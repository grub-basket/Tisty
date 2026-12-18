use std::collections::BTreeSet;
use std::sync::Mutex;

use tisty_core::api::syncing::agents::{self, Card, Endings, GLOBAL, Kind, Ledger};

use super::agent_docs::{global_made, rule_for_all, rule_made};
use super::agents_sync::{bodies, homes, joined_here, rewritten_by, round_now};
use crate::wiring::agents::{self as places, Homes};
use crate::{Answer, Refusal, Session, held};
use tisty_core::api::documents::docs;

pub const COPIED_TO: [&str; 3] = ["codex", "dsh", "copilot"];
const GLOBAL_RULE: &str = "rule";

fn fresh_global_rule(session: &Session) -> Option<String> {
    let taken: BTreeSet<String> = bodies(session)
        .iter()
        .filter_map(|(_, body)| Card::of(body))
        .filter(|card| card.level == GLOBAL && card.kind == Kind::Rule && card.computer.is_none())
        .map(|card| card.name.to_lowercase())
        .collect();
    (1..1000)
        .map(|n| match n {
            1 => format!("{GLOBAL_RULE}.md"),
            _ => format!("{GLOBAL_RULE}-{n}.md"),
        })
        .find(|name| !taken.contains(name))
}

pub(crate) fn global_rule_made(session: &mut Session, here: &str) -> Answer<docs::Doc> {
    let name = fresh_global_rule(session).ok_or_else(|| Refusal::of("agentNoPlace"))?;
    let seed = agents::doc_of(GLOBAL, Kind::Rule, &name, b"")
        .map_err(|e| Refusal::about("cannotWrite", e.to_string()))?;
    let global = global_made(session)?;
    let made = super::papers::made_with(session, Some(global), None, &seed)?;
    let mut ledger = Ledger::open(session.paths.data(), here);
    ledger.take_rule(&made.id, true);
    ledger
        .keep(session.paths.data())
        .map_err(super::agents_sync::refused)?;
    Ok(made)
}

fn own_rule(session: &Session, to: &str) -> Option<String> {
    let main = places::main_rule(to)?;
    let me = session.store.device().clone();
    let owned: Vec<(String, Card)> = bodies(session)
        .into_iter()
        .filter_map(|(file, body)| Some((file, Card::of(&body)?)))
        .filter(|(_, card)| card.kind == Kind::Rule && card.level == to && card.name == main)
        .collect();
    let mine = owned
        .iter()
        .find(|(_, card)| card.computer.as_ref() == Some(&me));
    let everyone = owned.iter().find(|(_, card)| card.computer.is_none());
    mine.or(everyone).map(|(file, _)| file.clone())
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CopyPlan {
    pub path: String,
    pub adds: String,
    pub made: bool,
    pub already: bool,
    pub outside: bool,
}

fn rule_text(session: &Session, file: &str) -> Answer<(String, String)> {
    let cannot = |e: tisty_core::Error| Refusal::about("cannotWrite", e.to_string());
    let body = docs::read(&session.paths.docs(), file).map_err(cannot)?;
    let card = Card::of(&body)
        .filter(|card| card.level == GLOBAL && card.kind == Kind::Rule)
        .ok_or_else(|| Refusal::of("agentNoCard"))?;
    let bytes = agents::rendered(&body).map_err(super::agents_sync::refused)?;
    let text = String::from_utf8(bytes).map_err(|_| Refusal::of("agentNotText"))?;
    let text = text.replace("\r\n", "\n").trim().to_string();
    match text.is_empty() {
        true => Err(Refusal::of("agentEmpty")),
        false => Ok((card.name, text)),
    }
}

fn written_words(body: &str) -> String {
    agents::rendered(body)
        .ok()
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .unwrap_or_default()
        .trim_start_matches('\u{feff}')
        .replace("\r\n", "\n")
}

fn holds_block(words: &str, text: &str) -> bool {
    let words = words.trim_end();
    words.match_indices(text).any(|(at, _)| {
        let end = at + text.len();
        (at == 0 || words[..at].ends_with("\n\n"))
            && (end == words.len() || words[end..].starts_with("\n\n"))
    })
}

fn new_name(session: &Session, to: &str) -> Option<String> {
    let seed = rule_for_all(session, to)?;
    Card::of(&seed).map(|card| card.name)
}

fn target_card(level: &str, name: String) -> Card {
    Card {
        level: level.to_string(),
        kind: Kind::Rule,
        name,
        endings: Endings::Lf,
        bom: false,
        open_end: false,
        computer: None,
        trigger: None,
    }
}

pub(crate) fn copy_plan(
    session: &Session,
    homes: &Homes,
    file: &str,
    to: &str,
) -> Answer<CopyPlan> {
    if !COPIED_TO.contains(&to) {
        return Err(Refusal::of("agentNoPlace"));
    }
    let (_, text) = rule_text(session, file)?;
    let into = own_rule(session, to);
    let brought = into.is_some();
    let was = match &into {
        Some(one) => docs::read(&session.paths.docs(), one)
            .map_err(|e| Refusal::about("cannotWrite", e.to_string()))?,
        None => String::new(),
    };
    let card = match into {
        Some(_) => Card::of(&was).ok_or_else(|| Refusal::of("agentNoCard"))?,
        None => target_card(
            to,
            new_name(session, to).ok_or_else(|| Refusal::of("agentNoPlace"))?,
        ),
    };
    let (_, at) = places::target_of(homes, &card).ok_or_else(|| Refusal::of("agentNoPlace"))?;
    let outside = !brought && std::fs::symlink_metadata(&at).is_ok();
    Ok(CopyPlan {
        path: places::shown_home(homes, &at),
        already: holds_block(&written_words(&was), &text),
        made: was.is_empty() && !outside,
        outside,
        adds: text,
    })
}

pub(crate) fn rule_copied(
    session: &mut Session,
    homes: &Homes,
    file: &str,
    to: &str,
    seen: &str,
) -> Answer<docs::Doc> {
    let plan = copy_plan(session, homes, file, to)?;
    if plan.adds != seen {
        return Err(Refusal::of("agentRuleMoved"));
    }
    if plan.already {
        let (name, _) = rule_text(session, file)?;
        return Err(Refusal::about("agentRuleCopied", name));
    }
    if plan.outside {
        return Err(Refusal::about("agentBringFirst", plan.path));
    }
    let into = match own_rule(session, to) {
        Some(found) => found,
        None => rule_made(session, to)?.id,
    };
    let was = docs::read(&session.paths.docs(), &into)
        .map_err(|e| Refusal::about("cannotWrite", e.to_string()))?;
    let now = match written_words(&was).trim().is_empty() {
        true => format!("{}\n{}\n", was.trim_end(), plan.adds),
        false => format!("{}\n\n{}\n", was.trim_end(), plan.adds),
    };
    rewritten_by(session, &into, &now, None)?;
    Ok(docs::Doc {
        title: docs::titled(&now),
        id: into,
    })
}

#[tauri::command(async)]
pub fn agent_rule_copy_plan(
    session: tauri::State<'_, Mutex<Session>>,
    file: String,
    to: String,
) -> Answer<CopyPlan> {
    let homes = homes()?;
    copy_plan(&held(&session), &homes, &file, &to)
}

#[tauri::command(async)]
pub fn agent_rule_copy(
    session: tauri::State<'_, Mutex<Session>>,
    file: String,
    to: String,
    seen: String,
) -> Answer<docs::Doc> {
    let homes = homes()?;
    let mut session = held(&session);
    joined_here(&mut session)?;
    let made = rule_copied(&mut session, &homes, &file, &to, &seen)?;
    let mut ledger = Ledger::open(session.paths.data(), &super::agents_sync::here());
    round_now(&session, &homes, &mut ledger);
    Ok(made)
}
