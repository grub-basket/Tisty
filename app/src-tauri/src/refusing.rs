use crate::{native, update};

pub use tisty_session::refusal::{Refusal, blamed, or_behind};

pub fn download_page(lang: &str) -> &'static str {
    if lang.to_ascii_lowercase().starts_with("es") {
        "https://www.tisty.app/es/#download"
    } else {
        "https://www.tisty.app/#download"
    }
}

/// The releases page hands a copy kept by the Store an installer that would settle beside the
/// package instead of replacing it, and leave the person with two Tistys.
const IN_THE_STORE: &str = "https://apps.microsoft.com/detail/9PGVWXD8X93N";

pub fn where_it_comes_from(lang: &str) -> &'static str {
    match update::route().route {
        update::Route::Store => IN_THE_STORE,
        _ => download_page(lang),
    }
}

pub fn page(lang: &str) -> String {
    format!("index.html?locale={lang}")
}

pub fn light_page(lang: &str) -> String {
    format!("viewer/index.html?locale={lang}")
}

pub struct Behind<'a> {
    pub lang: &'a str,
    pub itself: bool,
    pub written_by: &'a str,
    pub from_the_store: bool,
}

pub fn behind_words(behind: Behind) -> (String, &'static str, &'static str) {
    let said = |key| native::text(behind.lang, key);
    let mut told = said("behindSaid").to_string();
    if !behind.written_by.is_empty() {
        told.push_str(&native::with(
            behind.lang,
            "behindBy",
            &[("name", behind.written_by)],
        ));
        if behind.from_the_store {
            // The sync guard turns a newer history from another computer away before it lands here.
            told.push_str(said("behindStore"));
        }
    }
    if !behind.itself {
        told.push_str(said("behindHow"));
    }
    (told, said("behindYes"), said("behindNo"))
}

pub fn takes_itself_there() -> bool {
    update::self_installs(update::route().route) && !update::from_a_mount()
}

pub fn damaged_words(lang: &str) -> String {
    native::text(lang, "damaged").to_string()
}

pub fn still_writing_words(lang: &str) -> String {
    native::text(lang, "stillWriting").to_string()
}

pub fn not_moved_words(lang: &str, why: &str) -> String {
    format!("{}{why}", native::text(lang, "notMoved"))
}

pub fn behind_here(written_by: &str) -> (String, &'static str, &'static str) {
    behind_words(Behind {
        lang: native::own_lang(),
        itself: takes_itself_there(),
        written_by,
        from_the_store: tisty_core::paths::from_the_store(),
    })
}

const REFUSALS: &[&str] = &[
    "untitled",
    "ideaTooLong",
    "noSuchList",
    "ambiguousList",
    "badTag",
    "notATaskId",
    "notAListId",
    "notADate",
    "notAPriority",
    "notACadence",
    "pastDeadline",
    "pastReminder",
    "cannotRead",
    "cannotOpen",
    "cannotWrite",
    "attachmentTooBig",
    "noRemote",
    "syncLater",
    "syncLaterToLeave",
    "settingsUnreadable",
    "noMeetingPlace",
    "syncUnreadable",
    "syncRefused",
    "syncBroke",
    "syncFailed",
    "syncStuckDoc",
    "syncStuckHistory",
    "cloudEmptied",
    "cloudFull",
    "cloudLost",
    "cloudElsewhere",
    "wouldMerge",
    "remoteInsideStore",
    "otherStore",
    "restoreFailed",
    "stillCarrying",
    "sandboxCannotMerge",
    "noSuchDoc",
    "goneDoc",
    "folderAway",
    "folderAwayHolds",
    "folderIsAway",
    "goneWithTask",
    "notWithTask",
    "notAParcel",
    "parcelNewer",
    "parcelLocked",
    "wrongNumber",
    "parcelTorn",
    "parcelAsksIfMine",
    "noRoom",
    "nothingToCarry",
    "stillPacking",
    "aliasTooLong",
    "nameTooLong",
    "nameUnfit",
    "tooBig",
    "noSuchIcon",
    "noSuchColour",
    "noSuchFolder",
    "manyLists",
    "internal",
    "internalNamed",
    "saveStuck",
    "saveLate",
    "documentHeldOpen",
    "draftUnkept",
];

pub(crate) fn refusal_code(said: &str) -> Option<&'static str> {
    REFUSALS.iter().copied().find(|one| *one == said)
}

#[cfg(test)]
#[path = "refusing_test.rs"]
mod tests;
