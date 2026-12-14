use std::path::{Path, PathBuf};

use crate::{Answer, Refusal, caught};

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct KeptDraft {
    pub key: String,
    pub words: String,
    pub base: String,
    pub at: u64,
}

// Never behind the session's lock, which a stuck save holds; never in data, which travels to other computers.
pub struct Drafts(PathBuf);

impl Drafts {
    pub fn of(paths: &tisty_core::Paths) -> Self {
        Self(paths.drafts())
    }
}

fn named(key: &str) -> Answer<String> {
    let id = key.strip_prefix("task:").unwrap_or_default();
    match !id.is_empty() && id.len() <= 64 && id.bytes().all(|one| one.is_ascii_alphanumeric()) {
        true => Ok(format!("task-{id}.json")),
        false => Err(Refusal::of("notATaskId")),
    }
}

pub(crate) fn kept_in(at: &Path, draft: &KeptDraft) -> Answer<()> {
    let file = at.join(named(&draft.key)?);
    std::fs::create_dir_all(at).map_err(tisty_core::Error::from)?;
    let _ = tisty_core::paths::ours_alone(at);
    let bytes = serde_json::to_vec(draft).map_err(tisty_core::Error::from)?;
    Ok(tisty_core::store::write_atomic(&file, &bytes)?)
}

pub(crate) fn dropped_in(at: &Path, key: &str) -> Answer<()> {
    match std::fs::remove_file(at.join(named(key)?)) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
            Err(tisty_core::Error::from(e).into())
        }
        _ => Ok(()),
    }
}

pub(crate) fn all_in(at: &Path) -> Vec<KeptDraft> {
    let Ok(files) = std::fs::read_dir(at) else {
        return Vec::new();
    };
    files
        .flatten()
        .map(|one| one.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "json"))
        .filter_map(|path| std::fs::read(&path).ok())
        .filter_map(|bytes| serde_json::from_slice::<KeptDraft>(&bytes).ok())
        .filter(|draft| named(&draft.key).is_ok())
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
            },
        )
    })?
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
