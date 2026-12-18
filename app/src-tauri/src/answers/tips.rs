use std::path::Path;
use std::sync::Mutex;

use tisty_core::tips::{self, Calling, Facts, Seen};

use tisty_core::state::State;

use crate::quick_keys::{Bound, Door};
use crate::{Answer, Session, held};
use tisty_core::api::documents::docs;
use tisty_core::api::links::brainstorm;
use tisty_core::api::mcp::agent;

#[derive(serde::Serialize, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Tip {
    id: &'static str,
    agent: Option<String>,
    calling: Calling,
}

#[tauri::command(async)]
pub fn tip_due(
    session: tauri::State<'_, Mutex<Session>>,
    bound: tauri::State<'_, Bound>,
) -> Answer<Option<Tip>> {
    let skills = super::wired::ledger_here(&session).tisty_skills();
    let now = jiff::Timestamp::now();
    let (mut facts, root, sheets) = {
        let mut session = held(&session);
        if session.config.muted().iter().any(|one| one == tips::QUIET) {
            return Ok(None);
        }
        if session.config.here_since.is_none() {
            session.keep(|c| c.here_since = Some(now))?;
            return Ok(None);
        }
        let facts = tips::facts(&session.state, now, &jiff::tz::TimeZone::system());
        (facts, session.paths.docs(), sheets(&session.state))
    };
    facts.skills = skills;
    facts.quick_off = bound.held(Door::Task).is_none();
    if let Some((body, by_agent)) = sheet_read(&root, &sheets) {
        facts.ideas = brainstorm::ideas(&body);
        facts.ideas_by_agent = by_agent;
    }
    let session = held(&session);
    let seen = Seen {
        never: session.config.tips_seen.as_deref().unwrap_or_default(),
        ok: &session.config.tips_ok,
        shown_at: session.config.tip_shown_at,
        since: session.config.here_since,
    };
    Ok(tips::due(&facts, seen, now).map(|id| said(id, &facts)))
}

fn sheets(state: &State) -> Vec<(String, bool)> {
    let mut found: Vec<_> = state
        .docs
        .values()
        .filter(|one| one.brainstorm && one.page_of.is_none() && !state.held_away(one))
        .collect();
    found.sort_by_key(|one| one.id);
    found
        .into_iter()
        .map(|one| {
            let by_agent = one
                .wrote_by
                .as_ref()
                .is_some_and(|by| state.agents.contains(by));
            (one.file.clone(), by_agent)
        })
        .collect()
}

fn sheet_read(root: &Path, sheets: &[(String, bool)]) -> Option<(String, bool)> {
    sheets.iter().find_map(|(file, by_agent)| {
        docs::read(root, file)
            .ok()
            .filter(|body| tisty_markdown::front::brainstorm(body))
            .map(|body| (body, *by_agent))
    })
}

fn said(id: &'static str, facts: &Facts) -> Tip {
    let client = facts.via.as_deref().filter(|_| tips::is_skill(id));
    Tip {
        id,
        agent: client.map(agent::client_named),
        calling: client.map_or(Calling::Said, tips::calling),
    }
}

#[tauri::command]
pub fn tip_shown(session: tauri::State<'_, Mutex<Session>>) -> Answer<()> {
    held(&session).keep(|c| c.tip_shown_at = Some(jiff::Timestamp::now()))
}

#[tauri::command]
pub fn tip_done(
    session: tauri::State<'_, Mutex<Session>>,
    id: String,
    forever: bool,
) -> Answer<()> {
    let now = jiff::Timestamp::now();
    held(&session).keep(|c| {
        let mut never = c.tips_seen.take().unwrap_or_default();
        tips::settled(&mut never, &mut c.tips_ok, &id, forever, now);
        c.tips_seen = (!never.is_empty()).then_some(never);
    })
}

#[tauri::command]
pub fn tip_used(session: tauri::State<'_, Mutex<Session>>, id: String) -> Answer<()> {
    let mut session = held(&session);
    let known = session
        .config
        .tips_seen
        .as_deref()
        .unwrap_or_default()
        .contains(&id);
    if known || !tips::CATALOG.contains(&id.as_str()) {
        return Ok(());
    }
    session.keep(|c| {
        let mut never = c.tips_seen.take().unwrap_or_default();
        tips::used(&mut never, &id);
        c.tips_seen = Some(never);
    })
}

#[tauri::command]
pub fn tips_again(session: tauri::State<'_, Mutex<Session>>) -> Answer<()> {
    held(&session).keep(|c| {
        c.tips_seen = None;
        c.tips_ok.clear();
        c.tip_shown_at = None;
    })
}

#[cfg(test)]
#[path = "tips_test.rs"]
mod tests;
