use std::path::Path;
use std::sync::{Mutex, PoisonError};

use tisty_plugin::health::{Failed, Fault, HEALTH, Marks, Ward};

use crate::plugin_bridge::Approved;
use crate::plugin_frame::Live;
use crate::{Session, held};

// What the window does next: keep the plugin, stop its frames, or open them again from the installer's copy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Told {
    Again,
    Stopped,
    Restored,
}

impl Told {
    fn said(self) -> &'static str {
        match self {
            Self::Again => "again",
            Self::Stopped => "stopped",
            Self::Restored => "restored",
        }
    }
}

#[derive(Default)]
pub struct Warding(Mutex<Ward>);

pub fn marks(cache: &Path) -> Marks {
    std::fs::read(cache.join(HEALTH))
        .map(|bytes| Marks::read(&bytes))
        .unwrap_or_default()
}

fn marked(cache: &Path, id: &str, fault: Fault) -> std::io::Result<()> {
    let mut all = marks(cache);
    all.stop(id, fault);
    kept(cache, &all)
}

fn kept(cache: &Path, all: &Marks) -> std::io::Result<()> {
    std::fs::create_dir_all(cache)?;
    let written = cache.join(format!(".{HEALTH}.incoming"));
    std::fs::write(&written, all.written())?;
    std::fs::rename(written, cache.join(HEALTH))
}

// Turned on again by the person: its mark goes, so the next list opens it. Nothing written when it had none.
// Settings calls it from the switch that turns a plugin on again.
#[cfg_attr(not(test), allow(dead_code))]
pub fn cleared(cache: &Path, id: &str) -> std::io::Result<bool> {
    let mut all = marks(cache);
    if !all.again(id) {
        return Ok(false);
    }
    kept(cache, &all).map(|()| true)
}

// Turned on again by the person: its count starts from no failures, and an official may come back from the installer once more.
// Settings calls it from the switch that turns a plugin on again.
#[cfg_attr(not(test), allow(dead_code))]
pub fn forgotten(warding: &Warding, id: &str) {
    warding
        .0
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .forget(id);
}

// A stopped plugin leaves the bridge and the frames at once, and stays out until the person turns it on again.
pub fn told(
    warding: &Warding,
    cache: &Path,
    approved: &Approved,
    live: Option<&Live>,
    id: &str,
    fault: Fault,
) -> Told {
    let failed = {
        let mut ward = warding.0.lock().unwrap_or_else(PoisonError::into_inner);
        let failed = ward.failed(id);
        // Turned on again later, it starts from no failures, like a plugin never stopped.
        if failed == Failed::Stopped {
            ward.forget(id);
        }
        failed
    };
    match failed {
        Failed::Again => Told::Again,
        Failed::BundledBack => Told::Restored,
        Failed::Stopped => {
            approved.close(id);
            if let Some(live) = live {
                live.close(id);
            }
            // Unwritten, it is still stopped for as long as Tisty runs: the bridge and the frames let it go above.
            let _ = marked(cache, id, fault);
            Told::Stopped
        }
    }
}

#[tauri::command]
pub fn plugin_failed(
    app: tauri::AppHandle,
    session: tauri::State<'_, Mutex<Session>>,
    approved: tauri::State<'_, Approved>,
    warding: tauri::State<'_, Warding>,
    id: String,
    fault: String,
) -> Result<&'static str, String> {
    use tauri::Manager;
    let fault = Fault::named(&fault).ok_or_else(|| "invalid".to_owned())?;
    if approved.record(&id).is_none() {
        return Err("denied".to_owned());
    }
    let cache = held(&session).paths.cache().to_path_buf();
    let live = app.try_state::<Live>();
    Ok(told(&warding, &cache, &approved, live.as_deref(), &id, fault).said())
}

// Only an event or a command answered in time says a plugin works; a ping answered says only that it is there.
#[tauri::command]
pub fn plugin_worked(warding: tauri::State<'_, Warding>, id: String) {
    warding
        .0
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .worked(&id);
}

#[cfg(test)]
#[path = "plugin_health_test.rs"]
mod tests;
