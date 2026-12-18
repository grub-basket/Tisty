use std::sync::Mutex;

use tisty_core::witness::{self, Fact, channel};
use tisty_core::{Config, Event, Op};

use crate::platform::{CommandReach, Current};
use crate::{Answer, Session, blamed, held, wiring};

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Agent {
    pub(crate) on: bool,
    called: Option<String>,
    code: Option<String>,
    asks: bool,
    hooks: bool,
}

// What another computer is asked to compare before it lets this machine's agent in.
pub(crate) fn spoken_by(
    paths: &tisty_core::Paths,
    who: Option<&tisty_core::DeviceId>,
) -> Option<String> {
    tisty_core::signing::shown_kept(paths, who?)
        .as_deref()
        .and_then(tisty_core::signing::spoken)
}

/// One assistant as the person meets it: a client Tisty can wire, and what a hand of that name
/// has written in the whole log — on this machine and on the others.
#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Assistant {
    /// The id the client is wired under when Tisty knows it, else what it called itself,
    /// lower-case; `None` for what was written before clients were named.
    pub via: Option<String>,
    pub named: String,
    pub wired: Option<bool>,
    pub filed: usize,
    pub wrote: usize,
    pub last: Option<String>,
}

#[tauri::command(async)]
pub fn assistants(session: tauri::State<'_, Mutex<Session>>) -> Answer<Vec<Assistant>> {
    let (assistants, events) = {
        let mut session = held(&session);
        session.reload()?;
        (session.state.assistants.clone(), session.log()?)
    };
    Ok(hands(&events, &assistants, &wiring::seen()))
}

/// One row per hand, keyed by the id a known client is wired under so what `codex-mcp-client`
/// wrote sits on the Codex row; only what reached the list counts, never a join or a host.
pub fn hands(
    events: &[Event],
    assistants: &std::collections::BTreeSet<tisty_core::DeviceId>,
    seen: &[wiring::Seen],
) -> Vec<Assistant> {
    let mut tally: std::collections::BTreeMap<
        Option<String>,
        (usize, usize, Option<jiff::Timestamp>),
    > = Default::default();
    for event in events
        .iter()
        .filter(|one| assistants.contains(&one.device) && one.entity_id().is_some())
        .filter(|one| !matches!(one.op, Op::DocGist { .. }))
    {
        let key = event.via.as_deref().map(|via| {
            tisty_core::api::mcp::agent::client_id(via)
                .map_or_else(|| via.to_lowercase(), str::to_string)
        });
        let told = tally.entry(key).or_default();
        if matches!(event.op, Op::TaskAdd { .. } | Op::DocAdd { .. }) {
            told.0 += 1;
        }
        told.1 += 1;
        told.2 = Some(
            told.2
                .map_or(event.timestamp, |had| had.max(event.timestamp)),
        );
    }
    let wired: std::collections::BTreeMap<String, bool> = seen
        .iter()
        .map(|one| (one.id.to_string(), one.wired))
        .collect();
    let mut all: Vec<Assistant> = wired
        .keys()
        .map(|id| Some(id.clone()))
        .chain(tally.keys().cloned())
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .map(|via| {
            let (filed, wrote, last) = tally.get(&via).cloned().unwrap_or_default();
            Assistant {
                named: via
                    .as_deref()
                    .map(tisty_core::api::mcp::agent::client_named)
                    .unwrap_or_default(),
                wired: via.as_deref().and_then(|id| wired.get(id).copied()),
                filed,
                wrote,
                last: last.map(|at| at.to_string()),
                via,
            }
        })
        .collect();
    all.sort_by(|a, b| {
        b.wired
            .is_some()
            .cmp(&a.wired.is_some())
            .then(b.wrote.cmp(&a.wrote))
            .then(a.named.cmp(&b.named))
    });
    all
}

#[tauri::command(async)]
pub fn agent(session: tauri::State<'_, Mutex<Session>>) -> Answer<Agent> {
    let mut session = held(&session);
    session.reload()?;
    // Read here so a voice turned in the other copy reaches the PATH too, not only a turn in this one.
    let paths = session.paths.clone();
    std::thread::spawn(move || Current.keep(paths));
    Ok(as_agent(&session))
}

fn as_agent(session: &Session) -> Agent {
    let who = session.seated_agent();
    Agent {
        on: who.is_some(),
        code: spoken_by(&session.paths, who),
        called: who.map(|one| tisty_core::config::nicknamed(&one.0)),
        asks: session.config.asks_open_task(),
        hooks: session.config.turn_hooks(),
    }
}

// Its code is read from disk, so the session is let go first.
pub(crate) fn agent_apart(session: &Mutex<Session>) -> Agent {
    let (paths, who, asks, hooks) = {
        let session = held(session);
        (
            session.paths.clone(),
            session.seated_agent().cloned(),
            session.config.asks_open_task(),
            session.config.turn_hooks(),
        )
    };
    Agent {
        on: who.is_some(),
        code: spoken_by(&paths, who.as_ref()),
        called: who
            .as_ref()
            .map(|one| tisty_core::config::nicknamed(&one.0)),
        asks,
        hooks,
    }
}

// Each assistant's own `tisty mcp` reads this when a question is due, so a turn reaches them without a restart.
#[tauri::command]
pub fn agent_asks(session: tauri::State<'_, Mutex<Session>>, on: bool) -> Answer<Agent> {
    let mut session = held(&session);
    session.keep(|c| c.asks_open_task = (!on).then_some(false))?;
    Ok(as_agent(&session))
}

// `tisty hook` reads this on every call, so a turn reaches an assistant already running.
#[tauri::command]
pub fn agent_hooks(session: tauri::State<'_, Mutex<Session>>, on: bool) -> Answer<Agent> {
    let mut session = held(&session);
    session.keep(|c| c.turn_hooks = (!on).then_some(false))?;
    Ok(as_agent(&session))
}

/// Registering is the person's act. Nothing an assistant can say over the wire reaches here,
/// which is what stops one granting itself a voice by connecting.
#[tauri::command]
pub fn agent_turn(session: tauri::State<'_, Mutex<Session>>, on: bool) -> Answer<Agent> {
    {
        let mut session = held(&session);
        session.reload()?;
        let paths = session.paths.clone();
        // Kept before the turn, so a choice that could not be written never leaves the door to reopen on its own.
        session.keep(|c| c.door_chosen = Some(on))?;
        if on {
            tisty_core::api::mcp::agent::register(&paths)
                .map_err(|e| blamed(channel::STORE, "the agent could not be registered", e))?;
        } else {
            tisty_core::api::mcp::agent::retire(&paths)
                .map_err(|e| blamed(channel::STORE, "the agent could not be retired", e))?;
        }
        session.config = Config::load(&session.paths.config_file())
            .ok()
            .flatten()
            .unwrap_or_else(|| session.config.clone());
        session.reproject_after_writing_beside()?;
        if on {
            let _ = session.keep(|c| c.knock_heard = Some(jiff::Timestamp::now()));
        }
    }
    agent(session)
}

pub fn opened_by_default(session: &mut Session) {
    match tisty_core::api::mcp::agent::open_by_default(&session.paths) {
        Ok(Some(_)) => {
            if let Ok(Some(now)) = Config::load(&session.paths.config_file()) {
                session.config = now;
            }
            let _ = session.reproject_after_writing_beside();
        }
        Ok(None) => {}
        Err(e) => witness::warn(
            channel::STORE,
            "the door for assistants could not be opened",
            &[("why", Fact::Why(e.to_string()))],
        ),
    }
}

#[cfg(test)]
#[path = "agents_test.rs"]
mod tests;
