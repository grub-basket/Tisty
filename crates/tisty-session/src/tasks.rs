use tisty_core::model::{Task, TaskId};
use tisty_core::{Op, State};

use crate::{Answer, Desk, Refusal};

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
        tisty_core::round::closing_words(paths, store, state, id, summary)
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
            tisty_core::round::round_cleared(paths, store, state, id, said);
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

#[cfg(test)]
#[path = "tasks_test.rs"]
mod tests;
