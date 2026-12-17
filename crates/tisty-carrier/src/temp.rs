use std::path::PathBuf;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};

static TEMPS: AtomicU64 = AtomicU64::new(0);
static KEPT_IN: OnceLock<PathBuf> = OnceLock::new();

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
        Self(dir.join(format!("tisty-temp-{}-{n}-{at:x}", std::process::id())))
    }

    pub(crate) fn create(&self) -> std::io::Result<std::fs::File> {
        tisty_platform::Permissions::made_private(&tisty_platform::Current, &self.0)
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}
