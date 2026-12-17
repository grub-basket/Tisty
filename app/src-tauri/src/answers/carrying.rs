use std::sync::Mutex;

use tauri::Emitter;
use tisty_core::witness::{self, Fact, channel};
use tisty_core::{Op, Paths};

use crate::{Answer, Packing, Refusal, Session, blamed, folder_open, held, signing, weighed};

#[tauri::command(async)]
pub fn doc_copy(
    session: tauri::State<'_, Mutex<Session>>,
    id: String,
) -> Answer<tisty_core::docs::Doc> {
    let mut session = held(&session);
    let doc = id.parse().map_err(|_| Refusal::of("noSuchDoc"))?;
    super::placing::may_copy(&session, doc)?;
    session.copy_doc(&id)
}

#[tauri::command(async)]
pub fn doc_export(
    session: tauri::State<'_, Mutex<Session>>,
    id: String,
    into: String,
) -> Answer<Taken> {
    let mut session = held(&session);
    if let Ok(body) = tisty_core::docs::read(&session.paths.docs(), &id) {
        let _ = session.retell(&id, &body, None);
    }
    let said = tisty_core::docs::read(&session.paths.docs(), &id).unwrap_or_default();
    let pages: Vec<String> = session
        .state
        .docs
        .values()
        .find(|one| one.file == id)
        .map(|one| {
            session
                .state
                .pages_read(one.id, &said)
                .iter()
                .map(|page| page.file.clone())
                .collect()
        })
        .unwrap_or_default();
    let beside = session.dest();
    // A language leaves carrying the key of its group, so it finds the others when it comes back.
    let keyed = session.state.keyed(&id, &said);
    tisty_core::docs::laid_out_from(
        session.paths.data(),
        &id,
        &keyed,
        &pages,
        std::path::Path::new(&into),
        &tisty_core::docs::TakenOut {
            called: None,
            also: beside.as_deref(),
            shown: &|_| None,
        },
    )
    .map_err(|e| {
        witness::warn(
            channel::WINDOW,
            "a document could not be taken out",
            &[
                ("id", Fact::Id(id.clone())),
                ("why", Fact::Why(e.to_string())),
            ],
        );
        Refusal::about("cannotWrite", into)
    })
    .map(|took| {
        if !took.left.is_empty() {
            witness::warn(
                channel::WINDOW,
                "a document went out without everything it points at",
                &[
                    ("id", Fact::Id(id.clone())),
                    ("left", Fact::Count(took.left.len())),
                ],
            );
        }
        Taken {
            files: took.files,
            missed: took.missed,
            left: took.left.len(),
        }
    })
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Taken {
    files: usize,
    missed: usize,
    left: usize,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Packed {
    docs: usize,
    pages: usize,
    folders: usize,
    files: usize,
    missed: usize,
    left: usize,
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Unpacked {
    docs: usize,
    pages: usize,
    folders: usize,
    joined: usize,
    files: usize,
    missed: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    print: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<String>,
    broken: bool,
}

#[tauri::command(async)]
pub fn doc_import(
    session: tauri::State<'_, Mutex<Session>>,
    from: String,
    folder: Option<String>,
) -> Answer<Arrived> {
    let folder = folder
        .map(|at| at.parse().map_err(|_| Refusal::of("noSuchFolder")))
        .transpose()?;
    if let Some(at) = folder {
        landing(&held(&session), at)?;
    }
    let (doc, _, left) = arrived(&session, std::path::Path::new(&from), folder)?;
    Ok(Arrived { doc, left })
}

fn landing(session: &Session, at: tisty_core::model::FolderId) -> Answer<()> {
    if !session.state.folders.contains_key(&at) {
        return Err(Refusal::of("noSuchFolder"));
    }
    folder_open(&session.state, at, true)?;
    super::placing::may_make(session, Some(at), None, tisty_core::places::Making::Import)
}

#[derive(serde::Serialize, Clone, Copy, Default)]
pub struct Left {
    missed: usize,
    notes: usize,
}

#[derive(serde::Serialize)]
pub struct Arrived {
    #[serde(flatten)]
    doc: tisty_core::docs::Doc,
    #[serde(flatten)]
    left: Left,
}

// Reading and copying run without the session held, so a slow drive never stalls the rest of the window.
pub(crate) fn arrived(
    session: &tauri::State<'_, Mutex<Session>>,
    from: &std::path::Path,
    folder: Option<tisty_core::model::FolderId>,
) -> Answer<(tisty_core::docs::Doc, ulid::Ulid, Left)> {
    arrived_as(session, from, folder, |raw| raw)
}

pub(crate) fn arrived_as(
    session: &tauri::State<'_, Mutex<Session>>,
    from: &std::path::Path,
    folder: Option<tisty_core::model::FolderId>,
    turned: impl FnOnce(String) -> String,
) -> Answer<(tisty_core::docs::Doc, ulid::Ulid, Left)> {
    let (paths, own) = {
        let session = held(session);
        (session.paths.clone(), tistys_own(&session))
    };
    outside_tisty(&own, from)?;
    let (raw, room) = read_any(from)?;
    let raw = turned(raw);
    let near = room
        .as_ref()
        .map_or_else(|| from.to_path_buf(), |one| one.0.join("word.html"));
    let titles = tisty_core::arriving::Titles::of(&tisty_core::docs::all(&paths.docs()));
    let body = tisty_core::arriving::arrived_among(&raw, &titles).body;
    let mut reach = |at: &std::path::Path| {
        let at = at
            .canonicalize()
            .map_err(|_| "no file is there".to_string())?;
        match own.iter().any(|one| at.starts_with(one)) {
            true => Err("it is one of Tisty's own files".to_string()),
            false => Ok(at),
        }
    };
    let (body, brought) = tisty_core::beside::brought(
        &paths,
        &near,
        &body,
        &mut tisty_core::beside::Way {
            reach: &mut reach,
            outside: "",
            notes: false,
            came: tisty_core::attach::Via::Imported,
        },
    );
    drop(room);
    let mut session = held(session);
    let (doc, id) = imported(&mut session, &body, folder)?;
    if !brought.told.is_empty() {
        session
            .commit_all(brought.told)
            .map_err(|e| blamed(channel::WINDOW, "a document's files could not be kept", e))?;
    }
    let left = Left {
        missed: brought.missed.len(),
        notes: brought.papers.len(),
    };
    Ok((doc, id, left))
}

/// Every folder that holds Tisty's own files: its data, settings and cache, and the place it syncs to.
pub(crate) fn tistys_own(session: &Session) -> Vec<std::path::PathBuf> {
    let paths = &session.paths;
    [paths.data(), paths.config(), paths.cache()]
        .into_iter()
        .map(std::path::Path::to_path_buf)
        .chain(session.place())
        .chain(session.histories())
        .filter_map(|one| one.canonicalize().ok())
        .collect()
}

// A file inside Tisty's own folders is a document already here, someone else's copy included, never one to bring in as new.
pub(crate) fn outside_tisty(own: &[std::path::PathBuf], from: &std::path::Path) -> Answer<()> {
    match from
        .canonicalize()
        .is_ok_and(|at| own.iter().any(|one| at.starts_with(one)))
    {
        true => Err(Refusal::of("importedFromTisty")),
        false => Ok(()),
    }
}

pub(crate) struct Room(pub(crate) std::path::PathBuf);

impl Drop for Room {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

// A Word file's pictures live inside it, so they are laid beside a stand-in page and come in like any other.
pub(crate) fn read_any(from: &std::path::Path) -> Answer<(String, Option<Room>)> {
    let kind = from
        .extension()
        .map(|one| one.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    match kind.as_str() {
        "html" | "htm" => Ok((tisty_core::arriving::from_html(&read_web_page(from)?), None)),
        "docx" => {
            let cannot = || Refusal::about("cannotRead", from.display().to_string());
            let weighs = std::fs::metadata(from).map_err(|_| cannot())?.len();
            let most = tisty_core::arriving::WORD_AT_MOST;
            if weighs > most {
                return Err(Refusal::about("documentTooBig", weighed(most)));
            }
            let bytes = std::fs::read(from).map_err(|_| cannot())?;
            let word = tisty_core::arriving::from_word(&bytes).ok_or_else(cannot)?;
            let room =
                Room(std::env::temp_dir().join(format!("tisty-word-{}", ulid::Ulid::generate())));
            let media = room.0.join("media");
            if !word.pictures.is_empty() {
                std::fs::create_dir_all(&media).map_err(|_| cannot())?;
            }
            for (name, bytes) in &word.pictures {
                if let Err(e) = std::fs::write(media.join(name), bytes) {
                    witness::warn(
                        channel::WINDOW,
                        "a picture inside a Word file could not be laid down, and is left out",
                        &[("why", Fact::Why(e.to_string()))],
                    );
                }
            }
            Ok((tisty_core::arriving::from_html(&word.html), Some(room)))
        }
        _ => Ok((read_outside(from)?, None)),
    }
}

// Past this, what was copied is a whole site rather than something a person means to paste.
const PASTED_AT_MOST: usize = 2 * 1024 * 1024;

#[tauri::command(async)]
pub fn doc_from_html(html: String) -> Answer<String> {
    if html.len() > PASTED_AT_MOST {
        return Err(Refusal::about(
            "documentTooBig",
            weighed(PASTED_AT_MOST as u64),
        ));
    }
    let said = tisty_core::arriving::arrived(&tisty_core::arriving::from_pasted_html(&html)).body;
    Ok(said.trim().to_string())
}

#[tauri::command(async)]
pub fn doc_from_text(text: String) -> Answer<Option<String>> {
    if text.len() > PASTED_AT_MOST {
        return Ok(None);
    }
    Ok(tisty_core::arriving::from_text(&text))
}

pub(crate) fn read_outside(from: &std::path::Path) -> Answer<String> {
    outside_refused(from, tisty_core::docs::read_outside(from))
}

fn read_web_page(from: &std::path::Path) -> Answer<String> {
    outside_refused(from, tisty_core::docs::read_web_page_outside(from))
}

fn outside_refused(from: &std::path::Path, read: tisty_core::Result<String>) -> Answer<String> {
    read.map_err(|e| match e {
        tisty_core::Error::DocumentTooBig { limit, .. } => {
            Refusal::about("documentTooBig", weighed(limit))
        }
        _ => Refusal::about("cannotRead", from.display().to_string()),
    })
}

pub(crate) fn imported(
    session: &mut Session,
    body: &str,
    folder: Option<tisty_core::model::FolderId>,
) -> Answer<(tisty_core::docs::Doc, ulid::Ulid)> {
    let signed_as = signing(&session.state);
    imported_as(session, body, folder, false, signed_as)
}

/// A guest copy carries the name of whoever wrote it instead of the person's, as a duplicate of theirs does.
pub(crate) fn imported_as(
    session: &mut Session,
    body: &str,
    folder: Option<tisty_core::model::FolderId>,
    guest: bool,
    by: Option<String>,
) -> Answer<(tisty_core::docs::Doc, ulid::Ulid)> {
    if let Some(at) = folder {
        landing(session, at)?;
    }
    let made = tisty_core::docs::create(&session.paths.docs(), &session.config.device_id, body)
        .map_err(|e| blamed(channel::WINDOW, "a document could not be imported", e))?;

    let order = tisty_core::order::last_of(
        session
            .state
            .docs
            .values()
            .filter(|one| one.folder == folder)
            .map(|one| one.order.as_str()),
    );
    let id = ulid::Ulid::generate();
    session.commit(Op::DocAdd {
        id,
        d: tisty_core::event::DocAdd {
            step_of: None,
            wrote: None,
            guest,
            sown: false,
            made: None,
            by,
            file: made.id.clone(),
            order,
            said: Some(tisty_core::event::Said::of(body)),
            folder,
            page_of: None,
            task_of: None,
            edited: None,
        },
    })?;
    // A language brought back joins the group its key names.
    if let Some(anchor) = session.state.keyed_to(body, id) {
        session.commit(Op::DocTongue {
            id,
            d: tisty_core::event::Tongue { of: Some(anchor) },
        })?;
    }
    Ok((made, id))
}

#[derive(Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct Afoot {
    stage: &'static str,
    far: u64,
    done: usize,
    whole: usize,
}

fn along_the_way(
    app: &tauri::AppHandle,
    stage: &'static str,
) -> impl Fn(tisty_core::parcel::Step) + use<> {
    let app = app.clone();
    let said = std::sync::atomic::AtomicU64::new(u64::MAX);
    move |step| {
        let far = match step.whole {
            0 => 0,
            whole => (step.done as u64 * 100 / whole as u64).min(100),
        };
        if said.swap(far, std::sync::atomic::Ordering::Relaxed) == far {
            return;
        }
        let _ = app.emit(
            "carrying",
            Afoot {
                stage,
                far,
                done: step.done,
                whole: step.whole,
            },
        );
    }
}

fn standing(
    session: &tauri::State<'_, Mutex<Session>>,
    which: &[String],
) -> (Paths, tisty_core::State, Option<std::path::PathBuf>) {
    let mut session = held(session);
    for one in which {
        if let Ok(body) = tisty_core::docs::read(&session.paths.docs(), one) {
            let _ = session.retell(one, &body, None);
        }
    }
    (
        session.paths.clone(),
        (*session.state).clone(),
        session.dest(),
    )
}

#[tauri::command(async)]
pub async fn docs_pack(
    app: tauri::AppHandle,
    session: tauri::State<'_, Mutex<Session>>,
    alone: tauri::State<'_, Packing>,
    which: Vec<String>,
    into: String,
    number: Option<String>,
) -> Answer<Packed> {
    let _done = alone.inner().taken()?;
    let (paths, state, beside) = standing(&session, &which);
    let device = held(&session).config.device_id.clone();
    let asked = which.clone();
    let at = into.clone();
    let telling = along_the_way(&app, "packing");
    let locking = along_the_way(&app, "locking");
    let sent = tauri::async_runtime::spawn_blocking(move || {
        let signing = tisty_core::person::signer(&paths, &state.persons, &device);
        let signer = signing
            .as_ref()
            .map(|(key, certificate)| tisty_core::signed_parcel::Signer {
                key,
                certificate,
                name: state.signed.alias.as_deref(),
            });
        tisty_core::parcel::packed(
            &paths,
            &state,
            &asked,
            std::path::Path::new(&at),
            &tisty_core::parcel::Along {
                also: beside.as_deref(),
                say: Some(&telling),
                then: Some(&locking),
            },
            number.as_deref(),
            signer.as_ref(),
        )
    })
    .await
    .map_err(|_| Refusal::of("internal"))?
    .map_err(|e| {
        witness::warn(
            channel::WINDOW,
            "a parcel of documents could not be written",
            &[("why", Fact::Why(e.to_string()))],
        );
        match e {
            tisty_core::Error::TooBig => Refusal::of("tooBig"),
            tisty_core::Error::NothingToCarry => Refusal::of("nothingToCarry"),
            _ => Refusal::about("cannotWrite", into.clone()),
        }
    })?;

    if !sent.left.is_empty() {
        witness::warn(
            channel::WINDOW,
            "a parcel went out without everything it points at",
            &[("left", Fact::Count(sent.left.len()))],
        );
    }
    Ok(Packed {
        docs: sent.docs,
        pages: sent.pages,
        folders: sent.folders,
        files: sent.files,
        missed: sent.missed,
        left: sent.left.len(),
    })
}

#[tauri::command(async)]
pub async fn docs_unpack(
    app: tauri::AppHandle,
    session: tauri::State<'_, Mutex<Session>>,
    alone: tauri::State<'_, Packing>,
    from: String,
    number: Option<String>,
    answer: Option<String>,
) -> Answer<Unpacked> {
    let _done = alone.inner().taken()?;
    let (paths, state, device) = {
        let session = held(&session);
        (
            session.paths.clone(),
            session.state.clone(),
            session.config.device_id.clone(),
        )
    };
    let maker = tisty_carrier::folio_limits::maker(&paths.private());
    let at = from.clone();
    let telling = along_the_way(&app, "landing");
    let opening = along_the_way(&app, "opening");
    let answer = match answer.as_deref() {
        Some("mine") => Some(tisty_core::parcel::Answer::Mine),
        Some("theirs") => Some(tisty_core::parcel::Answer::Theirs),
        _ => None,
    };
    let (landed, ops) = tauri::async_runtime::spawn_blocking(move || {
        tisty_core::parcel::taken_answering(
            &paths,
            &state,
            &device,
            std::path::Path::new(&at),
            &tisty_core::parcel::Along {
                also: None,
                say: Some(&telling),
                then: Some(&opening),
            },
            number.as_deref(),
            answer,
        )
    })
    .await
    .map_err(|_| Refusal::of("internal"))?
    .map_err(|e| match e {
        tisty_core::Error::NotAParcel(_) => Refusal::about("notAParcel", from.clone()),
        tisty_core::Error::ParcelNewer(_) => Refusal::of("parcelNewer"),
        tisty_core::Error::ParcelLocked => Refusal::of("parcelLocked"),
        tisty_core::Error::WrongNumber => Refusal::of("wrongNumber"),
        tisty_core::Error::ParcelTorn => Refusal::of("parcelTorn"),
        tisty_core::Error::ParcelAsksIfMine => Refusal::of("parcelAsksIfMine"),
        tisty_core::Error::ParcelSignedBy { root, print, name } => {
            Refusal::told("parcelSignedBy", shown_as(name, &root, maker.as_ref())).with_print(print)
        }
        tisty_core::Error::NoRoom { needs, .. } => Refusal::about("noRoom", weighed(needs)),
        tisty_core::Error::TooBig => Refusal::of("tooBig"),
        other => blamed(channel::WINDOW, "a parcel could not be taken in", other),
    })?;

    // What landed is only real once the log says so: if it cannot be written, the bodies go
    // rather than sit in the folder as documents nobody knows about.
    let files: Vec<String> = ops
        .iter()
        .filter_map(|one| match one {
            tisty_core::Op::DocAdd { d, .. } => Some(d.file.clone()),
            _ => None,
        })
        .collect();
    let mut held = held(&session);
    if let Err(e) = held.commit_all(ops) {
        let papers = held.paths.docs();
        for file in files {
            let _ = tisty_core::docs::remove(&papers, &file);
        }
        return Err(blamed(
            channel::WINDOW,
            "a parcel landed but was not written",
            e,
        ));
    }
    drop(held);
    Ok(Unpacked {
        docs: landed.docs,
        pages: landed.pages,
        folders: landed.folders,
        joined: landed.joined,
        files: landed.files,
        missed: landed.missed,
        print: landed.signer.as_ref().map(|one| one.print.clone()),
        name: landed
            .signer
            .and_then(|one| shown_as(one.name, &one.root, maker.as_ref())),
        broken: landed.broken,
    })
}

// A name like the maker's from any other root is not shown, so a parcel never passes for theirs (167).
fn shown_as(
    name: Option<String>,
    root: &str,
    maker: Option<&tisty_carrier::folio_limits::FolioMaker>,
) -> Option<String> {
    name.filter(|one| {
        maker.is_none_or(|maker| {
            maker.root == root || !super::folio_standing::imitates_maker(one, maker)
        })
    })
}

#[cfg(test)]
#[path = "carrying_test.rs"]
mod tests;
