use std::path::{Path, PathBuf};

use crate::{Answer, Refusal, caught};
use tisty_core::api::documents::docs;

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct KeptDraft {
    pub key: String,
    pub words: String,
    pub base: String,
    pub at: u64,
    /// The words of the saves that went out and were not yet told landed, oldest first: the app may have died after
    /// one of them reached the disk.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sent: Vec<String>,
}

/// One change typed into a document's draft, in the window's own units (UTF-16), so the window never counts bytes.
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct DraftEdit {
    pub at: u64,
    pub from: usize,
    pub to: usize,
    pub insert: String,
    /// The words as they stand here went out as the save with this mark.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sent: Option<u64>,
    /// The save with this mark reached the disk: its words are the base from here on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub landed: Option<u64>,
}

// Never behind the session's lock, which a stuck save holds; never in data, which travels to other computers.
pub struct Drafts(PathBuf);

impl Drafts {
    pub fn of(paths: &tisty_core::Paths) -> Self {
        Self(paths.drafts())
    }
}

// A task's key or a document's own file name: neither can name a file outside the folder.
fn named(key: &str) -> Answer<String> {
    if let Some(id) = key.strip_prefix("task:") {
        return match !id.is_empty()
            && id.len() <= 64
            && id.bytes().all(|one| one.is_ascii_alphanumeric())
        {
            true => Ok(format!("task-{id}.json")),
            false => Err(Refusal::of("notATaskId")),
        };
    }
    match docs::well_formed(key) {
        true => Ok(format!("doc-{key}.json")),
        false => Err(Refusal::of("noSuchDoc")),
    }
}

pub(crate) fn kept_in(at: &Path, draft: &KeptDraft) -> Answer<()> {
    let file = at.join(named(&draft.key)?);
    std::fs::create_dir_all(at).map_err(tisty_core::Error::from)?;
    let _ = tisty_core::paths::ours_alone(at);
    let mut bytes = serde_json::to_vec(draft).map_err(tisty_core::Error::from)?;
    bytes.push(b'\n');
    // A task's draft is written once, when its save failed, so it waits for the device; a document's comes at every key.
    let flushed = draft.key.starts_with("task:");
    Ok(swapped(&file, &bytes, flushed).map_err(tisty_core::Error::from)?)
}

const RENAME_TRIES: u32 = 5;
const RENAME_PAUSE: std::time::Duration = std::time::Duration::from_millis(20);

// A whole new file takes the old one's place, so a crash leaves one or the other. A process that dies leaves its
// writes with the system, so a document's draft is not waited on the device, which would hold the next keys back.
fn swapped(file: &Path, bytes: &[u8], flushed: bool) -> std::io::Result<()> {
    static TURN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let turn = TURN.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let tmp = file.with_extension(format!("{}.{turn}.tmp", std::process::id()));
    let wrote = poured(&tmp, bytes, flushed).and_then(|()| renamed(&tmp, file));
    if wrote.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    wrote
}

fn poured(tmp: &Path, bytes: &[u8], flushed: bool) -> std::io::Result<()> {
    use std::io::Write;
    let mut out = std::fs::File::create(tmp)?;
    let _ = tisty_core::paths::ours_alone(tmp);
    out.write_all(bytes)?;
    if flushed {
        out.sync_all()?;
    }
    Ok(())
}

// A scanner or an indexer may hold the old file for a moment on Windows.
fn renamed(tmp: &Path, file: &Path) -> std::io::Result<()> {
    let mut tries = 1;
    loop {
        match std::fs::rename(tmp, file) {
            Err(_) if tries < RENAME_TRIES => {
                tries += 1;
                std::thread::sleep(RENAME_PAUSE);
            }
            done => return done,
        }
    }
}

pub(crate) fn dropped_in(at: &Path, key: &str) -> Answer<()> {
    match std::fs::remove_file(at.join(named(key)?)) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
            Err(tisty_core::Error::from(e).into())
        }
        _ => Ok(()),
    }
}

// A write the process died in leaves its temporary file; one of this process may still be on its way.
fn left_behind(path: &Path) -> bool {
    let ours = format!(".{}.", std::process::id());
    path.extension().is_some_and(|ext| ext == "tmp")
        && path
            .file_name()
            .and_then(|one| one.to_str())
            .is_some_and(|name| !name.contains(&ours))
}

// Each key adds a line to the draft its first change wrote whole, so a key costs its own words and not the document.
// A draft that is not there takes no line: the window writes it whole again.
pub(crate) fn edited_in(at: &Path, key: &str, edits: &[DraftEdit]) -> Answer<()> {
    use std::io::Write;
    let file = at.join(named(key)?);
    let mut lines = Vec::new();
    for one in edits {
        serde_json::to_writer(&mut lines, one).map_err(tisty_core::Error::from)?;
        lines.push(b'\n');
    }
    let mut out = std::fs::OpenOptions::new()
        .append(true)
        .open(&file)
        .map_err(tisty_core::Error::from)?;
    Ok(out.write_all(&lines).map_err(tisty_core::Error::from)?)
}

// The draft as written whole, then every change after it; a line the process died in the middle of ends the reading.
fn read_back(bytes: &[u8]) -> Option<KeptDraft> {
    let mut lines = bytes.split(|one| *one == b'\n');
    let mut draft: KeptDraft = serde_json::from_slice(lines.next()?).ok()?;
    let mut words: Vec<u16> = draft.words.encode_utf16().collect();
    let mut edited = false;
    let mut marks: Vec<(u64, String)> = Vec::new();
    for line in lines.filter(|line| !line.is_empty()) {
        let Ok(one) = serde_json::from_slice::<DraftEdit>(line) else {
            break;
        };
        if one.from > one.to || one.to > words.len() {
            break;
        }
        words.splice(one.from..one.to, one.insert.encode_utf16());
        draft.at = one.at;
        edited = true;
        if let Some(mark) = one.sent {
            marks.push((mark, String::from_utf16_lossy(&words)));
        }
        if let Some(mark) = one.landed
            && let Some(at) = marks.iter().position(|(one, _)| *one == mark)
        {
            draft.base = marks[at].1.clone();
            marks.drain(..=at);
        }
    }
    draft.sent = marks.into_iter().map(|(_, words)| words).collect();
    if edited {
        draft.words = String::from_utf16_lossy(&words);
    }
    Some(draft)
}

// A document's draft whose words all reached the disk holds nothing left to bring back, so it goes as it is read.
fn settled(at: &Path, file: &str, draft: &KeptDraft) -> bool {
    let done = !draft.key.starts_with("task:") && draft.words == draft.base;
    if done {
        let _ = std::fs::remove_file(at.join(file));
    }
    done
}

pub(crate) fn all_in(at: &Path) -> Vec<KeptDraft> {
    let Ok(files) = std::fs::read_dir(at) else {
        return Vec::new();
    };
    files
        .flatten()
        .map(|one| one.path())
        .filter(|path| {
            if left_behind(path) {
                let _ = std::fs::remove_file(path);
            }
            true
        })
        .filter(|path| path.extension().is_some_and(|ext| ext == "json"))
        .filter_map(|path| {
            Some((
                path.file_name()?.to_str()?.to_owned(),
                std::fs::read(&path).ok()?,
            ))
        })
        .filter_map(|(file, bytes)| Some((file, read_back(&bytes)?)))
        // A draft is only ever the one its own key names, so no file can speak for another.
        .filter(|(file, draft)| named(&draft.key).is_ok_and(|own| own == *file))
        .filter(|(file, draft)| !settled(at, file, draft))
        .map(|(_, draft)| draft)
        .collect()
}

#[tauri::command(async)]
pub fn draft_keep(
    drafts: tauri::State<'_, Drafts>,
    key: String,
    words: String,
    base: String,
    at: u64,
) -> Answer<()> {
    caught("draft_keep", || {
        kept_in(
            &drafts.0,
            &KeptDraft {
                key,
                words,
                base,
                at,
                sent: Vec::new(),
            },
        )
    })?
}

#[tauri::command(async)]
pub fn draft_edits(
    drafts: tauri::State<'_, Drafts>,
    key: String,
    edits: Vec<DraftEdit>,
) -> Answer<()> {
    caught("draft_edits", || edited_in(&drafts.0, &key, &edits))?
}

#[tauri::command(async)]
pub fn draft_drop(drafts: tauri::State<'_, Drafts>, key: String) -> Answer<()> {
    caught("draft_drop", || dropped_in(&drafts.0, &key))?
}

#[tauri::command(async)]
pub fn drafts_kept(drafts: tauri::State<'_, Drafts>) -> Answer<Vec<KeptDraft>> {
    caught("drafts_kept", || all_in(&drafts.0))
}

#[cfg(test)]
#[path = "drafting_test.rs"]
mod tests;
