// Every write goes through `tisty_core::Pen`; tests keep the store's own calls.
#![cfg_attr(not(test), deny(clippy::disallowed_methods))]

mod consenting;
mod holding;
mod joining;
mod papers;
mod platform;
pub mod reaching;
mod reminders;
mod tending;

#[cfg(test)]
#[path = "store_test.rs"]
mod store_test;

use std::sync::Arc;

use tauri::Manager;

use holding::{Doc, Phone, Standing};
use joining::Scanned;
use tisty_session::round::Settled;

pub(crate) type Held<'a> = tauri::State<'a, Arc<Phone>>;

// Every command leaves the main thread: the Keystore plugin answers on it.
pub(crate) async fn away<T: Send + 'static>(
    phone: &Held<'_>,
    work: impl FnOnce(&Phone) -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    let phone = Arc::clone(phone);
    tauri::async_runtime::spawn_blocking(move || work(&phone))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn phone_standing(phone: Held<'_>) -> Result<Standing, String> {
    away(&phone, Phone::standing).await
}

#[tauri::command]
async fn phone_connect(
    phone: Held<'_>,
    address: String,
    user: String,
    password: String,
) -> Result<String, String> {
    away(&phone, move |phone| {
        phone.connect(&address, &user, &password)
    })
    .await
}

#[tauri::command]
async fn phone_scan(phone: Held<'_>, said: String) -> Result<Scanned, String> {
    away(&phone, move |phone| phone.scan(&said)).await
}

#[tauri::command]
async fn phone_join(phone: Held<'_>, password: String) -> Result<(), String> {
    away(&phone, move |phone| phone.join(&password)).await
}

#[tauri::command]
async fn phone_join_signed(phone: Held<'_>) -> Result<(), String> {
    away(&phone, Phone::join_signed).await
}

#[tauri::command]
async fn phone_joined(phone: Held<'_>) -> Result<bool, String> {
    away(&phone, Phone::joined).await
}

#[tauri::command]
async fn phone_join_cancel(phone: Held<'_>) -> Result<(), String> {
    away(&phone, |phone| {
        phone.stop_joining();
        Ok(())
    })
    .await
}

#[tauri::command]
async fn phone_round(app: tauri::AppHandle, phone: Held<'_>) -> Result<Settled, String> {
    away(&phone, move |phone| {
        let settled = phone.round();
        booked(&app, phone);
        settled
    })
    .await
}

fn booked(app: &tauri::AppHandle, phone: &Phone) {
    match reminders::book(app, phone) {
        Ok(held) => log::info!("reminders booked: {held}"),
        Err(e) => log::warn!("the reminders were not booked: {e}"),
    }
}

#[tauri::command]
async fn reminders_book(app: tauri::AppHandle, phone: Held<'_>) -> Result<usize, String> {
    away(&phone, move |phone| reminders::book(&app, phone)).await
}

#[tauri::command]
async fn reminders_standing(
    app: tauri::AppHandle,
    phone: Held<'_>,
) -> Result<tisty_reminders::Standing, String> {
    away(&phone, move |_| reminders::standing(&app)).await
}

#[tauri::command]
async fn reminders_ask(
    app: tauri::AppHandle,
    phone: Held<'_>,
) -> Result<tisty_reminders::Standing, String> {
    away(&phone, move |phone| {
        let standing = reminders::ask(&app)?;
        booked(&app, phone);
        Ok(standing)
    })
    .await
}

#[tauri::command]
async fn reminders_ask_exact(app: tauri::AppHandle, phone: Held<'_>) -> Result<(), String> {
    away(&phone, move |_| reminders::ask_exact(&app)).await
}

#[tauri::command]
async fn reminders_opened(
    app: tauri::AppHandle,
    phone: Held<'_>,
) -> Result<Option<String>, String> {
    away(&phone, move |_| reminders::opened(&app)).await
}

// Trusts whatever key the log names, so a release build never carries it.
#[cfg(debug_assertions)]
#[tauri::command]
async fn phone_trust(phone: Held<'_>) -> Result<usize, String> {
    away(&phone, Phone::trust_every_machine).await
}

// Phase 0's question: a store copies a file by linking it, and falls back to a plain copy when the link fails.
#[cfg(debug_assertions)]
#[tauri::command]
async fn phone_probe_link() -> Result<serde_json::Value, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let room = platform::folders()?.files.join("link-probe");
        let _ = std::fs::remove_dir_all(&room);
        std::fs::create_dir_all(&room).map_err(|e| e.to_string())?;
        let from = room.join("from");
        std::fs::write(&from, b"probe").map_err(|e| e.to_string())?;
        let linked = std::fs::hard_link(&from, room.join("linked"));
        let copied = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(room.join("copied"))
            .and_then(|mut file| std::io::Write::write_all(&mut file, b"probe"))
            .and_then(|()| std::fs::read(room.join("copied")));
        let nlink = std::fs::metadata(&from).map(|kept| {
            #[cfg(unix)]
            {
                std::os::unix::fs::MetadataExt::nlink(&kept)
            }
            #[cfg(not(unix))]
            {
                let _ = kept;
                0
            }
        });
        let _ = std::fs::remove_dir_all(&room);
        Ok(serde_json::json!({
            "linked": linked.as_ref().map(|()| true).map_err(ToString::to_string),
            "links_to_the_first": nlink.map_err(|e| e.to_string()),
            "copied": copied.map(|said| said == b"probe").map_err(|e| e.to_string()),
        }))
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn phone_tasks(phone: Held<'_>) -> Result<Vec<String>, String> {
    away(&phone, Phone::task_titles).await
}

#[tauri::command]
async fn phone_docs(phone: Held<'_>) -> Result<Vec<Doc>, String> {
    away(&phone, Phone::docs).await
}

#[tauri::command]
async fn phone_read(phone: Held<'_>, id: String) -> Result<String, String> {
    away(&phone, move |phone| phone.read(&id)).await
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    platform::started();
    let built = tauri::Builder::default()
        .plugin(platform::plugin())
        .plugin(platform::scanner())
        .plugin(platform::sign_in())
        .plugin(platform::google())
        .plugin(tisty_reminders::init())
        .manage(Arc::new(Phone::new()))
        .setup(|app| {
            reminders::managed(app.handle());
            let app = app.handle().clone();
            tauri::async_runtime::spawn_blocking(move || {
                let phone = app.state::<Arc<Phone>>();
                booked(&app, &phone);
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            phone_standing,
            phone_connect,
            phone_scan,
            phone_join,
            phone_join_signed,
            phone_joined,
            phone_join_cancel,
            phone_round,
            #[cfg(debug_assertions)]
            phone_trust,
            #[cfg(debug_assertions)]
            phone_probe_link,
            phone_tasks,
            phone_docs,
            phone_read,
            tending::phone_photo,
            tending::phone_task,
            tending::phone_complete,
            tending::phone_reopen,
            tending::phone_step,
            papers::phone_papers,
            papers::phone_doc,
            papers::phone_bring,
            papers::phone_picture,
            papers::phone_open,
            reminders_book,
            reminders_standing,
            reminders_ask,
            reminders_ask_exact,
            reminders_opened,
        ])
        .run(tauri::generate_context!());
    if let Err(e) = built {
        log::error!("the phone's shell did not start: {e}");
    }
}
