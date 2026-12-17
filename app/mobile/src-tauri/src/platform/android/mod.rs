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
const LOST: &str = "lost";

static KEYSTORE: OnceLock<PluginHandle<Wry>> = OnceLock::new();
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
