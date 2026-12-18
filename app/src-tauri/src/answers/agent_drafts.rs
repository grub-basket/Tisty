use std::sync::Mutex;

use serde::Serialize;
use tisty_core::api::syncing::agents::{self, Card, Ledger, Making, Whom};
use tisty_core::event::{DeviceId, Draft, DraftId, Op};
use tisty_core::model::Drafted;

use super::agents_homes::Rooms;
use super::agents_sync::{bodies, here, joined_here, root_of, round_now};
use crate::wiring::agents::{self as places, Homes};
use crate::{Answer, Refusal, Session, held};
use tisty_core::api::documents::docs;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DraftFileShown {
    pub path: String,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HookShown {
    pub event: String,
    pub tools: String,
    pub timeout: u32,
    pub agents: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WhomShown {
    pub here: bool,
    pub assistant: Option<String>,
    pub suggested: bool,
    pub files: Vec<DraftFileShown>,
    pub lands: Vec<String>,
    pub blocked: Option<Blocked>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Blocked {
    pub code: &'static str,
    pub said: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DraftShown {
    pub id: String,
    pub kind: String,
    pub name: String,
    pub print: String,
    pub at: String,
    pub via: Option<String>,
    pub fits: bool,
    pub files: Vec<DraftFileShown>,
    pub hook: Option<HookShown>,
    pub whoms: Vec<WhomShown>,
}

// Only the computer whose own assistant proposed it offers it: the person who works with that assistant is there.
fn offered_here(session: &Session, drafted: &Drafted) -> bool {
    let me = session.store.device();
    drafted.made.computer == *me && session.state.hosts.get(&drafted.by) == Some(me)
}

fn cards(session: &Session) -> Vec<(String, Card)> {
    bodies(session)
        .into_iter()
        .filter_map(|(file, body)| Card::of(&body).map(|card| (file, card)))
        .collect()
}

fn title_of(session: &Session, file: &str) -> String {
    session
        .state
        .docs
        .values()
        .find(|one| one.file == file)
        .and_then(|one| one.title.clone())
        .unwrap_or_else(|| file.to_string())
}

// A file in its place that Tisty never wrote is the person's: the draft waits until they bring it in or choose otherwise.
fn foreign(homes: &Homes, ledger: &Ledger, bodies: &[(String, String)]) -> Option<String> {
    let readers = ledger.readers();
    bodies
        .iter()
        .filter_map(|(_, body)| Card::of(body))
        .flat_map(|card| places::lands_at(homes, &readers, &card))
        .find(|at| std::fs::symlink_metadata(at).is_ok() && ledger.written(at).is_none())
        .map(|at| places::shown_home(homes, &at))
}

fn blocked(
    session: &Session,
    homes: Option<&Homes>,
    ledger: Option<&Ledger>,
    drafted: &Drafted,
    whom: &Whom,
    made: &[(String, String)],
) -> Option<Blocked> {
    let me = session.store.device();
    let Some(ledger) = ledger else {
        return Some(Blocked {
            code: "agentDraftNoYes",
            said: String::new(),
        });
    };
    if root_of(&session.state).is_none() {
        return Some(Blocked {
            code: "noSuchFolder",
            said: String::new(),
        });
    }
    if let Some(file) = agents::taken_by(&drafted.made, whom, me, &cards(session)) {
        return Some(Blocked {
            code: "agentDraftTaken",
            said: title_of(session, &file),
        });
    }
    let at = homes.and_then(|homes| foreign(homes, ledger, made))?;
    Some(Blocked {
        code: "agentDraftForeign",
        said: at,
    })
}

fn shown_files(made: &[(String, String)]) -> Vec<DraftFileShown> {
    made.iter()
        .map(|(path, body)| DraftFileShown {
            path: path.clone(),
            text: agents::rendered(body)
                .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
                .unwrap_or_default(),
        })
        .collect()
}

fn shown(session: &Session, homes: Option<&Homes>, id: &DraftId, drafted: &Drafted) -> DraftShown {
    let made = &drafted.made;
    let me = session.store.device();
    let fits = agents::drafted(made, &agents::shipped_skills()).is_ok();
    let ledger = Ledger::mine(session.paths.data(), &here());
    let suggested = agents::suggested(made);
    let whoms = agents::making_of(made)
        .filter(|_| fits)
        .map(agents::whoms)
        .unwrap_or_default()
        .into_iter()
        .map(|whom| {
            let docs = agents::documents(made, &whom, me).unwrap_or_default();
            let lands = match (homes, &ledger) {
                (Some(homes), Some(ledger)) => docs
                    .iter()
                    .filter_map(|(_, body)| Card::of(body))
                    .flat_map(|card| places::lands_at(homes, &ledger.readers(), &card))
                    .map(|at| places::shown_home(homes, &at))
                    .collect(),
                _ => Vec::new(),
            };
            WhomShown {
                here: whom.here,
                assistant: whom.assistant.clone(),
                suggested: suggested.as_ref() == Some(&whom),
                files: shown_files(&docs),
                lands,
                blocked: blocked(session, homes, ledger.as_ref(), drafted, &whom, &docs),
            }
        })
        .collect();
    DraftShown {
        id: id.to_string(),
        kind: made.kind.clone(),
        name: made.name.clone(),
        print: drafted.print.clone(),
        at: drafted.at.to_string(),
        via: drafted.via.clone(),
        fits,
        files: made
            .files
            .iter()
            .map(|one| DraftFileShown {
                path: one.path.clone(),
                text: one.text.clone(),
            })
            .collect(),
        hook: made.hook.as_ref().map(|one| HookShown {
            event: one.event.clone(),
            tools: one.tools.clone(),
            timeout: one.timeout,
            agents: one.agents.clone(),
        }),
        whoms,
    }
}

pub(crate) fn drafts_of(session: &Session, homes: Option<&Homes>) -> Vec<DraftShown> {
    session
        .state
        .drafts
        .iter()
        .filter(|(_, one)| offered_here(session, one))
        .map(|(id, one)| shown(session, homes, id, one))
        .collect()
}

#[tauri::command(async)]
pub fn agents_drafts(session: tauri::State<'_, Mutex<Session>>) -> Answer<Vec<DraftShown>> {
    let mut session = held(&session);
    session.reload()?;
    Ok(drafts_of(&session, Homes::here().as_ref()))
}

fn waiting<'a>(session: &'a Session, id: &str, print: &str) -> Answer<(DraftId, &'a Drafted)> {
    let id: DraftId = id.parse().map_err(|_| Refusal::of("agentDraftChanged"))?;
    let drafted = session
        .state
        .drafts
        .get(&id)
        .filter(|one| offered_here(session, one))
        .ok_or_else(|| Refusal::of("agentDraftChanged"))?;
    match drafted.print == print {
        true => Ok((id, drafted)),
        false => Err(Refusal::of("agentDraftChanged")),
    }
}

fn settle(session: &mut Session, id: DraftId, print: &str, taken: bool) -> Answer<()> {
    let d = Draft {
        made: None,
        settles: Some(print.to_string()),
        taken,
    };
    session
        .commit(Op::AgentDraft { id, d })
        .map_err(|e| crate::or_behind(&e, Refusal::about("cannotWrite", e.to_string())))
}

fn placed_in(
    session: &mut Session,
    making: Making,
    whom: &Whom,
    me: &DeviceId,
) -> Answer<tisty_core::model::FolderId> {
    if !whom.here {
        return super::agent_docs::global_made(session);
    }
    if making == Making::Hook {
        return super::user_hooks::mine_made(session, me);
    }
    let level = whom.assistant.as_deref().unwrap_or(agents::GLOBAL);
    let root = root_of(&session.state).ok_or_else(|| Refusal::of("noSuchFolder"))?;
    let mut rooms = Rooms::of(&session.state, root, me);
    let into = rooms.of_assistant(&session.state, level);
    if !rooms.ops.is_empty() {
        session
            .commit_all(rooms.ops)
            .map_err(|e| crate::or_behind(&e, Refusal::about("cannotWrite", e.to_string())))?;
    }
    crate::folder_open(&session.state, into, true)?;
    super::placing::may_make(
        session,
        Some(into),
        None,
        tisty_core::api::documents::places::Making::Doc,
    )?;
    Ok(into)
}

pub(crate) fn approve(
    session: &mut Session,
    homes: Option<&Homes>,
    id: &str,
    print: &str,
    whom: &Whom,
) -> Answer<docs::Doc> {
    let me = session.store.device().clone();
    let (id, drafted) = waiting(session, id, print)?;
    let drafted = drafted.clone();
    agents::drafted(&drafted.made, &agents::shipped_skills())
        .map_err(|_| Refusal::of("agentDraftUnfit"))?;
    let making = agents::making_of(&drafted.made).ok_or_else(|| Refusal::of("agentDraftUnfit"))?;
    let made = agents::documents(&drafted.made, whom, &me)
        .map_err(|_| Refusal::of("agentDraftWhomUnfit"))?;
    let mut ledger = Ledger::mine(session.paths.data(), &here())
        .ok_or_else(|| Refusal::of("agentDraftNoYes"))?;
    if let Some(no) = blocked(session, homes, Some(&ledger), &drafted, whom, &made) {
        return Err(Refusal::about(no.code, no.said));
    }
    let folder = placed_in(session, making, whom, &me)?;
    let mut first = None;
    for (_, body) in &made {
        let doc = super::papers::made_with(session, Some(folder), None, body)?;
        // Approving is not applying: what was just made waits here for «apply here» before any round writes it.
        if ledger.wait_all([doc.id.as_str()]) {
            ledger
                .keep(session.paths.data())
                .map_err(|e| Refusal::about("cannotWrite", e.to_string()))?;
        }
        first.get_or_insert(doc);
    }
    settle(session, id, print, true)?;
    first.ok_or_else(|| Refusal::of("agentDraftUnfit"))
}

#[tauri::command(async)]
pub fn agent_draft_approve(
    session: tauri::State<'_, Mutex<Session>>,
    id: String,
    print: String,
    here_only: bool,
    assistant: Option<String>,
) -> Answer<docs::Doc> {
    let mut session = held(&session);
    session.reload()?;
    joined_here(&mut session)?;
    let homes = Homes::here();
    let whom = Whom {
        here: here_only,
        assistant,
    };
    let made = approve(&mut session, homes.as_ref(), &id, &print, &whom)?;
    if let Some(homes) = homes {
        let mut ledger = Ledger::open(session.paths.data(), &here());
        round_now(&session, &homes, &mut ledger);
    }
    Ok(made)
}

#[tauri::command(async)]
pub fn agent_draft_discard(
    session: tauri::State<'_, Mutex<Session>>,
    id: String,
    print: String,
) -> Answer<()> {
    let mut session = held(&session);
    session.reload()?;
    let (id, _) = waiting(&session, &id, &print)?;
    settle(&mut session, id, &print, false)
}

#[cfg(test)]
#[path = "agent_drafts_test.rs"]
mod tests;
