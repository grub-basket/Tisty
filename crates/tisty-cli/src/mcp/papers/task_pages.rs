use serde_json::Value;
use tisty_core::Pen;
use tisty_core::history::RestorePoint;
use tisty_core::model::TaskId;
use tisty_core::{Op, Paths, State, Store};

use super::super::asked::text;
use super::super::mistaken::no_document_called;
use super::super::task_notes::left_as_assistants;
use super::super::{Refused, history, hitch, moved, opened, retold};
use super::importing::{as_an_assistant, broken_rule};
use super::reading::in_sight;

const WRITE_A_PAGE: [&str; 2] = ["doc_edit", "doc_edit_table"];

pub(in crate::mcp) fn page_named(name: &str, args: &Value) -> Option<String> {
    let file = text(args, "doc")?;
    (WRITE_A_PAGE.contains(&name) && tisty_core::task_docs::task_of_file(&file).is_some())
        .then_some(file)
}

pub(in crate::mcp) fn page_written(name: &str, args: &Value) -> Option<String> {
    page_named(name, args)
}

struct PageWrite<'a> {
    file: &'a str,
    before: String,
    after: String,
    point: Option<RestorePoint>,
}

pub(in crate::mcp) fn on_its_page(
    paths: &Paths,
    file: &str,
    bears: bool,
    write: impl FnOnce() -> Result<Value, Refused>,
) -> Result<Value, Refused> {
    let (state, store) = opened(paths)?;
    let state = match tisty_core::step_pages::step_owned(file)
        .filter(|_| !state.docs.values().any(|one| one.file == file))
    {
        Some(_) if !bears => {
            return Err(Refused::Tool(format!(
                "{file} is not made yet: `doc_edit` with `mode: \"append\"` makes it with what \
                 you write first."
            )));
        }
        Some(page) => {
            born(paths, &state, store, file, page)?;
            opened(paths)?.0
        }
        None => state,
    };
    let Some(id) = tisty_core::task_docs::behind(&state).get(file).copied() else {
        let before = tisty_core::docs::read(&paths.docs(), file).unwrap_or_default();
        let said = write()?;
        super::versions::noted_if_gone_back(paths, file, &before, &said);
        return Ok(said);
    };
    if let Some(kept) = state.docs.values().find(|one| one.file == file) {
        in_sight(&state, kept, file)?;
    }
    if let Some(task) = state.tasks.get(&id).filter(|one| !one.is_open()) {
        return Err(history(task));
    }
    let root = paths.docs();
    let before = tisty_core::docs::read(&root, file).map_err(hitch)?;
    let point = tisty_core::history::restore_point(paths.data(), file);
    let mut said = write()?;
    let after = tisty_core::docs::read(&root, file).map_err(hitch)?;
    if after != before {
        let page = PageWrite {
            file,
            before,
            after,
            point,
        };
        let settled = settled(paths, id, &page)?;
        told_also(&mut said, &settled);
        if tisty_core::task_state::section(&page.before)
            != tisty_core::task_state::section(&page.after)
        {
            crate::mcp::leading::stated(paths, id);
        }
        if tisty_core::step_pages::step_owned(file).is_none() {
            noted_as_assistants(paths, &page);
        }
        let now = tisty_core::docs::read(&root, file).map_err(hitch)?;
        if now != page.after
            && let Some(print) = said.pointer_mut("/structuredContent/print")
        {
            *print = Value::String(tisty_core::attach::printed(now.as_bytes()));
        }
        super::versions::noted_if_gone_back(paths, file, &page.before, &said);
    }
    Ok(said)
}

// A step's page is born on the first write by the name its step's read gives.
fn born(
    paths: &Paths,
    state: &State,
    mut store: Store,
    file: &str,
    page: tisty_core::step_pages::StepPage,
) -> Result<(), Refused> {
    let found = page.step(state).and_then(|step| {
        let turn = state.tasks.values().find(|one| one.step(step).is_some())?;
        Some((turn, step))
    });
    let Some((task, step)) = found else {
        return Err(Refused::Tool(format!(
            "{file} names no step of a task here: `workspace_read` with the task and the step's \
             `ref` gives the name of its page."
        )));
    };
    if !task.is_open() {
        return Err(history(task));
    }
    if task.folded() {
        return Err(Refused::Missing(no_document_called(state, file)));
    }
    let owner = tisty_core::task_docs::owner(state, task.id);
    if let Some(words) = tisty_core::task_docs::of(state, owner) {
        in_sight(state, words, file)?;
        if state.shut(words.id) || state.held_away(words) {
            return Err(Refused::Tool(format!(
                "{:?}'s page is locked or put away, so none of its steps takes a page now.",
                task.title
            )));
        }
    }
    let named = tisty_core::step_pages::step_page_named(state, task.id, step);
    if named.as_deref() != Some(file) {
        return Err(Refused::Tool(format!(
            "the page of that step on {:?} is {}: write it by that name.",
            task.title,
            named.unwrap_or_default()
        )));
    }
    match tisty_core::step_pages::step_page_made(paths, &mut store, task.id, step).map_err(hitch)? {
        Some(_) => Ok(()),
        None => Err(moved(task)),
    }
}

// Written by the page's name, an assistant's notes are still theirs when a digest sorts them.
fn noted_as_assistants(paths: &Paths, page: &PageWrite) {
    let section = tisty_core::assistant_notes::section;
    if section(&page.before) != section(&page.after) {
        left_as_assistants(paths, page.file, &page.before, &page.after);
    }
    let state = tisty_core::task_state::section;
    if state(&page.before) != state(&page.after) {
        super::super::task_state::left_as_assistant(paths, page.file, &page.before, &page.after);
    }
}

fn told_also(said: &mut Value, more: &str) {
    if more.is_empty() {
        return;
    }
    for at in ["/content/0/text", "/structuredContent/said"] {
        if let Some(Value::String(text)) = said.pointer_mut(at) {
            text.push_str(more);
        }
    }
}

fn settled(paths: &Paths, id: TaskId, page: &PageWrite) -> Result<String, Refused> {
    let (state, mut store) = opened(paths)?;
    let Some(task) = state.tasks.get(&id) else {
        return Ok(String::new());
    };
    let (before, after) = (page.before.as_str(), page.after.as_str());
    let fields = tisty_markdown::front::fields;
    if fields(after) != fields(before) {
        undone(paths, &state, &mut store, page)?;
        return Err(Refused::Tool(format!(
            "the lines between `---` at the top of {:?}'s page belong to Tisty, and this write \
             changed them, so the page was put back as it was. A task's day, list, priority and \
             reminders never change from its page: `workspace_help` (`kind: \"rules\"`, `topic: \
             \"tasks\"`) says which tool changes each, and which are the person's alone. Write \
             again keeping those lines as `workspace_read` gives them.",
            task.title
        )));
    }
    if let Some(own) = tisty_core::step_pages::step_owned(page.file) {
        return match own.step_in(task) {
            Some(step) => step_written(&state, &mut store, task, step),
            None => Ok(String::new()),
        };
    }
    let state_moved =
        tisty_core::task_state::section(before) != tisty_core::task_state::section(after);
    if state_moved && let Err(refused) = crate::mcp::leading::may_state(paths, id, &task.title) {
        undone(paths, &state, &mut store, page)?;
        return Err(refused);
    }
    let mut ops = tisty_core::stages::reconciled(task, Some(before), after);
    if let Some(why) = broken_rule(task, &ops) {
        undone(paths, &state, &mut store, page)?;
        return Err(Refused::Tool(format!(
            "on {:?}'s page, {why}, so the page was put back as it was. Leave that box as it \
             stands and write again.",
            task.title
        )));
    }
    ops.extend(tisty_core::paged::paged(id, before, after));
    let ops: Vec<Op> = ops
        .into_iter()
        .filter_map(|op| as_an_assistant(&state, task, op))
        .collect();
    let steps = ops
        .iter()
        .filter(|op| !matches!(op, Op::TaskPaged { .. }))
        .count();
    let kept = kept_boxes(task, before, after);
    if ops.is_empty() {
        return boxes_back(paths, id, page, &kept);
    }
    let asked = ops.clone();
    let written = store
        .write_unless(ops, |events| {
            let held = State::replay(events);
            held.tasks
                .get(&id)
                .is_none_or(|now| !now.is_open() || broken_rule(now, &asked).is_some())
        })
        .map_err(hitch)?;
    if written.is_none() {
        undone(paths, &state, &mut store, page)?;
        return Err(moved(task));
    }
    if steps == 0 {
        return boxes_back(paths, id, page, &kept);
    }
    let (state, mut store) = opened(paths)?;
    if let Some(task) = state.tasks.get(&id) {
        let ticked = tisty_core::stages::ticked(task, after);
        put_back(paths, &state, &mut store, page.file, after, &ticked)?;
    }
    Ok(format!(
        " Its boxes went to {:?} as {steps} change(s) to its steps; a box ticked on the \
         person's task stays your word until they take it.{}",
        task.title,
        kept_told(&kept)
    ))
}

// A step with notes or records outlives its box, so a box taken off it comes back on the page.
fn kept_boxes(task: &tisty_core::Task, before: &str, after: &str) -> Vec<String> {
    let now: Vec<tisty_core::model::StepId> = tisty_core::stages::shown(task, after)
        .into_iter()
        .map(|(step, _)| step)
        .collect();
    tisty_core::stages::shown(task, before)
        .into_iter()
        .map(|(step, _)| step)
        .filter(|step| !now.contains(step) && task.step_kept(*step))
        .filter_map(|step| task.step(step).map(|one| one.text.clone()))
        .collect()
}

fn boxes_back(
    paths: &Paths,
    id: TaskId,
    page: &PageWrite,
    kept: &[String],
) -> Result<String, Refused> {
    if kept.is_empty() {
        return Ok(String::new());
    }
    let (state, mut store) = opened(paths)?;
    if let Some(task) = state.tasks.get(&id) {
        let ticked = tisty_core::stages::ticked(task, &page.after);
        put_back(paths, &state, &mut store, page.file, &page.after, &ticked)?;
    }
    Ok(kept_told(kept))
}

fn kept_told(kept: &[String]) -> String {
    if kept.is_empty() {
        return String::new();
    }
    let named: Vec<String> = kept.iter().map(|one| format!("{one:?}")).collect();
    format!(
        " The box of {} was put back on the page: that step has notes or records, so it \
         stays. Discard it with `task_edit_steps` (`action: \"discard\"`) instead.",
        named.join(", ")
    )
}

// A step's page holds no boxes of the task: what moved is only that the step was written on.
fn step_written(
    state: &State,
    store: &mut Store,
    task: &tisty_core::Task,
    step: tisty_core::model::StepId,
) -> Result<String, Refused> {
    let id = task.id;
    let op = Op::TaskPaged {
        id,
        d: tisty_core::event::Paged {
            section: tisty_core::paged::step_section(step),
            change: tisty_core::event::PageChange::Written,
        },
    };
    let Some(op) = as_an_assistant(state, task, op) else {
        return Ok(String::new());
    };
    let written = store
        .write_unless(vec![op], |events| {
            State::replay(events)
                .tasks
                .get(&id)
                .is_none_or(|now| !now.is_open() || now.step(step).is_none())
        })
        .map_err(hitch)?;
    if written.is_none() {
        return Err(moved(task));
    }
    Ok(String::new())
}

// A refused write leaves no trace: the page and its one step back are as they were before it.
fn undone(
    paths: &Paths,
    state: &State,
    store: &mut Store,
    page: &PageWrite,
) -> Result<(), Refused> {
    let back = put_back(paths, state, store, page.file, &page.after, &page.before)?;
    if back && let Some(point) = &page.point {
        tisty_core::history::set_restore_point(paths.data(), page.file, point).map_err(hitch)?;
    }
    Ok(())
}

/// Only over what this write left: a page the window saved since keeps the person's words.
fn put_back(
    paths: &Paths,
    state: &State,
    store: &mut Store,
    file: &str,
    left: &str,
    body: &str,
) -> Result<bool, Refused> {
    if left == body {
        return Ok(true);
    }
    let whole =
        tisty_core::docs::rewrite_if(&paths.docs(), &crate::mcp::writing(paths), file, left, body)
            .map_err(hitch)?;
    match whole {
        Some(whole) => retold(state, store, file, &whole).map(|()| true),
        None => Ok(false),
    }
}
