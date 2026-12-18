use std::sync::Mutex;

use tisty_core::witness::channel;

use crate::{Answer, Refusal, Session, blamed, held};
use tisty_core::api::documents::attach;
use tisty_core::api::documents::docs;
use tisty_core::api::documents::merge;

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Torn {
    rifts: Vec<merge::Rift>,
    print: String,
}

// Read with the session let go of: the other side may be a cloud, and the window waits behind whoever holds it.
fn three_bodies(
    carrier: &tisty_carrier::Shared,
    here: &tisty_carrier::Here,
    id: &str,
) -> Option<(String, String, String)> {
    let base = docs::read_carried(&here.data, id)?;
    let (mine, theirs) = carrier.both_papers(here, id).ok()?;
    Some((base, mine, theirs))
}

fn print_of_three(base: &str, mine: &str, theirs: &str) -> String {
    attach::printed(format!("{base}\u{0}{mine}\u{0}{theirs}").as_bytes())
}

#[tauri::command(async)]
pub fn paper_rifts(session: tauri::State<'_, Mutex<Session>>, id: String) -> Answer<Torn> {
    torn(&session, &id)
}

fn torn(session: &Mutex<Session>, id: &str) -> Answer<Torn> {
    let (carrier, here) = {
        let session = held(session);
        if session.state.shut_tight(id) {
            return Err(Refusal::of(match session.state.away(id) {
                true => "documentAway",
                false => "documentLocked",
            }));
        }
        (session.carrying()?, session.here())
    };
    let Some((base, mine, theirs)) = three_bodies(&carrier, &here, id) else {
        return Ok(Torn {
            rifts: Vec::new(),
            print: String::new(),
        });
    };
    Ok(Torn {
        print: print_of_three(&base, &mine, &theirs),
        rifts: merge::rifts(&base, &mine, &theirs),
    })
}

// Only both sides holding the same words means settled elsewhere; a side missing or unread may still be at odds.
#[tauri::command(async)]
pub fn still_at_odds(session: tauri::State<'_, Mutex<Session>>, ids: Vec<String>) -> Vec<String> {
    let (carrier, docs) = {
        let session = held(&session);
        let Ok(carrier) = session.carrying() else {
            return ids;
        };
        (carrier, session.paths.docs())
    };
    ids.into_iter()
        .filter(|id| !settled(&carrier, &docs, id))
        .collect()
}

fn settled(carrier: &tisty_carrier::Shared, docs: &std::path::Path, id: &str) -> bool {
    let Ok(at) = docs::resolve(docs, id) else {
        return false;
    };
    let Ok(Some(mine)) = docs::print_of(&at) else {
        return false;
    };
    carrier.paper_print(id).is_some_and(|theirs| theirs == mine)
}

// Settling what two machines already wrote is not writing into it, so only a lock guards it, never the archive.
fn unlocked(session: &Session, id: &str) -> Answer<()> {
    match session.state.shut_tight(id) {
        true => Err(Refusal::of("documentLocked")),
        false => Ok(()),
    }
}

#[tauri::command(async)]
pub fn weave_paper(
    session: tauri::State<'_, Mutex<Session>>,
    id: String,
    picks: Vec<String>,
    print: String,
) -> Answer<()> {
    woven(&session, &id, &picks, &print)
}

fn woven(session: &Mutex<Session>, id: &str, picks: &[String], print: &str) -> Answer<()> {
    let (carrier, here) = {
        let session = held(session);
        unlocked(&session, id)?;
        (session.carrying()?, session.here())
    };
    let Some((base, mine, theirs)) = three_bodies(&carrier, &here, id) else {
        return Err(Refusal::of("noBase"));
    };
    if print_of_three(&base, &mine, &theirs) != print {
        return Err(Refusal::of("movedUnderfoot"));
    }
    let picked: Vec<merge::Pick> = picks
        .iter()
        .map(|one| match one.as_str() {
            "mine" => merge::Pick::Mine,
            "theirs" => merge::Pick::Theirs,
            _ => merge::Pick::Both,
        })
        .collect();
    let whole = merge::woven_with(&base, &mine, &theirs, &picked)
        .ok_or_else(|| Refusal::of("cannotWeave"))?;

    let mut session = held(session);
    unlocked(&session, id)?;
    let papers = session.paths.docs();
    let stood = docs::print_of_text(&mine);
    let made =
        docs::rewrite(&papers, &session.writer(), id, &whole, &stood).map_err(|e| match e {
            tisty_core::Error::AlreadyRunning => Refusal::of("documentBeingWritten"),
            e => blamed(channel::SYNC, "the woven body could not be written", e),
        })?;
    if made == docs::Rewrite::Moved {
        return Err(Refusal::of("movedUnderfoot"));
    }
    session.mind(id);
    let hand = crate::signing(&session.state);
    session.retell(id, &whole, hand);
    Ok(())
}

#[cfg(test)]
#[path = "rifts_test.rs"]
mod tests;
