use crate::Pen;
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::LazyLock;

use ulid::Ulid;

use crate::event::{DocAdd, Op, Said};
use crate::model::{DocId, Kept, TaskId};
use crate::state::State;

pub const KEY: &str = "task";

/// The front matter key a document of its own names the task it goes with.
pub const WITH_KEY: &str = "with_task";

// Turned by a fixed word so the document never answers to the permissions held over its task.
const TURNED: u128 = 0x5441_534b_5f44_4f43_5f4f;

const PREFIX: &str = "t_";

/// Named from the task and the turn, so machines agree and one made again after a delete is new.
pub fn file_at(task: TaskId, turn: u32) -> String {
    format!(
        "{PREFIX}{}-{turn:04}",
        task.to_string().to_ascii_lowercase()
    )
}

pub fn id_at(task: TaskId, turn: u32) -> DocId {
    Ulid::from_parts(
        task.timestamp_ms(),
        task.random() ^ TURNED ^ u128::from(turn),
    )
}

pub fn task_of_file(file: &str) -> Option<TaskId> {
    owned(file)
        .map(|(task, _)| task)
        .or_else(|| crate::step_pages::step_owned(file).map(|page| page.task))
}

/// The task and the id its own making would give a file, so taking it in early makes no twin.
pub fn owned(file: &str) -> Option<(TaskId, DocId)> {
    let (head, number) = file.get(PREFIX.len()..)?.rsplit_once('-')?;
    let turn = number.parse::<u32>().ok().filter(|turn| *turn > 0)?;
    let task = Ulid::from_string(&head.to_ascii_uppercase()).ok()?;
    // A name in another case still names this task, so no guard is passed by changing it.
    file_at(task, turn)
        .eq_ignore_ascii_case(file)
        .then(|| (task, id_at(task, turn)))
}

/// The front matter's line naming the task is bookkeeping, never what a search was looking for.
pub(crate) fn bookkept(line: &str) -> bool {
    line.split_once(':').is_some_and(|(key, _)| {
        let key = key.trim();
        key.eq_ignore_ascii_case(KEY) || key.eq_ignore_ascii_case(WITH_KEY)
    })
}

pub fn seed(task: TaskId) -> String {
    format!("---\n{KEY}: {task}\n---\n")
}

pub fn task_in(body: &str) -> Option<TaskId> {
    tisty_markdown::front::fields(body)
        .into_iter()
        .find(|one| one.key.eq_ignore_ascii_case(KEY))
        .and_then(|one| one.values.into_iter().next())
        .and_then(|said| Ulid::from_string(said.trim()).ok())
}

/// The task a document's `with_task:` line names, if it names one.
pub fn with_task_in(body: &str) -> Option<TaskId> {
    tisty_markdown::front::fields(body)
        .into_iter()
        .find(|one| one.key.eq_ignore_ascii_case(WITH_KEY))
        .and_then(|one| one.values.into_iter().next())
        .and_then(|said| Ulid::from_string(said.trim()).ok())
}

/// A version put back keeps the `with_task:` line the document has now, so going back never
/// puts it away with a task, nor brings it out of one.
pub fn with_task_kept(now: &str, was: &str) -> String {
    let line = |body: &str| {
        tisty_markdown::front::fields(body)
            .into_iter()
            .find(|one| one.key.eq_ignore_ascii_case(WITH_KEY))
            .map(|one| one.values.into_iter().next().unwrap_or_default())
    };
    match (line(now), line(was)) {
        (Some(said), had) if had.as_deref() != Some(said.as_str()) => {
            tisty_markdown::front::with_field(was, WITH_KEY, &said)
        }
        (None, Some(_)) => tisty_markdown::front::without_field(was, WITH_KEY),
        _ => was.to_string(),
    }
}

pub fn of(state: &State, task: TaskId) -> Option<&Kept> {
    state.docs.values().find(|kept| kept.task_of == Some(task))
}

/// A task leaving the log for good takes its document along, so its words do not outlive it.
pub fn erased_with(state: &State, task: TaskId) -> Vec<Op> {
    let words = of(state, task).map(|one| one.id);
    // A later turn's pages hang under its first turn's words, which stay, so they are named here.
    let mut ops: Vec<Op> = words
        .into_iter()
        .chain(
            step_pages_of(state, task)
                .filter(|one| words.is_none() || one.page_of != words)
                .map(|one| one.id),
        )
        .map(|id| Op::DocDelete { id })
        .collect();
    ops.push(Op::TaskDelete { id: task });
    ops
}

/// The pages of this task's own steps, never those of another turn of its routine.
pub fn step_pages_of(state: &State, task: TaskId) -> impl Iterator<Item = &Kept> {
    let held = state.tasks.get(&task);
    state.docs.values().filter(move |kept| {
        kept.step_of
            .is_some_and(|step| held.is_some_and(|one| one.step(step).is_some()))
    })
}

pub fn owner(state: &State, task: TaskId) -> TaskId {
    owned_by(state, task, &mut std::collections::HashMap::new())
}

// A first turn erased since still owns the words its later turns write in, kept for them.
fn owned_by(
    state: &State,
    task: TaskId,
    known: &mut std::collections::HashMap<TaskId, TaskId>,
) -> TaskId {
    let mut path = vec![task];
    let mut at = task;
    // A walk that loops is answered from where it started, so only a plain chain is remembered.
    let mut plain = true;
    let root = loop {
        if let Some(root) = known.get(&at) {
            break *root;
        }
        if path.len() > state.tasks.len() {
            plain = false;
            break at;
        }
        match state.tasks.get(&at).and_then(|one| one.after) {
            Some(before) if before == task => {
                plain = false;
                break at;
            }
            Some(before) if state.tasks.contains_key(&before) => {
                at = before;
                path.push(at);
            }
            Some(before) if state.docs.values().any(|one| one.task_of == Some(before)) => {
                break before;
            }
            _ => break at,
        }
    };
    if plain {
        for one in path {
            known.insert(one, root);
        }
    }
    root
}

/// A routine's words are its first turn's, but they lead to the turn still open, or else the last;
/// a step's page leads to the turn that holds its step.
pub fn behind(state: &State) -> std::collections::BTreeMap<String, TaskId> {
    let mut now: std::collections::BTreeMap<TaskId, TaskId> = std::collections::BTreeMap::new();
    let mut known = std::collections::HashMap::new();
    let turns = state.tasks.iter().filter(|(_, one)| one.after.is_some());
    for id in turns.map(|(id, _)| id) {
        let first = owned_by(state, *id, &mut known);
        let held = now.entry(first).or_insert(first);
        let open = |task: &TaskId| state.tasks.get(task).is_some_and(|it| it.is_open());
        if (open(id), *id) > (open(held), *held) {
            *held = *id;
        }
    }
    let step_turns: std::collections::HashMap<crate::model::StepId, TaskId> = state
        .tasks
        .values()
        .flat_map(|task| task.steps.iter().map(move |step| (step.id, task.id)))
        .collect();
    state
        .docs
        .values()
        .filter_map(|kept| {
            let task = state.of_a_task(kept)?;
            let turn = kept
                .step_of
                .and_then(|step| step_turns.get(&step).copied())
                .filter(|turn| owned_by(state, *turn, &mut known) == task);
            Some((
                kept.file.clone(),
                turn.or_else(|| now.get(&task).copied()).unwrap_or(task),
            ))
        })
        .collect()
}

// A name a deleted document held is swept from disk, and its id stays erased: both are skipped.
fn turn(state: &State, task: TaskId) -> u32 {
    let mut at = 1;
    while state.shed.contains(&file_at(task, at))
        || state.is_erased(id_at(task, at))
        || state.trash.contains_key(&id_at(task, at))
    {
        at += 1;
    }
    at
}

pub fn first_words(state: &State, task: TaskId) -> String {
    opened(state, task, "")
}

pub fn opened(state: &State, task: TaskId, template: &str) -> String {
    let one = state.tasks.get(&task);
    let mut said = one
        .and_then(|one| one.description.as_deref())
        .map(str::trim)
        .filter(|said| !said.is_empty());
    let mut steps = one.map(|one| crate::stages::lines(&crate::stages::ordered(one)));
    let mut out = seed(task);
    let template = template.replace("\r\n", "\n");
    let template = template.trim();
    if !template.is_empty() {
        out.push('\n');
        let mut gap = false;
        let mut last = "";
        for line in template.lines() {
            // The journal stays in the task's history, so the notes' hint is never filled from it.
            let notes_here = notes().contains(&last.trim());
            last = line;
            if std::mem::take(&mut gap) && !line.trim().is_empty() {
                out.push('\n');
            }
            out.push_str(line);
            out.push('\n');
            let Some(hint) = hinted(line) else {
                continue;
            };
            let held = match (boxed(hint), notes_here) {
                (true, _) => steps.take().filter(|lines| !lines.is_empty()),
                (false, true) => None,
                (false, false) => said.take().map(|said| format!("{}\n", deeper(said))),
            };
            if let Some(held) = held {
                out.push('\n');
                out.push_str(&held);
                gap = true;
            }
        }
    }
    if let Some(said) = said {
        out.push_str(&format!("\n{said}\n"));
    }
    match one {
        Some(one) => crate::stages::ticked(one, &out),
        None => out,
    }
}

/// Another machine's words for a task's page stay on the page under their own heading, never as a document apart.
pub fn kept_beside(page: &str, theirs: &str, heading: &str) -> String {
    let past = tisty_markdown::front::span(theirs).map_or(0, |at| at.end);
    let said = deeper(theirs[past..].trim());
    if said.trim().is_empty() || page.contains(&said) {
        return page.to_string();
    }
    let line = if page.contains("\r\n") { "\r\n" } else { "\n" };
    let kept = page.trim_end_matches(['\n', '\r']);
    format!("{kept}{line}{line}## {heading}{line}{line}{said}{line}")
}

// A description's own headings sit one level under its section, so they never read as the template's.
pub(crate) fn deeper(said: &str) -> String {
    let mut fenced = tisty_markdown::fences::fencing();
    said.lines()
        .map(|line| {
            if fenced(line) {
                return line.to_string();
            }
            let marks = line.chars().take_while(|one| *one == '#').count();
            let heading = (1..=6).contains(&marks) && line[marks..].starts_with([' ', '\t']);
            match heading {
                true => format!("{}{}", "#".repeat((marks + 1).clamp(3, 6)), &line[marks..]),
                false => unboxed(line),
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

// Words that were never steps keep their boxes as text, so bringing them to a page adds no step.
fn unboxed(line: &str) -> String {
    let bare = line.trim_start_matches(['>', ' ', '\t']);
    let rest = bare
        .strip_prefix(['-', '*', '+'])
        .or_else(|| {
            let digits = bare.chars().take_while(char::is_ascii_digit).count();
            (digits > 0)
                .then(|| bare[digits..].strip_prefix(['.', ')']))
                .flatten()
        })
        .filter(|rest| rest.starts_with([' ', '\t']))
        .map(str::trim_start);
    let boxed = rest.filter(|rest| {
        ["[ ]", "[x]", "[X]"].iter().any(|one| {
            rest.strip_prefix(one)
                .is_some_and(|after| after.is_empty() || after.starts_with([' ', '\t']))
        })
    });
    match boxed {
        Some(rest) => {
            let at = line.len() - rest.len();
            format!("{}\\{}", &line[..at], &line[at..])
        }
        None => line.to_string(),
    }
}

pub(crate) fn notes() -> &'static [&'static str] {
    crate::i18n::headings("core.taskPage.notes")
}

pub fn ready_when(page: &str) -> Option<String> {
    said_under(page, "core.taskPage.doneWhen")
}

pub fn closed_with(page: &str) -> Option<String> {
    said_under(page, "core.taskPage.whenItCloses")
}

fn said_under(page: &str, heading: &str) -> Option<String> {
    let (_, words) = crate::closing::held(page, crate::i18n::headings(heading))?;
    let mut said = page[words].to_string();
    while let Some(open) = said.find("<!--") {
        let close = said[open..]
            .find("-->")
            .map_or(said.len(), |at| open + at + "-->".len());
        said.replace_range(open..close, "");
    }
    let said = said.trim();
    (!said.is_empty()).then(|| said.to_string())
}

const TASK: [&str; 5] = [
    "core.taskPage.description",
    "core.taskPage.doneWhen",
    "core.taskPage.steps",
    "core.taskPage.notes",
    "core.taskPage.whenItCloses",
];

const ROUTINE: [&str; 3] = [
    "core.routinePage.whatFor",
    "core.routinePage.everyRound",
    "core.routinePage.thisTime",
];

struct Templates {
    task: String,
    routine: String,
}

static TEMPLATES: LazyLock<BTreeMap<&'static str, Templates>> = LazyLock::new(|| {
    crate::i18n::languages()
        .map(|lang| {
            let page = |sections: &[&str]| {
                sections
                    .iter()
                    .map(|key| {
                        format!(
                            "## {}
<!-- {} -->
",
                            crate::i18n::t(lang, key),
                            crate::i18n::t(lang, &format!("{key}Hint"))
                        )
                    })
                    .collect::<Vec<_>>()
                    .join(
                        "
",
                    )
            };
            let made = Templates {
                task: page(&TASK),
                routine: page(&ROUTINE),
            };
            (lang, made)
        })
        .collect()
});

/// Whoever writes on a task writes on its page, made from its template the first time.
pub fn wrote(
    paths: &crate::Paths,
    store: &mut crate::Store,
    task: TaskId,
    edit: impl FnOnce(&str, &crate::model::Task) -> Option<String>,
) -> crate::Result<()> {
    written_on(paths, store, task, true, edit)
}

// A note added beside the page keeps no step back, so going back never takes it off unseen.
pub fn noted_beside(
    paths: &crate::Paths,
    store: &mut crate::Store,
    task: TaskId,
    edit: impl FnOnce(&str, &crate::model::Task) -> Option<String>,
) -> crate::Result<()> {
    written_on(paths, store, task, false, edit)
}

fn written_on(
    paths: &crate::Paths,
    store: &mut crate::Store,
    task: TaskId,
    keep: bool,
    edit: impl FnOnce(&str, &crate::model::Task) -> Option<String>,
) -> crate::Result<()> {
    let mut state = State::replay(&store.read_all()?);
    let Some(first) = state.tasks.get(&task).cloned() else {
        return Ok(());
    };
    let by = state.signed.alias.clone();
    let writer = crate::history::Writer::now(paths.data(), store.via());
    let owner = owner(&state, task);
    let (file, made) = match of(&state, owner) {
        Some(kept) => (kept.file.clone(), false),
        None => {
            let config = crate::Config::load_or_init(paths)?;
            let body = opened(&state, task, template(&first, config.locale.as_deref()));
            let (op, created) =
                made_with(&paths.docs(), &writer, &state, owner, &body, by.clone())?;
            let file = match &op {
                Op::DocAdd { d, .. } => d.file.clone(),
                _ => return Ok(()),
            };
            store.write_one(op)?;
            state = State::replay(&store.read_all()?);
            (file, created)
        }
    };
    let Some(now) = state.tasks.get(&task) else {
        return Ok(());
    };
    let edited = |was: &str| edit(was, now).filter(|said| said != was);
    // A page made just now has only its template to go back to, which would take the write off.
    let whole = match keep && !made {
        true => crate::docs::amend(&paths.docs(), &writer, &file, edited)?,
        false => crate::docs::amend_unkept(&paths.docs(), &writer, &file, edited)?,
    };
    let Some(whole) = whole else {
        return Ok(());
    };
    let mut told = state.settling(&file, &whole);
    if let Some(kept) = state.docs.values().find(|one| one.file == file) {
        let said = Said::of(&whole).by(by);
        if said.news_for(kept) {
            told.push(Op::DocSaid {
                id: kept.id,
                d: said,
            });
        }
    }
    if !told.is_empty() {
        store.write_batch(told)?;
    }
    Ok(())
}

/// The page a task opens on, in the language Tisty speaks: one that comes back is a routine's.
pub fn template(task: &crate::model::Task, configured: Option<&str>) -> &'static str {
    let lang = crate::i18n::lang_of(&crate::model::spoken(configured));
    let Some(made) = TEMPLATES
        .get(lang)
        .or_else(|| TEMPLATES.get(crate::i18n::FALLBACK))
    else {
        return "";
    };
    match task.repeat.is_some() || task.after.is_some() {
        true => &made.routine,
        false => &made.task,
    }
}

/// A description goes in the first section with a plain hint, or at the end of a page without one.
pub fn described(body: &str, said: &str) -> String {
    let said = deeper(said.trim());
    let said = said.as_str();
    let lines: Vec<&str> = body.split_inclusive('\n').collect();
    let level = |line: &str| {
        let marks = line.trim_start().chars().take_while(|c| *c == '#').count();
        ((1..=6).contains(&marks) && line.trim_start()[marks..].starts_with([' ', '\t']))
            .then_some(marks)
    };
    let slot = (1..lines.len()).find(|at| {
        level(lines[at - 1]).is_some() && hinted(lines[*at]).is_some_and(|hint| !boxed(hint))
    });
    let Some(hint) = slot else {
        if body.contains(said) {
            return body.to_string();
        }
        let mut out = body.trim_end_matches(['\n', '\r']).to_string();
        if !out.is_empty() {
            out.push_str("\n\n");
        }
        out.push_str(said);
        out.push('\n');
        return out;
    };
    // The description's own headings sit deeper than its section, so only a peer of the section ends it.
    let own = level(lines[hint - 1]).unwrap_or(1);
    let mut fenced = false;
    let end = (hint + 1..lines.len())
        .find(|at| {
            let bare = lines[*at].trim_start();
            if bare.starts_with("```") || bare.starts_with("~~~") {
                fenced = !fenced;
            }
            !fenced && level(lines[*at]).is_some_and(|marks| marks <= own)
        })
        .unwrap_or(lines.len());
    let mut out: String = lines[..=hint].concat();
    if !out.ends_with('\n') {
        out.push('\n');
    }
    out.push('\n');
    out.push_str(said);
    out.push('\n');
    if end < lines.len() {
        out.push('\n');
        out.push_str(&lines[end..].concat());
    }
    out
}

pub fn holds_description(page: &str, said: &str) -> bool {
    let page: Vec<&str> = page.lines().map(str::trim_end).collect();
    let written = deeper(said.trim());
    let said: Vec<&str> = written.lines().map(str::trim_end).collect();
    !said.is_empty() && page.windows(said.len()).any(|one| one == said.as_slice())
}

// The window reads a box hint the same way, so both agree on which hint asks for steps.
pub(crate) fn boxed(hint: &str) -> bool {
    hint.strip_prefix('-')
        .is_some_and(|rest| rest.trim_start().starts_with("[ ]"))
}

fn hinted(line: &str) -> Option<&str> {
    line.trim()
        .strip_prefix("<!--")?
        .strip_suffix("-->")
        .map(str::trim)
}

/// `from` is the turn asking: a routine's document is its first turn's, seeded with today's steps.
pub fn made(
    root: &Path,
    writer: &crate::history::Writer,
    state: &State,
    task: TaskId,
    from: TaskId,
    template: &str,
    by: Option<String>,
) -> crate::Result<Op> {
    let first = opened(state, from, template);
    made_with(root, writer, state, task, &first, by).map(|(op, _)| op)
}

/// Made with the words a person already wrote; false when the file was there before them.
pub fn made_with(
    root: &Path,
    writer: &crate::history::Writer,
    state: &State,
    task: TaskId,
    first: &str,
    by: Option<String>,
) -> crate::Result<(Op, bool)> {
    let (id, file) = planned(state, task);
    let created = crate::docs::create_named_by(root, writer, &file, first)?;
    let body = match created {
        true => first.to_string(),
        false => crate::docs::read(root, &file)?,
    };
    let op = Op::DocAdd {
        id,
        d: DocAdd {
            file,
            order: crate::order::last_of(state.docs.values().map(|one| one.order.as_str())),
            by,
            said: Some(Said::of(&body)),
            task_of: Some(task),
            ..DocAdd::default()
        },
    };
    Ok((op, created))
}

pub(crate) fn planned(state: &State, task: TaskId) -> (DocId, String) {
    match of(state, task) {
        Some(kept) => (kept.id, kept.file.clone()),
        None => {
            let at = turn(state, task);
            (id_at(task, at), file_at(task, at))
        }
    }
}

// What all the turns of a task say at once, read in one walk over the tasks.
struct Turns {
    any: bool,
    held: bool,
    closed: Option<jiff::Timestamp>,
}

// Still open, or a part of another: either keeps the documents that name it in sight.
fn holding(task: &crate::model::Task) -> bool {
    task.is_open() || task.part_of.is_some()
}

impl State {
    // Every turn of a task, its first included; the walk back is remembered across them.
    pub(crate) fn each_turn(&self, first: TaskId) -> impl Iterator<Item = &crate::model::Task> {
        let mut known = std::collections::HashMap::new();
        self.tasks
            .get(&first)
            .into_iter()
            .chain(self.tasks.values().filter(move |one| {
                one.id != first
                    && one.after.is_some()
                    && owned_by(self, one.id, &mut known) == first
            }))
    }

    fn some_turn(&self, first: TaskId, is: impl Fn(&crate::model::Task) -> bool) -> bool {
        self.each_turn(first).any(is)
    }

    /// The turn whose steps hold a step page's step; none when the page is no step's or the step is gone.
    pub fn turn_of_step_page(&self, kept: &crate::model::Kept) -> Option<&crate::model::Task> {
        let step = kept.step_of?;
        let first = kept
            .page_of
            .and_then(|up| self.docs.get(&up))
            .and_then(|up| up.task_of)
            .or_else(|| crate::step_pages::step_owned(&kept.file).map(|page| page.task))?;
        self.each_turn(first).find(|turn| turn.step(step).is_some())
    }

    fn turns(&self, first: TaskId) -> Turns {
        let mut turns = Turns {
            any: false,
            held: false,
            closed: None,
        };
        for one in self.each_turn(first) {
            turns.any = true;
            turns.held |= holding(one);
            turns.closed = turns.closed.max(one.completed_at);
            if turns.held {
                break;
            }
        }
        turns
    }

    // The mother's closed turns, or nothing when none is closed for good: an open turn, or one
    // part of another, keeps the document out, and so does a task that is not here at all.
    fn closed_mother(&self, named: TaskId) -> Option<Option<jiff::Timestamp>> {
        let first = owner(self, named);
        // Cut short where the task named or its first turn holds already, before walking every task.
        if [named, first]
            .iter()
            .any(|id| self.tasks.get(id).is_some_and(holding))
        {
            return None;
        }
        let turns = self.turns(first);
        (turns.any && !turns.held).then_some(turns.closed)
    }

    /// A task's words, and any page hung under them, are seen while one of its turns is in sight.
    pub fn doc_in_sight(&self, kept: &crate::model::Kept) -> bool {
        if let Some(turn) = self.turn_of_step_page(kept) {
            return !turn.folded();
        }
        let words_in_sight = |kept: &crate::model::Kept| {
            kept.task_of
                .is_none_or(|first| self.some_turn(first, |task| !task.folded()))
        };
        words_in_sight(kept)
            && kept
                .page_of
                .and_then(|up| self.docs.get(&up))
                .is_none_or(words_in_sight)
    }

    // Such a page would name its task to an agent through its place, as the shut diary would.
    pub fn hung_out_of_sight(&mut self) {
        let hidden: Vec<crate::model::DocId> = self
            .docs
            .values()
            .filter(|one| one.task_of.is_none() && !self.doc_in_sight(one))
            .map(|one| one.id)
            .collect();
        for id in hidden {
            self.docs.remove(&id);
        }
    }

    /// A task's words are put away with it, and come back the moment any turn of it is open again.
    /// So is a document that names the task it goes with.
    pub fn closed_with_its_task(&self, kept: &crate::model::Kept) -> bool {
        if let Some(turn) = self.turn_of_step_page(kept) {
            return !turn.is_open() || self.gone_with_its_mother(kept);
        }
        let words = match kept.step_of {
            Some(_) => kept
                .page_of
                .and_then(|up| self.docs.get(&up))
                .unwrap_or(kept),
            None => kept,
        };
        words
            .task_of
            .is_some_and(|first| !self.some_turn(first, crate::model::Task::is_open))
            || self.gone_with_its_mother(kept)
    }

    // A language goes with the task its anchor names; a page or a task's words name none of their own.
    fn naming_its_mother<'a>(
        &'a self,
        kept: &'a crate::model::Kept,
    ) -> Option<(&'a crate::model::Kept, TaskId)> {
        let own = kept
            .translation_of
            .and_then(|anchor| self.docs.get(&anchor))
            .unwrap_or(kept);
        let named = own.with_task?;
        self.names_its_mother(kept).then_some((own, named))
    }

    /// Whether the task a document's `with_task:` line names is still here, any turn of it.
    pub fn mother_stands(&self, kept: &crate::model::Kept) -> bool {
        self.naming_its_mother(kept)
            .is_some_and(|(_, named)| self.some_turn(owner(self, named), |_| true))
    }

    /// The open turn of the task a document goes with, else its latest, and whether it is open.
    pub fn its_mother(&self, kept: &crate::model::Kept) -> Option<(&crate::model::Task, bool)> {
        let (_, named) = self.naming_its_mother(kept)?;
        let first = owner(self, named);
        let shown = self
            .tasks
            .values()
            .filter(|one| one.id == first || (one.after.is_some() && owner(self, one.id) == first))
            .max_by_key(|one| (one.is_open(), one.id))?;
        Some((shown, shown.is_open()))
    }

    /// The documents that go with a task, any turn of it, one for all its languages.
    pub fn going_with(&self, task: TaskId) -> Vec<&crate::model::Kept> {
        let first = owner(self, task);
        let mut all: Vec<&crate::model::Kept> = self
            .docs
            .values()
            .filter(|kept| kept.translation_of.is_none())
            .filter(|kept| {
                self.naming_its_mother(kept)
                    .is_some_and(|(_, named)| owner(self, named) == first)
            })
            .collect();
        all.sort_by_key(|kept| (kept.made, kept.id));
        all
    }

    pub fn names_its_mother(&self, kept: &crate::model::Kept) -> bool {
        let own = kept
            .translation_of
            .and_then(|anchor| self.docs.get(&anchor))
            .unwrap_or(kept);
        kept.page_of.is_none()
            && kept.task_of.is_none()
            && own.page_of.is_none()
            && own.task_of.is_none()
    }

    /// A document goes with the task its `with_task:` line names once no turn of that task is
    /// open. Only a task of its own counts, never a part of another, nor a card under AGENTS. A
    /// line written after the task last closed waits for the next closing, or the person's word.
    pub fn gone_with_its_mother(&self, kept: &crate::model::Kept) -> bool {
        let Some((own, named)) = self.naming_its_mother(kept) else {
            return false;
        };
        let Some(closed) = self.closed_mother(named) else {
            return false;
        };
        !line_waits(own, named, closed)
            && !crate::agents::holds(self, kept)
            && !crate::agents::holds(self, own)
    }

    /// Whether a document stays only because its line was written after its closed task last closed.
    pub fn waits_for_its_mother(&self, kept: &crate::model::Kept) -> bool {
        let Some((own, named)) = self.naming_its_mother(kept) else {
            return false;
        };
        let Some(closed) = self.closed_mother(named) else {
            return false;
        };
        line_waits(own, named, closed)
            && !crate::agents::holds(self, kept)
            && !crate::agents::holds(self, own)
    }
}

// A line written after its task last closed waits, unless the person gave their word for it.
fn line_waits(own: &crate::model::Kept, named: TaskId, closed: Option<jiff::Timestamp>) -> bool {
    own.with_task_agreed != Some(named)
        && own
            .with_task_at
            .is_some_and(|at| closed.is_none_or(|closed| at > closed))
}

#[cfg(test)]
#[path = "task_docs_test.rs"]
mod tests;
