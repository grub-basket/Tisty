use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock, PoisonError};

static TEMPS: AtomicU64 = AtomicU64::new(0);
static KEPT_IN: OnceLock<PathBuf> = OnceLock::new();
static LIVE: Mutex<BTreeSet<PathBuf>> = Mutex::new(BTreeSet::new());

/// Set once where the system's own temporary folder is not the app's to write, as on a phone.
pub fn temps_in(dir: impl Into<PathBuf>) -> bool {
    KEPT_IN.set(dir.into()).is_ok()
}

pub(crate) struct Temp(pub(crate) PathBuf);

impl Temp {
    pub(crate) fn new() -> Self {
        let n = TEMPS.fetch_add(1, Ordering::Relaxed);
        let at = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |since| since.as_nanos());
        let dir = KEPT_IN.get().cloned().unwrap_or_else(std::env::temp_dir);
        let path = dir.join(format!("tisty-temp-{}-{n}-{at:x}", std::process::id()));
        LIVE.lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(path.clone());
        Self(path)
    }

    pub(crate) fn create(&self) -> std::io::Result<std::fs::File> {
        tisty_platform::Permissions::made_private(&tisty_platform::Current, &self.0)
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
        LIVE.lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(&self.0);
    }
}

/// The most any temporary file of this process holds right now: a sealed download lands in one
/// before a byte of it reaches its own place, so that is where its progress shows.
pub fn largest_in_flight() -> u64 {
    held_now().into_iter().max().unwrap_or(0)
}

// Read outside the lock, so a temporary made or dropped meanwhile never waits on the disk.
pub(crate) fn held_now() -> Vec<u64> {
    let live: Vec<PathBuf> = LIVE
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .iter()
        .cloned()
        .collect();
    live.iter()
        .filter_map(|at| std::fs::metadata(at).ok())
        .map(|one| one.len())
        .collect()
}

#[cfg(test)]
#[path = "temp_test.rs"]
mod tests;
