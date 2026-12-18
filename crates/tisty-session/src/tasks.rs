use tisty_core::event::StepRef;
use tisty_core::model::{Task, TaskId};
use tisty_core::{Op, State};

use crate::{Answer, Desk, Refusal};
use tisty_core::api::tasks::round;

pub fn task_id(raw: &str) -> Answer<TaskId> {
    raw.parse().map_err(|_| Refusal::of("notATaskId"))
}

fn as_it_stands(desk: &impl Desk, id: TaskId) -> Answer<Task> {
    desk.state()
        .tasks
        .get(&id)
        .cloned()
        .ok_or_else(|| Refusal::of("notATaskId"))
}

/// The words a closing leaves are written apart from the close, so undoing it never takes them.
pub fn complete<D: Desk>(
    desk: &mut D,
    id: TaskId,
    also: &[jiff::civil::Date],
    summary: Option<&str>,
    now: jiff::ZonedDateTime,
    before: impl FnOnce(&State, &[Op]),
) -> Answer<Task> {
    let closing = {
        let (paths, store, state) = desk.page_and_store();
        round::closing_words(paths, store, state, id, summary)
    };
    if summary.is_some_and(|one| !one.trim().is_empty()) {
        desk.page_settled(id);
    }
    if !closing.ops.is_empty() {
        desk.commit_all(closing.ops)?;
    }
    let ops = match also.is_empty() {
        true => desk.state().completing(id, now),
        false => desk.state().covering(id, now, also),
    };
    before(desk.state(), &ops);
    desk.commit_all(ops)?;
    if let Some(said) = &closing.said {
        {
            let (paths, store, state) = desk.page_and_store();
            round::round_cleared(paths, store, state, id, said);
        }
        desk.page_settled(id);
    }
    as_it_stands(desk, id)
}

pub fn reopen<D: Desk>(desk: &mut D, id: TaskId) -> Answer<Task> {
    let ops = desk.state().reopening(id);
    desk.commit_all(ops)?;
    as_it_stands(desk, id)
}

/// A step already where it was asked to be, or one gone, is left alone.
pub fn marking(state: &State, id: TaskId, step: &str, done: bool) -> Answer<Option<Op>> {
    let task = state
        .tasks
        .get(&id)
        .ok_or_else(|| Refusal::of("notATaskId"))?;
    if !task.is_open() {
        return Err(Refusal::of("taskClosed"));
    }
    let Some(found) = task.steps.iter().find(|one| one.id.to_string() == step) else {
        return Ok(None);
    };
    if found.done == done {
        return Ok(None);
    }
    let d = StepRef { step: found.id };
    Ok(Some(match done {
        true => Op::StepDone { id, d },
        false => Op::StepUndone { id, d },
    }))
}

pub fn step_marked<D: Desk>(desk: &mut D, id: TaskId, step: &str, done: bool) -> Answer<Task> {
    if let Some(op) = marking(desk.state(), id, step, done)? {
        desk.commit_all(vec![op])?;
    }
    as_it_stands(desk, id)
}

#[cfg(test)]
#[path = "tasks_test.rs"]
mod tests;
