use std::path::Path;
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::policy::{self, Refused};

pub const LIMITS_URL: &str = from_folio!("limits/limits.json");
pub const SIGNATURE_URL: &str = from_folio!("limits/limits.json.minisig");

pub(crate) const KEY: &str = "RWTBkOCJN2ITUeWMK6V3gXmiJGo2hT6mX+hgcjpQ9F6QBO9sWnO84Mak";
const SPARE: &str = include_str!("../folio-spare.pub").trim_ascii();
pub(crate) const KEYS: [&str; 2] = [KEY, SPARE];
const SIGNED_AS: &str = "limits.json";
pub(crate) const KEPT: &str = "folio-limits.json";
const SIGNED_KEPT: &str = "folio-limits.signed.json";
const SIGNATURE_KEPT: &str = "folio-limits.signed.json.minisig";
const ASKED: &str = "folio-limits-asked";
const ASKED_EVERY: Duration = Duration::from_secs(60 * 60);
const PRESSED: &str = "folio-limits-pressed";
const SIGNED_ASKED: &str = "folio-limits-signed-asked";
// GitHub keeps them five minutes anyway, so a press within a minute of the last learns nothing newer.
const PRESSED_EVERY: Duration = Duration::from_secs(60);
const NOTE_AT_MOST: usize = 400;
const NOTE_LINES_AT_MOST: usize = 6;
const FLOOR: &[u8] = include_bytes!("folio_signed/limits.json");
const FLOOR_SIGNATURE: &str = include_str!("folio_signed/limits.json.minisig");

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct FolioLimits {
    pub serial: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ttl_days: Option<Vec<u64>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shares_at_most: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub languages_at_most: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key_bytes_at_most: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub envelope_bytes_at_most: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first_bytes_at_most: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rest_bytes_at_most: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pictures_at_most: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub picture_bytes_at_most: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pictures_bytes_at_most: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub files_at_most: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub files_bytes_at_most: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uploads_of_a_root_an_hour: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub new_shares_a_day: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub upload_waits_minutes: Option<Vec<u64>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uploads_halted_until: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub oldest_contract_taken: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub oldest_contract_served: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub terms: Option<FolioTerms>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sharing_open: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sharing_closed_note: Option<FolioNote>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub maker: Option<FolioMaker>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct FolioMaker {
    pub root: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub domain: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct FolioNote {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub es: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub en: Option<String>,
}

impl FolioNote {
    fn fit(self) -> Self {
        Self {
            es: fit_note(self.es),
            en: fit_note(self.en),
        }
    }
}

// These can make a line read differently from what it says, or hide part of it.
fn hides_text(one: char) -> bool {
    one.is_control() && one != '\n'
        || matches!(
            one,
            '\u{061c}' | '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{2069}' | '\u{feff}'
        )
}

fn fit_note(said: Option<String>) -> Option<String> {
    let said = said?.replace("\r\n", "\n");
    let said = said.trim();
    let fits = !said.is_empty()
        && said.chars().count() <= NOTE_AT_MOST
        && said.lines().count() <= NOTE_LINES_AT_MOST
        && !said.chars().any(hides_text);
    fits.then(|| said.to_owned())
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FolioTerms {
    pub version: String,
    pub es: String,
    pub en: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "state", rename_all = "camelCase")]
pub enum SharingNow {
    Open,
    Closed { note: Option<FolioNote> },
    Unreached,
}

impl SharingNow {
    pub fn opened_to(self, maker: bool) -> Self {
        match self {
            Self::Closed { .. } if maker => Self::Open,
            now => now,
        }
    }
}

fn read_under(said: &[u8], signature: &str, keys: &[&str]) -> Result<FolioLimits, Refused> {
    policy::believed(said, signature, || {
        policy::signed_as(said, signature, keys, SIGNED_AS)
    })
}

pub fn kept(home: &Path) -> Option<FolioLimits> {
    policy::kept_at(&home.join(KEPT))
}

pub fn floor() -> FolioLimits {
    read_under(FLOOR, FLOOR_SIGNATURE, &KEYS).unwrap_or_default()
}

// Until Folio's own arrive, the signed ones this Tisty was built with rule every upload.
pub fn in_force(home: &Path) -> FolioLimits {
    let floor = floor();
    kept(home)
        .filter(|one| one.serial >= floor.serial)
        .unwrap_or(floor)
}

pub fn accepted(home: &Path, said: &[u8], signature: &str) -> Result<FolioLimits, Refused> {
    let limits = read_under(said, signature, &KEYS)?;
    let held = kept(home).map_or(0, |one| one.serial).max(floor().serial);
    if limits.serial < held {
        return Err(Refused::Behind {
            kept: held,
            said: limits.serial,
        });
    }
    // A disk that will not keep them leaves the floor in force, and Folio still holds to its own.
    if let Ok(bytes) = serde_json::to_vec(&limits) {
        let _ = std::fs::create_dir_all(home);
        let _ = tisty_core::store::write_atomic(&home.join(KEPT), &bytes);
        let _ = tisty_core::store::write_atomic(&home.join(SIGNED_KEPT), said);
        let _ = tisty_core::store::write_atomic(&home.join(SIGNATURE_KEPT), signature.as_bytes());
    }
    Ok(limits)
}

// Who the maker is grants more than a warning, so it is read again under Folio's signature every time.
pub fn maker(home: &Path) -> Option<FolioMaker> {
    let said = std::fs::read(home.join(SIGNED_KEPT)).ok()?;
    let signature = std::fs::read_to_string(home.join(SIGNATURE_KEPT)).ok()?;
    read_under(&said, &signature, &KEYS).ok()?.maker
}

pub fn maker_root(home: &Path) -> Option<String> {
    maker(home).map(|one| one.root)
}

pub fn uploads_halted(limits: Option<&FolioLimits>, now: u64) -> bool {
    policy::pause_holds(limits.and_then(|one| one.uploads_halted_until), now)
}

pub fn heed(
    home: &Path,
    bring: impl Fn(&str) -> Option<Vec<u8>>,
) -> Option<Result<FolioLimits, Refused>> {
    if !policy::ask_now(&home.join(ASKED), ASKED_EVERY) {
        return None;
    }
    heed_now(home, bring)
}

pub fn heed_on_press(
    home: &Path,
    bring: impl Fn(&str) -> Option<Vec<u8>>,
) -> Option<Result<FolioLimits, Refused>> {
    let pressed = home.join(PRESSED);
    if !policy::ask_now(&pressed, PRESSED_EVERY) {
        return None;
    }
    let heard = heed_now(home, bring);
    if !matches!(heard, Some(Ok(_))) {
        // A press that brought nothing it could take must not hold the next one back.
        let _ = std::fs::remove_file(&pressed);
    }
    heard
}

pub fn heed_now(
    home: &Path,
    bring: impl Fn(&str) -> Option<Vec<u8>>,
) -> Option<Result<FolioLimits, Refused>> {
    // The two files are asked for apart, so a publish between them looks like a bad signature.
    match brought_and_accepted(home, &bring)? {
        Err(Refused::Unsigned) => brought_and_accepted(home, &bring),
        told => Some(told),
    }
}

pub fn sharing_now(home: &Path, bring: impl Fn(&str) -> Option<Vec<u8>>) -> SharingNow {
    let due = policy::ask_now(&home.join(ASKED), ASKED_EVERY);
    // Who the maker is lives only in the signed copy, which a Tisty from before it never kept.
    let unsigned = !due
        && !home.join(SIGNED_KEPT).is_file()
        && policy::ask_now(&home.join(SIGNED_ASKED), PRESSED_EVERY);
    match limits_for_sharing(home, due, unsigned, &bring) {
        Some(limits) if limits.sharing_open == Some(true) => SharingNow::Open,
        Some(limits) => SharingNow::Closed {
            note: limits.sharing_closed_note.map(FolioNote::fit),
        },
        None => {
            // A look that reached nothing must not hold the next try back for an hour.
            let _ = std::fs::remove_file(home.join(ASKED));
            SharingNow::Unreached
        }
    }
}

fn limits_for_sharing(
    home: &Path,
    due: bool,
    unsigned: bool,
    bring: &impl Fn(&str) -> Option<Vec<u8>>,
) -> Option<FolioLimits> {
    let held = kept(home);
    if !due && !unsigned && held.is_some() {
        return held;
    }
    match heed_now(home, bring) {
        Some(Ok(limits)) => Some(limits),
        Some(Err(Refused::Behind { .. })) => held,
        // Asked within the hour only for the signed copy, so what was kept still answers as before.
        _ if !due => held,
        _ => None,
    }
}

fn brought_and_accepted(
    home: &Path,
    bring: &impl Fn(&str) -> Option<Vec<u8>>,
) -> Option<Result<FolioLimits, Refused>> {
    let said = bring(LIMITS_URL)?;
    let signed = bring(SIGNATURE_URL)?;
    Some(accepted(home, &said, &String::from_utf8_lossy(&signed)))
}

#[cfg(test)]
#[path = "folio_limits_test.rs"]
mod tests;
