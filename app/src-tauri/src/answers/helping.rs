use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use tisty_core::witness::{self, Fact, channel};

use crate::{Answer, Refusal, Session, elsewhere, held};
use tisty_core::api::documents::attach;

const PATIENCE: std::time::Duration = std::time::Duration::from_secs(20);
/// The largest picture in the help weighs under 4 MB.
const PICTURE_AT_MOST: u64 = 16 * 1024 * 1024;

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    slug: String,
    title: &'static str,
    section: &'static str,
    order: usize,
}

#[derive(Debug, Default, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Pictures {
    weighs: u64,
    missing: u64,
    kept: BTreeMap<String, String>,
}

#[tauri::command]
pub fn help_pages(lang: String) -> Vec<Entry> {
    tisty_help::pages(&lang)
        .iter()
        .map(|one| Entry {
            slug: one.slug(),
            title: one.title(),
            section: one.section,
            order: one.order,
        })
        .collect()
}

#[tauri::command]
pub fn help_page(lang: String, slug: String) -> Option<String> {
    tisty_help::found(&lang, &slug).map(|one| one.readable(&lang))
}

pub fn folder(cache: &Path) -> PathBuf {
    cache.join("help-pictures")
}

fn kept_at(folder: &Path, url: &str) -> PathBuf {
    let kind = url
        .rsplit_once('.')
        .map(|(_, kind)| kind.to_ascii_lowercase())
        .filter(|kind| kind.len() <= 4 && kind.chars().all(|one| one.is_ascii_alphanumeric()))
        .unwrap_or_else(|| "png".to_string());
    let named = attach::printed(url.as_bytes());
    folder.join(format!("{}.{kind}", &named[..16]))
}

fn standing(folder: &Path, lang: &str) -> Pictures {
    let mut said = Pictures::default();
    for url in tisty_help::pictures(lang) {
        let bytes = tisty_help::weight(&url).unwrap_or_default();
        said.weighs += bytes;
        let at = kept_at(folder, &url);
        if at.is_file() {
            said.kept.insert(url, at.display().to_string());
        } else {
            said.missing += bytes;
        }
    }
    said
}

fn brought(client: &reqwest::blocking::Client, url: &str, to: &Path) -> Result<(), String> {
    let bytes = crate::bringing::brought(client, url, PICTURE_AT_MOST)?;
    if !crate::bringing::is_picture(&bytes) {
        return Err("not a picture".to_string());
    }
    tisty_core::store::write_atomic(to, &bytes).map_err(|why| why.to_string())
}

fn bring_all(folder: &Path, lang: &str) -> (Pictures, usize) {
    let _ = std::fs::create_dir_all(folder);
    let wanted = tisty_help::pictures(lang);
    let Some(client) = crate::bringing::client(PATIENCE) else {
        return (standing(folder, lang), wanted.len());
    };
    let mut failed = 0;
    for url in wanted {
        let at = kept_at(folder, &url);
        if !at.is_file() && brought(&client, &url, &at).is_err() {
            failed += 1;
        }
    }
    (standing(folder, lang), failed)
}

fn folder_of(session: &Mutex<Session>) -> PathBuf {
    folder(held(session).paths.cache())
}

#[tauri::command(async)]
pub fn help_pictures(session: tauri::State<'_, Mutex<Session>>, lang: String) -> Pictures {
    standing(&folder_of(&session), &lang)
}

#[tauri::command]
pub async fn help_pictures_fetch(
    session: tauri::State<'_, Mutex<Session>>,
    lang: String,
) -> Answer<Pictures> {
    let at = folder_of(&session);
    let (said, failed) = elsewhere(move || bring_all(&at, &lang)).await?;
    witness::note(
        channel::WINDOW,
        "the help's pictures were brought on asking",
        &[("failed", Fact::Count(failed))],
    );
    if failed > 0 && said.kept.is_empty() {
        return Err(Refusal::of("helpPicturesAway"));
    }
    Ok(said)
}

#[cfg(test)]
#[path = "helping_test.rs"]
mod tests;
