use serde_json::{Value, json};
use tisty_core::Paths;

use tisty_core::State;
use tisty_core::api::tasks::standing::Standing;
use tisty_core::model::{Priority, Step, Tag, Task, TaskId};

use super::asked::{strings, text};
use super::dropped::{self, decided_not_to_do};
use super::jsonrpc::{mirrored, told};
use super::layered_reading::{self, Reading, Wanted};
use super::lists;
use super::mistaken::not_a_task_id;
use super::pressing::{name_pressing, pressed, pressing, tallied};
use super::resuming::{
    Asked, Heard, LEFT_NAMED, LeftOff, MOVED_PAGE, MOVED_SHOWN, Moved, Since, Window, ended_task,
    last_task, left_off, looks_now, moved_since, seen_whole, whose,
};
use super::task_reading::{Label, Page, widened, window};
use super::task_state::Stated;
use super::unpathing::unpathed_body;
use super::{Refused, hitch, named, opened, trail, when};
use tisty_core::api::documents::attach;
use tisty_core::api::documents::docs;
use tisty_core::api::mcp::agent;
use tisty_core::api::tasks::stages;
use tisty_core::api::tasks::task_docs;

const TASK_ONLY: [&str; 4] = ["fields", "notes", "ref", "full"];
const WAITING: &str = "waiting on the person";
const SAID_WAITING: &str = "said done, waiting on the person";
// `full` on a large mother spends the context its index and one `ref` would have saved.
const LAYERED_FIRST: &str = "`workspace_read` it without `full`: its index first, then the `ref` \
                             of the step you take up.";
const DOC_ONLY: [&str; 9] = [
    "section", "from", "to", "chars", "cursor", "as", "marks", "versions", "version",
];

pub(super) fn read(paths: &Paths, args: &Value) -> Result<Value, Refused> {
    let (only, other) = match (text(args, "task"), text(args, "doc")) {
        (Some(_), Some(_)) => {
            return Err(Refused::Tool(
                "`workspace_read` reads one thing at a time: a `task` or a `doc`, not both.".into(),
            ));
        }
        (None, None) => {
            return Err(Refused::Tool(
                "`workspace_read` needs a `task` id or a `doc` id; `workspace_search` finds either."
                    .into(),
            ));
        }
        (Some(_), None) => (&DOC_ONLY[..], "a `doc`"),
        (None, Some(_)) => (&TASK_ONLY[..], "a `task`"),
    };
    if text(args, "task").is_some() {
        sized(args)?;
    }
    let sized_here = |key: &str| text(args, "task").is_some() && SIZED.contains(&key);
    if let Some(stray) = only
        .iter()
        .find(|key| args.get(**key).is_some() && !sized_here(key))
    {
        return Err(Refused::Tool(format!(
            "`{stray}` is for reading {other}, so it goes with {other} id. Nothing was read."
        )));
    }
    match text(args, "task") {
        Some(said) => read_task(paths, args, said),
        None => super::papers::reading::read_doc(paths, args),
    }
}

// A task read is sized by `chars` and carried on by `cursor` only where it holds that much.
const SIZED: [&str; 2] = ["chars", "cursor"];

fn sized(args: &Value) -> Result<(), Refused> {
    let full = args.get("full").and_then(Value::as_bool).unwrap_or(false);
    let all = args.get("notes").and_then(Value::as_u64) == Some(0);
    if args.get("ref").is_some() {
        return Ok(());
    }
    if args.get("cursor").is_some() && !all {
        return Err(Refused::Tool(
            "`cursor` on a task carries on a `notes: 0` read in parts; its trail pages with \
             `view: \"trail\"`. Nothing was read."
                .into(),
        ));
    }
    if args.get("chars").is_some() && !full && !all {
        return Err(Refused::Tool(format!(
            "`chars` on a task sizes a `full: true` read or a `notes: 0` one, up to {}. Nothing \
             was read.",
            super::task_reading::ASKED_AT_MOST
        )));
    }
    Ok(())
}

fn read_task(paths: &Paths, args: &Value, said: String) -> Result<Value, Refused> {
    let today = jiff::ZonedDateTime::now().date();
    let (state, store) = opened(paths)?;
    let Ok(id) = said.parse::<TaskId>() else {
        return Err(Refused::Tool(not_a_task_id(&state, &said)));
    };
    if let Some(task) = state.tasks.get(&id).filter(|one| decided_not_to_do(one)) {
        let card = dropped::card(&state, task);
        return Ok(told(
            format!("{} {}", dropped::told(&card), dropped::ONLY_THIS),
            card,
        ));
    }
    // Hidden is the person taking something out of sight. An agent reading its journal whole
    // would undo that decision on the one task most likely to deserve it.
    let Some(task) = state.tasks.get(&id).filter(|one| !one.folded()) else {
        if state.is_erased(id) {
            return Err(gone(&state, &said));
        }
        return Err(Refused::Tool(format!(
            "no task here has the id {said}. Look it up again with `workspace_search`."
        )));
    };

    let asked = strings(args, "fields")?;
    if let Some(odd) = asked
        .iter()
        .find(|one| !READ_FIELDS.contains(&one.as_str()))
    {
        return Err(Refused::Tool(format!(
            "`fields` has no {odd:?}. The notes are `journal`, the page `document`, the records \
             `prs` and `issues`, the foot and its weights `said`; every key: {}.",
            READ_FIELDS.join(", ")
        )));
    }
    let wants = |key: &str| asked.is_empty() || asked.iter().any(|one| one == key);

    let mut whole = match asked.is_empty() {
        true => brief(task, &state, today),
        false => {
            let brief = brief(task, &state, today);
            let mut kept = serde_json::Map::new();
            kept.insert("id".into(), json!(task.id.to_string()));
            for key in &asked {
                if let Some(one) = brief.get(key.as_str()) {
                    kept.insert(key.clone(), one.clone());
                }
            }
            Value::Object(kept)
        }
    };
    let full = args.get("full").and_then(Value::as_bool).unwrap_or(false);
    let reference = text(args, "ref");
    if task.read_in_layers() {
        let asked_for = match (&reference, full) {
            (Some(_), true) => {
                return Err(Refused::Tool(
                    "`ref` reads one step or record and `full` all of the task: send one of them."
                        .into(),
                ));
            }
            (Some(said), false) => Wanted::Ref(said),
            (None, true) => Wanted::Full,
            (None, false) => Wanted::Index,
        };
        let reading = Reading {
            paths,
            state: &state,
            store: &store,
            task,
            brief: whole,
            asked: &asked,
            log: Default::default(),
            story: Default::default(),
        };
        let (plainly, whole) = layered_reading::read(&reading, args, asked_for)?;
        return answered(&state, task, args, plainly, whole);
    }
    if reference.is_some() {
        return Err(Refused::Tool(format!(
            "`ref` opens one step or record of a task kept in layers; {} reads whole without it.",
            named_task(&state, task)
        )));
    }
    if full {
        return Err(Refused::Tool(format!(
            "`full` brings every page of a task kept in layers; {} reads whole without it, \
             and `view: \"trail\"` brings its trail.",
            named_task(&state, task)
        )));
    }
    let owner = task_docs::owner(&state, task.id);
    let (page, page_print) = wants("document")
        .then(|| {
            let kept = task_docs::of(&state, owner)?;
            let body = docs::read(&paths.docs(), &kept.file).ok()?;
            let print = attach::printed(body.as_bytes());
            // The page comes back as it is stored, so it can be written back as it came.
            let (body, boxed) = stages::ticked_boxes(task, &body);
            let yours = task.is_open();
            let digest = docs::read_notes_before(paths.data(), &kept.file)
                .filter(|slot| !slot.undone)
                .map(|slot| slot.after);
            Some((
                Page::new(kept.file.clone(), body, boxed, yours, digest),
                print,
            ))
        })
        .flatten()
        .unzip();
    let named = |key: &str| asked.iter().any(|one| one == key);
    let shown_page = page.as_ref().and_then(Page::whole);
    let description = task.description.as_deref().filter(|one| {
        named("description")
            || (wants("description")
                && !shown_page.is_some_and(|page| task_docs::holds_description(&page.body, one)))
    });
    let steps_apart = task
        .steps
        .iter()
        .any(|one| !shown_page.is_some_and(|page| page.boxed.contains(&one.id)));
    if let Some(body) = description {
        whole["description"] = json!(body);
    }
    let waiting = |one: &Step| task.is_open() && one.said && !one.done;
    if wants("steps") && !task.steps.is_empty() {
        whole["steps"] = json!(
            task.steps
                .iter()
                .map(|one| {
                    let mut step = json!({ "text": one.text, "done": one.done });
                    if one.by_agent {
                        step["by_agent"] = json!(true);
                    }
                    if waiting(one) {
                        step["said_done"] = json!(true);
                    }
                    step
                })
                .collect::<Vec<_>>()
        );
    }
    // The page no longer copies the journal, so the answer says how many notes it holds, as the window does.
    let noted = task.journal().count();
    if let Some(page) = &page {
        whole["document"] = page.structured();
        whole["document"]["print"] = json!(page_print);
        if noted > 0 {
            whole["document"]["journal"] = json!(noted);
        }
    } else if noted > 0 && wants("journal") {
        whole["journal_notes"] = json!(noted);
    }
    let parts: Vec<&Task> = state
        .parts_of(task.id)
        .filter(|one| !one.folded())
        .collect();
    if wants("parts") && !parts.is_empty() {
        whole["parts"] = json!(
            parts
                .iter()
                .map(|one| {
                    let mut part = json!({ "id": one.id.to_string(), "title": one.title, "status": one.status });
                    if waiting_word(one).is_some() {
                        part["stage"] = json!("waiting");
                    }
                    part
                })
                .collect::<Vec<_>>()
        );
    }
    let stated = (wants("state") || wants("journal"))
        .then(|| Stated::of(paths, &state, task, page.as_ref()));
    let journal: Vec<&tisty_core::model::LogEntry> = task.journal().collect();
    let after = stated.as_ref().and_then(Stated::after);
    let notes = window(&journal, widened(args)?, after, kept_here, |one| Label {
        by: one
            .by
            .as_ref()
            .and_then(|by| whose(&state, by, one.via.as_deref(), one.at, store.device())),
        step: None,
        key: task.important(one.id).is_some(),
    });
    if wants("journal") {
        notes.structured(&mut whole);
        notes.counted(&mut whole, UNPATHED);
    }
    if let Some(stated) = stated.as_ref().filter(|_| wants("state")) {
        stated.structured(&mut whole, &notes);
    }
    if wants("kept") && !task.references().is_empty() {
        whole["kept"] = json!(
            task.references()
                .iter()
                .map(|one| json!({ "target": one.target, "label": one.label }))
                .collect::<Vec<_>>()
        );
    }

    let mut plainly = named_task(&state, task);
    if !task.is_open() {
        let notice = format!(
            "{} — {}: it reads as it ended, and nothing on it changes",
            standing(task),
            how_it_ended(task)
        );
        plainly.push_str(&format!(" ({notice})"));
        whole["notice"] = json!(notice);
    }
    plainly.push_str(&facts_line(&whole));
    if let Some(stated) = stated.as_ref().filter(|_| wants("state")) {
        plainly.push_str(&stated.told(&notes));
    }
    if let Some(body) = description {
        plainly.push_str("\n\n");
        plainly.push_str(body);
    }
    if wants("steps") && steps_apart {
        for one in &task.steps {
            plainly.push_str(&match (one.done, waiting(one)) {
                (true, _) => format!("\n[x] {}", one.text),
                (false, true) => format!("\n[~] {} ({SAID_WAITING})", one.text),
                (false, false) => format!("\n[ ] {}", one.text),
            });
        }
    }
    if let Some(page) = &page {
        plainly.push_str(&page.told());
    }
    // The page comes back as stored, so a box an agent said done is told after it.
    if wants("steps") && !steps_apart && task.steps.iter().any(waiting) {
        plainly.push_str("\n\nOn its page, steps an agent said done:");
        for one in task.steps.iter().filter(|one| waiting(one)) {
            plainly.push_str(&format!("\n[~] {} ({SAID_WAITING})", one.text));
        }
    }
    if wants("parts") {
        for one in &parts {
            let (mark, waiting) = match (one.is_open(), waiting_word(one)) {
                (false, _) => ('x', String::new()),
                (true, Some(word)) => ('~', format!(" ({word}, {WAITING})")),
                (true, None) => (' ', String::new()),
            };
            plainly.push_str(&format!(
                "\npart [{mark}] {} — {}{waiting}",
                one.id, one.title
            ));
        }
    }
    if wants("journal") {
        plainly.push_str(&notes.told(UNPATHED));
    }
    answered(&state, task, args, plainly, whole)
}

fn answered(
    state: &State,
    task: &Task,
    args: &Value,
    plainly: String,
    mut whole: Value,
) -> Result<Value, Refused> {
    super::each::said_once(&mut whole, &["journal", "parts"]);
    let print = answer_print(&plainly, &whole, &unseen(state, task));
    if let Some(since) = text(args, "print").and_then(|held| held_since(&held, &print)) {
        return Ok(told(
            format!(
                "Nothing on {} changed since you read it{since}: what you hold still stands. \
                 Without `print`, `workspace_read` brings it whole again.",
                named_task(state, task)
            ),
            json!({ "id": task.id.to_string(), "status": task.status, "unchanged": true, "print": text(args, "print") }),
        ));
    }
    whole["print"] = json!(format!("{print}.{}", jiff::Timestamp::now().as_second()));
    Ok(mirrored(plainly, whole))
}

fn answer_print(plainly: &str, whole: &Value, unseen: &str) -> String {
    let shown = format!("{plainly}\n{whole}\n{unseen}");
    attach::printed(shown.as_bytes())[..PRINT_HELD].to_string()
}

// An index cuts steps and never shows a step's page, yet either moving must move the print.
fn unseen(state: &State, task: &Task) -> String {
    let owner = task_docs::owner(state, task.id);
    let parts: Vec<&Task> = state.parts_of(task.id).collect();
    let mut pages: Vec<&tisty_core::model::Kept> = state
        .docs
        .values()
        .filter(|one| {
            state
                .of_a_task(one)
                .is_some_and(|of| of == task.id || of == owner)
        })
        .collect();
    pages.sort_by_key(|one| one.id);
    serde_json::to_string(&(task, parts, pages)).unwrap_or_default()
}

// The print carries the second it was read at, so «unchanged since» needs no memory of the call.
fn held_since(held: &str, print: &str) -> Option<String> {
    let (said, at) = held.split_once('.').unwrap_or((held, ""));
    if said != print {
        return None;
    }
    let since = at
        .parse::<i64>()
        .ok()
        .and_then(|second| jiff::Timestamp::from_second(second).ok())
        .map(|at| format!(", {}", when(at)))
        .unwrap_or_default();
    Some(since)
}

const PRINT_HELD: usize = 16;

pub(super) fn catch_up(paths: &Paths, args: &Value) -> Result<Value, Refused> {
    let (state, store) = opened(paths)?;
    let today = jiff::ZonedDateTime::now().date();

    let listed = lists::open_by_name(&state);
    let named: Vec<&str> = listed.iter().map(|(name, _)| *name).collect();

    let mut folders: Vec<String> = state
        .folders
        .keys()
        .filter(|id| !state.folder_away(**id))
        .map(|id| trail(&state, *id))
        .collect();
    folders.sort();

    let tags = counted_tags(&state);

    let log = store.read_all().map_err(hitch)?;
    let head = cursor_head(&log);

    let mut kept = serde_json::Map::new();
    kept.insert("lists".into(), json!(named));
    if !folders.is_empty() {
        kept.insert(
            "folders".into(),
            json!(folders.iter().take(AT_A_GLANCE).collect::<Vec<_>>()),
        );
    }
    if folders.len() > AT_A_GLANCE {
        kept.insert("folders_more".into(), json!(folders.len() - AT_A_GLANCE));
    }
    if !tags.is_empty() {
        kept.insert(
            "tags".into(),
            json!(
                tags.iter()
                    .take(TAGS_AT_A_GLANCE)
                    .map(|(one, times)| json!({ "tag": one, "times": times }))
                    .collect::<Vec<_>>()
            ),
        );
    }
    if tags.len() > TAGS_AT_A_GLANCE {
        kept.insert("tags_more".into(), json!(tags.len() - TAGS_AT_A_GLANCE));
    }
    let open = state
        .tasks
        .values()
        .filter(|one| one.is_open() && !one.folded())
        .count();
    let papers = state.papers().filter(|one| !state.held_away(one)).count();
    let pressing = pressing(&state, today);
    let tally = tallied(&pressing);
    let mut counts = json!({ "open": open, "docs": papers });
    for (how, many) in &tally {
        counts[how] = json!(many);
    }
    kept.insert("counts".into(), counts);
    if let Some(head) = head {
        kept.insert("cursor".into(), json!(head.to_string()));
    }

    let left = left_off(
        paths,
        &state,
        log.iter().rev().filter(|one| one.device == *store.device()),
        LEFT_NAMED,
    );
    let mut said = Vec::new();
    if let Some(task) = last_task(&state, &left) {
        let on = left
            .task_at
            .map(|at| format!(", {}", when(at)))
            .unwrap_or_default();
        let progress = super::brain::project::progress(paths, &state, task);
        said.push(format!(
            "Last open task an agent worked on here: {}{on}: {}.",
            named_task(&state, task),
            progress.told()
        ));
        let mut last = json!({ "id": task.id.to_string(), "title": task.title });
        progress.put(&mut last);
        last["said"] = json!(progress.how_far());
        if let Some(list) = list_of(&state, task) {
            last["list"] = json!(list);
        }
        if let Some(at) = left.task_at {
            last["at"] = json!(when(at));
        }
        if task.read_in_layers() {
            said.push(LAYERED_FIRST.into());
            last["read"] = json!(LAYERED_FIRST);
        }
        kept.insert("last".into(), last);
    } else if let Some(task) = ended_task(&state, &left) {
        let how = match &task.resolved {
            _ if task.hidden => "the person put it out of sight",
            _ if task.dropped_by_agent() => "an agent dropped it, not the person",
            _ if task.is_dropped() => "the person dropped it",
            _ if !task.is_open() => "it is closed",
            Some(said) if said.drop => {
                "an agent said it is not being done, and it waits for the person"
            }
            Some(_) => "an agent said it is done, and it waits for the person",
            None => "it is closed",
        };
        let named = match task.hidden {
            true => String::new(),
            false => format!(", {},", named_task(&state, task)),
        };
        said.push(format!(
            "The task an agent here was last on{named} is not open to pick up: {how}."
        ));
    }
    let asked = match text(args, "since") {
        None => None,
        Some(since) => Some(
            Window::read(&since, &jiff::tz::TimeZone::system()).ok_or_else(|| {
                Refused::Tool(format!(
                    "`since` has to be a `cursor` a previous `workspace_resume` handed back, an \
                     instant with its offset such as 2026-12-10T17:00:00Z, or a day such as \
                     2026-12-10, not {since:?}."
                ))
            })?,
        ),
    };
    if asked.is_none() {
        others_named(&state, &left, &mut said, &mut kept);
    }
    let since = asked
        .map(Since::Asked)
        .or_else(|| left.seen.clone().map(Since::Seen))
        .or(left.at.map(Since::At));
    let mut seen = seen_whole(&log);
    let mut heard = Heard::new();
    let mut whole = true;
    if let Some(since) = &since {
        let moved = moved_since(
            &state,
            &log,
            Asked {
                since,
                mine_too: asked.is_some(),
                seen: left.seen.clone().unwrap_or_default(),
                heard: asked.map_or_else(|| left.heard.clone(), |_| Heard::new()),
            },
            store.device(),
            today,
        );
        let by = moved_by(&moved, asked.is_some());
        let from = moved_from(
            asked,
            left.looked_at.or_else(|| since.latest()),
            &left.heard,
        );
        let cut = moved.cut();
        whole = !cut;
        let shown = moved.page;
        said.push(moved_head(&moved, asked.is_some(), &from, &by));
        if !moved.lines.is_empty() {
            said.push(moved.lines.join("\n"));
        }
        if asked.is_some() {
            said.push(REPLAY.to_string());
        }
        if let Some(cursor) = asked
            .zip(head)
            .and_then(|(window, head)| window_cursor(window, head, cut.then_some(shown)))
        {
            kept.insert("cursor".into(), json!(cursor));
        }
        if asked.is_none()
            && let Some(at) = since.latest()
        {
            kept.insert("since".into(), json!(at.to_string()));
        }
        for (key, more, shown) in [
            ("tasks", moved.tasks_more, moved.tasks),
            ("docs", moved.docs_more, moved.docs),
        ] {
            if more > 0 {
                kept.insert(format!("{key}_more"), json!(more));
            }
            if !shown.is_empty() {
                kept.insert(key.into(), json!(shown));
            }
        }
        seen = moved.seen;
        heard = moved.heard;
    }
    if asked.is_none() {
        let newest = newest_docs(&state);
        if !newest.is_empty() {
            said.push(newest_told(&newest));
            kept.insert("newest".into(), json!(newest));
        }
        said.push(format!(
            "{} list(s), {} folder(s), {} tag(s), {open} open task(s){}, {papers} document(s) \
             not archived, pages included.",
            named.len(),
            folders.len(),
            tags.len(),
            pressed(&tally),
        ));
        let inbox = (lists::inbox_named(&state), lists::open_in_the_inbox(&state));
        said.push(open_by_list(&listed, inbox));
        kept.insert(
            "open_by_list".into(),
            listed
                .iter()
                .chain([&inbox])
                .map(|(name, open)| (name.to_string(), json!(open)))
                .collect::<serde_json::Map<_, _>>()
                .into(),
        );
        if let Some(named) = name_pressing(&state, &pressing, open, today, &mut kept) {
            said.push(named);
        }
        if let Some(waiting) = said_done_waiting(&state, &mut kept) {
            said.push(waiting);
        }
        if let Some((left, sheet)) = super::left_open::glance(&state) {
            said.push(left);
            kept.insert("closed_with_open_records".into(), sheet);
        }
        if folders.len() > AT_A_GLANCE {
            said.push(format!(
                "Here are the first {AT_A_GLANCE} folders; `workspace_search` with `{{}}` names every one."
            ));
        }
        if let Some((glanced, sheet)) = super::ideas::glance(paths, &state) {
            said.push(glanced);
            kept.insert("ideas".into(), sheet);
        }
        if let Some((due, review)) = super::reviewing::glance(paths, &state, today) {
            said.push(due);
            kept.insert("review".into(), review);
        }
    }
    if since.is_none() {
        said.push("Next time, what moved since this call comes with it as well.".to_string());
    }
    if asked.is_none() {
        looks_now(paths, &seen, heard, whole);
    }
    if let Some(cursor) = kept.get("cursor").and_then(Value::as_str) {
        said.push(match cursor.contains('/') {
            true => format!("`cursor` {cursor}: send it as `since` for the next ones."),
            false => {
                format!("`cursor` {cursor}: send it as `since` to hear again what moved after it.")
            }
        });
    }
    let mut kept = Value::Object(kept);
    super::each::said_once(&mut kept, &["tasks", "docs", "pressing"]);
    Ok(told(spoken(&said), kept))
}

// The person may name a task other than the last: the open ones this client worked on here, beside it.
fn others_named(
    state: &State,
    left: &LeftOff,
    said: &mut Vec<String>,
    kept: &mut serde_json::Map<String, Value>,
) {
    let others: Vec<(&Task, jiff::Timestamp)> = left
        .open
        .iter()
        .filter(|(id, _)| Some(*id) != left.task)
        .filter_map(|(id, at)| state.tasks.get(id).map(|task| (task, *at)))
        .collect();
    if !others.is_empty() {
        let named: Vec<String> = others
            .iter()
            .map(|(task, at)| format!("{}, {}", named_task(state, task), when(*at)))
            .collect();
        said.push(format!(
            "{}: {}.",
            match (left.task, left.ended) {
                (Some(_), _) => "Other open task(s) an agent worked on here",
                (None, Some(_)) => "Open task(s) an agent here worked on before that one",
                (None, None) => "Open task(s) an agent worked on here",
            },
            named.join("; ")
        ));
        kept.insert(
            "others".into(),
            json!(
                others
                    .iter()
                    .map(|(task, at)| json!({
                        "id": task.id.to_string(),
                        "title": task.title,
                        "at": when(*at),
                    }))
                    .collect::<Vec<_>>()
            ),
        );
    }
    if left.task.is_some() || !others.is_empty() {
        said.push(NAMED_BY_TITLE.to_string());
    }
}

// When what is listed moved: the day asked, the window a cursor holds, or since the last visit.
// A clock ahead stamps the future: a cursor past now would skip what is written meanwhile.
fn cursor_head(log: &[tisty_core::Event]) -> Option<jiff::Timestamp> {
    let now = jiff::Timestamp::now();
    log.iter().map(|one| one.timestamp.min(now)).max()
}

fn moved_by(moved: &Moved, asked: bool) -> String {
    match (asked, moved.by.is_empty()) {
        (true, _) => ", yours included".to_string(),
        (false, true) => String::new(),
        (false, false) => format!(
            ", by {}",
            moved.by.iter().cloned().collect::<Vec<_>>().join(" and ")
        ),
    }
}

// A page an earlier look cut short left items before that look, still unread.
fn moved_from(asked: Option<Window>, last: Option<jiff::Timestamp>, heard: &Heard) -> String {
    let from = moved_since_when(asked, last);
    match asked.is_none() && !heard.is_empty() {
        true => format!("{from}, plus what an earlier page left unread"),
        false => from,
    }
}

fn moved_since_when(asked: Option<Window>, last: Option<jiff::Timestamp>) -> String {
    match (asked, last) {
        (Some(Window { day: Some(day), .. }), _) => format!("on {day}"),
        (
            Some(Window {
                skip: 1..,
                from,
                to,
                ..
            }),
            _,
        ) => format!(
            "between {} and {}",
            when(
                from.checked_add(jiff::SignedDuration::from_nanos(1))
                    .unwrap_or(from)
            ),
            to.map_or_else(|| "now".to_string(), when)
        ),
        (Some(_), _) => "since then".to_string(),
        (None, Some(at)) => format!("since you were last here, {}", when(at)),
        (None, None) => "since you were last here".to_string(),
    }
}

// A page cut hands where the next starts; the last page hands the window's end, so what moved
// after it comes with the next `since`.
fn said_done_waiting(state: &State, kept: &mut serde_json::Map<String, Value>) -> Option<String> {
    let waiting = state
        .tasks
        .values()
        .filter(|one| one.is_open() && !one.folded() && one.resolved.is_some())
        .count();
    (waiting > 0).then(|| {
        kept.insert("said_done_waiting".into(), json!(waiting));
        format!(
            "{waiting} task(s) said done or not doing wait for the person: `workspace_search` \
             with `said_done: true` lists them."
        )
    })
}

fn window_cursor(window: Window, head: jiff::Timestamp, cut: Option<usize>) -> Option<String> {
    match (cut, window.to) {
        (Some(shown), _) => Some(window.next(head, shown)),
        (None, Some(to)) => Some(to.min(head).to_string()),
        (None, None) => None,
    }
}

fn moved_head(moved: &Moved, asked: bool, from: &str, by: &str) -> String {
    let shown = moved.page;
    let cut = moved.cut();
    format!(
        "{} task(s) and {} document(s) moved {from}{by}.{}",
        moved.tasks_all,
        moved.docs_all,
        match (cut, asked) {
            _ if shown == 0 => String::new(),
            (false, false) => " One line each, in the order they first moved:".to_string(),
            (true, false) => format!(
                " The first that moved, at most {MOVED_SHOWN} of each kind; the next \
                 `workspace_resume` without `since` brings the rest:"
            ),
            (_, true) => format!(
                " {} to {} of {}, in the order they first moved{}:",
                moved.skipped + 1,
                moved.skipped + shown,
                moved.tasks_all + moved.docs_all,
                match cut {
                    true => format!(
                        "; {} more, {MOVED_PAGE} at a time, with the `cursor` below",
                        moved.after
                    ),
                    false => String::new(),
                }
            ),
        }
    )
}

// A list of lines stands on lines of its own; the sentences around it run on.
fn spoken(said: &[String]) -> String {
    let mut all = String::new();
    for (at, one) in said.iter().enumerate() {
        let lined = |one: &String| one.starts_with("- ");
        if at > 0 {
            all.push(match lined(one) || lined(&said[at - 1]) {
                true => '\n',
                false => ' ',
            });
        }
        all.push_str(one);
    }
    all
}

const REPLAY: &str = "This was a replay: nothing was remembered, so your next call without `since` still tells what moved since your last call without it.";
const NAMED_BY_TITLE: &str = "If the person named a task, `workspace_read` it by its title.";

fn open_by_list(listed: &[(&str, usize)], (named, inbox): (&str, usize)) -> String {
    let all: String = listed
        .iter()
        .map(|(name, open)| format!("{name} {open}, "))
        .collect();
    format!(
        "Open by list: {all}and {inbox} in no list, which `workspace_search` with `list` «{named}» brings."
    )
}

pub(super) fn counted_tags(state: &State) -> Vec<(&str, usize)> {
    let mut how: std::collections::BTreeMap<&str, usize> = Default::default();
    for one in state
        .tasks
        .values()
        .filter(|task| !task.hidden)
        .flat_map(|task| &task.tags)
        .chain(state.papers().flat_map(|one| &one.tags))
    {
        *how.entry(one.as_str()).or_default() += 1;
    }
    let mut tags: Vec<(&str, usize)> = how.into_iter().collect();
    tags.sort_by(|(one, mine), (other, theirs)| theirs.cmp(mine).then(one.cmp(other)));
    tags
}

fn newest_told(newest: &[Value]) -> String {
    let named: Vec<String> = newest
        .iter()
        .map(|one| {
            format!(
                "{:?} [{}]",
                one["title"].as_str().unwrap_or_default(),
                one["doc"].as_str().unwrap_or_default()
            )
        })
        .collect();
    format!("Newest documents: {}.", named.join(", "))
}

fn newest_docs(state: &State) -> Vec<Value> {
    let mut newest: Vec<&tisty_core::model::Kept> =
        state.papers().filter(|one| !state.held_away(one)).collect();
    newest.sort_by_key(|one| std::cmp::Reverse((one.wrote, one.id)));
    newest
        .iter()
        .take(NEWEST_AT_CATCH_UP)
        .map(|one| json!({ "doc": one.file, "title": one.title }))
        .collect()
}

// The same text is published, drawn for people and whole for assistants, so an answer can point a person there.
pub(super) const GUIDE: &str = "https://markdown.tisty.app/";

pub(super) const NEWEST_SHOWN: usize = 8;
const NEWEST_AT_CATCH_UP: usize = 3;

const TAGS_AT_A_GLANCE: usize = 40;
const AT_A_GLANCE: usize = 30;
const READ_FIELDS: [&str; 33] = [
    "id",
    "title",
    "status",
    "closed",
    "notice",
    "date",
    "deadline",
    "standing",
    "reminders",
    "tags",
    "source",
    "list",
    "priority",
    "by_agent",
    "for",
    "via",
    "said_done",
    "said_not_doing",
    "part_of",
    "parts",
    "description",
    "steps",
    "state",
    "document",
    "journal",
    "kept",
    "print",
    "up_next",
    "important",
    "prs",
    "issues",
    "said",
    "corrections",
];

/// The tombstone knows: what the person erased is said to be erased, not merely missing.
pub(super) fn gone(state: &State, said: &str) -> Refused {
    match said.parse::<TaskId>() {
        Ok(id) if state.is_erased(id) => Refused::Tool(format!(
            "{said} was erased by the person, and stays erased. If the same work has come back, \
             propose it anew."
        )),
        Ok(id) if let Some(refused) = dropped::refused(state, id) => refused,
        _ => Refused::Tool(format!(
            "no task here has the id {said}. It may have been deleted."
        )),
    }
}

// An agent's word leaves a part open until the person decides, as `brain`'s project view says.
fn waiting_word(part: &Task) -> Option<&'static str> {
    let word = part.resolved.as_ref().filter(|_| part.is_open())?;
    Some(if word.drop {
        "said not doing"
    } else {
        "said done"
    })
}

pub(super) fn standing(task: &Task) -> String {
    match task.completed_at.filter(|_| !task.is_open()) {
        Some(at) => format!("{} {}", named(task.status), when(at)),
        None => named(task.status).to_string(),
    }
}

/// Done and dropped are not the same thing to tell the person who asks; and what they hid,
/// `read` does not reach.
pub(super) fn how_it_ended(task: &Task) -> String {
    let mut said = match task.status {
        tisty_core::model::Status::Dropped if task.dropped_by_agent() => {
            "An agent dropped it — the person never decided it — and it is history".to_string()
        }
        tisty_core::model::Status::Dropped => {
            "The person dropped it — they decided not to do it — and it is history".to_string()
        }
        _ => "It is done, and history".to_string(),
    };
    if task.hidden {
        said.push_str(", put away by the person where `workspace_read` does not reach");
    }
    match &task.reopen_asked {
        Some(asked) => said.push_str(&format!(
            "; asked {} to reopen, which waits for the person",
            when(asked.at)
        )),
        None if task.left_closed => said.push_str("; asked to reopen, the person left it closed"),
        None => {}
    }
    said
}

/// Attaching records where a file came from, and those paths are the person's disk. The agent
/// needs the card, not the shape of their home directory.
pub(super) fn kept_here(body: &str) -> String {
    unpathed_body(body)
}

pub(super) const UNPATHED: &str = "A path on this machine reads as [path] here, unless it was written in backticks; the person \
     sees it whole in the window.";

/// A field that says nothing still costs the reader a line, so it is left out.
pub(super) fn brief(task: &Task, state: &State, today: jiff::civil::Date) -> Value {
    let mut kept = serde_json::Map::new();
    let mut put = |key: &str, one: Value| {
        let empty = one.is_null()
            || one.as_str() == Some("")
            || one.as_array().is_some_and(|all| all.is_empty());
        if !empty {
            kept.insert(key.into(), one);
        }
    };
    put("id", json!(task.id.to_string()));
    put("title", json!(task.title));
    put("status", json!(task.status));
    put(
        "closed",
        json!(task.completed_at.filter(|_| !task.is_open()).map(when)),
    );
    put(
        "date",
        json!(task.date.as_ref().map(|d| d.date().to_string())),
    );
    put(
        "deadline",
        json!(task.deadline.as_ref().map(|d| d.date().to_string())),
    );
    put("standing", json!(standing_of(task, today)));
    put(
        "reminders",
        json!(
            task.reminders
                .iter()
                .map(|one| one.at.to_string())
                .collect::<Vec<_>>()
        ),
    );
    put(
        "tags",
        json!(task.tags.iter().map(Tag::as_str).collect::<Vec<_>>()),
    );
    put("source", json!(task.source));
    // Where it ended up and how the person ranked it: reading them is how an agent sees a
    // decision it cannot make itself.
    put("list", json!(list_of(state, task)));
    put(
        "priority",
        json!((task.priority != Priority::Unset).then_some(task.priority)),
    );
    let by_agent = task
        .created_by
        .as_ref()
        .is_some_and(|who| state.assistants.contains(who));
    put("by_agent", json!(by_agent));
    put(
        "for",
        json!(match (by_agent, state.agents_own(task)) {
            (false, _) => None,
            (true, true) => Some("agent"),
            (true, false) => Some("person"),
        }),
    );
    put(
        "via",
        json!(
            task.created_via
                .as_deref()
                .filter(|_| by_agent)
                .map(agent::client_named)
        ),
    );
    put(
        "said_done",
        json!(
            task.resolved
                .as_ref()
                .filter(|one| !one.drop)
                .map(|one| when(one.at))
        ),
    );
    put(
        "said_not_doing",
        json!(
            task.resolved
                .as_ref()
                .filter(|one| one.drop)
                .map(|one| when(one.at))
        ),
    );
    put(
        "reopen_asked",
        json!(task.reopen_asked.as_ref().map(|one| when(one.at))),
    );
    put(
        "part_of",
        json!(task.part_of.map(|whole| whole.to_string())),
    );
    let (closed, all) = state
        .parts_of(task.id)
        .filter(|part| !part.folded())
        .fold((0, 0), |(closed, all), part| {
            (closed + usize::from(!part.is_open()), all + 1)
        });
    if all > 0 {
        put("parts", json!(format!("{closed}/{all}")));
    }
    Value::Object(kept)
}

/// A closed task's dates no longer press, so it is never handed a standing that would read as urgent.
pub(super) fn standing_of(task: &Task, today: jiff::civil::Date) -> Option<Standing> {
    let how = tisty_core::api::tasks::standing::standing(task, today);
    (task.is_open() && how != Standing::Undated).then_some(how)
}

pub(super) fn list_of<'a>(state: &'a State, task: &Task) -> Option<&'a str> {
    task.list
        .and_then(|at| state.lists.get(&at))
        .map(|one| one.name.as_str())
}

pub(super) fn placed(state: &State, task: &Task) -> String {
    list_of(state, task).map_or_else(|| "in the inbox".to_string(), |one| format!("in {one}"))
}

// A client that hands the model only the text must still see when a task is due, as `fields` kept it.
pub(super) fn facts_line(whole: &Value) -> String {
    let word = |key: &str| whole.get(key).and_then(Value::as_str);
    let listed = |key: &str| -> Vec<String> {
        whole
            .get(key)
            .and_then(Value::as_array)
            .map(|all| {
                all.iter()
                    .filter_map(Value::as_str)
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default()
    };
    let mut said: Vec<String> = Vec::new();
    let mut put = |key: &str, shown: &dyn Fn(&str) -> String| {
        if let Some(one) = word(key) {
            said.push(shown(one));
        }
    };
    put("date", &|on| format!("date {on}"));
    put("deadline", &|owed| format!("deadline {owed}"));
    put("standing", &|how| how.replace('_', " "));
    put("priority", &|rank| format!("priority {rank}"));
    put("for", &|whose| format!("for the {whose}"));
    put("said_done", &|at| format!("said done {at}"));
    put("said_not_doing", &|at| format!("said not doing {at}"));
    put("reopen_asked", &|at| format!("asked to reopen {at}"));
    put("part_of", &|whole| format!("part of {whole}"));
    put("parts", &|parts| format!("parts {parts} closed"));
    put("source", &|from| format!("source {from}"));
    let reminders = listed("reminders");
    if !reminders.is_empty() {
        said.push(format!("reminders {}", reminders.join(", ")));
    }
    let tags: Vec<String> = listed("tags")
        .iter()
        .map(|one| format!("#{}", one.trim_start_matches('#')))
        .collect();
    if !tags.is_empty() {
        said.push(format!("tags {}", tags.join(" ")));
    }
    match said.is_empty() {
        true => String::new(),
        false => format!("\n{}", said.join(" · ")),
    }
}

pub(super) fn named_task(state: &State, task: &Task) -> String {
    format!("{:?} {} [{}]", task.title, placed(state, task), task.id)
}

#[cfg(test)]
#[path = "looking_test.rs"]
mod tests;
