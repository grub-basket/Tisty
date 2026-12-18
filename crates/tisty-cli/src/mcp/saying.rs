use serde_json::{Value, json};
use tisty_core::Pen;
use tisty_core::event::{LogAdd, Op, Resolve};
use tisty_core::{Paths, State};
use ulid::Ulid;

use super::asked::text;
use super::chores::{seen_task, still_in_sight};
use super::jsonrpc::told;
use super::{Refused, history, hitch, moved, opened, unticked, when};
use tisty_core::api::tasks::mother::{self, Unpublished};
use tisty_core::model::{Record, RecordKind, RecordStage, Task};

use git_label::{AS_OF, Looked, Read, Unread};
use tisty_core::api::mcp::agent;
use tisty_core::api::tasks::record_link;

#[path = "git_label.rs"]
pub(crate) mod git_label;

pub(super) fn say_done(paths: &Paths, args: &Value) -> Result<Value, Refused> {
    spoken_for(paths, args, false)
}

pub(super) fn say_not_doing(paths: &Paths, args: &Value) -> Result<Value, Refused> {
    spoken_for(paths, args, true)
}

fn spoken_for(paths: &Paths, args: &Value, drop: bool) -> Result<Value, Refused> {
    let saying = if drop {
        "saying a task will not be done"
    } else {
        "saying a task is done"
    };
    let Some(said) = text(args, "task") else {
        return Err(Refused::Tool(format!("{saying} needs the `task` id.")));
    };
    let Some(body) = text(args, "body") else {
        return Err(Refused::Tool(format!(
            "{saying} needs a `body`: {} Without it the person has only your word and nothing \
             to check it against.",
            if drop {
                "why it should not be done, and what you found that says so."
            } else {
                "what you did and how you know it holds."
            }
        )));
    };
    let (branch, pr) = match drop {
        true => (None, None),
        false => (landed(args, "branch")?, landed(args, "pr")?),
    };
    let (state, mut store) = opened(paths)?;
    let (id, task) = seen_task(&state, &said)?;
    let me = store.device().clone();
    if !task.is_open() {
        return Err(history(task));
    }
    if let Some(already) = &task.resolved {
        let who = match super::owning::own_word(already, &me) {
            true => "you".to_string(),
            false => already
                .via
                .as_deref()
                .map(agent::client_named)
                .unwrap_or_else(|| "an assistant".to_string()),
        };
        return Err(Refused::Tool(format!(
            "{who} already said {:?} {} on {}, and the person has not looked yet. Saying \
             it again would only stack another entry on the journal: {}.",
            task.title,
            if already.drop {
                "would not be done"
            } else {
                "was done"
            },
            when(already.at),
            super::chores::SAID_DONE_WAY_OUT
        )));
    }
    let open_parts = open_parts(&state, id);
    if !drop && open_parts > 0 {
        return Err(Refused::Tool(format!(
            "{:?} still has {open_parts} part(s) open, and a whole is done only when its parts \
             are. Say each of yours done as you finish it. What only the person can do goes to \
             them with `task_edit_steps` (`action: \"remove\"`, `to_person: true`), and their part \
             never holds the whole; then `task_resolve` (`outcome: \"done\"`). Whether to let the \
             rest go is the person's call: say what is left with `task_note`.",
            task.title
        )));
    }
    if drop && (task.repeat.is_some() || task.after.is_some()) {
        return Err(Refused::Tool(format!(
            "{:?} is a turn of something that repeats, and dropping it would end the repeat. \
             Whether it goes on is the person's call: say why with `task_note`.",
            task.title
        )));
    }
    if !drop && let Some(refusal) = unticked(task, state.agents_own(task)) {
        return Err(refusal);
    }
    if !drop && let Some(refusal) = against_done(task) {
        return Err(refusal);
    }
    let why = text(args, "why").filter(|_| !drop);
    if why
        .as_deref()
        .is_some_and(|one| one.chars().count() > WHY_AT_MOST)
    {
        return Err(Refused::Tool(format!(
            "`why` is at most {WHY_AT_MOST} characters: one or two sentences on why what git \
             shows open is not this task's. Nothing was said."
        )));
    }
    let mut reader = git_label::Reader::new(paths);
    let looked: Vec<(&Record, Looked)> = match drop {
        true => Vec::new(),
        false => task
            .records
            .iter()
            .filter_map(|one| Some((one, reader.record(one)?)))
            .collect(),
    };
    let mut git: Vec<(&Record, Read)> = Vec::new();
    let mut unread: Vec<(&Record, Unread)> = Vec::new();
    for (one, looked) in looked {
        match looked {
            Looked::Read(read) => git.push((one, read)),
            Looked::Unread(why) => unread.push((one, why)),
        }
    }
    let left_here: Vec<&(&Record, Read)> = git
        .iter()
        .filter(|(_, read)| git_label::left_here(read))
        .collect();
    let why = why.filter(|_| git_label::warned_before(id));
    if !left_here.is_empty() && why.is_none() {
        git_label::warned(id);
        return Err(not_yet(task, &left_here));
    }
    let body = match (&why, left_here.is_empty()) {
        (Some(why), false) => format!(
            "{body}\n\nLeft as {AS_OF} shows it ({}): {why}",
            named_git(task, &left_here)
        ),
        _ => body,
    };

    let attended = state.agents_own(task);
    let zone = jiff::tz::TimeZone::system();
    let entry = Ulid::generate();
    // Judged again under the lock: the mark must not land beside a step the person just
    // unticked, nor on top of one another agent just left.
    let written = store
        .write_unless(
            vec![
                Op::TaskLog {
                    id,
                    d: LogAdd::new(entry, body).in_zone(zone.iana_name().map(str::to_string)),
                },
                Op::TaskResolve {
                    id,
                    d: Resolve::new(entry)
                        .said_by(jiff::Timestamp::now(), me.clone())
                        .dropping(drop)
                        .as_word(!attended)
                        .landing(branch.clone(), pr.clone()),
                },
            ],
            |events| {
                let held = State::replay(events);
                held.tasks.get(&id).is_none_or(|now| {
                    !still_in_sight(now)
                        || held.agents_own(now) != attended
                        || now.resolved.is_some()
                        || (!drop && now.steps.iter().any(|step| step.open()))
                        || (!drop && now.records.iter().any(mother::against_done))
                })
            },
        )
        .map_err(hitch)?;
    if written.is_none() {
        let failed_since = match drop {
            true => None,
            false => opened(paths)
                .ok()
                .and_then(|(now, _)| now.tasks.get(&id).and_then(against_done)),
        };
        return Err(failed_since.unwrap_or_else(|| moved(task)));
    }

    let mut kept = json!({
        "id": id.to_string(),
        "title": task.title,
        "link_for_the_person": super::linked_task(&task.title, &id.to_string()),
        "open": true,
    });
    if let Some(branch) = &branch {
        kept["branch"] = json!(branch);
    }
    if let Some(pr) = &pr {
        kept["pr"] = json!(pr);
    }
    let on = match (&branch, &pr) {
        (_, Some(pr)) => format!(", on {pr}"),
        (Some(branch), None) => format!(", on the branch {branch}"),
        (None, None) => String::new(),
    };
    let left = Unpublished::of(task);
    let said = match drop {
        true => format!(
            "Said it will not be done: {:?}{on}. It stays open until the person decides.",
            task.title
        ),
        false if left.any() => {
            kept["left_open"] = left_open(left);
            format!(
                "Said done, not published: {}. {:?}{on} stays open until the person decides; \
                 do not wait for merging: record each `merged` or `solved` when it lands.{}",
                named_unpublished(task, &git),
                task.title,
                unrecorded(&state, task, pr.as_deref(), branch.as_deref())
            )
        }
        false => format!(
            "Said done: {:?}{on}. It stays open until the person decides.{}",
            task.title,
            unrecorded(&state, task, pr.as_deref(), branch.as_deref())
        ),
    };
    let mut said = said;
    if !git.is_empty() {
        let refs = super::layer_refs::Refs::of(task);
        kept["git"] = git
            .iter()
            .map(|(one, read)| {
                let mut line = git_label::kept(read);
                line["ref"] = json!(refs.of_id(one.id));
                line
            })
            .collect();
        said.push_str(&format!(" Git labels read {AS_OF}."));
    }
    if !unread.is_empty() {
        let refs = super::layer_refs::Refs::of(task);
        kept["git_unread"] = unread
            .iter()
            .map(|(one, why)| {
                let mut line = why.kept();
                line["ref"] = json!(refs.of_id(one.id));
                line
            })
            .collect();
        said.push_str(&git_label::unread_said(
            unread
                .iter()
                .map(|(one, why)| (named_record(one, &refs.of_id(one.id)), why))
                .collect(),
        ));
    }
    if why.is_some() && !left_here.is_empty() {
        said.push_str(" Your `why` is on the proof, where the person reads it.");
    }
    if !drop {
        said.push_str(&discarded(task, &mut kept));
    }
    Ok(told(said, kept))
}

const NAMED_AT_MOST: usize = 5;
const WHY_AT_MOST: usize = 500;

fn titled(one: &Record) -> String {
    format!("{:?}", one.title.chars().take(80).collect::<String>())
}

fn named_records(
    task: &Task,
    records: Vec<&Record>,
    name: impl Fn(&Record, &str) -> String,
) -> String {
    let refs = super::layer_refs::Refs::of(task);
    let mut named: Vec<String> = records
        .iter()
        .take(NAMED_AT_MOST)
        .map(|one| name(one, &refs.of_id(one.id)))
        .collect();
    if records.len() > NAMED_AT_MOST {
        named.push(format!("and {} more", records.len() - NAMED_AT_MOST));
    }
    named.join(", ")
}

fn named_unpublished(task: &Task, git: &[(&Record, Read)]) -> String {
    let read = |one: &Record| {
        git.iter()
            .find(|(held, _)| held.id == one.id)
            .map(|(_, read)| format!("; git: {}", git_label::label(read)))
            .unwrap_or_default()
    };
    named_records(
        task,
        mother::unpublished(task).collect(),
        |one, at| match one.kind {
            RecordKind::Pr if one.is_branch() && one.branch.is_some() => {
                format!("{} with no PR ({at}{})", branch_named(one), read(one))
            }
            RecordKind::Pr if one.is_branch() => {
                format!("{} ({at}{})", branch_named(one), read(one))
            }
            RecordKind::Pr => format!(
                "PR {} ({}, {at}{})",
                titled(one),
                stage_word(one.stage),
                read(one)
            ),
            _ => format!("issue {} (open, {at})", titled(one)),
        },
    )
}

// A done with steps set aside is told so, never held: the person sees what was not done before confirming.
fn discarded(task: &Task, kept: &mut Value) -> String {
    let set_aside: Vec<&tisty_core::model::Step> = task
        .steps
        .iter()
        .filter(|one| one.dropped.is_some())
        .collect();
    if set_aside.is_empty() {
        return String::new();
    }
    let refs = super::layer_refs::Refs::of(task);
    let why = |one: &tisty_core::model::Step| {
        one.dropped
            .as_ref()
            .map(|it| it.why.clone())
            .unwrap_or_default()
    };
    kept["discarded"] = set_aside
        .iter()
        .map(|one| json!({ "ref": refs.of_id(one.id), "text": one.text, "why": why(one) }))
        .collect();
    let mut named: Vec<String> = set_aside
        .iter()
        .take(NAMED_AT_MOST)
        .map(|one| {
            format!(
                "{:?} ({}, why: {:?})",
                one.text.chars().take(80).collect::<String>(),
                refs.of_id(one.id),
                why(one).chars().take(120).collect::<String>()
            )
        })
        .collect();
    if set_aside.len() > NAMED_AT_MOST {
        named.push(format!("and {} more", set_aside.len() - NAMED_AT_MOST));
    }
    format!(
        " {} step(s) were discarded, not done: {}.",
        set_aside.len(),
        named.join(", ")
    )
}

fn named_record(one: &Record, at: &str) -> String {
    format!("{} ({at})", branch_named(one))
}

/// A PR record as an agent acts on it: a branch by its own name, the title only beside it.
fn branch_named(one: &Record) -> String {
    match (one.is_branch(), one.branch.as_deref()) {
        (true, Some(branch)) => format!("branch `{branch}`, {}", titled(one)),
        (true, None) => format!("PR record {} with no link or branch", titled(one)),
        (false, _) => format!("PR {}", titled(one)),
    }
}

fn named_git(task: &Task, left: &[&(&Record, Read)]) -> String {
    let refs = super::layer_refs::Refs::of(task);
    left.iter()
        .map(|(one, read)| {
            format!(
                "{} ({}): {}",
                branch_named(one),
                refs.of_id(one.id),
                git_label::label(read)
            )
        })
        .collect::<Vec<_>>()
        .join(", ")
}

// Git only suggests: one warning, and the agent who knows better says why and is heard.
fn not_yet(task: &Task, left: &[&(&Record, Read)]) -> Refused {
    Refused::Tool(format!(
        "{:?} is not said done yet: {AS_OF}, {}. Nothing was said. If it stays unpublished on \
         purpose, say done again now with `why`, such as \"not part of this task\" or \"closed \
         hours: published when the window opens\"; the person reads it beside your proof. If it \
         should be published first, commit what is left, publish it the way this person works \
         (pushing may be theirs), and say done again.",
        task.title,
        named_git(task, left)
    ))
}

fn stage_word(stage: RecordStage) -> String {
    serde_json::to_value(stage)
        .ok()
        .and_then(|said| said.as_str().map(str::to_string))
        .unwrap_or_default()
}

/// Said beside the counts a finished task leaves, in the same words and keys.
pub(super) fn left_open(left: Unpublished) -> Value {
    let mut kept = json!({ "prs": left.prs, "issues": left.issues });
    if left.branches > 0 {
        kept["branches"] = json!(left.branches);
    }
    kept
}

pub(super) fn not_published(left: Unpublished) -> String {
    [
        (left.branches, "branch(es) with no PR"),
        (left.prs, "open PR(s)"),
        (left.issues, "open issue(s)"),
    ]
    .into_iter()
    .filter(|(n, _)| *n > 0)
    .map(|(n, word)| format!("{n} {word}"))
    .collect::<Vec<_>>()
    .join(", ")
}

fn against_done(task: &Task) -> Option<Refused> {
    let against: Vec<&Record> = task
        .records
        .iter()
        .filter(|one| mother::against_done(one))
        .collect();
    if against.is_empty() {
        return None;
    }
    let named = named_records(task, against, |one, at| match one.kind {
        RecordKind::Pr => format!("the failed {} ({at})", branch_named(one)),
        _ => format!("the pending item {} ({at})", titled(one)),
    });
    Some(Refused::Tool(format!(
        "{:?} still has {named} open, and each says its work is not done yet. A failed PR: \
         once it passes, `task_note` with `record` (its `ref`, `stage: \"fixed\"`), or \
         `\"discarded\"` if it was given up. A pending item: `stage: \"solved\"` once it is \
         settled, or `\"discarded\"`. Then `task_resolve` again. Nothing was said.",
        task.title
    )))
}

// `pr` and `branch` only name where the work landed: the PR list is the records of the task, its mother and its parts.
fn unrecorded(
    state: &State,
    task: &tisty_core::model::Task,
    pr: Option<&str>,
    branch: Option<&str>,
) -> String {
    let Some(pr) = pr.map(str::trim).filter(|one| !one.is_empty()) else {
        return branch_unrecorded(state, task, branch);
    };
    let asked = record_link::read(pr);
    let repo = asked.as_ref().and_then(|link| link.repo.clone());
    let (named_repo, after_hash) = match pr.rsplit_once('#') {
        Some((repo, number)) if !repo.is_empty() && !repo.contains("://") => (Some(repo), number),
        _ => (None, pr.trim_start_matches('#')),
    };
    let repo = repo.or_else(|| {
        named_repo.and_then(|named| {
            record_link::read(&format!("https://github.com/{named}/pull/0"))
                .and_then(|link| link.repo)
        })
    });
    let number = after_hash
        .parse::<u64>()
        .ok()
        .or_else(|| asked.and_then(|link| link.number));
    let mother = task.part_of.and_then(|whole| state.tasks.get(&whole));
    let held = std::iter::once(task)
        .chain(mother)
        .chain(state.parts_of(task.id))
        .flat_map(|one| one.records.iter())
        .filter(|one| one.kind == tisty_core::model::RecordKind::Pr)
        .filter_map(|one| one.url.as_deref())
        .filter_map(record_link::read)
        .any(|link| {
            number.is_some()
                && link.number == number
                && repo
                    .as_ref()
                    .is_none_or(|asked| link.repo.as_ref() == Some(asked))
        });
    match held {
        true => String::new(),
        false => format!(
            " {pr} is not among its records: `task_note` with `record` (`kind: \"pr\"`, its \
             `url` and stage) puts it in the task's pull requests."
        ),
    }
}

// A branch a done names and no record holds is said here, by the server, the one that advises after a done.
fn branch_unrecorded(state: &State, task: &Task, branch: Option<&str>) -> String {
    let Some(branch) = branch.map(str::trim).filter(|one| !one.is_empty()) else {
        return String::new();
    };
    let mother = task.part_of.and_then(|whole| state.tasks.get(&whole));
    let held = std::iter::once(task)
        .chain(mother)
        .chain(state.parts_of(task.id))
        .flat_map(|one| one.records.iter())
        .any(|one| one.kind == RecordKind::Pr && one.branch.as_deref() == Some(branch));
    match held {
        true => String::new(),
        false => format!(
            " Branch `{branch}` is not among its records: `task_note` with `record` (`kind: \
             \"pr\"`, `stage: \"open\"`, `branch`, `repo`) puts it there."
        ),
    }
}

/// The agent's parts still open and unmarked, which keep a whole from being said done.
pub(super) fn open_parts(state: &State, id: tisty_core::model::TaskId) -> usize {
    state
        .parts_of(id)
        .filter(|part| {
            part.is_open() && !part.folded() && part.resolved.is_none() && !part.for_person
        })
        .count()
}

const LANDED_AT_MOST: usize = 200;

fn landed(args: &Value, key: &str) -> Result<Option<String>, Refused> {
    let Some(said) = text(args, key) else {
        return Ok(None);
    };
    // A pull request is never a branch, so one written without its scheme is read as a link.
    let schemeless = key == "pr" && !said.contains("://");
    let linked = match schemeless {
        true => format!("https://{said}"),
        false => said.clone(),
    };
    if record_link::names_someone(&linked) {
        let bare = record_link::without_someone(&linked);
        let bare = match schemeless {
            true => bare.trim_start_matches("https://").to_string(),
            false => bare,
        };
        return Err(Refused::Tool(format!(
            "this `{key}` carries a name, a password or a key: what is said here reaches every \
             computer of the person, so write it without them, as `{bare}`. Nothing was said."
        )));
    }
    if said.chars().count() > LANDED_AT_MOST || said.contains(char::is_control) {
        return Err(Refused::Tool(format!(
            "`{key}` is one line of at most {LANDED_AT_MOST} characters: the branch name, or the \
             pull request's number or link. Nothing was said."
        )));
    }
    Ok(Some(said))
}

/// Asking to reopen is a word as saying done is: the task stays closed until the person answers.
pub(super) fn say_reopen(paths: &Paths, args: &Value) -> Result<Value, Refused> {
    let Some(said) = text(args, "task") else {
        return Err(Refused::Tool(
            "asking to reopen a task needs the `task` id.".into(),
        ));
    };
    let Some(body) = text(args, "body") else {
        return Err(Refused::Tool(
            "asking to reopen a task needs a `body`: what of its aim was not met, and the proof. \
             Without it the person has only your word."
                .into(),
        ));
    };
    let (state, mut store) = opened(paths)?;
    let (id, task) = seen_task(&state, &said)?;
    if let Some(refusal) = not_to_reopen(&state, task) {
        return Err(refusal);
    }

    let zone = jiff::tz::TimeZone::system();
    let entry = Ulid::generate();
    let written = store
        .write_unless(
            vec![
                Op::TaskLog {
                    id,
                    d: LogAdd::new(entry, body).in_zone(zone.iana_name().map(str::to_string)),
                },
                Op::TaskReopenAsk {
                    id,
                    d: Resolve::new(entry).said_by(jiff::Timestamp::now(), store.device().clone()),
                },
            ],
            |events| {
                let held = State::replay(events);
                held.tasks.get(&id).is_none_or(|now| {
                    now.status != tisty_core::model::Status::Done
                        || now.folded()
                        || now.reopen_asked.is_some()
                        || now.left_closed
                })
            },
        )
        .map_err(hitch)?;
    if written.is_none() {
        return Err(moved(task));
    }
    Ok(told(
        format!(
            "Asked the person to reopen {:?}. It stays closed until they decide; `workspace_read` \
             tells you when they have.",
            task.title
        ),
        json!({
            "id": id.to_string(),
            "title": task.title,
            "link_for_the_person": super::linked_task(&task.title, &id.to_string()),
            "open": false,
            "reopen_asked": true,
        }),
    ))
}

fn not_to_reopen(state: &State, task: &tisty_core::model::Task) -> Option<Refused> {
    let title = &task.title;
    if task.is_open() && task.resolved.is_some() {
        return Some(Refused::Tool(format!(
            "{title:?} is still open, so there is nothing to reopen.{}",
            super::chores::said_done_way_out(task)
        )));
    }
    if task.is_open() {
        return Some(Refused::Tool(format!(
            "{title:?} is open, so there is nothing to reopen: say what you found with \
             `task_note`."
        )));
    }
    if task.status == tisty_core::model::Status::Dropped {
        let how = match task.dropped_by_agent() {
            true => "by an agent, not by the person —",
            false => "— the person decided not to do it —",
        };
        return Some(Refused::Tool(format!(
            "{title:?} was dropped {how} and only they bring it back. If they ask you, \
             `task_create` it again with `again`."
        )));
    }
    if task.repeat.is_some() || task.after.is_some() {
        return Some(Refused::Tool(format!(
            "{title:?} is a turn of something that repeats: reopening it would take back the turn \
             after it, and the next one comes anyway. What is left goes in a new task naming \
             this one."
        )));
    }
    if let Some(whole) = task.part_of.and_then(|at| state.tasks.get(&at))
        && !whole.is_open()
    {
        return Some(Refused::Tool(format!(
            "{title:?} is a part of {:?}, which is closed too: ask to reopen that one, \
             [{}].",
            whole.title, whole.id
        )));
    }
    if let Some(asked) = &task.reopen_asked {
        return Some(Refused::Tool(format!(
            "Reopening {title:?} was asked on {} and waits for the person: asking again would \
             only stack another entry on its journal.",
            when(asked.at)
        )));
    }
    if task.left_closed {
        return Some(Refused::Tool(format!(
            "The person was asked to reopen {title:?} and left it closed. What is still left \
             goes in a new task with `task_create`, naming this one by its title and the day it \
             closed."
        )));
    }
    None
}

/// Where an agent meets a closed task's wall is where it learns it may ask for it back.
pub(crate) fn ask_to_reopen(task: &tisty_core::model::Task) -> &'static str {
    let askable = task.status == tisty_core::model::Status::Done
        && !task.hidden
        && task.reopen_asked.is_none()
        && !task.left_closed;
    match askable {
        true => {
            " If it closed too soon or what it delivered failed, ask to reopen it with \
             `task_resolve` (`outcome: \"reopen\"`)."
        }
        false => "",
    }
}
