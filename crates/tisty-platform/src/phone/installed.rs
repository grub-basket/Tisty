use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock, PoisonError};

const FILE: &str = "inst";
const BYTES: usize = 16;

static KEPT_IN: OnceLock<PathBuf> = OnceLock::new();
static KNOWN: Mutex<Option<String>> = Mutex::new(None);
static TURN: AtomicU64 = AtomicU64::new(0);

pub fn keep_identity_in(no_backup: impl Into<PathBuf>) -> bool {
    KEPT_IN.set(no_backup.into()).is_ok()
}

pub(crate) fn kept() -> Option<String> {
    let mut known = KNOWN.lock().unwrap_or_else(PoisonError::into_inner);
    if known.is_none() {
        *known = drawn_in(KEPT_IN.get()?);
    }
    known.clone()
}

/// `None` when the id could not be written: one drawn again on every start would read as another machine each time.
pub(crate) fn drawn_in(dir: &Path) -> Option<String> {
    let at = dir.join(FILE);
    if let Some(id) = read(&at) {
        return Some(id);
    }
    written(dir, &at, &drawn()?).ok()?;
    read(&at)
}

fn read(at: &Path) -> Option<String> {
    let said = fs::read_to_string(at).ok()?;
    let said = said.trim();
    whole(said).then(|| said.to_string())
}

fn whole(said: &str) -> bool {
    said.len() == BYTES * 2
        && said
            .bytes()
            .all(|one| matches!(one, b'0'..=b'9' | b'a'..=b'f'))
}

fn drawn() -> Option<String> {
    let mut bytes = [0u8; BYTES];
    getrandom::fill(&mut bytes).ok()?;
    Some(bytes.iter().map(|one| format!("{one:02x}")).collect())
}

fn written(dir: &Path, at: &Path, id: &str) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    let turn = TURN.fetch_add(1, Ordering::Relaxed);
    let aside = dir.join(format!("{FILE}.{}.{turn}.new", std::process::id()));
    let done = synced(&aside, id).and_then(|()| published(&aside, at));
    let _ = fs::remove_file(&aside);
    done
}

// The first id kept wins, so two starts drawing at once end on one; only a file holding none is written over.
fn published(aside: &Path, at: &Path) -> io::Result<()> {
    match fs::hard_link(aside, at) {
        Ok(()) => Ok(()),
        Err(_) if read(at).is_some() => Ok(()),
        Err(_) => fs::rename(aside, at),
    }
}

fn synced(at: &Path, id: &str) -> io::Result<()> {
    let mut file = fs::File::create(at)?;
    file.write_all(id.as_bytes())?;
    file.sync_all()
}

#[cfg(test)]
#[path = "installed_test.rs"]
mod tests;
