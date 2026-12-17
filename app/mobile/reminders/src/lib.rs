//! Android's alarms for the phone's reminders. Rust says which rings are wanted; the Kotlin side keeps
//! them on disk, so its receivers ring them with Tisty closed and book them again after a restart.
//! Off a phone the plugin loads but holds nothing, and every call says so.

use serde::{Deserialize, Serialize};
use tauri::plugin::{Builder, TauriPlugin};
use tauri::{Manager, Runtime};

#[cfg(target_os = "android")]
const PLUGIN_PACKAGE: &str = "dev.rgdevment.tisty.reminders";
#[cfg(target_os = "android")]
const PLUGIN_CLASS: &str = "RemindersPlugin";
#[cfg(not(target_os = "android"))]
const ONLY_ON_A_PHONE: &str = "reminders are booked only on a phone";

/// One ring as Android keeps it: `at` in milliseconds since the epoch, `key` its identity.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Alarm {
    pub key: String,
    pub at: i64,
    pub heading: String,
    pub title: String,
    pub task: String,
    pub heard: bool,
}

/// What the phone lets reminders do, for «Recordatorios: Permitidos» in Settings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Standing {
    /// `granted`, `denied`, or `prompt` while the person was never asked.
    pub notifications: String,
    /// Whether a notification shows at all: the permission, and the app's switch in Android's settings.
    pub shows: bool,
    /// Whether rings go at their minute; without it Android rings them within a window after.
    pub exact: bool,
    /// The phone's language, two letters, for the words a ring shows.
    pub language: String,
}

#[derive(Debug, Deserialize)]
struct Keys {
    keys: Vec<String>,
}

#[derive(Debug, Serialize)]
struct Gone<'a> {
    keys: &'a [String],
}

#[derive(Debug, Deserialize)]
struct Held {
    held: bool,
}

#[derive(Debug, Deserialize)]
struct Opened {
    task: Option<String>,
}

/// The Kotlin side, managed by the plugin on a phone. Call it off the main thread: Kotlin answers on it.
pub struct Alarms<R: Runtime> {
    #[cfg(target_os = "android")]
    handle: tauri::plugin::PluginHandle<R>,
    #[cfg(not(target_os = "android"))]
    nothing: std::marker::PhantomData<fn() -> R>,
}

impl<R: Runtime> Alarms<R> {
    #[cfg(target_os = "android")]
    fn ran<T: serde::de::DeserializeOwned>(
        &self,
        command: &str,
        given: impl Serialize,
    ) -> Result<T, String> {
        self.handle
            .run_mobile_plugin(command, given)
            .map_err(|e| e.to_string())
    }

    #[cfg(not(target_os = "android"))]
    fn ran<T: serde::de::DeserializeOwned>(
        &self,
        _command: &str,
        _given: impl Serialize,
    ) -> Result<T, String> {
        let _ = &self.nothing;
        Err(ONLY_ON_A_PHONE.to_string())
    }

    pub fn standing(&self) -> Result<Standing, String> {
        self.ran("standing", ())
    }

    /// Asks the person to let notifications show, on Android 13 and later; before, they show unasked.
    pub fn ask(&self) -> Result<Standing, String> {
        self.ran("ask", ())
    }

    /// Opens Android's «Alarms and reminders» page, where the person lets rings go at their minute.
    pub fn ask_exact(&self) -> Result<(), String> {
        self.ran("askExact", ())
    }

    pub fn pending(&self) -> Result<Vec<String>, String> {
        self.ran::<Keys>("pending", ()).map(|said| said.keys)
    }

    pub fn cancel(&self, keys: &[String]) -> Result<(), String> {
        self.ran("cancel", Gone { keys })
    }

    pub fn add(&self, alarm: &Alarm) -> Result<bool, String> {
        self.ran::<Held>("add", alarm).map(|said| said.held)
    }

    /// The task whose ring the person tapped, once: a cold start keeps it until the page asks.
    pub fn opened(&self) -> Result<Option<String>, String> {
        self.ran::<Opened>("opened", ()).map(|said| said.task)
    }
}

pub fn init<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("tisty-reminders")
        .setup(|app, api| {
            #[cfg(target_os = "android")]
            {
                let handle = api.register_android_plugin(PLUGIN_PACKAGE, PLUGIN_CLASS)?;
                app.manage(Alarms { handle });
            }
            #[cfg(not(target_os = "android"))]
            {
                let _ = (app, api);
                app.manage(Alarms::<R> {
                    nothing: std::marker::PhantomData,
                });
            }
            Ok(())
        })
        .build()
}
