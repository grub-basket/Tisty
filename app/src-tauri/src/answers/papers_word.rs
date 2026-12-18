use std::sync::Mutex;

use tisty_core::witness::channel;

use super::papers::keep_file;
use crate::{Answer, Session, blamed, held};
use tisty_core::api::documents::arriving;
use tisty_core::api::documents::attach;
use tisty_core::api::documents::leaving_word;

// The pictures come from the store and its sync folder alike, read whole since Word carries them inside.
#[tauri::command(async)]
pub fn doc_word(
    session: tauri::State<'_, Mutex<Session>>,
    bodies: Vec<String>,
    at: String,
    dateline: Option<leaving_word::Dateline>,
    drawings: Option<Vec<Drawing>>,
) -> Answer<()> {
    let drawn: std::collections::HashMap<String, Vec<u8>> = drawings
        .unwrap_or_default()
        .into_iter()
        .filter_map(|one| {
            let png = base64::Engine::decode(&base64::engine::general_purpose::STANDARD, one.png);
            Some((leaving_word::drawn_key(&one.source), png.ok()?))
        })
        .collect();
    let (data, beside) = {
        let session = held(&session);
        (session.paths.data().to_path_buf(), session.dest())
    };
    let mut picture = |src: &str| {
        let found = attach::found(src, &data, beside.as_deref()).ok()?;
        let file = std::fs::File::open(found).ok()?;
        let mut bytes = Vec::new();
        std::io::Read::read_to_end(
            &mut std::io::Read::take(file, arriving::WORD_AT_MOST),
            &mut bytes,
        )
        .ok()?;
        Some(bytes)
    };
    let made = leaving_word::to_word_drawn(&bodies, dateline.as_ref(), &mut picture, &|key| {
        drawn.get(key).cloned()
    })
    .map_err(|e| {
        blamed(
            channel::WINDOW,
            "a Word file could not be made",
            tisty_core::Error::Io(e),
        )
    })?;
    keep_file(at, made)
}

/// A diagram as the window drew it for Word: its source and its PNG, in base64.
#[derive(serde::Deserialize)]
pub struct Drawing {
    source: String,
    png: String,
}
