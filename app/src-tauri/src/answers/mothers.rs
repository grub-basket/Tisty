use std::sync::Mutex;

use tisty_core::event::{DeviceId, Event, Said};
use tisty_core::model::{DocId, Kept, Status, TaskId};
use tisty_core::{Op, State};

use tisty_core::api::tasks::task_docs::{WITH_KEY, owner};

use super::agents_homes::kept_of;
use super::parts::task_id;
use crate::{Answer, Refusal, Session, held};
use tisty_core::api::documents::docs;

#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Mother {
    pub id: String,
    pub title: String,
    /// Another document that already goes with it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub holds: Option<String>,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WithTask {
    id: String,
    title: String,
    open: bool,
    waits: bool,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Mothered {
    #[serde(skip_serializing_if = "Option::is_none")]
    with_task: Option<WithTask>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    names_task: bool,
    /// Away because its task, or the task of the document it is a page of, is closed.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    gone_with_task: bool,
}

pub(crate) fn mothered(state: &State, kept: &Kept) -> Mothered {
    Mothered {
        with_task: with_task(state, kept),
        names_task: kept.translation_of.is_none() && state.names_its_mother(kept),
        gone_with_task: gone_with_task(state, kept),
    }
}

fn with_task(state: &State, kept: &Kept) -> Option<WithTask> {
    let (task, open) = state.its_mother(kept)?;
    Some(WithTask {
        id: task.id.to_string(),
        title: task.title.clone(),
        open,
        waits: state.waits_for_its_mother(kept),
    })
}

pub(crate) fn gone_with_task(state: &State, kept: &Kept) -> bool {
    let up = kept.page_of.and_then(|up| state.docs.get(&up));
    state.gone_with_its_mother(up.unwrap_or(kept))
}

fn anchor<'a>(state: &'a State, kept: &'a Kept) -> &'a Kept {
    kept.translation_of
        .and_then(|up| state.docs.get(&up))
        .unwrap_or(kept)
}

pub fn offered(state: &State, kept: &Kept) -> Vec<Mother> {
    if !state.names_its_mother(kept) {
        return Vec::new();
    }
    let own = anchor(state, kept);
    let mut held: std::collections::HashMap<TaskId, &Kept> = std::collections::HashMap::new();
    for other in state.docs.values() {
        if other.id == own.id || other.translation_of.is_some() {
            continue;
        }
        if let Some((mother, _)) = state.its_mother(other) {
            held.entry(owner(state, mother.id)).or_insert(other);
        }
    }
    let mut all: Vec<Mother> = state
        .tasks
        .values()
        .filter(|one| one.status == Status::Open && !one.folded() && one.part_of.is_none())
        .map(|one| Mother {
            id: one.id.to_string(),
            title: one.title.clone(),
            holds: held
                .get(&owner(state, one.id))
                .map(|other| other.title.clone().unwrap_or_else(|| other.file.clone())),
        })
        .collect();
    all.sort_by_key(|one| one.title.to_lowercase());
    all
}

pub fn going_with(state: &State, task: TaskId) -> Vec<String> {
    state
        .going_with(task)
        .into_iter()
        .map(|kept| kept.file.clone())
        .collect()
}

#[tauri::command(async)]
pub fn mothers_offered(
    session: tauri::State<'_, Mutex<Session>>,
    doc: String,
) -> Answer<Vec<Mother>> {
    let session = held(&session);
    let kept = kept_of(&session, &doc).ok_or_else(|| Refusal::of("noSuchDoc"))?;
    Ok(offered(&session.state, kept))
}

#[tauri::command(async)]
pub fn docs_with_task(
    session: tauri::State<'_, Mutex<Session>>,
    id: String,
) -> Answer<Vec<String>> {
    let id = task_id(&id)?;
    let session = held(&session);
    Ok(going_with(&session.state, id))
}

/// A document that would leave the library with its task, as the closing would leave it.
#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Leaving {
    pub task: String,
    pub file: String,
    pub title: String,
}

/// Tried on a copy of the state, so a routine that comes back and a line that waits ask nothing.
pub fn leaving(state: &State, ids: &[TaskId], drop: bool) -> Vec<Leaving> {
    let mut all = Vec::new();
    for &id in ids {
        let before = state.going_with(id);
        if before.is_empty() {
            continue;
        }
        let staying: Vec<DocId> = before
            .iter()
            .filter(|kept| !state.gone_with_its_mother(kept))
            .map(|kept| kept.id)
            .collect();
        let mut after = state.clone();
        let ops = match drop {
            true => vec![Op::TaskDrop { id }],
            false => state.completing(id, jiff::ZonedDateTime::now()),
        };
        let at = jiff::Timestamp::now();
        for op in ops {
            after.apply(&Event::new(DeviceId("closing".into()), at, op));
        }
        for doc in staying {
            let Some(kept) = after.docs.get(&doc) else {
                continue;
            };
            if after.gone_with_its_mother(kept) {
                all.push(Leaving {
                    task: id.to_string(),
                    file: kept.file.clone(),
                    title: kept.title.clone().unwrap_or_else(|| kept.file.clone()),
                });
            }
        }
    }
    all
}

/// Each document the person keeps in the library loses its line before the task closes; a
/// refusal closes nothing.
pub(crate) fn kept_back(
    session: &mut Session,
    id: TaskId,
    staying: Option<Vec<String>>,
) -> Answer<()> {
    let Some(staying) = staying else {
        return Ok(());
    };
    let going = going_with(&session.state, id);
    if let Some(stray) = staying.iter().find(|file| !going.contains(file)) {
        return Err(Refusal::about("notWithTask", stray.clone()));
    }
    for file in staying {
        line_taken_out(session, file)?;
    }
    Ok(())
}

fn line_taken_out(session: &mut Session, file: String) -> Answer<()> {
    let body = super::agents_homes::read(session, &file)?;
    let body = tisty_markdown::front::without_field(&body, WITH_KEY);
    let alone = docs::hold(&session.paths.docs())
        .ok_or_else(|| super::papers::unwritten(tisty_core::Error::AlreadyRunning))?;
    super::papers::written_open(session, alone, file, body, Some(true), None)?;
    Ok(())
}

// A page or a translation goes back with the document that holds the line.
fn holding_line<'a>(state: &'a State, kept: &'a Kept) -> &'a Kept {
    let up = kept
        .page_of
        .and_then(|up| state.docs.get(&up))
        .unwrap_or(kept);
    anchor(state, up)
}

#[tauri::command(async)]
pub fn docs_leaving(
    session: tauri::State<'_, Mutex<Session>>,
    ids: Vec<String>,
    drop: bool,
) -> Answer<Vec<Leaving>> {
    let ids = ids
        .iter()
        .map(|id| task_id(id))
        .collect::<Result<Vec<_>, _>>()?;
    let session = held(&session);
    Ok(leaving(&session.state, &ids, drop))
}

/// Written even when locked, and the lock kept: a locked document gone with its task has no other way back.
#[tauri::command(async)]
pub fn doc_back_to_library(session: tauri::State<'_, Mutex<Session>>, doc: String) -> Answer<()> {
    let mut session = held(&session);
    let kept = kept_of(&session, &doc).ok_or_else(|| Refusal::of("noSuchDoc"))?;
    let target = holding_line(&session.state, kept);
    if !session.state.gone_with_its_mother(target) && !session.state.waits_for_its_mother(target) {
        return Err(Refusal::about("notWithTask", doc));
    }
    let file = target.file.clone();
    line_taken_out(&mut session, file)
}

/// The person's word on a line that waits: the document goes with its closed task at once.
#[tauri::command(async)]
pub fn doc_with_task_agreed(session: tauri::State<'_, Mutex<Session>>, doc: String) -> Answer<()> {
    let mut session = held(&session);
    let kept = kept_of(&session, &doc).ok_or_else(|| Refusal::of("noSuchDoc"))?;
    let target = holding_line(&session.state, kept);
    if !session.state.waits_for_its_mother(target) {
        return Err(Refusal::about("notWithTask", doc));
    }
    let id = target.id;
    let d = Said {
        title: target.title.clone().unwrap_or_default(),
        bytes: target.bytes,
        tags: Some(target.tags.clone()),
        by: None,
        ..Said::default()
    }
    .with_task_agreed();
    session.commit(Op::DocSaid { id, d })?;
    Ok(())
}

#[cfg(test)]
#[path = "mothers_test.rs"]
mod tests;
