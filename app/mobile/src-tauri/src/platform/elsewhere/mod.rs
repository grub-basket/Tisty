use std::path::{Path, PathBuf};
use std::sync::Arc;

use tauri::Wry;
use tauri::plugin::TauriPlugin;
use tauri_plugin_barcode_scanner as _;
use tisty_carrier::{Hitch, Secrets};

const ONLY_ON_A_PHONE: &str = "the phone's shell runs only on a phone";

pub struct Folders {
    pub files: PathBuf,
}

pub fn plugin() -> TauriPlugin<Wry> {
    tauri::plugin::Builder::new("keystore").build()
}

// The camera's plugin is built only for a phone; anywhere else the name is held by an empty one.
pub fn scanner() -> TauriPlugin<Wry> {
    tauri::plugin::Builder::new("barcode-scanner").build()
}

pub fn show(_: &Path) -> Result<(), String> {
    Err(ONLY_ON_A_PHONE.to_string())
}

pub fn started() {}

pub fn folders() -> Result<Folders, String> {
    Err(ONLY_ON_A_PHONE.to_string())
}

pub fn reach_ready() -> Result<(), String> {
    Err(ONLY_ON_A_PHONE.to_string())
}

pub fn secrets(_: &Path, _: &str) -> Result<Arc<dyn Secrets>, Hitch> {
    Err(Hitch::Broke(ONLY_ON_A_PHONE.into()))
}
