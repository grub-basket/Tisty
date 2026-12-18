use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use tisty_core::api::syncing::agents::{self, Card, Ledger, Refused, Seen, Standing, Target};

use super::agents_moving::{Scope, scope};
use super::agents_sync::{refused, unled};
use crate::wiring::agents::{
    Homes, Placed, Stance, assistant, lead_of, sides, stance, stands, targets,
};
use crate::{Answer, Refusal, Session, held};
use tisty_core::api::documents::attach;
use tisty_core::api::documents::docs;

#[derive(serde::Serialize, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase", tag = "state")]
pub enum Said {
    Synced,
    Pending,
    Unled,
    Held,
    Unproven,
    Outside { mine: bool, gone: bool },
    Both,
    Off,
    NoConsent,
    Empty,
    Linked,
    Broken { why: String },
    Fronted,
    Unreadable { why: String },
}

#[derive(serde::Serialize, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Backup {
    n: u64,
    bytes: u64,
    pinned: bool,
}

#[derive(serde::Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Place {
    assistant: String,
    named: String,
    at: String,
    said: Said,
    /// How many documents the file is made of, so a composed file says so.
    shared: usize,
    changed: Option<String>,
    bytes: Option<u64>,
    kept: Vec<Backup>,
    /// The documents that hold this file back, by title.
    held_by: Vec<String>,
    /// Held until the person chooses which document writes it here.
    clash: bool,
    theirs: Option<TheirsSaid>,
    readers: Vec<String>,
    folder: String,
    lines: Vec<super::agents_sync::Line>,
    cut: bool,
    file_print: Option<String>,
}

#[derive(serde::Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct TheirsSaid {
    unit: String,
    kept: bool,
}

#[derive(serde::Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct AgentDoc {
    kind: &'static str,
    level: String,
    named: Option<String>,
    name: String,
    label: String,
    code: bool,
    /// Sync is off for the whole AGENTS folder, so no single assistant can be turned back on here.
    folder_off: bool,
    called: Named,
    /// Documents that would write the same file here: the person chooses which one does.
    rivals: Vec<Named>,
    /// Whether this computer writes it, and if not, why: the person's choice or approval waits.
    here: &'static str,
    /// The words the card was drawn from, so an approval names the text the person saw.
    print: String,
    places: Vec<Place>,
    /// An assistant's change waiting beside the approved text, shown as a comparison.
    proposal: Option<Box<super::agent_proposals::Proposal>>,
    /// Words waiting for the person's approval: what changed since the last approval, and whose hand wrote them.
    agreeing: Option<Box<Agreeing>>,
    /// When the file and the document both changed: whose hand wrote the document's side, and through which agent.
    wrote: Option<Wrote>,
    own: agents::OwnFront,
    missed: Vec<String>,
    unasked: Vec<String>,
    absent: Vec<String>,
    copy_to: Vec<String>,
    clipboard: bool,
}

#[derive(serde::Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Agreeing {
    hand: agents::Hand,
    approved: &'static str,
    lines: Vec<super::agents_sync::Line>,
}

fn agreeing_of(session: &Session, file: &str, body: &str) -> Option<Box<Agreeing>> {
    let kept = session.state.docs.values().find(|one| one.file == file)?;
    let said = agents::agreeing(
        &session.state,
        session.paths.data(),
        kept,
        body,
        session.store.device(),
    );
    let (approved, lines) = match said.approved {
        agents::Approved::Never => ("never", Vec::new()),
        agents::Approved::Elsewhere => ("elsewhere", Vec::new()),
        agents::Approved::Kept(was) => (
            "kept",
            super::agents_sync::compared(was.as_bytes(), body.as_bytes()),
        ),
    };
    Some(Box::new(Agreeing {
        hand: said.hand,
        approved,
        lines,
    }))
}

#[derive(serde::Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Wrote {
    hand: agents::Hand,
    via: Option<String>,
    at: Option<String>,
}

fn wrote_of(session: &Session, file: &str, body: &str) -> Option<Wrote> {
    let kept = session.state.docs.values().find(|one| one.file == file)?;
    let hand = agents::hand(
        &session.state,
        session.paths.data(),
        kept,
        body,
        session.store.device(),
    );
    Some(Wrote {
        hand,
        via: (hand == agents::Hand::Agent)
            .then(|| kept.wrote_via.clone())
            .flatten(),
        at: kept.wrote.map(|at| at.to_string()),
    })
}

pub(crate) fn named(id: &str) -> String {
    assistant(id)
        .map(|one| one.name)
        .or_else(|| crate::wiring::skill_readers::reader_name(id))
        .map_or_else(|| id.to_string(), str::to_string)
}

pub(crate) fn said(standing: Standing, piece: usize) -> Said {
    match standing {
        Standing::UpToDate | Standing::Agreed => Said::Synced,
        Standing::Write | Standing::Wrote => Said::Pending,
        Standing::Held | Standing::Foreign { .. } => Said::Held,
        Standing::Unproven => Said::Unproven,
        Standing::Outside { now, piece: traced } => Said::Outside {
            mine: traced == Some(piece),
            gone: now.is_none(),
        },
        Standing::Both { .. } => Said::Both,
        Standing::Off => Said::Off,
        Standing::NoConsent => Said::NoConsent,
        Standing::Empty => Said::Empty,
        Standing::Linked => Said::Linked,
        Standing::Broken {
            why: agents::Refused::Fronted,
            ..
        } => Said::Fronted,
        Standing::Broken { why, .. } => Said::Broken {
            why: why.to_string(),
        },
        Standing::Unreadable(why) => Said::Unreadable { why },
    }
}

fn bytes_at(at: &Path) -> Option<u64> {
    std::fs::metadata(at).ok().map(|one| one.len())
}

fn changed_at(at: &Path) -> Option<String> {
    let when = std::fs::metadata(at).ok()?.modified().ok()?;
    jiff::Timestamp::try_from(when)
        .ok()
        .map(|one| one.to_string())
}

struct Against {
    lines: Vec<super::agents_sync::Line>,
    cut: bool,
    file_print: Option<String>,
}

fn against(target: &Target, standing: Option<&Standing>) -> Against {
    let none = || Against {
        lines: Vec::new(),
        cut: false,
        file_print: None,
    };
    let now = match standing {
        Some(Standing::Outside { now: Some(now), .. } | Standing::Both { now }) => now,
        _ => return none(),
    };
    let Ok(wanted) = agents::wanted(target) else {
        return none();
    };
    Against {
        lines: super::agents_sync::compared(&wanted, now),
        cut: super::agents_sync::too_long(&wanted) || super::agents_sync::too_long(now),
        file_print: Some(attach::printed(now)),
    }
}

pub(crate) fn place(data: &Path, ledger: &Ledger, target: &Target, piece: usize) -> Place {
    let unled_here = lead_of(target).is_some_and(|lead| unled(ledger, &lead));
    let standing = (!unled_here).then(|| agents::standing(ledger, target));
    let Against {
        lines,
        cut,
        file_print,
    } = against(target, standing.as_ref());
    Place {
        assistant: target.assistant.clone(),
        named: named(&target.assistant),
        at: target.at.to_string_lossy().into_owned(),
        lines,
        cut,
        file_print,
        said: standing.map_or(Said::Unled, |standing| said(standing, piece)),
        shared: target.pieces.len(),
        changed: changed_at(&target.at),
        bytes: bytes_at(&target.at),
        held_by: Vec::new(),
        clash: false,
        theirs: None,
        readers: Vec::new(),
        folder: String::new(),
        kept: agents::kept(data, &target.at)
            .into_iter()
            .map(|one| Backup {
                n: one.n,
                bytes: one.bytes,
                pinned: one.pinned,
            })
            .collect(),
    }
}

fn theirs_said(ledger: &Ledger, card: &agents::Card, target: &Target) -> Option<TheirsSaid> {
    let (unit, stands) =
        crate::wiring::agents::theirs_of(ledger, card, &target.at, &target.assistant)?;
    Some(TheirsSaid {
        unit: unit.to_string_lossy().into_owned(),
        kept: stands == crate::wiring::agents::Theirs::Kept,
    })
}

/// The files a document is written into, each with where the document stands among its pieces.
pub(crate) fn placed_for(file: &str, all: Vec<Placed>) -> Vec<(Target, usize)> {
    all.into_iter()
        .filter_map(|one| {
            let piece = one.files.iter().position(|named| named == file)?;
            Some((one.target, piece))
        })
        .collect()
}

fn ledger(data: &Path) -> Ledger {
    Ledger::open(data, &tisty_core::machine::here().unwrap_or_default())
}

struct Opened {
    card: Card,
    body: String,
    print: String,
    gate: agents::Gate,
    label: String,
    data: PathBuf,
    ledger: Ledger,
    rivals: BTreeSet<String>,
    stance: Stance,
    here: Seen,
    places: Vec<(Target, usize)>,
}

// Words approved here that still wait say so, or approving would read as applying.
fn here_word(seen: Seen, agreed_here: bool, stance: Stance) -> &'static str {
    match seen {
        Seen::Admitted if stance == Stance::Asks => "contested",
        Seen::Admitted if stance == Stance::Aside => "aside",
        Seen::Admitted => "applied",
        Seen::WaitingHere if agreed_here => "approvedWaiting",
        Seen::WaitingHere => "waiting",
        Seen::DeclinedHere => "declined",
        Seen::NotAgreed => "notAgreed",
        Seen::PlacedByAgent => "placedByAgent",
        Seen::OtherComputersMemory => "otherMemory",
        Seen::OtherComputer => "otherComputer",
        Seen::Apart => "apart",
        Seen::Away | Seen::Plain | Seen::Unread => "away",
        Seen::HookWaiting => "hookWaiting",
        Seen::HookRegistered => "hookRegistered",
    }
}

fn agreed_here(session: &Session, file: &str) -> bool {
    session
        .state
        .docs
        .values()
        .find(|one| one.file == file)
        .is_some_and(|kept| kept.agreed_by.as_ref() == Some(session.store.device()))
}

// Only a document in AGENTS is written anywhere; elsewhere its card is a property like any other.
fn opened(
    session: &Session,
    homes: Option<&Homes>,
    machine: &str,
    file: &str,
) -> Answer<Option<Opened>> {
    let bodies = super::agents_sync::bodies(session);
    let Some((card, label, body)) = bodies
        .iter()
        .find(|(one, _)| one == file)
        .and_then(|(_, body)| Some((Card::of(body)?, agents::shown(body)?.label, body.clone())))
    else {
        return Ok(None);
    };
    let data = session.paths.data().to_path_buf();
    let ledger = Ledger::open(&data, machine);
    let gate = super::agents_sync::gated(session, &ledger);
    let here = gate.seen(file).unwrap_or(Seen::Away);
    let all = match homes {
        Some(homes) => targets(homes, &gate, &ledger),
        None => Vec::new(),
    };
    let rivals = homes
        .map(|homes| sides(homes, &gate, file).rival_files())
        .unwrap_or_default();
    let stance = homes.map_or(Stance::Goes, |homes| stance(homes, &gate, &ledger, file));
    let twins = crate::wiring::shared_skills::twins_of(&gate, file);
    let places = std::iter::once(file)
        .chain(twins.iter().map(String::as_str))
        .map(|one| placed_for(one, all.clone()))
        .find(|found| !found.is_empty())
        .unwrap_or_default();
    Ok(Some(Opened {
        card,
        print: docs::print_of_text(&body),
        body,
        label,
        data,
        ledger,
        gate,
        rivals,
        stance,
        here,
        places,
    }))
}

fn one_place(session: &Session, file: &str, at: &str) -> Answer<(PathBuf, Target, usize)> {
    let machine = tisty_core::machine::here().unwrap_or_default();
    let opened = opened(session, Homes::here().as_ref(), &machine, file)?
        .ok_or_else(|| Refusal::of("agentNoCard"))?;
    let (target, piece) = opened
        .places
        .into_iter()
        .find(|(target, _)| target.at.to_string_lossy() == at)
        .ok_or_else(|| Refusal::of("agentNoPlace"))?;
    Ok((opened.data, target, piece))
}

/// What Tisty kept of each file this document is written to here, found the way restoring finds it.
pub(crate) fn kept_for(
    session: &Session,
    file: &str,
) -> Answer<Vec<super::agent_history::FileKept>> {
    let machine = tisty_core::machine::here().unwrap_or_default();
    kept_here(session, Homes::here().as_ref(), &machine, file)
}

pub(crate) fn kept_here(
    session: &Session,
    homes: Option<&Homes>,
    machine: &str,
    file: &str,
) -> Answer<Vec<super::agent_history::FileKept>> {
    let Some(opened) = opened(session, homes, machine, file)? else {
        return Ok(Vec::new());
    };
    Ok(opened
        .places
        .iter()
        .map(|(target, _)| super::agent_history::FileKept {
            at: target.at.to_string_lossy().into_owned(),
            named: named(&target.assistant),
            kept: agents::kept(&opened.data, &target.at),
        })
        .collect())
}

#[derive(serde::Serialize, Debug)]
#[serde(untagged)]
pub enum Told {
    Card(Option<Box<AgentDoc>>),
    Text(Option<String>),
}

fn carded(card: Option<AgentDoc>) -> Told {
    Told::Card(card.map(Box::new))
}

/// What «New rule» under Global › Rules › an agent starts with: that agent's rule for all computers, under a name none of them takes yet.
pub(crate) fn rule_for_all(session: &Session, level: &str) -> Option<String> {
    let level = assistant(level)?.id;
    // With one rules file the scopes share it and the person chooses; otherwise a name any computer uses would clash there.
    let shared_file = crate::wiring::agents::single_rule(level).is_some();
    let address = |name: &str| format!("{level}/{}/{name}", agents::Kind::Rule.word());
    let taken: BTreeSet<String> = super::agents_sync::bodies(session)
        .iter()
        .filter_map(|(_, body)| Card::of(body))
        .filter(|card| !shared_file || card.computer.is_none())
        .map(|card| card.address())
        .collect();
    let name = crate::wiring::agents::fresh_rule(level, |name| taken.contains(&address(name)))?;
    agents::doc_of(level, agents::Kind::Rule, &name, b"").ok()
}

// An agent that reads one rules file has one for all at most: once it exists, «New rule» opens it.
fn rule_of_all(session: &Session, level: &str) -> Option<docs::Doc> {
    let main = crate::wiring::agents::single_rule(level)?;
    let address = format!("{level}/{}/{main}", agents::Kind::Rule.word());
    super::agents_sync::bodies(session)
        .into_iter()
        .find(|(_, body)| {
            Card::of(body).is_some_and(|card| card.computer.is_none() && card.address() == address)
        })
        .map(|(id, body)| docs::Doc {
            title: docs::titled(&body),
            id,
        })
}

/// «New rule» under Global › Rules › an agent: made in Global, approved as it starts, for all computers.
pub(crate) fn rule_made(session: &mut Session, level: &str) -> Answer<docs::Doc> {
    let Some(seed) = rule_for_all(session, level) else {
        return rule_of_all(session, level).ok_or_else(|| Refusal::of("agentNoPlace"));
    };
    let global = global_made(session)?;
    super::papers::made_with(session, Some(global), None, &seed)
}

pub(crate) fn global_made(session: &mut Session) -> Answer<tisty_core::model::FolderId> {
    let root =
        super::agents_sync::root_of(&session.state).ok_or_else(|| Refusal::of("noSuchFolder"))?;
    // Global put away is asked about as it is, never made a second time beside it.
    let kept = session
        .state
        .folders
        .values()
        .find(|one| {
            one.parent == Some(root)
                && one.computer.is_none()
                && one.name == crate::wiring::agents::GLOBAL_FOLDER
        })
        .map(|one| one.id);
    let global = match kept {
        Some(at) => at,
        None => {
            let mut ops = Vec::new();
            let at = agents::room(
                &session.state,
                &mut ops,
                root,
                crate::wiring::agents::GLOBAL_FOLDER,
            );
            session
                .commit_all(ops)
                .map_err(|e| crate::or_behind(&e, Refusal::about("cannotWrite", e.to_string())))?;
            at
        }
    };
    crate::folder_open(&session.state, global, true)?;
    super::placing::may_make(
        session,
        Some(global),
        None,
        tisty_core::api::documents::places::Making::Doc,
    )?;
    Ok(global)
}

#[tauri::command(async)]
pub fn agent_rule_new(
    session: tauri::State<'_, Mutex<Session>>,
    level: String,
) -> Answer<docs::Doc> {
    let mut session = held(&session);
    match level == agents::GLOBAL {
        true => super::agent_rule_copy::global_rule_made(
            &mut session,
            &tisty_core::machine::here().unwrap_or_default(),
        ),
        false => rule_made(&mut session, &level),
    }
}

/// The card of a document, or, given a file and something to do there, what doing it gives back.
#[tauri::command(async)]
pub fn agent_doc(
    session: tauri::State<'_, Mutex<Session>>,
    file: String,
    at: Option<String>,
    asked: Option<Asked>,
) -> Answer<Told> {
    super::agents_sync::joined_here(&mut held(&session))?;
    match (at, asked) {
        (_, Some(Asked::Take { here })) => taken_here(&session, &file, here).map(carded),
        (_, Some(Asked::Leave)) => left(&session, &file).map(carded),
        (_, Some(Asked::Agree { print })) => agreed(&session, &file, &print).map(carded),
        (_, Some(Asked::Approve { print, over })) => settled(&session, &file, |one| {
            super::agent_proposals::approve(one, &file, &print, &over)
        }),
        (_, Some(Asked::Settle)) => settled(&session, &file, |one| {
            super::agents_homes::moved_here(one, std::slice::from_ref(&file))
        }),
        (_, Some(Asked::Discard { print })) => settled(&session, &file, |one| {
            super::agent_proposals::discard(one, &file, &print)
        }),
        (Some(at), Some(asked)) => done_at(&session, &file, &at, asked).map(Told::Text),
        _ => card(&session, &file).map(carded),
    }
}

fn settled(
    session: &Mutex<Session>,
    file: &str,
    then: impl FnOnce(&mut Session) -> Answer<()>,
) -> Answer<Told> {
    let machine = tisty_core::machine::here().unwrap_or_default();
    {
        let mut one = held(session);
        then(&mut one)?;
        if let Some(homes) = Homes::here() {
            let mut ledger = Ledger::open(one.paths.data(), &machine);
            super::agents_sync::round_now(&one, &homes, &mut ledger);
        }
    }
    card(session, file).map(carded)
}

fn taken_here(session: &Mutex<Session>, file: &str, here: bool) -> Answer<Option<AgentDoc>> {
    let machine = tisty_core::machine::here().unwrap_or_default();
    take_here(&held(session), Homes::here().as_ref(), &machine, file, here)?;
    card(session, file)
}

// A copy that could not be taken away is said, after everything else was done.
fn left(session: &Mutex<Session>, file: &str) -> Answer<Option<AgentDoc>> {
    let homes = super::agents_sync::homes()?;
    let machine = tisty_core::machine::here().unwrap_or_default();
    let untaken = super::agents_drop::left_here(&held(session), &homes, &machine, file)?;
    if let Some(first) = untaken.first() {
        let at: Vec<&str> = untaken.iter().map(|one| one.at.as_str()).collect();
        return Err(Refusal::about(first.refusal.code, at.join(", ")));
    }
    card(session, file)
}

fn agreed(session: &Mutex<Session>, file: &str, print: &str) -> Answer<Option<AgentDoc>> {
    let machine = tisty_core::machine::here().unwrap_or_default();
    agree(
        &mut held(session),
        Homes::here().as_ref(),
        &machine,
        file,
        print,
    )?;
    card(session, file)
}

pub(crate) fn take_here(
    session: &Session,
    homes: Option<&Homes>,
    machine: &str,
    file: &str,
    here: bool,
) -> Answer<()> {
    let data = session.paths.data();
    let mut ledger = Ledger::open(data, machine);
    match homes {
        Some(homes) => {
            let gate = super::agents_sync::gated(session, &ledger);
            super::agents_homes::chosen(session, &mut ledger, &gate, homes, file, here);
        }
        None => ledger.take(file, here),
    }
    ledger.take_rule(file, here);
    ledger.keep(data).map_err(refused)?;
    if let Some(homes) = homes {
        super::agents_sync::round_now(session, homes, &mut ledger);
    }
    Ok(())
}

// Only the words the person was shown become theirs, so they may reach the agents' files.
pub(crate) fn agree(
    session: &mut Session,
    homes: Option<&Homes>,
    machine: &str,
    file: &str,
    print: &str,
) -> Answer<()> {
    let body = docs::read(&session.paths.docs(), file)
        .map_err(|e| Refusal::about("cannotWrite", e.to_string()))?;
    if docs::print_of_text(&body) != print {
        return Err(Refusal::of("agentDocChanged"));
    }
    super::agents_homes::read_here(session, file)?;
    let hand = crate::signing(&session.state);
    session.retell_written(file, &body, hand);
    if let Some(homes) = homes {
        let mut ledger = Ledger::open(session.paths.data(), machine);
        super::agents_sync::round_now(session, homes, &mut ledger);
    }
    Ok(())
}

fn held_by(
    state: &tisty_core::State,
    gate: &agents::Gate,
    ledger: &Ledger,
    target: &Target,
) -> Vec<String> {
    ledger
        .applied_at(&target.at)
        .filter(|file| gate.held(file))
        .map(|file| titled(state, file))
        .collect()
}

fn titled(state: &tisty_core::State, file: &str) -> String {
    state
        .docs
        .values()
        .find(|one| one.file == file)
        .and_then(|one| one.title.clone())
        .unwrap_or_else(|| file.to_string())
}

/// A document by its title and whose it is, so two of the same title still read apart.
#[derive(serde::Serialize, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Named {
    title: String,
    of: Scope,
}

fn named_doc(session: &Session, file: &str) -> Named {
    let state = &session.state;
    let computer = state
        .docs
        .values()
        .find(|one| one.file == file)
        .and_then(|one| agents::computer_of(state, one.folder));
    Named {
        title: titled(state, file),
        of: scope(session, computer.as_ref()),
    }
}

fn card(session: &Mutex<Session>, file: &str) -> Answer<Option<AgentDoc>> {
    let machine = tisty_core::machine::here().unwrap_or_default();
    let mut session = held(session);
    session.reload()?;
    super::agents_sync::joined_here(&mut session)?;
    card_of(&session, Homes::here().as_ref(), &machine, file)
}

pub(crate) fn card_of(
    session: &Session,
    homes: Option<&Homes>,
    machine: &str,
    file: &str,
) -> Answer<Option<AgentDoc>> {
    let Some(opened) = opened(session, homes, machine, file)? else {
        return Ok(None);
    };
    let ledger = &opened.ledger;
    let card = opened.card;
    let stands = homes.map(|homes| (homes, stands(homes, &opened.gate, ledger)));
    let reach = homes.map_or_else(crate::wiring::agents::Reach::default, |homes| {
        crate::wiring::agents::reach(homes, opened.gate.readers(), &card)
    });
    let names = |ids: &[&str]| ids.iter().copied().map(named).collect::<Vec<String>>();
    let clash = |target: &Target| {
        target.held()
            && stands
                .as_ref()
                .is_some_and(|(homes, stands)| stands.asks_at(homes, &card, &target.at))
    };
    let mut doc = AgentDoc {
        wrote: None,
        proposal: super::agent_proposals::proposal_of(session, file, &opened.body)
            .filter(|_| opened.here != Seen::OtherComputer)
            .map(Box::new),
        agreeing: (opened.here == Seen::NotAgreed)
            .then(|| agreeing_of(session, file, &opened.body))
            .flatten(),
        own: agents::own_front(&opened.body),
        kind: card.kind.word(),
        named: (card.level != agents::GLOBAL).then(|| named(&card.level)),
        code: card.code(),
        folder_off: ledger.consented() && !ledger.syncs(""),
        called: named_doc(session, file),
        rivals: opened
            .rivals
            .iter()
            .map(|one| named_doc(session, one))
            .collect(),
        here: match crate::wiring::agents::room_of(&card.level) {
            Some(_) => here_word(opened.here, agreed_here(session, file), opened.stance),
            None => "newer",
        },
        print: opened.print,
        places: opened
            .places
            .iter()
            .map(|(target, piece)| Place {
                held_by: held_by(&session.state, &opened.gate, ledger, target),
                clash: clash(target),
                theirs: theirs_said(ledger, &card, target),
                readers: homes.map_or_else(Vec::new, |homes| {
                    crate::wiring::agents::readers_of(homes, &target.at, &target.assistant)
                        .into_iter()
                        .map(named)
                        .collect()
                }),
                folder: {
                    let folder = crate::wiring::agents::folder_of(&card, &target.at);
                    homes.map_or_else(
                        || folder.to_string_lossy().into_owned(),
                        |homes| crate::wiring::agents::shown_home(homes, folder),
                    )
                },
                ..place(&opened.data, ledger, target, *piece)
            })
            .collect(),
        copy_to: reach
            .missed
            .iter()
            .map(|id| id.to_string())
            .chain(
                opened
                    .places
                    .iter()
                    .map(|(target, _)| target.assistant.to_string())
                    .filter(|id| id == "copilot" && card.kind == agents::Kind::Rule),
            )
            .filter(|id| super::agent_rule_copy::COPIED_TO.contains(&id.as_str()))
            .collect::<BTreeSet<String>>()
            .into_iter()
            .collect(),
        clipboard: card.kind == agents::Kind::Rule && reach.missed.contains(&"cursor"),
        missed: names(&reach.missed),
        unasked: names(&reach.unasked),
        absent: names(&reach.absent),
        level: card.level,
        name: card.name,
        label: opened.label,
    };
    if doc.places.iter().any(|one| one.said == Said::Both) {
        doc.wrote = wrote_of(session, file, &opened.body);
    }
    Ok(Some(doc))
}

#[derive(serde::Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase", tag = "do")]
pub enum Asked {
    /// The document as the file now says it, written in through the core so its history keeps what it said.
    Bring {
        #[serde(default)]
        print: Option<String>,
        #[serde(default)]
        file: Option<String>,
    },
    /// What the file holds now, or one of its backups, as text to look at.
    Held {
        backup: Option<u64>,
    },
    Restore {
        backup: u64,
    },
    /// «Apply here» or «not on this computer», kept in this computer's ledger alone.
    Take {
        here: bool,
    },
    /// «Take it out of this computer» once applied: left here, and its untouched copies go with a backup.
    Leave,
    Agree {
        print: String,
    },
    /// The proposal the card showed, printed `print`, over the text it showed it against, printed `over`.
    Approve {
        print: String,
        over: String,
    },
    Discard {
        print: String,
    },
    /// For the computer of the folder it sits in, when its `agent:` line says another.
    Settle,
}

pub(crate) fn done(
    data: &Path,
    ledger: &Ledger,
    target: &Target,
    piece: usize,
    asked: &Asked,
) -> Answer<Option<String>> {
    match *asked {
        Asked::Held { backup: None } if !ledger.consented() => Err(Refused::NoConsent),
        Asked::Bring { .. } => agents::bring(ledger, target, piece).map(Some),
        Asked::Held { backup: Some(n) } => {
            agents::read_kept(data, &target.at, n).map(|bytes| Some(text(&bytes)))
        }
        Asked::Held { backup: None } => now(&target.at).map(|bytes| Some(text(&bytes))),
        Asked::Restore { backup } => agents::restore(data, ledger, target, backup).map(|()| None),
        Asked::Take { .. }
        | Asked::Leave
        | Asked::Agree { .. }
        | Asked::Approve { .. }
        | Asked::Discard { .. }
        | Asked::Settle => Ok(None),
    }
    .map_err(refused)
}

fn now(at: &Path) -> Result<Vec<u8>, Refused> {
    let meta = std::fs::symlink_metadata(at)?;
    if meta.file_type().is_symlink() {
        return Err(Refused::Linked);
    }
    if meta.len() > docs::READ_AT_MOST {
        return Err(Refused::TooBig);
    }
    Ok(std::fs::read(at)?)
}

fn still_reads(at: &Path, seen: &str) -> bool {
    now(at).is_ok_and(|bytes| attach::printed(&bytes) == seen)
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

fn done_at(session: &Mutex<Session>, file: &str, at: &str, asked: Asked) -> Answer<Option<String>> {
    let (data, target, piece) = one_place(&held(session), file, at)?;
    // What writes waits for any sync round, which writes the same files under the lock.
    let mut writing =
        matches!(asked, Asked::Restore { .. } | Asked::Bring { .. }).then(|| held(session));
    if let Asked::Bring {
        file: Some(seen), ..
    } = &asked
        && !still_reads(&target.at, seen)
    {
        return Err(Refusal::of("agentFileChangedSince"));
    }
    match (
        done(&data, &ledger(&data), &target, piece, &asked)?,
        writing.as_deref_mut(),
        &asked,
    ) {
        (Some(body), Some(session), Asked::Bring { print, .. }) => kept_in(
            session,
            Homes::here().as_ref(),
            Brought {
                file,
                body: &body,
                by: &target.assistant,
                seen: print.as_deref(),
            },
        ),
        (told, _, _) => Ok(told),
    }
}

// Brought words are written as the assistant whose file they come from, so the history keeps what the
// document said before, and a round settles the file at once.
pub(crate) struct Brought<'a> {
    pub(crate) file: &'a str,
    pub(crate) body: &'a str,
    pub(crate) by: &'a str,
    pub(crate) seen: Option<&'a str>,
}

pub(crate) fn kept_in(
    session: &mut Session,
    homes: Option<&Homes>,
    brought: Brought,
) -> Answer<Option<String>> {
    let Brought {
        file,
        body,
        by,
        seen,
    } = brought;
    let was = docs::read(&session.paths.docs(), file)
        .map_err(|e| Refusal::about("cannotWrite", e.to_string()))?;
    // Words written after the card was drawn are never brought over unseen.
    if seen.is_some_and(|seen| docs::print_of_text(&was) != seen) {
        return Err(Refusal::of("agentDocChanged"));
    }
    let body = agents::rendered(body)
        .and_then(|bytes| agents::brought(&was, &bytes))
        .unwrap_or_else(|_| body.to_string());
    if docs::unchanged(&was, &body) {
        return Err(Refusal::of("agentBringSame"));
    }
    let twins = crate::wiring::shared_skills::twins_of(
        &super::agents_sync::gated(session, &ledger(session.paths.data())),
        file,
    );
    super::agents_sync::rewritten_by(session, file, &body, Some(by.to_string()))?;
    super::agents_sync::rewritten_twins(session, &twins, file, &body, Some(by.to_string()))?;
    if let Some(homes) = homes {
        let mut ledger = ledger(session.paths.data());
        super::agents_sync::round_now(session, homes, &mut ledger);
    }
    Ok(None)
}

#[cfg(test)]
#[path = "agent_docs_test.rs"]
mod tests;
