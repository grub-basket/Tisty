use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::barred::denied;
use super::origin::{of, root_of};
use super::remote::normalized;
use crate::paths::as_written;

const FILE: &str = "repos.json";
const LOCK: &str = "repos.json.lock";
const LOCK_WAIT: std::time::Duration = std::time::Duration::from_secs(2);
const VERSION: u32 = 1;
const FOLDERS_AT_MOST: usize = 8;
const REPOS_AT_MOST: usize = 400;

#[derive(Debug, Default, Serialize, Deserialize)]
struct Index {
    version: u32,
    #[serde(default)]
    repos: Vec<Known>,
}

#[derive(Debug, Serialize, Deserialize)]
struct Known {
    repo: String,
    #[serde(default)]
    folders: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Chosen {
    Kept(PathBuf),
    Other(Option<String>),
    NoRepo,
    Denied,
}

pub fn is_repo(said: &str) -> bool {
    !said.contains([':', '@'])
        && normalized(&format!("https://{said}"), &[]).as_deref() == Some(said)
}

pub fn folders(cache: &Path, repo: &str) -> Vec<PathBuf> {
    read(cache)
        .unwrap_or_default()
        .repos
        .into_iter()
        .find(|one| one.repo == repo)
        .map(|one| one.folders.into_iter().map(PathBuf::from).collect())
        .unwrap_or_default()
}

/// A folder kept for `repo` whose origin still says so: a moved or re-cloned one is passed over.
pub fn found(cache: &Path, repo: &str) -> Option<PathBuf> {
    if !is_repo(repo) {
        return None;
    }
    folders(cache, repo)
        .into_iter()
        .find(|at| at.is_dir() && of(at).as_deref() == Some(repo))
}

/// A folder kept for `repo` that macOS keeps from Tisty, so it reads as gone though it is there.
pub fn denied_in(cache: &Path, repo: &str) -> Option<PathBuf> {
    if !is_repo(repo) {
        return None;
    }
    folders(cache, repo).into_iter().find(|at| denied(at))
}

pub fn choose(cache: &Path, repo: &str, folder: &Path) -> crate::Result<Chosen> {
    let Some(root) = root_of(folder) else {
        return Ok(match denied(folder) {
            true => Chosen::Denied,
            false => Chosen::NoRepo,
        });
    };
    match of(&root) {
        Some(origin) if origin == repo && is_repo(repo) => {
            remember(cache, repo, &root)?;
            Ok(Chosen::Kept(root))
        }
        origin => Ok(Chosen::Other(origin)),
    }
}

/// The checkout `root` hangs from, kept for `repo` only when its origin says so: a worktree comes and goes.
pub fn learned(cache: &Path, repo: &str, root: &Path) -> Option<PathBuf> {
    if !is_repo(repo) || of(root).as_deref() != Some(repo) {
        return None;
    }
    let checkout = super::standing::checkout_of(root);
    // A cache that cannot be written still leaves the folder to read this once.
    if found(cache, repo).map(|at| as_written(&at)) != Some(as_written(&checkout)) {
        let _ = remember(cache, repo, &checkout);
    }
    Some(checkout)
}

pub fn remember(cache: &Path, repo: &str, folder: &Path) -> crate::Result<()> {
    if !is_repo(repo) {
        return Ok(());
    }
    std::fs::create_dir_all(cache)?;
    let lock = std::fs::OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(false)
        .open(cache.join(LOCK))?;
    if !held(&lock) {
        return Ok(());
    }
    let Some(mut index) = read(cache) else {
        return Ok(());
    };
    let here = as_written(folder);
    let mut known = match index.repos.iter().position(|one| one.repo == repo) {
        Some(at) => index.repos.remove(at),
        None => Known {
            repo: repo.to_string(),
            folders: Vec::new(),
        },
    };
    known
        .folders
        .retain(|kept| as_written(Path::new(kept)) != here);
    known.folders.insert(0, folder.display().to_string());
    known.folders.truncate(FOLDERS_AT_MOST);
    index.repos.insert(0, known);
    index.repos.truncate(REPOS_AT_MOST);
    index.version = VERSION;
    let said = serde_json::to_vec_pretty(&index)?;
    crate::store::write_atomic(&cache.join(FILE), &said)
}

#[derive(Deserialize)]
struct Versioned {
    version: u32,
}

// A newer Tisty's index is left alone, never written over by this one.
// The hook remembers too, and a turn never waits long on another process's write.
fn held(lock: &std::fs::File) -> bool {
    let since = std::time::Instant::now();
    loop {
        match lock.try_lock() {
            Ok(()) => return true,
            Err(std::fs::TryLockError::WouldBlock) if since.elapsed() < LOCK_WAIT => {
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
            Err(_) => return false,
        }
    }
}

fn read(cache: &Path) -> Option<Index> {
    let Ok(said) = std::fs::read(cache.join(FILE)) else {
        return Some(Index::default());
    };
    match serde_json::from_slice::<Versioned>(&said) {
        Ok(versioned) if versioned.version > VERSION => None,
        _ => Some(
            serde_json::from_slice::<Index>(&said)
                .ok()
                .filter(|index| index.version == VERSION)
                .unwrap_or_default(),
        ),
    }
}

#[cfg(test)]
#[path = "repos_test.rs"]
mod tests;
