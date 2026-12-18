use std::sync::Mutex;

use tisty_core::witness::{self, Fact, channel};
use tisty_session::reading::unopened as refused;

use crate::clocking::Clock;
use crate::{Answer, Refusal, Session, Task, finding, held, herald, or_behind, show, weighed};
use tisty_core::api::documents::docs;
use tisty_core::api::syncing::holes;
use tisty_core::api::syncing::lately;

// Two keepings at once can each miss the other and store one file twice, so one keeps at a time.
#[derive(Default)]
pub struct Keeping(std::sync::Arc<Mutex<()>>);

impl Keeping {
    pub(crate) fn turn(&self) -> std::sync::Arc<Mutex<()>> {
        self.0.clone()
    }
}

pub(crate) fn kept_alone(
    lock: &Mutex<()>,
    source: &std::path::Path,
    root: &std::path::Path,
    ceiling: u64,
    name: &str,
) -> Answer<tisty_core::api::documents::attach::Kept> {
    let _alone = lock
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    kept_at(source, root, ceiling, name)
}

// Turning a photo can take seconds, so it runs where blocking work goes, as a pasted file's keeping does.
#[tauri::command]
pub async fn attach(
    session: tauri::State<'_, Mutex<Session>>,
    keeping: tauri::State<'_, Keeping>,
    path: String,
    label: Option<String>,
    shape: Option<String>,
) -> Answer<String> {
    let source = std::path::PathBuf::from(&path);
    let name = label
        .or_else(|| {
            source
                .file_name()
                .and_then(|n| n.to_str())
                .map(str::to_string)
        })
        .unwrap_or_default();
    let (root, ceiling) = room_for(&session);
    let lock = keeping.turn();
    let kept =
        crate::elsewhere(move || shaped(&lock, &source, name, shape.as_deref(), &root, ceiling))
            .await??;
    noted(&session, &kept.0);
    Ok(kept.0.written(&kept.1))
}

// Asked once by the window: where nothing here can draw a HEIC, it stays a file to open elsewhere.
#[tauri::command(async)]
pub fn draws_heic() -> bool {
    crate::drawn::draws_heic()
}

fn shaped(
    lock: &Mutex<()>,
    source: &std::path::Path,
    name: String,
    shape: Option<&str>,
    root: &std::path::Path,
    ceiling: u64,
) -> Answer<(tisty_core::api::documents::attach::Kept, String)> {
    let Some(how) = shape else {
        return kept_alone(lock, source, root, ceiling, &name).map(|kept| (kept, name));
    };
    let named = as_jpeg(&name);
    let made = crate::drawn::reshaped(source, &named, how == "light")
        .ok_or_else(|| Refusal::about("cannotTurn", name.clone()))?;
    let kept = kept_alone(lock, &made, root, ceiling, &named);
    if let Some(room) = made.parent() {
        let _ = std::fs::remove_dir_all(room);
    }
    kept.map(|kept| (kept, named))
}

fn as_jpeg(name: &str) -> String {
    let stem = std::path::Path::new(name)
        .file_stem()
        .and_then(|one| one.to_str())
        .unwrap_or(name);
    format!("{stem}.jpg")
}

pub(crate) fn pasted_name(raw: &str, kind: &str) -> String {
    let leaf = raw.rsplit(['/', '\\']).next().unwrap_or_default().trim();
    let stem = leaf
        .split('.')
        .next()
        .unwrap_or_default()
        .to_ascii_uppercase();
    // A drive mark, a character Windows refuses or a device name would put the bytes somewhere else.
    let reserved = matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || (stem.len() == 4
            && (stem.starts_with("COM") || stem.starts_with("LPT"))
            && stem.ends_with(|one: char| one.is_ascii_digit()));
    let refused = leaf
        .chars()
        .any(|one| one.is_control() || "<>:\"|?*".contains(one));
    if !leaf.is_empty() && leaf != "." && leaf != ".." && !reserved && !refused {
        return leaf.to_string();
    }
    let ending = match kind {
        "image/png" => "png",
        "image/jpeg" => "jpg",
        "image/gif" => "gif",
        "image/webp" => "webp",
        "application/pdf" => "pdf",
        "text/plain" => "txt",
        _ => "bin",
    };
    format!("pasted.{ending}")
}

pub(crate) fn room_for(session: &tauri::State<'_, Mutex<Session>>) -> (std::path::PathBuf, u64) {
    let session = held(session);
    (
        session.paths.data().to_path_buf(),
        session.config.copies_up_to(),
    )
}

fn kept_at(
    source: &std::path::Path,
    root: &std::path::Path,
    ceiling: u64,
    name: &str,
) -> Answer<tisty_core::api::documents::attach::Kept> {
    tisty_core::api::documents::attach::keep(source, root, ceiling).map_err(|e| {
        witness::warn(channel::ATTACH, "the file could not be kept", &e.told());
        match e {
            tisty_core::Error::AttachmentTooBig { limit, .. } => {
                Refusal::about("attachmentTooBig", weighed(limit))
            }
            _ => or_behind(&e, Refusal::about("cannotRead", name.to_string())),
        }
    })
}

pub(crate) fn noted(
    session: &tauri::State<'_, Mutex<Session>>,
    kept: &tisty_core::api::documents::attach::Kept,
) {
    if let Err(e) = held(session).commit(kept.told(tisty_core::api::documents::attach::Via::Window))
    {
        witness::warn(
            channel::ATTACH,
            "what an attachment holds could not be written down",
            &[
                ("at", Fact::Id(kept.at.clone())),
                ("why", Fact::Why(e.to_string())),
            ],
        );
    }
}

#[tauri::command]
pub fn owed(session: tauri::State<'_, Mutex<Session>>, id: String) -> Answer<Vec<String>> {
    owed_by(&session, &mut Clock::start("owed"), id)
}

pub(crate) fn owed_by(
    session: &Mutex<Session>,
    clock: &mut Clock,
    id: String,
) -> Answer<Vec<String>> {
    let id = id.parse().map_err(|_| Refusal::of("notATaskId"))?;
    let session = clock.held(session);
    let today = jiff::ZonedDateTime::now().date();
    Ok(session
        .state
        .owed_since(id, today)
        .iter()
        .map(ToString::to_string)
        .collect())
}

#[tauri::command]
pub fn complete(
    app: tauri::AppHandle,
    session: tauri::State<'_, Mutex<Session>>,
    id: String,
    also: Option<Vec<String>>,
    summary: Option<String>,
    staying: Option<Vec<String>>,
    rung: Option<bool>,
) -> Answer<Task> {
    let task = completed(
        &session,
        &mut Clock::start("complete"),
        id,
        also,
        summary,
        staying,
    )?;
    // The window rang its tick at the click; a closing it did not ring still sounds here.
    if task.status == tisty_core::Status::Done && rung != Some(true) {
        let _ = herald::told(
            &app,
            tisty_core::api::tasks::herald::Happening::Done {
                title: task.title.clone(),
            },
        );
    }
    Ok(task)
}

pub(crate) fn completed(
    session: &Mutex<Session>,
    clock: &mut Clock,
    id: String,
    also: Option<Vec<String>>,
    summary: Option<String>,
    staying: Option<Vec<String>>,
) -> Answer<Task> {
    let id = id.parse().map_err(|_| Refusal::of("notATaskId"))?;
    let also = also
        .unwrap_or_default()
        .iter()
        .map(|day| {
            day.parse::<jiff::civil::Date>()
                .map_err(|_| Refusal::about("notADate", day))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let mut session = clock.held(session);
    let began = session.writes();
    super::mothers::kept_back(&mut session, id, staying)?;
    let task = tisty_session::tasks::complete(
        &mut *session,
        id,
        &also,
        summary.as_deref(),
        jiff::ZonedDateTime::now(),
        |state, ops| super::closing_undo::remember(state, id, ops),
    )?;
    session.answered(began);
    Ok(task)
}

pub(crate) fn read_out(reference: String, at: finding::Where) -> Answer<Vec<u8>> {
    tisty_session::reading::attachment(&reference, &at, &crate::vouching::vouches)
}

#[tauri::command]
pub async fn attached(
    session: tauri::State<'_, Mutex<Session>>,
    reference: String,
) -> Answer<Vec<u8>> {
    finding::fetched(&session, reference, read_out).await
}

fn pointed_at(reference: String, at: finding::Where) -> Answer<String> {
    let found = finding::handed_over(&reference, &at)?;
    lately::used(&at.reached, &reference);
    Ok(found.to_string_lossy().into_owned())
}

#[tauri::command]
pub async fn served(
    session: tauri::State<'_, Mutex<Session>>,
    reference: String,
) -> Answer<String> {
    let cache = held(&session).paths.cache().to_path_buf();
    finding::fetched(&session, reference, move |reference, at| {
        let named = reference.clone();
        let found = pointed_at(reference, at)?;
        let seen = crate::drawn::as_seen(std::path::PathBuf::from(found), &cache)
            .ok_or_else(|| Refusal::about("cannotDraw", named))?;
        Ok(seen.to_string_lossy().into_owned())
    })
    .await
}

pub fn copied_out(reference: String, at: finding::Where, to: &str) -> Answer<()> {
    let found = finding::handed_over(&reference, &at)?;
    std::fs::copy(&found, to).map_err(|_| refused(&found, &reference))?;
    lately::used(&at.reached, &reference);
    Ok(())
}

#[tauri::command]
pub async fn copied(
    session: tauri::State<'_, Mutex<Session>>,
    reference: String,
    to: String,
) -> Answer<()> {
    finding::fetched(&session, reference, move |reference, at| {
        copied_out(reference, at, &to)
    })
    .await
}

// Only what this computer already holds counts: asking the cloud is what a player waits to be told to do.
#[tauri::command(async)]
pub fn kept_here(session: tauri::State<'_, Mutex<Session>>, reference: String) -> bool {
    let looking = finding::where_to(&session, &reference);
    finding::where_it_lies(&reference, &looking.data, looking.shared.as_deref())
        .is_some_and(|at| !holes::a_hole(&at))
}

#[tauri::command(async)]
pub fn weighs(session: tauri::State<'_, Mutex<Session>>, reference: String) -> Answer<u64> {
    let looking = finding::where_to(&session, &reference);
    finding::weight_of(
        &reference,
        &looking.data,
        looking.shared.as_deref(),
        looking.weight,
    )
    .ok_or_else(|| Refusal::about("cannotRead", reference))
}

fn looked_up(reference: String, at: finding::Where) -> Answer<std::path::PathBuf> {
    let found = finding::handed_over(&reference, &at)?;
    lately::used(&at.reached, &reference);
    Ok(found)
}

#[tauri::command]
pub async fn opened(
    app: tauri::AppHandle,
    session: tauri::State<'_, Mutex<Session>>,
    reference: String,
) -> Answer<()> {
    let at = finding::fetched(&session, reference.clone(), looked_up).await?;
    if !safe_to_open(&at) {
        return show(&at, &reference);
    }
    handed(&at).map_err(|_| Refusal::about("cannotOpen", reference))?;
    let _ = app;
    Ok(())
}

#[tauri::command]
pub async fn shown_in_folder(
    session: tauri::State<'_, Mutex<Session>>,
    reference: String,
) -> Answer<()> {
    let at = finding::fetched(&session, reference.clone(), looked_up).await?;
    show(&at, &reference)
}

fn handed(at: &std::path::Path) -> Result<(), Box<dyn std::error::Error>> {
    tauri_plugin_opener::open_path(at, None::<&str>)?;
    Ok(())
}

fn safe_to_open(at: &std::path::Path) -> bool {
    let name = at
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or_default()
        .trim_end_matches(['.', ' '])
        .to_lowercase();
    let ext = name.rsplit_once('.').map(|(_, e)| e).unwrap_or_default();
    matches!(
        ext,
        "pdf"
            | "txt"
            | "md"
            | "markdown"
            | "rtf"
            | "csv"
            | "tsv"
            | "json"
            | "xml"
            | "yaml"
            | "yml"
            | "toml"
            | "log"
            | "png"
            | "jpg"
            | "jpeg"
            | "gif"
            | "webp"
            | "avif"
            | "bmp"
            | "tiff"
            | "tif"
            | "heic"
            | "svg"
            | "ico"
            | "mp3"
            | "wav"
            | "flac"
            | "aac"
            | "ogg"
            | "opus"
            | "m4a"
            | "mp4"
            | "m4v"
            | "mov"
            | "webm"
            | "mkv"
            | "avi"
            | "doc"
            | "docx"
            | "xls"
            | "xlsx"
            | "ppt"
            | "pptx"
            | "odt"
            | "ods"
            | "odp"
            | "pages"
            | "numbers"
            | "key"
            | "epub"
            | "zip"
            | "gz"
            | "tar"
            | "bz2"
            | "xz"
            | "7z"
    )
}

#[cfg(test)]
#[path = "attaching_test.rs"]
mod tests;

#[tauri::command]
pub fn roomy() -> u64 {
    docs::BODY_ROOMY
}
