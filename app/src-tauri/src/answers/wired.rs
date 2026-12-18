use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use tisty_core::api::syncing::agents::Ledger;

use super::agents::{Agent, agent_apart};
use crate::wiring::Bringer;
use crate::wiring::agents::Homes;
use crate::{Answer, Refusal, Session, held, waking, wiring};
use tisty_core::api::mcp::hook_ran;

// The plugin's and the extension's records are agent files, so they are read only after this computer's yes to Agents, to Tisty's skills or to that agent's records.
fn brought_here(session: &Mutex<Session>) -> BTreeSet<&'static str> {
    brought_with(&ledger_here(session), Homes::here)
}

pub(crate) fn brought_with(
    ledger: &Ledger,
    homes: impl FnOnce() -> Option<Homes>,
) -> BTreeSet<&'static str> {
    let readable = readable(ledger);
    match readable.is_empty() {
        true => BTreeSet::new(),
        false => homes()
            .map(|homes| wiring::hooks_brought(&homes, &readable))
            .unwrap_or_default(),
    }
}

// Only this computer's own folders hold the plugin and the extension Tisty reads; a WSL distro has its own.
pub(crate) fn marked(mut seen: Vec<wiring::Seen>, brought: &BTreeSet<&str>) -> Vec<wiring::Seen> {
    for one in seen.iter_mut().filter(|one| one.place.is_none()) {
        let by = brought.contains(one.id.as_str());
        if let Some(hooks) = one.hooks.as_mut().filter(|_| wiring::brings(&one.id)) {
            hooks.plugged = by;
        }
        one.by_plugin = by && wiring::plugin_connects(&one.id);
    }
    seen
}

// Looking without a click never opens the plugin's or the extension's records, so whether they bring hooks is not known here.
pub(crate) fn unasked(mut seen: Vec<wiring::Seen>) -> Vec<wiring::Seen> {
    for one in &mut seen {
        let brings = wiring::brings(&one.id);
        if let Some(hooks) = one.hooks.as_mut().filter(|_| brings) {
            hooks.plugin_unknown = true;
        }
    }
    seen
}

pub(crate) fn stamped(mut seen: Vec<wiring::Seen>, cache: &Path) -> Vec<wiring::Seen> {
    for one in seen.iter_mut().filter(|one| one.place.is_none()) {
        if let Some(hooks) = one.hooks.as_mut() {
            hooks.ran = hook_ran::last(cache, &one.id);
        }
    }
    seen
}

fn cache_here(session: &Mutex<Session>) -> PathBuf {
    held(session).paths.cache().to_path_buf()
}

fn shown(session: &Mutex<Session>, seen: Vec<wiring::Seen>) -> Vec<wiring::Seen> {
    stamped(marked(seen, &brought_here(session)), &cache_here(session))
}

// It waits on the session while a round runs, so it never holds the window's thread.
#[tauri::command(async)]
pub fn wiring(session: tauri::State<'_, Mutex<Session>>) -> Vec<wiring::Seen> {
    shown(&session, wiring::seen())
}

#[derive(serde::Serialize)]
pub struct Watched {
    agent: Agent,
    seen: Option<Vec<wiring::Seen>>,
}

// Asked for with nobody looking at the agents, so a closed door means none of their files is opened.
#[tauri::command(async)]
pub fn wiring_watched(session: tauri::State<'_, Mutex<Session>>) -> Watched {
    let agent = agent_apart(&session);
    let seen = agent
        .on
        .then(|| stamped(unasked(wiring::seen()), &cache_here(&session)));
    Watched { agent, seen }
}

#[tauri::command(async)]
pub fn hooks_round(session: tauri::State<'_, Mutex<Session>>) -> Vec<wiring::Refreshed> {
    round_here(&session)
}

pub(crate) fn round_here(session: &Mutex<Session>) -> Vec<wiring::Refreshed> {
    match agent_apart(session).on {
        true => wiring::hooks_round(&readable(&ledger_here(session)), skill_use(session)),
        false => Vec::new(),
    }
}

fn readable(ledger: &Ledger) -> BTreeSet<&'static str> {
    let all = ledger.consented() || ledger.tisty_skills();
    wiring::bringers()
        .filter(|id| all || ledger.reads_records(id))
        .collect()
}

fn records_read(session: &Mutex<Session>, id: &str, allowed: bool) {
    if !wiring::brings(id) {
        return;
    }
    let data = held(session).paths.data().to_path_buf();
    let machine = tisty_core::machine::here().unwrap_or_default();
    let mut ledger = Ledger::open(&data, &machine);
    if ledger.reads_records(id) == allowed || !ledger.named() {
        return;
    }
    ledger.read_records(id, allowed);
    let _ = ledger.keep(&data);
}

fn skill_use(session: &Mutex<Session>) -> bool {
    held(session).config.skill_use()
}

pub(crate) fn ledger_here(session: &Mutex<Session>) -> Ledger {
    let data = held(session).paths.data().to_path_buf();
    let machine = tisty_core::machine::here().unwrap_or_default();
    Ledger::open(&data, &machine)
}

// The distros the person already looked into, read only while the door is open.
#[tauri::command(async)]
pub fn wsl_watched(
    session: tauri::State<'_, Mutex<Session>>,
    names: Vec<String>,
) -> Vec<wiring::Seen> {
    match agent_apart(&session).on {
        true => wiring::seen_in_running(&names),
        false => Vec::new(),
    }
}

#[tauri::command(async)]
pub fn wiring_known() -> Vec<wiring::Seen> {
    wiring::known()
}

#[tauri::command]
pub fn wsl_distros() -> Vec<String> {
    wiring::distros()
}

#[derive(serde::Serialize)]
pub struct InDistro {
    distro: wiring::Distro,
    seen: Vec<wiring::Seen>,
}

/// Reading a distro's files starts it, so it is looked into only when the person asks.
#[tauri::command(async)]
pub fn wsl_seen(name: String) -> Answer<InDistro> {
    if wiring::alias_off() {
        return Err(Refusal::of("aliasOff"));
    }
    let (distro, seen) =
        wiring::seen_in_distro(&name).ok_or_else(|| Refusal::about("wslUnread", name))?;
    Ok(InDistro { distro, seen })
}

#[tauri::command(async)]
pub fn wire(session: tauri::State<'_, Mutex<Session>>, id: String) -> Answer<Vec<wiring::Seen>> {
    let done = wiring::wire(&id);
    if wiring::plugin_connects(&id) && read_well(&done) {
        records_read(&session, &id, true);
    }
    done.map(|seen| shown(&session, seen))
        .map_err(connect_stuck)
}

fn connect_stuck(why: wiring::Stuck) -> Refusal {
    match why {
        wiring::Stuck::PluginUnread(Bringer::Plugin, at) => Refusal::about("wiredRecordUnread", at),
        other => stuck(other),
    }
}

fn read_well<T>(done: &Result<T, wiring::Stuck>) -> bool {
    matches!(
        done,
        Ok(_) | Err(wiring::Stuck::Plugged(_) | wiring::Stuck::Connected)
    )
}

#[tauri::command(async)]
pub fn unwire(session: tauri::State<'_, Mutex<Session>>, id: String) -> Answer<Vec<wiring::Seen>> {
    let done = wiring::unwire(&id);
    if done.is_ok() {
        records_read(&session, &id, false);
    }
    done.map(|seen| shown(&session, seen)).map_err(stuck)
}

#[tauri::command(async)]
pub fn leave_to_plugin(
    session: tauri::State<'_, Mutex<Session>>,
    id: String,
) -> Answer<Vec<wiring::Seen>> {
    let done = wiring::leave_to_plugin(&id);
    if done.is_ok() {
        records_read(&session, &id, true);
    }
    done.map(|seen| shown(&session, seen)).map_err(stuck)
}

#[tauri::command(async)]
pub fn records_forget(session: tauri::State<'_, Mutex<Session>>, id: String) -> Vec<wiring::Seen> {
    records_read(&session, &id, false);
    shown(&session, wiring::seen())
}

#[tauri::command(async)]
pub fn hook(session: tauri::State<'_, Mutex<Session>>, id: String) -> Answer<Vec<wiring::Seen>> {
    let done = wiring::hook(&id, skill_use(&session));
    if read_well(&done) {
        records_read(&session, &id, true);
    }
    done.map(|seen| shown(&session, seen)).map_err(stuck)
}

#[tauri::command(async)]
pub fn unhook(session: tauri::State<'_, Mutex<Session>>, id: String) -> Answer<Vec<wiring::Seen>> {
    wiring::unhook(&id)
        .map(|seen| shown(&session, seen))
        .map_err(stuck)
}

#[derive(serde::Serialize)]
pub struct Mended {
    seen: Vec<wiring::Seen>,
    connection: Option<Refusal>,
    hooks: Option<Refusal>,
}

#[tauri::command(async)]
pub fn mend(
    session: tauri::State<'_, Mutex<Session>>,
    id: String,
    ask: wiring::Mend,
) -> Answer<Mended> {
    let done = wiring::mend(&id, &ask).map_err(stuck)?;
    if !matches!(done.hooks, Some(wiring::Stuck::PluginUnread(..))) {
        records_read(&session, &id, true);
    }
    Ok(Mended {
        seen: shown(&session, done.seen),
        connection: done.connection.map(stuck),
        hooks: done.hooks.map(stuck),
    })
}

pub(crate) fn stuck(why: wiring::Stuck) -> Refusal {
    match why {
        wiring::Stuck::NoSuch => Refusal::of("noSuchAgent"),
        wiring::Stuck::Shut => Refusal::of("wslShut"),
        wiring::Stuck::AliasOff => Refusal::of("aliasOff"),
        wiring::Stuck::Unread(at) => Refusal::about("settingsUnread", at),
        wiring::Stuck::Moved(at) => Refusal::about("settingsMoved", at),
        wiring::Stuck::Plugged(Bringer::Plugin) => Refusal::of("hooksByPlugin"),
        wiring::Stuck::Plugged(Bringer::Extension) => Refusal::of("hooksByExtension"),
        wiring::Stuck::Unplugged(Bringer::Plugin) => Refusal::of("hooksNotByPlugin"),
        wiring::Stuck::Unplugged(Bringer::Extension) => Refusal::of("hooksNotByExtension"),
        wiring::Stuck::Connected => Refusal::of("wiredByPlugin"),
        wiring::Stuck::PluginUnread(Bringer::Plugin, at) => Refusal::about("hooksRecordUnread", at),
        wiring::Stuck::PluginUnread(Bringer::Extension, at) => {
            Refusal::about("hooksExtensionUnread", at)
        }
        wiring::Stuck::HooksApart(at) => Refusal::about("hooksApart", at),
        wiring::Stuck::HooksPuzzling(at) => Refusal::about("hooksPuzzling", at),
        wiring::Stuck::Puzzling(at) => Refusal::about("settingsPuzzling", at),
        wiring::Stuck::Unfixable(at) => Refusal::about("settingsUnfixable", at),
        wiring::Stuck::Unborn(at) => Refusal::about("settingsUnborn", at),
        wiring::Stuck::Cannot(why) => Refusal::about("cannotWrite", why),
        wiring::Stuck::Linked(at) => Refusal::about("copilotLinked", at),
    }
}

#[tauri::command]
pub fn waking() -> waking::Waking {
    waking::waking()
}

#[tauri::command]
pub fn wake_for(wanted: bool) -> Answer<waking::Waking> {
    waking::wake(wanted).map_err(|e| Refusal::about("cannotWrite", e.to_string()))
}

#[derive(Debug, PartialEq, Eq)]
pub enum WakeOffer {
    Not,
    Ask(waking::Waking),
    Settled,
}

pub fn wake_offer(
    asked: bool,
    reminded: bool,
    looked: impl FnOnce() -> waking::Waking,
) -> WakeOffer {
    if asked || !reminded {
        return WakeOffer::Not;
    }
    let now = looked();
    match (now.offered, now.wakes) {
        (true, false) if now.theirs => WakeOffer::Not,
        (true, false) => WakeOffer::Ask(now),
        (true, true) => WakeOffer::Settled,
        (false, _) => WakeOffer::Not,
    }
}

pub fn reminded(state: &tisty_core::State) -> bool {
    state
        .tasks
        .values()
        .any(|task| task.status == tisty_core::model::Status::Open && !task.reminders.is_empty())
}

// Asking the machine can wait on Windows, so it is done off the window's thread and without holding the session.
#[tauri::command(async)]
pub fn wake_due(session: tauri::State<'_, Mutex<Session>>) -> Answer<Option<waking::Waking>> {
    let (asked, reminded) = {
        let session = held(&session);
        (
            session.config.asked_to_wake == Some(true),
            reminded(&session.state),
        )
    };
    match wake_offer(asked, reminded, waking::waking) {
        WakeOffer::Ask(now) => Ok(Some(now)),
        WakeOffer::Settled => held(&session)
            .keep(|c| c.asked_to_wake = Some(true))
            .map(|()| None),
        WakeOffer::Not => Ok(None),
    }
}

#[tauri::command]
pub fn wake_asked(session: tauri::State<'_, Mutex<Session>>) -> Answer<()> {
    held(&session).keep(|c| c.asked_to_wake = Some(true))
}

// The offer may have been read before the welcome turned starting on, so a no turns off this copy's own entry, and only one that wakes.
pub fn declined(
    looked: impl FnOnce() -> waking::Waking,
    off: impl FnOnce() -> std::io::Result<waking::Waking>,
) -> std::io::Result<()> {
    match looked().wakes {
        true => off().map(|_| ()),
        false => Ok(()),
    }
}

#[tauri::command(async)]
pub fn wake_declined(session: tauri::State<'_, Mutex<Session>>) -> Answer<()> {
    // The answer is kept even when the machine refused it, so the same card does not come back.
    let off = declined(waking::waking, || waking::wake(false));
    held(&session).keep(|c| c.asked_to_wake = Some(true))?;
    off.map_err(|e| Refusal::about("cannotWrite", e.to_string()))
}

#[cfg(test)]
#[path = "wired_test.rs"]
mod tests;
