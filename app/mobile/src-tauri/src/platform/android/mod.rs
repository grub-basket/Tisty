use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use tauri::Wry;
use tauri::plugin::{PluginHandle, TauriPlugin, mobile::PluginInvokeError};
use tisty_carrier::{Hitch, Seal, SealedTokens, Secrets};
use tisty_core::signing::KeySeal;
use zeroize::Zeroizing;

const PLUGIN_PACKAGE: &str = "dev.rgdevment.tisty";
const PLUGIN_CLASS: &str = "KeystorePlugin";
const SIGN_IN_CLASS: &str = "SignInPlugin";
const GOOGLE_CLASS: &str = "GooglePlugin";
const LOST: &str = "lost";
// Google answered that it does not know this build's package and signature.
pub const NOT_OFFERED: &str = "notOffered";
// The phone has no Google Play services, which Google's way into Drive on Android needs.
pub const NO_SERVICES: &str = "noServices";

static KEYSTORE: OnceLock<PluginHandle<Wry>> = OnceLock::new();
static SIGN_IN: OnceLock<PluginHandle<Wry>> = OnceLock::new();
static GOOGLE: OnceLock<PluginHandle<Wry>> = OnceLock::new();
static VERIFIER: OnceLock<()> = OnceLock::new();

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
    tauri::plugin::Builder::new("keystore")
        .setup(|_, api| {
            let handle = api.register_android_plugin(PLUGIN_PACKAGE, PLUGIN_CLASS)?;
            let _ = KEYSTORE.set(handle);
            Ok(())
        })
        .build()
}

pub fn sign_in() -> TauriPlugin<Wry> {
    tauri::plugin::Builder::new("signin")
        .setup(|_, api| {
            let handle = api.register_android_plugin(PLUGIN_PACKAGE, SIGN_IN_CLASS)?;
            let _ = SIGN_IN.set(handle);
            Ok(())
        })
        .build()
}

#[derive(serde::Serialize)]
struct Page<'a> {
    url: &'a str,
}

#[derive(serde::Deserialize)]
struct Returned {
    url: String,
    #[serde(default)]
    closed: bool,
}

fn signing_in() -> Result<&'static PluginHandle<Wry>, String> {
    SIGN_IN
        .get()
        .ok_or_else(|| "the sign-in plugin is not loaded".to_string())
}

/// Opens the provider's page in a Custom Tab: the person's own browser, never the app's webview.
pub fn browse(url: &str) -> Result<(), String> {
    signing_in()?
        .run_mobile_plugin::<()>("browse", Page { url })
        .map_err(|e| e.to_string())
}

/// The last link the browser handed back to the app, taken so it is read once.
pub fn returned() -> Result<Option<String>, String> {
    let said: Returned = signing_in()?
        .run_mobile_plugin("returned", ())
        .map_err(|e| e.to_string())?;
    if said.closed {
        return Err(crate::consenting::CLOSED.to_string());
    }
    Ok(Some(said.url).filter(|url| !url.is_empty()))
}

pub fn google() -> TauriPlugin<Wry> {
    tauri::plugin::Builder::new("google")
        .setup(|_, api| {
            let handle = api.register_android_plugin(PLUGIN_PACKAGE, GOOGLE_CLASS)?;
            let _ = GOOGLE.set(handle);
            Ok(())
        })
        .build()
}

#[derive(serde::Serialize)]
struct Asked<'a> {
    scope: &'a str,
    account: Option<&'a str>,
    interactive: bool,
    stale: Option<&'a str>,
}

#[derive(serde::Deserialize)]
struct Available {
    available: bool,
}

/// Whether Google Play services is on this phone and ready; without it Drive is not reached.
pub fn google_services() -> bool {
    GOOGLE
        .get()
        .and_then(|handle| handle.run_mobile_plugin::<Available>("available", ()).ok())
        .is_some_and(|said| said.available)
}

#[derive(serde::Deserialize)]
struct Access {
    access: String,
}

/// A short access token from Play services; `interactive` lets Google ask the person, else a grant gone is `Lost`.
/// `stale` is the token handed out before, which Play services is told to drop so it never comes back.
pub fn google_token(
    scope: &str,
    account: Option<&str>,
    interactive: bool,
    stale: Option<&str>,
) -> Result<String, Hitch> {
    let handle = GOOGLE
        .get()
        .ok_or_else(|| Hitch::Broke("the Google plugin is not loaded".into()))?;
    let said: Access = handle
        .run_mobile_plugin(
            "token",
            Asked {
                scope,
                account,
                interactive,
                stale,
            },
        )
        .map_err(|e| match e {
            PluginInvokeError::InvokeRejected(said) => match said.code.as_deref() {
                Some(LOST) => Hitch::Lost,
                Some(NOT_OFFERED) => Hitch::Missing(NOT_OFFERED.into()),
                Some(NO_SERVICES) => Hitch::Missing(NO_SERVICES.into()),
                _ => Hitch::Troubled(said.message.unwrap_or_default()),
            },
            other => Hitch::Broke(other.to_string()),
        })?;
    Ok(said.access)
}

pub fn scanner() -> TauriPlugin<Wry> {
    tauri_plugin_barcode_scanner::init()
}

/// Hands the file to the app the person picks; Android asks which when more than one opens it.
pub fn show(path: &Path) -> Result<(), String> {
    keystore()
        .map_err(|e| format!("{e:?}"))?
        .run_mobile_plugin::<()>("show", Shown { path })
        .map_err(|e| match e {
            PluginInvokeError::InvokeRejected(said) => said.code.unwrap_or_default(),
            other => other.to_string(),
        })
}

pub fn started() {
    android_logger::init_once(
        android_logger::Config::default()
            .with_max_level(log::LevelFilter::Info)
            .with_tag("tisty"),
    );
}

fn keystore() -> Result<&'static PluginHandle<Wry>, Hitch> {
    KEYSTORE
        .get()
        .ok_or_else(|| Hitch::Broke("the Keystore plugin is not loaded".into()))
}

/// Asked off the main thread only: the plugin answers on it, so a call from there would wait on itself.
pub fn folders() -> Result<Folders, String> {
    let handle = keystore().map_err(|e| format!("{e:?}"))?;
    let said: Said = handle
        .run_mobile_plugin("folders", ())
        .map_err(|e| e.to_string())?;
    tisty_platform::installed::keep_identity_in(said.no_backup);
    tisty_carrier::temps_in(said.cache);
    tisty_core::signing::seal_keys_with(Arc::new(Keystore(handle.clone())));
    Ok(Folders { files: said.files })
}

// Without it the first https request panics: the verifier asks Android's trust store through the app's context.
pub fn reach_ready() -> Result<(), String> {
    if VERIFIER.get().is_some() {
        return Ok(());
    }
    let context = ndk_context::android_context();
    #[allow(unsafe_code)]
    // SAFETY: tao fills the context with the process's JavaVM and activity before any command runs.
    let vm = unsafe { jni::JavaVM::from_raw(context.vm().cast()) };
    vm.attach_current_thread(|env| -> Result<(), jni::errors::Error> {
        #[allow(unsafe_code)]
        // SAFETY: the activity is a global reference that outlives the process's every thread.
        let activity = unsafe { jni::objects::JObject::from_raw(env, context.context().cast()) };
        rustls_platform_verifier::android::init_with_env(env, activity)
    })
    .map_err(|e| e.to_string())?;
    let _ = VERIFIER.set(());
    Ok(())
}

pub fn secrets(home: &Path, scope: &str) -> Result<Arc<dyn Secrets>, Hitch> {
    let seal = Arc::new(Keystore(keystore()?.clone()));
    Ok(Arc::new(SealedTokens::under(home, scope, seal)))
}

struct Keystore(PluginHandle<Wry>);

impl Keystore {
    fn ran(&self, command: &str, bytes: &[u8]) -> Result<Vec<u8>, Hitch> {
        let given = Bytes {
            data: STANDARD.encode(bytes),
        };
        let got: Bytes = self.0.run_mobile_plugin(command, given).map_err(refused)?;
        STANDARD
            .decode(got.data)
            .map_err(|_| Hitch::Broke("the Keystore answered with what is not base64".into()))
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

impl Seal for Keystore {
    fn sealed(&self, open: &[u8]) -> Result<Vec<u8>, Hitch> {
        self.ran("seal", open)
    }

    fn opened(&self, sealed: &[u8]) -> Result<Vec<u8>, Hitch> {
        self.ran("open", sealed)
    }
}

impl KeySeal for Keystore {
    fn sealed(&self, open: &[u8]) -> Option<Vec<u8>> {
        self.ran("seal", open)
            .inspect_err(|e| log::error!("the Keystore did not seal the signing key: {e:?}"))
            .ok()
    }

    fn opened(&self, sealed: &[u8]) -> Option<Zeroizing<Vec<u8>>> {
        self.ran("open", sealed)
            .inspect_err(|e| log::error!("the Keystore did not open the signing key: {e:?}"))
            .ok()
            .map(Zeroizing::new)
    }
}
