use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use tauri::Emitter;
use tisty_core::State;
use tisty_core::api::documents::attach;
use tisty_session::finding::{self, Where};
use tisty_session::{Desk, Refusal};

use crate::holding::{Phone, sealed_of};
use crate::tending::said;
use crate::{Held, away, platform, reaching};
use tisty_core::api::links::refs;
use tisty_core::api::syncing::lately;
use tisty_core::api::syncing::parting;

const PIECE_ABOUT: usize = 64 * 1024;
// Often enough for a bar that moves, seldom enough that watching never slows the download it watches.
const LOOKED_EVERY: Duration = Duration::from_millis(250);
// A picture drawn in a sheet is read whole into the window, so one past this stays a row to open instead.
const PICTURED_UP_TO: u64 = 16 * 1024 * 1024;
pub const BRINGING: &str = "phone-bringing";

#[derive(serde::Serialize)]
pub struct Folder {
    pub id: String,
    pub name: String,
    pub color: Option<String>,
}

#[derive(serde::Serialize)]
pub struct Paper {
    pub id: String,
    pub title: String,
    pub folder: Option<String>,
    pub edited: Option<jiff::Timestamp>,
}

#[derive(serde::Serialize)]
pub struct Papers {
    pub folders: Vec<Folder>,
    pub docs: Vec<Paper>,
}

#[derive(serde::Serialize)]
pub struct Attached {
    pub reference: String,
    pub name: String,
    pub bytes: Option<u64>,
    pub here: bool,
}

#[derive(Clone, serde::Serialize)]
pub struct Bringing {
    pub reference: String,
    pub got: u64,
    pub of: Option<u64>,
}

#[derive(serde::Serialize)]
pub struct Drawn {
    pub id: String,
    pub title: String,
    pub place: Option<String>,
    pub edited: Option<jiff::Timestamp>,
    pub design: Option<String>,
    pub pieces: Vec<String>,
    pub attachments: Vec<Attached>,
}

fn titled(title: Option<&String>, file: &str) -> String {
    title.cloned().unwrap_or_else(|| {
        Path::new(file).file_stem().map_or_else(
            || file.to_string(),
            |stem| stem.to_string_lossy().into_owned(),
        )
    })
}

fn folder_named(state: &State, folder: Option<tisty_core::model::FolderId>) -> Option<String> {
    folder
        .and_then(|id| state.folders.get(&id))
        .map(|one| one.name.clone())
}

fn attached(state: &State, data: &Path, reference: &str, label: Option<&str>) -> Attached {
    let key = attach::canonical(reference).unwrap_or_else(|| finding::plain(reference).to_string());
    let leaf = attach::leaf_of(&key).unwrap_or(&key).to_string();
    let logged = state.kept.get(&key).map(|(_, bytes)| *bytes);
    Attached {
        name: label
            .map(str::trim)
            .filter(|one| !one.is_empty())
            .map_or(leaf, str::to_string),
        bytes: finding::weight_of(&key, data, None, logged),
        here: finding::where_it_lies(&key, data, None).is_some(),
        reference: key,
    }
}

fn attachments_in(state: &State, data: &Path, body: &str) -> Vec<Attached> {
    let mut seen = std::collections::BTreeSet::new();
    refs::extract(body)
        .into_iter()
        .filter(|one| attach::names_an_attachment(&one.target))
        .filter(|one| seen.insert(one.target.clone()))
        .map(|one| attached(state, data, &one.target, one.label.as_deref()))
        .collect()
}

// The whole digest the log wrote down answers for the file, or else the few bits its name carries.
fn vouches(at: &Path, reference: &str, avowed: Option<&str>) -> Option<bool> {
    let leaf = attach::leaf_of(reference)?;
    let (sha256, _) = attach::hashed(at).ok()?;
    Some(attach::vouched(leaf, &sha256) && avowed.is_none_or(|one| one == sha256))
}

// A document is named in the log by its id and kept on disk by its file.
pub(crate) fn drawn(ledger: &tisty_session::Ledger, id: &str) -> Result<Drawn, String> {
    let state = ledger.state();
    let kept = state
        .docs
        .values()
        .find(|one| one.id.to_string() == id)
        .ok_or_else(|| said(Refusal::about("noSuchDoc", id)))?;
    let body =
        tisty_session::reading::doc(&ledger.paths().docs(), &kept.file, || true).map_err(said)?;
    let read = tisty_markdown::read(&body);
    Ok(Drawn {
        id: id.to_string(),
        title: titled(kept.title.as_ref(), &kept.file),
        place: folder_named(state, kept.folder),
        edited: kept.wrote.or(kept.made),
        design: tisty_markdown::front::laid(&body).design,
        pieces: tisty_markdown::pieces(&read, PIECE_ABOUT),
        attachments: attachments_in(state, ledger.paths().data(), &body),
    })
}

// What has come so far: the carrier writes beside the file under this run's own name, and renames it whole at the end.
// From a sealed cloud the bytes land first in a temporary file and reach the part only once opened, so both count;
// a round never runs beside a bring, so no other download fills one meanwhile.
fn come_so_far(target: &Path) -> u64 {
    beside_it(target).max(tisty_carrier::largest_in_flight())
}

fn beside_it(target: &Path) -> u64 {
    let (Some(shelf), Some(stem)) = (target.parent(), target.file_stem()) else {
        return 0;
    };
    let ours = format!("{}.{}.", stem.to_string_lossy(), parting::ours());
    std::fs::read_dir(shelf)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|one| {
            let named = one.file_name();
            let named = named.to_string_lossy();
            named.starts_with(&ours) && named.ends_with(".part")
        })
        .filter_map(|one| one.metadata().ok())
        .map(|one| one.len())
        .max()
        .unwrap_or(0)
}

// Watches the download on a side thread and says how far it got until the guard is dropped.
struct Watching(Arc<AtomicBool>);

impl Drop for Watching {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Relaxed);
    }
}

fn watched(target: PathBuf, of: Option<u64>, told: impl Fn(u64) + Send + 'static) -> Watching {
    let done = Arc::new(AtomicBool::new(false));
    let seen = Arc::clone(&done);
    std::thread::spawn(move || {
        let mut last: Option<u64> = None;
        while !seen.load(Ordering::Relaxed) {
            let got = come_so_far(&target);
            let got = of.map_or(got, |of| got.min(of));
            // The part is renamed whole at the end, so what was seen never goes back to nothing.
            let got = last.map_or(got, |last| got.max(last));
            if last != Some(got) && !seen.load(Ordering::Relaxed) {
                told(got);
                last = Some(got);
            }
            std::thread::sleep(LOOKED_EVERY);
        }
    });
    Watching(done)
}

impl Phone {
    pub fn papers(&self) -> Result<Papers, String> {
        self.with(|ledger| {
            let state = ledger.state();
            let mut folders: Vec<&tisty_core::model::Folder> =
                state.folders.values().filter(|one| !one.archived).collect();
            folders.sort_by(|one, two| one.order.cmp(&two.order));
            Ok(Papers {
                folders: folders
                    .into_iter()
                    .map(|one| Folder {
                        id: one.id.to_string(),
                        name: one.name.clone(),
                        color: one.color.clone(),
                    })
                    .collect(),
                docs: state
                    .papers()
                    .filter(|kept| !state.held_away(kept))
                    .map(|kept| Paper {
                        id: kept.id.to_string(),
                        title: titled(kept.title.as_ref(), &kept.file),
                        folder: kept.folder.map(|id| id.to_string()),
                        edited: kept.wrote.or(kept.made),
                    })
                    .collect(),
            })
        })
    }

    pub fn doc(&self, id: &str) -> Result<Drawn, String> {
        self.with(|ledger| drawn(ledger, id))
    }

    fn looking(&self, reference: &str) -> Result<(Where, Attached), String> {
        self.with(|ledger| {
            let paths = ledger.paths().clone();
            let at = tisty_carrier::cloud_of(ledger.config().sync.as_ref())
                .cloned()
                .ok_or("this phone has no cloud yet")?;
            let sealed = sealed_of(ledger.state(), ledger.config(), &paths)?;
            let carrier = reaching::carrier(
                &paths,
                &at,
                sealed
                    .as_ref()
                    .map(|(cloud, named)| (cloud.as_str(), named.as_str())),
            )?;
            let home = tisty_carrier::Here::of(&paths, ledger.config());
            let found = Where::looking(
                &paths,
                ledger.state(),
                None,
                Some((carrier, home)),
                reference,
            );
            Ok((
                found,
                attached(ledger.state(), paths.data(), reference, None),
            ))
        })
    }

    // Alone as a round is, yet without the store's lock: a tick on the phone never waits on the network.
    pub fn bring(
        &self,
        reference: &str,
        label: Option<&str>,
        told: impl Fn(Bringing) + Send + 'static,
    ) -> Result<Attached, String> {
        if !attach::names_an_attachment(reference) {
            return Err(said(Refusal::about("cannotRead", reference.to_string())));
        }
        let _alone = self.alone();
        platform::reach_ready()?;
        let (at, named) = self.looking(reference)?;
        let watching = attach::resolve(&named.reference, &at.data)
            .ok()
            .map(|target| {
                let (reference, of) = (named.reference.clone(), named.bytes);
                watched(target, of, move |got| {
                    told(Bringing {
                        reference: reference.clone(),
                        got,
                        of,
                    })
                })
            });
        let brought = finding::handed_over_with(&named.reference, &at, &vouches);
        drop(watching);
        brought.map_err(said)?;
        lately::used(&at.reached, &named.reference);
        self.with(|ledger| {
            Ok(attached(
                ledger.state(),
                ledger.paths().data(),
                &named.reference,
                label.or(Some(&named.name)),
            ))
        })
    }

    // Only a picture already on the phone is read, and only from its own shelf: drawing one never reaches the network.
    pub fn picture(&self, reference: &str) -> Result<Vec<u8>, String> {
        let found = self.with(|ledger| {
            let key = attach::canonical(reference)
                .filter(|key| attach::pictured(key))
                .ok_or_else(|| said(Refusal::about("cannotRead", reference.to_string())))?;
            finding::where_it_lies(&key, ledger.paths().data(), None)
                .ok_or_else(|| said(Refusal::about("heldAway", key)))
        })?;
        let weighs = std::fs::metadata(&found).map_err(|e| e.to_string())?.len();
        if weighs > PICTURED_UP_TO {
            return Err(said(Refusal::about("cannotRead", reference.to_string())));
        }
        std::fs::read(&found).map_err(|e| e.to_string())
    }

    pub fn open(&self, reference: &str) -> Result<(), String> {
        let found = self.with(|ledger| {
            let key = attach::canonical(reference)
                .ok_or_else(|| said(Refusal::about("cannotRead", reference.to_string())))?;
            finding::where_it_lies(&key, ledger.paths().data(), None)
                .ok_or_else(|| said(Refusal::about("heldAway", key)))
        })?;
        platform::show(&found)
    }
}

#[tauri::command]
pub async fn phone_papers(phone: Held<'_>) -> Result<Papers, String> {
    away(&phone, Phone::papers).await
}

#[tauri::command]
pub async fn phone_doc(phone: Held<'_>, id: String) -> Result<Drawn, String> {
    away(&phone, move |phone| phone.doc(&id)).await
}

#[tauri::command]
pub async fn phone_bring(
    app: tauri::AppHandle,
    phone: Held<'_>,
    reference: String,
    label: Option<String>,
) -> Result<Attached, String> {
    away(&phone, move |phone| {
        phone.bring(&reference, label.as_deref(), move |bringing| {
            let _ = app.emit(BRINGING, bringing);
        })
    })
    .await
}

#[tauri::command]
pub async fn phone_picture(
    phone: Held<'_>,
    reference: String,
) -> Result<tauri::ipc::Response, String> {
    away(&phone, move |phone| phone.picture(&reference))
        .await
        .map(tauri::ipc::Response::new)
}

#[tauri::command]
pub async fn phone_open(phone: Held<'_>, reference: String) -> Result<(), String> {
    away(&phone, move |phone| phone.open(&reference)).await
}

#[cfg(test)]
#[path = "papers_test.rs"]
mod tests;
