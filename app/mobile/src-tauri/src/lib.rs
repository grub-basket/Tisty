mod holding;
mod platform;
pub mod reaching;

use std::sync::Arc;

use holding::{Doc, Phone, Standing};
use tisty_session::round::Settled;

type Held<'a> = tauri::State<'a, Arc<Phone>>;

// Every command leaves the main thread: the Keystore plugin answers on it.
async fn away<T: Send + 'static>(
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
async fn phone_round(phone: Held<'_>) -> Result<Settled, String> {
    away(&phone, Phone::round).await
}

// Trusts whatever key the log names, so a release build never carries it.
#[cfg(debug_assertions)]
#[tauri::command]
async fn phone_trust(phone: Held<'_>) -> Result<usize, String> {
    away(&phone, Phone::trust_every_machine).await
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
        .manage(Arc::new(Phone::new()))
        .invoke_handler(tauri::generate_handler![
            phone_standing,
            phone_connect,
            phone_round,
            #[cfg(debug_assertions)]
            phone_trust,
            phone_tasks,
            phone_docs,
            phone_read,
        ])
        .run(tauri::generate_context!());
    if let Err(e) = built {
        log::error!("the phone's shell did not start: {e}");
    }
}
