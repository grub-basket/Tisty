use serde_json::{Value, json};
use tisty_core::Pen;
use tisty_core::event::{LogAdd, Op, RecordAdd, Restage};
use tisty_core::model::{Record, RecordKind, RecordStage, StepId, StepStage, Task, TaskId};
use tisty_core::record_link::{
    branch_record_id, is_full_commit, keepable, names_someone, record_id, repo_named, repo_of,
    without_someone,
};
use tisty_core::{Paths, State, Store};
use ulid::Ulid;

use super::asked::text;
use super::chores::{step_noted, still_in_sight};
use super::jsonrpc::told;
use super::layer_refs::{Held, Refs};
use super::looking::gone;
use super::mistaken::not_a_task_id;
use super::saying::git_label;
use super::task_notes::too_long_a_note;
use super::{Refused, hitch, moved, opened};
use tisty_core::local_git::{CommitAt, commit_at};

const TITLE_AT_MOST: usize = 200;
// A first line this short reads as a status, not a name, so the answer says how to give one.
const TITLE_WORDS_AT_LEAST: usize = 3;
// A check that failed and was fixed at once is still told: the window shows the pull request's road.
const PR_MOVES_ON: &str = ": `failed`, with what failed, as soon as a check or review fails, even \
                           one you fix at once; `fixed` with the new `commit`; `merged` once you \
                           see it merged.";
const RECORD_TAKES: [&str; 8] = [
    "kind", "stage", "title", "url", "ref", "repo", "branch", "commit",
];

struct Asked {
    kind: Option<RecordKind>,
    stage: RecordStage,
    title: Option<String>,
    url: Option<String>,
    by_ref: Option<String>,
    repo: Option<String>,
    branch: Option<String>,
    commit: Option<String>,
}

impl Asked {
    fn repo(&self) -> Option<String> {
        self.url
            .as_deref()
            .and_then(repo_of)
            .or_else(|| self.repo.clone())
    }

    fn pull_only(&self) -> bool {
        self.repo.is_some() || self.branch.is_some() || self.commit.is_some()
    }
}

pub(super) fn filed(paths: &Paths, args: &Value) -> Result<Value, Refused> {
    let Some(body) = text(args, "body") else {
        return Err(Refused::Tool(
            "a record needs a `body`: its first line names it, and the rest says why.".into(),
        ));
    };
    let Some(said) = text(args, "task") else {
        return Err(Refused::Tool("a record needs a `task` id.".into()));
    };
    let mut asked = asked(args)?;
    let (state, store) = opened(paths)?;
    let Ok(id) = said.parse::<TaskId>() else {
        return Err(Refused::Tool(not_a_task_id(&state, &said)));
    };
    let Some(task) = state.tasks.get(&id).filter(|one| !one.hidden) else {
        return Err(gone(&state, &said));
    };
    if let Some(why) = too_long_a_note(&state, task, &body, false) {
        return Err(why);
    }
    let refs = Refs::of(task);
    let held = held_record(task, &refs, &asked)?;
    if !task.is_open() {
        return after_closing(store, task, &refs, held, &asked, args, &body);
    }
    // Met by its branch alone, a record is moved, never renamed: only its `ref` names which to rename.
    let by_branch = asked.by_ref.is_none() && held.is_some() && by_link(task, &asked).is_none();
    let kept_title = match by_branch {
        true => asked
            .title
            .take()
            .filter(|said| held.is_some_and(|one| one.title != *said)),
        false => None,
    };
    let step = match text(args, "step") {
        Some(one) => Some(step_noted(task, &one)?.id),
        None => None,
    };
    let replaces = super::task_state::replacing(&state, task, args)?;
    let note = |step: Option<StepId>| Op::TaskLog {
        id,
        d: LogAdd::new(Ulid::generate(), body.clone())
            .in_zone(jiff::tz::TimeZone::system().iana_name().map(str::to_string))
            .replacing(replaces)
            .on_step(step),
    };
    // A record on a step to do starts it, as a plain note does, so the answer says so.
    let landed = match held {
        Some(record) => step.or(record.step),
        None => step,
    };
    let begun = landed
        .and_then(|one| task.step(one))
        .filter(|one| task.stage_of(one) == StepStage::Todo)
        .map(|one| one.text.clone());
    let placed = commit_placed(paths, task, held, &asked)?;
    let git = git_asked(&asked, held);
    let answer = match held {
        Some(record) => moved_on(
            store,
            task,
            &refs,
            record,
            &asked,
            note(step.or(record.step)),
        ),
        None => fresh(store, task, &asked, step, &body, note(step)),
    }?;
    let answer = match begun {
        Some(text) => begun_told(answer, &text),
        None => answer,
    };
    let answer = match placed {
        Some((line, at)) => placed_said(answer, &line, at),
        None => answer,
    };
    let answer = match (by_branch, held) {
        (true, Some(record)) => met_by_branch(answer, &refs, record, kept_title.as_deref()),
        _ => answer,
    };
    Ok(git_label::filed(paths, git, answer))
}

fn begun_told(mut answer: Value, step: &str) -> Value {
    let line = format!(" The step {step:?} now reads as begun.");
    for at in ["/content/0/text", "/structuredContent/said"] {
        if let Some(Value::String(text)) = answer.pointer_mut(at) {
            text.push_str(&line);
        }
    }
    if let Some(fields) = answer["structuredContent"].as_object_mut() {
        fields.insert("step_begun".into(), json!(true));
    }
    answer
}

// A commit the clone does not know is held once; one only on this computer is said, with where the one it replaces lives.
fn commit_placed(
    paths: &Paths,
    task: &Task,
    held: Option<&Record>,
    asked: &Asked,
) -> Result<Option<(String, &'static str)>, Refused> {
    let Some(commit) = asked.commit.as_deref() else {
        return Ok(None);
    };
    let kept = held.and_then(|one| one.commit.as_deref());
    if asked.kind.or(held.map(|one| one.kind)) != Some(RecordKind::Pr) || kept == Some(commit) {
        return Ok(None);
    }
    let Some(repo) = asked
        .repo()
        .or_else(|| held.and_then(|one| one.url.as_deref().and_then(repo_of).or(one.repo.clone())))
    else {
        return Ok(None);
    };
    let Some(root) = git_label::folder(paths.cache(), &repo) else {
        return Ok(None);
    };
    let deadline = git_label::deadline();
    let short = git_label::short(commit);
    // Where the new commit lives is in the git label read after writing; this says only what it lacks.
    match commit_at(&root, commit, deadline) {
        CommitAt::Missing if git_label::held_before(task.id, commit) => Ok(Some((
            " It is filed as you sent it again.".to_string(),
            "missing",
        ))),
        CommitAt::Missing => Err(Refused::Tool(format!(
            "`{short}` is not a commit this computer's clone of {repo} knows, as of its last \
             `git fetch`, so it is held this once. Nothing was written. Check it with `git \
             rev-parse HEAD` on the PR's branch; if it was pushed from another computer, run `git \
             fetch` and send it again; if it lives only there, say so in the `body` and send it, \
             and it is filed."
        ))),
        CommitAt::OnlyHere => Ok(Some((
            kept.filter(|one| commit_at(&root, one, deadline) == CommitAt::Remote)
                .map(|one| {
                    format!(
                        " `{}`, the commit it replaces, is on the remote.",
                        git_label::short(one)
                    )
                })
                .unwrap_or_default(),
            "only_here",
        ))),
        CommitAt::Remote | CommitAt::Unchecked => Ok(None),
    }
}

fn placed_said(mut answer: Value, line: &str, at: &str) -> Value {
    if let Some(text) = answer["content"][0]["text"].as_str() {
        answer["content"][0]["text"] = json!(format!("{text}{line}"));
    }
    if let Some(said) = answer["structuredContent"]["said"].as_str() {
        answer["structuredContent"]["said"] = json!(format!("{said}{line}"));
    }
    if answer["structuredContent"].is_object() {
        answer["structuredContent"]["commit_at"] = json!(at);
    }
    answer
}

fn git_asked(asked: &Asked, held: Option<&Record>) -> Option<git_label::Asked> {
    let kind = asked.kind.or(held.map(|one| one.kind));
    let kept = |field: fn(&Record) -> Option<String>| held.and_then(field);
    (kind == Some(RecordKind::Pr) && asked.stage.open()).then(|| git_label::Asked {
        repo: asked.repo().or_else(|| kept(|one| one.repo.clone())),
        branch: asked
            .branch
            .clone()
            .or_else(|| kept(|one| one.branch.clone())),
        commit: asked
            .commit
            .clone()
            .or_else(|| kept(|one| one.commit.clone())),
        url: asked.url.clone().or_else(|| kept(|one| one.url.clone())),
    })
}

fn fresh(
    mut store: Store,
    task: &Task,
    asked: &Asked,
    step: Option<StepId>,
    body: &str,
    note: Op,
) -> Result<Value, Refused> {
    let Some(kind) = asked.kind else {
        return Err(Refused::Tool(
            "A new record needs `kind`: `pr`, `issue` or `pending`.".into(),
        ));
    };
    fits(kind, asked)?;
    let id = task.id;
    let record = match (&asked.url, asked.repo(), &asked.branch) {
        (Some(url), _, _) => record_id(id, url),
        (None, Some(repo), Some(branch))
            if task.record(branch_record_id(id, &repo, branch)).is_none() =>
        {
            branch_record_id(id, &repo, branch)
        }
        _ => Ulid::generate(),
    };
    let (title, why, cut) = match &asked.title {
        Some(named) => (named.clone(), Some(body.trim().to_string()), false),
        None => titled(body),
    };
    let mut add = RecordAdd::new(record, kind, title.clone(), asked.stage);
    add.step = step;
    add.url = asked.url.clone();
    add.why = why;
    add.repo = asked.repo();
    add.branch = asked.branch.clone();
    add.commit = asked.commit.clone();
    let repo = add.repo.clone();
    let ops = vec![Op::TaskRecord { id, d: add }, note];
    let written = store
        .write_unless(ops, |events| {
            State::replay(events)
                .tasks
                .get(&id)
                .is_none_or(|now| !still_in_sight(now) || now.record(record).is_some())
        })
        .map_err(hitch)?;
    if written.is_none() {
        return Err(moved(task));
    }
    let named = Refs::with(task, Some((record, kind))).of_id(record);
    let branch = kind == RecordKind::Pr && asked.url.is_none();
    let what = match (branch, &asked.branch) {
        (true, Some(name)) => format!("branch `{name}`, {title:?},"),
        (true, None) => format!("branch {title:?}"),
        (false, _) => format!("{} {title:?}", kind_said(kind)),
    };
    let on = step
        .and_then(|one| task.step(one))
        .map(|one| format!(", on its step {:?}", one.text))
        .unwrap_or_default();
    let mut cut_said = match (cut, &asked.title) {
        (true, _) => format!(
            " Its first line ran past {TITLE_AT_MOST} characters, so the title is cut there; \
             `title` names it."
        ),
        (false, None) if title.split_whitespace().count() < TITLE_WORDS_AT_LEAST => {
            " Its title is the body's first line; `title` names it.".to_string()
        }
        (false, _) => String::new(),
    };
    if kind == RecordKind::Pr && asked.stage.open() {
        let nothing_to_read = asked.url.is_none()
            && asked.repo().is_none()
            && asked.branch.is_none()
            && asked.commit.is_none();
        let wanted: Vec<&str> = [
            (nothing_to_read, "`repo` (`host/owner/name`)"),
            (
                asked.commit.is_none(),
                "`commit` (the full hash of the last commit on its branch)",
            ),
        ]
        .into_iter()
        .filter_map(|(wanted, name)| wanted.then_some(name))
        .collect();
        if !wanted.is_empty() {
            cut_said.push_str(&format!(
                " Send its {} with this record's `ref` once you have them: Tisty reads git on \
                 this computer by them.",
                wanted.join(" and ")
            ));
        }
    }
    if step.is_none() && kind != RecordKind::Pending && task.steps.iter().any(|one| one.open()) {
        cut_said.push_str(
            " It sits on no step, so it never comes up in what is up next: a record of one step \
             is filed with `step`.",
        );
    }
    let (no_pr, send) = match branch {
        true => (
            ", with no pull request yet",
            "Send this `ref` again with `task_note` (`record`) and its `url` when the pull request \
             opens, and as it moves on",
        ),
        false => (
            "",
            "Send its `url` or this `ref` again with `task_note` (`record`) as it moves on",
        ),
    };
    let mut said = json!({
        "id": id.to_string(),
        "title": task.title,
        "record": named,
        "kind": kind,
        "stage": asked.stage,
        "url": asked.url,
        "repo": repo,
    });
    if branch {
        said["published"] = json!("branch");
    }
    Ok(told(
        format!(
            "Filed the {what} on {:?}{on} as {named}, {}{no_pr}.{cut_said} {send}{}",
            task.title,
            stage_word(asked.stage),
            match (kind, asked.stage) {
                (RecordKind::Pr, RecordStage::Open | RecordStage::Failed | RecordStage::Fixed) => {
                    PR_MOVES_ON
                }
                _ => ".",
            }
        ),
        said,
    ))
}

fn moved_on(
    mut store: Store,
    task: &Task,
    refs: &Refs,
    record: &Record,
    asked: &Asked,
    note: Op,
) -> Result<Value, Refused> {
    let named = refs.of_id(record.id);
    if asked.kind.is_some_and(|kind| kind != record.kind) {
        return Err(Refused::Tool(format!(
            "{named} is a {}, and `kind` only files a new record: leave it out to move this one, \
             or file the other without `ref`. Nothing was written.",
            kind_said(record.kind)
        )));
    }
    if let (Some(had), Some(said)) = (&record.url, &asked.url)
        && !same_link(had, said)
        && record_id(task.id, had) != record_id(task.id, said)
    {
        return Err(Refused::Tool(format!(
            "{named} keeps its link, {had}: a pull request at another address is a new record, \
             filed without `ref`. Nothing was written."
        )));
    }
    fits(record.kind, asked)?;
    let id = task.id;
    let rid = record.id;
    let linked = (asked.url.is_some() && record.url.is_none())
        || (asked.repo.is_some() && record.repo.is_none());
    let renamed = asked
        .title
        .as_deref()
        .is_some_and(|title| title != record.title);
    let moving = match linked || renamed {
        true => Op::TaskRecord {
            id,
            d: linked_now(record, asked, note_body(&note)),
        },
        false => Op::RecordStage {
            id,
            d: restage(record, asked, note_body(&note)),
        },
    };
    let ops = vec![moving, note];
    let written = store
        .write_unless(ops, |events| {
            State::replay(events)
                .tasks
                .get(&id)
                .is_none_or(|now| !still_in_sight(now) || now.record(rid).is_none())
        })
        .map_err(hitch)?;
    if written.is_none() {
        return Err(moved(task));
    }
    let mut said = match record.stage == asked.stage {
        true => format!(
            "{named} of {:?} stays {}; this note is its why now.",
            task.title,
            stage_word(asked.stage)
        ),
        false => format!(
            "Moved {named} of {:?} from {} to {}.",
            task.title,
            stage_word(record.stage),
            stage_word(asked.stage)
        ),
    };
    let opened = record.is_branch() && asked.url.is_some();
    if opened {
        said.push_str(&format!(
            " It was a branch with no pull request; it is the pull request {} now.",
            asked.url.as_deref().unwrap_or_default()
        ));
    }
    match (linked, renamed) {
        (_, true) => said.push_str(&format!(
            " Its title is now {:?}.",
            asked.title.as_deref().unwrap_or_default()
        )),
        (true, false) if opened => said.push_str(" Its title stays."),
        (true, false) => said.push_str(" It has its link now; its title stays."),
        (false, false) => {}
    }
    said.push_str(&swapped(record, asked));
    said.push_str(&step_left(task, refs, record, asked.stage));
    let mut kept = json!({
        "id": id.to_string(),
        "title": task.title,
        "record": named,
        "kind": record.kind,
        "stage": asked.stage,
        "was": record.stage,
    });
    if record.is_branch() && asked.url.is_none() {
        kept["published"] = json!("branch");
    }
    Ok(told(said, kept))
}

// A branch or commit sent again replaces the one kept, so the answer names what it replaced.
fn swapped(record: &Record, asked: &Asked) -> String {
    let mut said = String::new();
    for (name, had, now) in [
        ("branch", &record.branch, &asked.branch),
        ("commit", &record.commit, &asked.commit),
    ] {
        match (had, now) {
            (Some(had), Some(now)) if had != now => {
                said.push_str(&format!(" Its {name} is now `{now}`, in place of `{had}`."));
            }
            (None, Some(now)) => said.push_str(&format!(" Its {name} is `{now}`.")),
            _ => {}
        }
    }
    said
}

fn after_closing(
    mut store: Store,
    task: &Task,
    refs: &Refs,
    held: Option<&Record>,
    asked: &Asked,
    args: &Value,
    body: &str,
) -> Result<Value, Refused> {
    let closed = format!(
        "{:?} is closed, so only a record it already has, still open, moves now: to `failed`, \
         `fixed`, `merged` or `discarded`, without reopening it, and nothing else is written on it.",
        task.title
    );
    let Some(record) = held else {
        return Err(Refused::Tool(format!(
            "{closed} It has no such record; send its `ref` or its `url`."
        )));
    };
    let named = refs.of_id(record.id);
    if text(args, "step").is_some() || text(args, "replaces").is_some() {
        return Err(Refused::Tool(format!(
            "{closed} Leave `step` and `replaces` out."
        )));
    }
    if asked.pull_only()
        || asked
            .title
            .as_deref()
            .is_some_and(|one| one != record.title)
    {
        return Err(Refused::Tool(format!(
            "{closed} Its title, repo, branch and commit stay as they were: leave them out."
        )));
    }
    let d = Restage {
        record: record.id,
        stage: asked.stage,
        why: Some(body.to_string()),
        branch: None,
        commit: None,
    };
    if !tisty_core::layered::ends_after_closing(task.hidden, Some(record), &d) {
        return Err(Refused::Tool(match record.stage.open() {
            false => format!("{closed} {named} is {} already.", stage_word(record.stage)),
            true => format!("{closed} {named} cannot go to {}.", stage_word(asked.stage)),
        }));
    }
    let id = task.id;
    let check = d.clone();
    let written = store
        .write_unless(vec![Op::RecordStage { id, d }], |events| {
            State::replay(events).tasks.get(&id).is_none_or(|now| {
                now.is_open()
                    || !tisty_core::layered::ends_after_closing(
                        now.hidden,
                        now.record(check.record),
                        &check,
                    )
            })
        })
        .map_err(hitch)?;
    if written.is_none() {
        return Err(moved(task));
    }
    Ok(told(
        format!(
            "Moved {named} of {:?} from {} to {}; the task stays closed, as it was.",
            task.title,
            stage_word(record.stage),
            stage_word(asked.stage)
        ),
        json!({
            "id": id.to_string(),
            "title": task.title,
            "record": named,
            "kind": record.kind,
            "stage": asked.stage,
            "was": record.stage,
            "closed": true,
        }),
    ))
}

fn asked(args: &Value) -> Result<Asked, Refused> {
    let Some(record) = args.get("record").and_then(Value::as_object) else {
        return Err(Refused::Tool(
            "`record` is an object: `kind`, `stage`, `url`, `ref`, `branch`, `commit`.".into(),
        ));
    };
    if let Some(stray) = record
        .keys()
        .find(|key| !RECORD_TAKES.contains(&key.as_str()))
    {
        return Err(Refused::Tool(format!(
            "`{stray}` is not something `record` takes. It takes: {}. Without `title`, its title \
             is the body's first line.",
            RECORD_TAKES.join(", ")
        )));
    }
    let word = |name: &str| {
        record
            .get(name)
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|one| !one.is_empty())
            .map(str::to_string)
    };
    let Some(stage) = word("stage") else {
        return Err(Refused::Tool(
            "`record` needs `stage`: `open`, `failed`, `fixed`, `merged`, `solved` or `discarded`."
                .into(),
        ));
    };
    let stage: RecordStage = serde_json::from_value(json!(stage)).map_err(|_| {
        Refused::Tool(format!(
            "{stage:?} is no stage: `open`, `failed`, `fixed`, `merged`, `solved` or `discarded`."
        ))
    })?;
    let kind = match word("kind") {
        Some(said) => Some(serde_json::from_value(json!(said)).map_err(|_| {
            Refused::Tool(format!("{said:?} is no kind: `pr`, `issue` or `pending`."))
        })?),
        None => None,
    };
    let title = word("title");
    if let Some(title) = title.as_deref()
        && (title.contains(['\n', '\r']) || title.chars().count() > TITLE_AT_MOST)
    {
        return Err(Refused::Tool(format!(
            "`title` names the record in one line of at most {TITLE_AT_MOST} characters; the \
             body says why. Nothing was written."
        )));
    }
    let url = word("url");
    if let Some(url) = url.as_deref().filter(|one| names_someone(one)) {
        return Err(Refused::Tool(format!(
            "this `url` carries a name, a password or a key: what is written here reaches every \
             computer of the person, so write it without them, as `{}`. Nothing was written.",
            without_someone(url)
        )));
    }
    if let Some(url) = url.as_deref().filter(|one| !keepable(one)) {
        return Err(Refused::Tool(format!(
            "{url:?} is not a web link: `url` is the record's `https://` address. A local path is \
             never kept, since what is written here reaches every computer of the person. Nothing \
             was written."
        )));
    }
    let repo = match word("repo") {
        Some(said) => Some(repo_named(&said).ok_or_else(|| {
            Refused::Tool(format!(
                "{said:?} is not a repo: `repo` is `host/owner/repo`, as its web address names \
                 it, never a local path. Nothing was written."
            ))
        })?),
        None => None,
    };
    let branch = word("branch");
    if let Some(branch) = branch
        .as_deref()
        .filter(|one| !tisty_core::relay::record::is_branch(one))
    {
        return Err(Refused::Tool(format!(
            "{branch:?} is not a branch name: letters, digits and `-_./+#@`, at most {} \
             characters. Nothing was written.",
            tisty_core::relay::record::BRANCH_AT_MOST
        )));
    }
    let commit = word("commit").map(|one| one.to_ascii_lowercase());
    if let Some(commit) = commit.as_deref().filter(|one| !is_full_commit(one)) {
        return Err(Refused::Tool(format!(
            "{commit:?} is not a whole commit: `commit` is the full hash of the PR's last commit, \
             40 characters, as `git rev-parse HEAD` prints it. Nothing was written."
        )));
    }
    Ok(Asked {
        kind,
        stage,
        title,
        url,
        by_ref: word("ref"),
        repo,
        branch,
        commit,
    })
}

fn held_record<'a>(
    task: &'a Task,
    refs: &Refs,
    asked: &Asked,
) -> Result<Option<&'a Record>, Refused> {
    if let Some(said) = &asked.by_ref {
        return match refs.find(task, said) {
            Some(Held::Record(one)) => Ok(Some(one)),
            Some(Held::Step(_)) => Err(Refused::Tool(format!(
                "{said:?} is a step: `ref` in `record` names a record, and a note about a step \
                 names it in `step`. Nothing was written."
            ))),
            Some(Held::Note(_)) | None => Err(Refused::Tool(format!(
                "{said:?} is not a record of {:?}: leave `ref` out and send `kind` to file a new \
                 one. Nothing was written.",
                task.title
            ))),
        };
    }
    Ok(by_link(task, asked).or_else(|| on_its_branch(task, asked)))
}

fn by_link<'a>(task: &'a Task, asked: &Asked) -> Option<&'a Record> {
    asked.url.as_deref().and_then(|url| {
        task.record(record_id(task.id, url)).or_else(|| {
            task.records
                .iter()
                .find(|one| one.url.as_deref().is_some_and(|had| same_link(had, url)))
        })
    })
}

// The answer opens with how the record was met, so a move is never read as a new record.
fn met_by_branch(mut answer: Value, refs: &Refs, record: &Record, title: Option<&str>) -> Value {
    let named = refs.of_id(record.id);
    let mut line = format!(
        "Same branch `{}` as {named}, so this moved that record rather than filing another.",
        record.branch.as_deref().unwrap_or_default()
    );
    if let Some(title) = title {
        line.push_str(&format!(
            " Its title stays {:?}, not {title:?}: send its `ref` with `title` to rename it.",
            record.title
        ));
    }
    if let Some(text) = answer["content"][0]["text"].as_str() {
        answer["content"][0]["text"] = json!(format!("{line} {text}"));
    }
    if let Some(said) = answer["structuredContent"]["said"].as_str() {
        answer["structuredContent"]["said"] = json!(format!("{line} {said}"));
    }
    if answer["structuredContent"].is_object() {
        answer["structuredContent"]["met_by"] = json!("branch");
    }
    answer
}

// A branch noted before its pull request opened is the same record once the link comes.
fn on_its_branch<'a>(task: &'a Task, asked: &Asked) -> Option<&'a Record> {
    let branch = asked.branch.as_deref()?;
    let repo = asked.repo();
    task.records.iter().find(|one| {
        one.kind == RecordKind::Pr
            && one.stage.open()
            && one.branch.as_deref() == Some(branch)
            && (one.url.is_none() || asked.url.is_none())
            && match (&one.repo, &repo) {
                (Some(had), Some(said)) => had == said,
                _ => true,
            }
    })
}

fn fits(kind: RecordKind, asked: &Asked) -> Result<(), Refused> {
    if !kind.takes(asked.stage) {
        return Err(Refused::Tool(
            match kind {
                RecordKind::Pr => {
                    "A pull request takes `open`, `failed`, `fixed`, `merged` or `discarded`."
                }
                RecordKind::Issue | RecordKind::Pending => {
                    "An issue or a pending item takes `open`, `solved` or `discarded`."
                }
            }
            .into(),
        ));
    }
    if kind != RecordKind::Pr && asked.pull_only() {
        return Err(Refused::Tool(
            "`repo`, `branch` and `commit` belong to a pull request; an issue or a pending item \
             takes none of them. A branch with no pull request yet is `kind: \"pr\"` with `repo`, \
             `branch` and `commit` and no `url`: it reads as a branch until its `url` comes. \
             Nothing was written."
                .into(),
        ));
    }
    Ok(())
}

fn restage(record: &Record, asked: &Asked, why: String) -> Restage {
    Restage {
        record: record.id,
        stage: asked.stage,
        why: Some(why),
        branch: asked.branch.clone(),
        commit: asked.commit.clone(),
    }
}

fn linked_now(record: &Record, asked: &Asked, why: String) -> RecordAdd {
    let title = asked.title.clone().unwrap_or_else(|| record.title.clone());
    let mut add = RecordAdd::new(record.id, record.kind, title, asked.stage);
    add.step = record.step;
    add.url = asked.url.clone().or_else(|| record.url.clone());
    add.why = Some(why);
    add.repo = asked.repo().or_else(|| record.repo.clone());
    add.branch = asked.branch.clone().or_else(|| record.branch.clone());
    add.commit = asked.commit.clone().or_else(|| record.commit.clone());
    add
}

fn note_body(note: &Op) -> String {
    match note {
        Op::TaskLog { d, .. } => d.body.clone(),
        _ => String::new(),
    }
}

// The first line names the record; it never changes after, so a later «Merged.» is only its why.
fn titled(body: &str) -> (String, Option<String>, bool) {
    let mut lines = body.lines().map(str::trim).skip_while(|one| one.is_empty());
    let first = lines.next().unwrap_or_default();
    let heading = first.trim_start_matches('#');
    let first = match heading.starts_with(' ') {
        true => heading.trim(),
        false => first,
    };
    let cut = first.chars().count() > TITLE_AT_MOST;
    let title: String = match cut {
        true => format!(
            "{}…",
            first.chars().take(TITLE_AT_MOST - 1).collect::<String>()
        ),
        false => first.to_string(),
    };
    let rest = lines.collect::<Vec<_>>().join("\n").trim().to_string();
    (title, (!rest.is_empty()).then_some(rest), cut)
}

fn same_link(had: &str, said: &str) -> bool {
    had.trim()
        .trim_end_matches('/')
        .eq_ignore_ascii_case(said.trim().trim_end_matches('/'))
}

fn stage_word(stage: RecordStage) -> &'static str {
    match stage {
        RecordStage::Open => "open",
        RecordStage::Failed => "failed",
        RecordStage::Fixed => "fixed",
        RecordStage::Merged => "merged",
        RecordStage::Solved => "solved",
        RecordStage::Discarded => "discarded",
    }
}

// A record closed on a step still open says what the step may want, once, when it moves.
fn step_left(task: &Task, refs: &Refs, record: &Record, stage: RecordStage) -> String {
    if record.stage == stage || !matches!(stage, RecordStage::Merged | RecordStage::Discarded) {
        return String::new();
    }
    let Some(step) = record
        .step
        .and_then(|one| task.step(one))
        .filter(|one| one.open())
    else {
        return String::new();
    };
    let others_open = task
        .records
        .iter()
        .any(|one| one.id != record.id && one.step == Some(step.id) && one.stage.open());
    if others_open {
        return String::new();
    }
    let at = format!("{:?} ({})", step.text, refs.of_id(step.id));
    match stage {
        RecordStage::Merged => format!(
            " Its step {at} is still open: tick it with `task_edit_steps` if the merge was all \
             it asked."
        ),
        _ => format!(
            " Its step {at} is still open: discard or reword it if nothing replaces this {}.",
            kind_said(record.kind)
        ),
    }
}

fn kind_said(kind: RecordKind) -> &'static str {
    match kind {
        RecordKind::Pr => "pull request",
        RecordKind::Issue => "issue",
        RecordKind::Pending => "pending item",
    }
}
