use std::sync::Mutex;

use tisty_core::model::{Status, TaskId};
use tisty_core::{Op, State};

use crate::{Answer, Refusal, Session, Task, held};

struct Closed {
    id: TaskId,
    back: Vec<Op>,
    let_go: Vec<(TaskId, String)>,
    left: Vec<(TaskId, Status)>,
}

static LAST: Mutex<Option<Closed>> = Mutex::new(None);

fn last() -> std::sync::MutexGuard<'static, Option<Closed>> {
    LAST.lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

pub(crate) fn remember(before: &State, id: TaskId, ops: &[Op]) {
    let left: Vec<(TaskId, Status)> = ops
        .iter()
        .filter_map(|op| match op {
            Op::TaskDrop { id: part } => Some((*part, Status::Dropped)),
            Op::TaskDone { id: part, .. } => Some((*part, Status::Done)),
            _ => None,
        })
        .filter(|(part, _)| {
            before
                .tasks
                .get(part)
                .is_some_and(|one| one.part_of == Some(id))
        })
        .collect();
    let mut dropped: Vec<&tisty_core::model::Task> = ops
        .iter()
        .filter_map(|op| match op {
            Op::TaskDrop { id: part } => before.tasks.get(part),
            _ => None,
        })
        .filter(|part| part.part_of == Some(id))
        .collect();
    dropped.sort_by(|one, two| one.order.cmp(&two.order));
    let let_go: Vec<(TaskId, String)> = dropped
        .into_iter()
        .map(|part| (part.id, part.title.clone()))
        .collect();
    let back = (!let_go.is_empty())
        .then(|| tisty_core::inverse_all(before, ops))
        .flatten();
    *last() = back.map(|back| Closed {
        id,
        back,
        let_go,
        left,
    });
}

#[tauri::command]
pub fn let_go(id: String) -> Answer<Vec<String>> {
    let id: TaskId = id.parse().map_err(|_| Refusal::of("notATaskId"))?;
    Ok(last()
        .as_ref()
        .filter(|one| one.id == id)
        .map(|one| one.let_go.iter().map(|(_, title)| title.clone()).collect())
        .unwrap_or_default())
}

// A part someone took up again since the closing stays as they left it.
fn still_let_go(state: &State, closed: &Closed) -> Vec<Op> {
    let moved: Vec<TaskId> = closed
        .left
        .iter()
        .filter(|(part, was)| state.tasks.get(part).is_none_or(|one| one.status != *was))
        .map(|(part, _)| *part)
        .collect();
    closed
        .back
        .iter()
        .filter(|op| about(op).is_none_or(|id| !moved.contains(&id)))
        .cloned()
        .collect()
}

fn about(op: &Op) -> Option<TaskId> {
    match op {
        Op::TaskReopen { id }
        | Op::TaskDone { id, .. }
        | Op::TaskDrop { id }
        | Op::TaskResolve { id, .. }
        | Op::TaskUnresolve { id }
        | Op::StepDone { id, .. }
        | Op::StepUndone { id, .. }
        | Op::StepSaid { id, .. }
        | Op::StepUnsaid { id, .. } => Some(*id),
        _ => None,
    }
}

#[tauri::command]
pub fn undo_close(session: tauri::State<'_, Mutex<Session>>, id: String) -> Answer<Task> {
    let id: TaskId = id.parse().map_err(|_| Refusal::of("notATaskId"))?;
    let mut session = held(&session);
    session.reload()?;
    let closed = last().take_if(|one| one.id == id);
    let done = session
        .state
        .tasks
        .get(&id)
        .is_some_and(|task| task.status == Status::Done);
    let ops = match closed {
        Some(closed) if done => still_let_go(&session.state, &closed),
        _ => session.state.reopening(id),
    };
    session.commit_all(ops)?;
    session
        .state
        .tasks
        .get(&id)
        .cloned()
        .ok_or_else(|| Refusal::of("notATaskId"))
}

#[cfg(test)]
#[path = "closing_undo_test.rs"]
mod tests;
