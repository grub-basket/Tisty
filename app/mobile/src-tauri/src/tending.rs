use std::collections::BTreeMap;

use tisty_core::api::tasks::standing::Standing;
use tisty_core::model::Task;
use tisty_core::{List, Op, State};
use tisty_session::row::Row;
use tisty_session::{Desk, Refusal, View, tasks};

use crate::holding::Phone;
use crate::{Held, away};

#[derive(serde::Serialize)]
pub struct Photo {
    pub tasks: Vec<Task>,
    pub total: usize,
    pub lists: Vec<List>,
    pub standings: BTreeMap<String, Standing>,
}

pub(crate) fn said(refusal: Refusal) -> String {
    match refusal.name {
        Some(name) => format!("{}: {name}", refusal.code),
        None => refusal.code.to_string(),
    }
}

impl Phone {
    pub fn photo(&self, view: View) -> Result<Photo, String> {
        self.with(|ledger| {
            let snapshot = tisty_session::photo::taken(
                ledger.state(),
                ledger.paths(),
                ledger.config(),
                None,
                Some(view),
                jiff::ZonedDateTime::now().date(),
            )
            .map_err(said)?;
            Ok(Photo {
                tasks: snapshot.tasks.into_iter().map(Row::into_task).collect(),
                total: snapshot.total,
                lists: snapshot.lists,
                standings: snapshot.standings,
            })
        })
    }

    pub fn task(&self, id: &str) -> Result<Task, String> {
        let id = tasks::task_id(id).map_err(said)?;
        self.with(|ledger| {
            ledger
                .state()
                .tasks
                .get(&id)
                .cloned()
                .ok_or_else(|| said(Refusal::of("notATaskId")))
        })
    }

    pub fn complete(&self, id: &str) -> Result<Task, String> {
        let id = tasks::task_id(id).map_err(said)?;
        self.with(|ledger| {
            tasks::complete(
                ledger,
                id,
                &[],
                None,
                jiff::ZonedDateTime::now(),
                |_: &State, _: &[Op]| {},
            )
            .map_err(said)
        })
    }

    pub fn reopen(&self, id: &str) -> Result<Task, String> {
        let id = tasks::task_id(id).map_err(said)?;
        self.with(|ledger| tasks::reopen(ledger, id).map_err(said))
    }

    pub fn step(&self, id: &str, step: &str, done: bool) -> Result<Task, String> {
        let id = tasks::task_id(id).map_err(said)?;
        self.with(|ledger| tasks::step_marked(ledger, id, step, done).map_err(said))
    }
}

#[tauri::command]
pub async fn phone_photo(phone: Held<'_>, view: View) -> Result<Photo, String> {
    away(&phone, move |phone| phone.photo(view)).await
}

#[tauri::command]
pub async fn phone_task(phone: Held<'_>, id: String) -> Result<Task, String> {
    away(&phone, move |phone| phone.task(&id)).await
}

#[tauri::command]
pub async fn phone_complete(phone: Held<'_>, id: String) -> Result<Task, String> {
    away(&phone, move |phone| phone.complete(&id)).await
}

// Undoing a tick reopens it: the parts a whole let go of when it closed stay let go.
#[tauri::command]
pub async fn phone_reopen(phone: Held<'_>, id: String) -> Result<Task, String> {
    away(&phone, move |phone| phone.reopen(&id)).await
}

#[tauri::command]
pub async fn phone_step(
    phone: Held<'_>,
    id: String,
    step: String,
    done: bool,
) -> Result<Task, String> {
    away(&phone, move |phone| phone.step(&id, &step, done)).await
}
