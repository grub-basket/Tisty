use std::path::{Path, PathBuf};
use std::sync::Arc;

use tauri::Wry;
use tauri::plugin::TauriPlugin;
use tauri_plugin_barcode_scanner as _;
use tisty_carrier::{Hitch, Secrets};

const ONLY_ON_A_PHONE: &str = "the phone's shell runs only on a phone";
pub const NOT_OFFERED: &str = "notOffered";
pub const NO_SERVICES: &str = "noServices";

pub fn google_services() -> bool {
    false
}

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

pub fn sign_in() -> TauriPlugin<Wry> {
    tauri::plugin::Builder::new("signin").build()
}

pub fn browse(_: &str) -> Result<(), String> {
    Err(ONLY_ON_A_PHONE.to_string())
}

pub fn returned() -> Result<Option<String>, String> {
    Err(ONLY_ON_A_PHONE.to_string())
}

pub fn google() -> TauriPlugin<Wry> {
    tauri::plugin::Builder::new("google").build()
}

pub fn google_token(_: &str, _: Option<&str>, _: bool, _: Option<&str>) -> Result<String, Hitch> {
    Err(Hitch::Broke(ONLY_ON_A_PHONE.into()))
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
