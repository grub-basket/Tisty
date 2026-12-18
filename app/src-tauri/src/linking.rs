use percent_encoding::{NON_ALPHANUMERIC, utf8_percent_encode};

use crate::platform::{Current, Links};
use crate::{Answer, Refusal};
use tisty_core::api::documents::address;

const SCHEME: &str = "linkunbound";

// Besides the web, mail and phone, the window only ever sends someone to the store's own pages.
const OPENED: [&str; 5] = ["http", "https", "mailto", "tel", "ms-windows-store"];

pub fn on_the_web(url: &str) -> bool {
    matches!(url.split_once(':'), Some((scheme, rest))
        if !rest.is_empty()
            && (scheme.eq_ignore_ascii_case("http") || scheme.eq_ignore_ascii_case("https")))
}

pub fn openable(url: &str) -> bool {
    matches!(url.split_once(':'), Some((scheme, rest))
        if !rest.is_empty() && OPENED.iter().any(|one| scheme.eq_ignore_ascii_case(one)))
}

pub fn through(url: &str) -> String {
    format!(
        "{SCHEME}://open?url={}",
        utf8_percent_encode(url, NON_ALPHANUMERIC)
    )
}

// LinkUnbound refuses a link carrying control characters and says nothing, so the browser takes it.
pub fn as_opened(url: &str, a_handler: bool) -> String {
    match a_handler && on_the_web(url) && !url.chars().any(char::is_control) {
        true => through(url),
        false => url.to_string(),
    }
}

pub fn a_handler_is_there() -> bool {
    Current.handles(SCHEME)
}

#[tauri::command]
pub fn open_link(app: tauri::AppHandle, url: String) -> Answer<()> {
    let said = url.trim();
    if let Some(doc) = address::doc_asked(said) {
        crate::viewing::to_doc(&app, doc);
        return Ok(());
    }
    if !openable(said) {
        return Err(Refusal::about("cannotOpen", said.to_string()));
    }
    let asked = as_opened(said, a_handler_is_there());
    if asked != said && tauri_plugin_opener::open_url(&asked, None::<&str>).is_ok() {
        return Ok(());
    }
    tauri_plugin_opener::open_url(said, None::<&str>)
        .map_err(|_| Refusal::about("cannotOpen", said.to_string()))
}

#[cfg(test)]
#[path = "linking_test.rs"]
mod tests;
