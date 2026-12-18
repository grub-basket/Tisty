use std::sync::Mutex;

use jiff::Timestamp;
use serde::Serialize;
use tisty_core::api::tasks::relay::record::{self, Consent, Kept, Pace, Upkept};

use super::relaying_retire::device;
use crate::{Answer, Session, held};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Relaying {
    kept: Kept,
    wiped_by: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    wipe_sent: Option<bool>,
}

fn as_relaying(session: &Session) -> Relaying {
    Relaying {
        kept: record::kept(&session.paths, &session.state),
        wiped_by: session.config.relay_wiped_by.clone(),
        wipe_sent: None,
    }
}

pub(crate) fn tend(session: &mut Session, pace: Pace) {
    let upkept = record::upkeep(
        &session.paths,
        session.config.relay.as_ref(),
        &device(session),
        Timestamp::now(),
        pace,
    );
    if let Upkept::WipedBy(by) = upkept {
        let named = session
            .state
            .named
            .get(&tisty_core::DeviceId(by))
            .map(|one| one.name.clone());
        let _ = session.keep(|config| {
            config.relay = None;
            config.relay_wiped_by = Some(named.unwrap_or_default());
        });
    }
}

#[tauri::command]
pub fn relay_kept(session: tauri::State<'_, Mutex<Session>>) -> Answer<Relaying> {
    Ok(as_relaying(&held(&session)))
}

#[tauri::command]
pub fn relay_turn(session: tauri::State<'_, Mutex<Session>>, on: bool) -> Answer<Relaying> {
    let mut session = held(&session);
    session.keep(|config| {
        config.relay = on.then(|| Consent::new(Timestamp::now()));
        config.relay_wiped_by = None;
    })?;
    if !on {
        record::forget_locals(session.paths.cache());
    }
    tend(&mut session, Pace::Person);
    Ok(as_relaying(&session))
}

#[tauri::command]
pub fn relay_send(
    session: tauri::State<'_, Mutex<Session>>,
    origins: Vec<String>,
) -> Answer<Relaying> {
    let mut session = held(&session);
    session.keep(|config| {
        if let Some(consent) = config.relay.as_mut() {
            for origin in origins {
                if consent.pending(&origin) {
                    consent.sends.insert(origin);
                }
            }
        }
    })?;
    tend(&mut session, Pace::Person);
    Ok(as_relaying(&session))
}

#[tauri::command]
pub fn relay_leave_out(
    session: tauri::State<'_, Mutex<Session>>,
    rule: String,
) -> Answer<Relaying> {
    let rule = rule.trim().trim_matches('/').to_lowercase();
    let mut session = held(&session);
    if !rule.is_empty() {
        session.keep(|config| {
            if let Some(consent) = config.relay.as_mut() {
                consent
                    .sends
                    .retain(|origin| !record::matches_rule(origin, &rule));
                consent.left_out.insert(rule);
            }
        })?;
    }
    tend(&mut session, Pace::Person);
    Ok(as_relaying(&session))
}

#[tauri::command]
pub fn relay_let_in(session: tauri::State<'_, Mutex<Session>>, rule: String) -> Answer<Relaying> {
    let mut session = held(&session);
    session.keep(|config| {
        if let Some(consent) = config.relay.as_mut() {
            consent.left_out.remove(&rule);
        }
    })?;
    tend(&mut session, Pace::Person);
    Ok(as_relaying(&session))
}

#[tauri::command]
pub fn relay_wipe_all(session: tauri::State<'_, Mutex<Session>>) -> Answer<Relaying> {
    let mut session = held(&session);
    let now = Timestamp::now();
    record::forget_locals(session.paths.cache());
    let sent = record::lay_down(&session.paths, &device(&session), Some(now), now);
    session.keep(|config| {
        config.relay = None;
        config.relay_wiped_by = None;
    })?;
    Ok(Relaying {
        wipe_sent: Some(sent),
        ..as_relaying(&session)
    })
}

#[tauri::command]
pub fn relay_hand_over(session: tauri::State<'_, Mutex<Session>>) -> Answer<Relaying> {
    let mut session = held(&session);
    tend(&mut session, Pace::Person);
    Ok(as_relaying(&session))
}

#[cfg(test)]
#[path = "relaying_record_test.rs"]
mod tests;
