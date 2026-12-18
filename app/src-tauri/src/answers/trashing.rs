use std::sync::Mutex;

use tisty_core::api::documents::trash::Trashed;

use crate::{Answer, Session, held};
use tisty_core::api::documents::trash;

#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Thrown {
    id: String,
    title: String,
    at: String,
    until: String,
    pages: usize,
    tongues: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    by: Option<String>,
}

pub(crate) fn listed(session: &Session) -> Vec<Thrown> {
    let state = &session.state;
    let here = session.store.device();
    trash::picked(state, jiff::Timestamp::now())
        .into_iter()
        .map(|row| {
            let along = trash::along(state, row.kept.id);
            let pages = along
                .iter()
                .filter(|one| one.kept.page_of.is_some())
                .count();
            Thrown {
                id: row.kept.id.to_string(),
                title: titled(row),
                at: row.at.to_string(),
                until: row.until().to_string(),
                pages,
                tongues: along.len() - pages,
                by: (row.by != *here)
                    .then(|| state.named.get(&row.by).map(|one| one.name.clone()))
                    .flatten(),
            }
        })
        .collect()
}

fn titled(row: &Trashed) -> String {
    row.kept.title.clone().unwrap_or_default()
}

#[tauri::command]
pub fn doc_drop(
    app: tauri::AppHandle,
    session: tauri::State<'_, Mutex<Session>>,
    id: String,
) -> Answer<()> {
    let dropped = held(&session).drop_doc(&id);
    if dropped.is_ok() {
        super::folio::stops_what_lost_its_document(&app);
    }
    dropped
}

#[tauri::command(async)]
pub fn trash_list(session: tauri::State<'_, Mutex<Session>>) -> Answer<Vec<Thrown>> {
    let mut session = held(&session);
    let _ = session.reload();
    if session.config.sync.is_none() {
        session.purge_due(jiff::Timestamp::now());
    }
    Ok(listed(&session))
}

#[tauri::command(async)]
pub fn trash_restore(session: tauri::State<'_, Mutex<Session>>, id: String) -> Answer<()> {
    held(&session).restore_doc(&id)
}

#[tauri::command(async)]
pub fn trash_purge(session: tauri::State<'_, Mutex<Session>>, id: String) -> Answer<()> {
    held(&session).purge_doc(&id)
}

#[tauri::command(async)]
pub fn trash_empty(session: tauri::State<'_, Mutex<Session>>) -> Answer<usize> {
    held(&session).empty_trash()
}

#[cfg(test)]
#[path = "trashing_test.rs"]
mod tests;
