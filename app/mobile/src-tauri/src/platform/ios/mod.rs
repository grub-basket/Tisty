use std::path::{Path, PathBuf};
use std::sync::Arc;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use tauri::Wry;
use tauri::plugin::{PluginHandle, TauriPlugin, mobile::PluginInvokeError};
use tisty_carrier::{Hitch, Seal, SealedTokens, Secrets};
use tisty_core::signing::KeySeal;
use zeroize::Zeroizing;

const LOST: &str = "lost";
const NOT_ON_IOS_YET: &str = "signing in through the browser is not on iOS yet";
pub const NOT_OFFERED: &str = "notOffered";
pub const NO_SERVICES: &str = "noServices";

pub struct Folders {
    pub files: PathBuf,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct Said {
    files: PathBuf,
    no_backup: PathBuf,
    cache: PathBuf,
}

#[derive(serde::Serialize)]
struct Shown<'a> {
    path: &'a Path,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Bytes {
    data: String,
}

pub fn plugin() -> TauriPlugin<Wry> {
    tisty_keystore::init()
}

pub fn scanner() -> TauriPlugin<Wry> {
    tauri_plugin_barcode_scanner::init()
}

// Drive and OneDrive come with the iOS sign-in phase: until then Google says it is not offered here.
pub fn google_services() -> bool {
    true
}

pub fn sign_in() -> TauriPlugin<Wry> {
    tauri::plugin::Builder::new("signin").build()
}

pub fn browse(_: &str) -> Result<(), String> {
    Err(NOT_ON_IOS_YET.to_string())
}

pub fn returned() -> Result<Option<String>, String> {
    Err(NOT_ON_IOS_YET.to_string())
}

pub fn google() -> TauriPlugin<Wry> {
    tauri::plugin::Builder::new("google").build()
}

pub fn google_token(_: &str, _: Option<&str>, _: bool, _: Option<&str>) -> Result<String, Hitch> {
    Err(Hitch::Missing(NOT_OFFERED.into()))
}

pub fn show(path: &Path) -> Result<(), String> {
    keychain()
        .map_err(|e| format!("{e:?}"))?
        .run_mobile_plugin::<()>("show", Shown { path })
        .map_err(|e| match e {
            PluginInvokeError::InvokeRejected(said) => said.code.unwrap_or_default(),
            other => other.to_string(),
        })
}

pub fn started() {
    static CONSOLE: Console = Console;
    if log::set_logger(&CONSOLE).is_ok() {
        log::set_max_level(log::LevelFilter::Info);
    }
}

struct Console;

impl log::Log for Console {
    fn enabled(&self, said: &log::Metadata) -> bool {
        said.level() <= log::Level::Info
    }

    fn log(&self, said: &log::Record) {
        if self.enabled(said.metadata()) {
            eprintln!("tisty {} {}", said.level(), said.args());
        }
    }

    fn flush(&self) {}
}

fn keychain() -> Result<&'static PluginHandle<Wry>, Hitch> {
    tisty_keystore::handle().ok_or_else(|| Hitch::Broke("the Keychain plugin is not loaded".into()))
}

/// Asked off the main thread only: the plugin answers on it, so a call from there would wait on itself.
pub fn folders() -> Result<Folders, String> {
    let handle = keychain().map_err(|e| format!("{e:?}"))?;
    let said: Said = handle
        .run_mobile_plugin("folders", ())
        .map_err(|e| e.to_string())?;
    tisty_platform::installed::keep_identity_in(said.no_backup);
    tisty_carrier::temps_in(said.cache);
    tisty_core::signing::seal_keys_with(Arc::new(Keychain(handle.clone())));
    Ok(Folders { files: said.files })
}

// The verifier reads the system's trust store through Security.framework, with nothing to start first.
pub fn reach_ready() -> Result<(), String> {
    Ok(())
}

pub fn secrets(home: &Path, scope: &str) -> Result<Arc<dyn Secrets>, Hitch> {
    let seal = Arc::new(Keychain(keychain()?.clone()));
    Ok(Arc::new(SealedTokens::under(home, scope, seal)))
}

struct Keychain(PluginHandle<Wry>);

impl Keychain {
    fn ran(&self, command: &str, bytes: &[u8]) -> Result<Vec<u8>, Hitch> {
        let given = Bytes {
            data: STANDARD.encode(bytes),
        };
        let got: Bytes = self.0.run_mobile_plugin(command, given).map_err(refused)?;
        STANDARD
            .decode(got.data)
            .map_err(|_| Hitch::Broke("the Keychain answered with what is not base64".into()))
    }
}

fn refused(e: PluginInvokeError) -> Hitch {
    match e {
        PluginInvokeError::InvokeRejected(said) if said.code.as_deref() == Some(LOST) => {
            Hitch::Lost
        }
        other => Hitch::Broke(other.to_string()),
    }
}

impl Seal for Keychain {
    fn sealed(&self, open: &[u8]) -> Result<Vec<u8>, Hitch> {
        self.ran("seal", open)
    }

    fn opened(&self, sealed: &[u8]) -> Result<Vec<u8>, Hitch> {
        self.ran("open", sealed)
    }
}

impl KeySeal for Keychain {
    fn sealed(&self, open: &[u8]) -> Option<Vec<u8>> {
        self.ran("seal", open)
            .inspect_err(|e| log::error!("the Keychain did not seal the signing key: {e:?}"))
            .ok()
    }

    fn opened(&self, sealed: &[u8]) -> Option<Zeroizing<Vec<u8>>> {
        self.ran("open", sealed)
            .inspect_err(|e| log::error!("the Keychain did not open the signing key: {e:?}"))
            .ok()
            .map(Zeroizing::new)
    }
}
