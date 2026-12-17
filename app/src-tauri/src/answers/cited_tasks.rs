use std::sync::Mutex;

use tisty_core::model::Task;
pub use tisty_session::tasks::marking;

use super::parts::{answered, task_id};
use crate::{Answer, Session, held};

#[tauri::command(async)]
pub fn task_step_marked(
    session: tauri::State<'_, Mutex<Session>>,
    id: String,
    step: String,
    done: bool,
) -> Answer<Task> {
    let id = task_id(&id)?;
    let mut session = held(&session);
    session.reload()?;
    if let Some(op) = marking(&session.state, id, &step, done)? {
        session.commit(op)?;
    }
    answered(&session, id)
}

#[cfg(test)]
#[path = "cited_tasks_test.rs"]
mod tests;
