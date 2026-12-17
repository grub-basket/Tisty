//! The iPhone's Keychain, as the phone's shell asks it: Swift seals and opens bytes under a key that
//! never leaves this iPhone, names the app's folders and shows an attachment. Off an iPhone the
//! plugin loads but holds nothing, and the shell never asks it.

use std::sync::OnceLock;

use tauri::Wry;
use tauri::plugin::{Builder, PluginHandle, TauriPlugin};

static HANDLE: OnceLock<PluginHandle<Wry>> = OnceLock::new();

#[cfg(target_os = "ios")]
tauri::ios_plugin_binding!(init_plugin_tisty_keystore);

pub fn init() -> TauriPlugin<Wry> {
    Builder::new("tisty-keystore")
        .setup(|_, api| {
            #[cfg(target_os = "ios")]
            {
                let handle = api.register_ios_plugin(init_plugin_tisty_keystore)?;
                let _ = HANDLE.set(handle);
            }
            #[cfg(not(target_os = "ios"))]
            let _ = api;
            Ok(())
        })
        .build()
}

/// The Swift side once the plugin is loaded. Call it off the main thread: Swift answers on it.
pub fn handle() -> Option<&'static PluginHandle<Wry>> {
    HANDLE.get()
}
