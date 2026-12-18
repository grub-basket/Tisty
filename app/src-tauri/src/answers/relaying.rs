use std::collections::BTreeSet;
use std::sync::Mutex;

use tisty_core::api::tasks::relay::record::{Recent, Upstream};
use tisty_core::api::tasks::relay::{self, Computer, Here, Left};
use tisty_core::{Config, DeviceId, Event, Op, Paths, State, TaskId};

use crate::to_window::ToWindow;
use crate::{Answer, Refusal, Session, held};
use tisty_core::api::mcp::agent;

#[derive(Debug, PartialEq, Eq, serde::Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Place {
    Here,
    Named { name: String },
    Unknown,
}

#[derive(Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Row {
    pub task: String,
    pub title: String,
    pub list: Option<String>,
    pub at: String,
    pub client: Option<String>,
    pub place: Place,
    pub done: usize,
    pub all: usize,
    pub next: Option<String>,
    pub stale: bool,
    pub git: Option<Git>,
    pub pending: bool,
    pub old: bool,
    pub passed: bool,
}

/// What Pick up shows: the rows, and how many older or removed ones wait behind «Show older».
#[derive(Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Card {
    pub rows: Vec<Row>,
    pub older: usize,
}

#[derive(Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Git {
    pub branch: Option<String>,
    pub uncommitted: u32,
    pub ahead: u32,
    pub upstream: Upstream,
    pub checked: String,
    pub cut: Option<String>,
}

#[tauri::command(async)]
pub fn relay_card(session: tauri::State<'_, Mutex<Session>>, older: Option<bool>) -> Answer<Card> {
    let (paths, agents) = taken(&session)?;
    let events = relay::agents_events_newest_first(&paths, &agents);
    let session = held(&session);
    let ids = Ids::of(&session.config);
    let records = relay::record::recent(&paths, &session.state);
    let now = jiff::Timestamp::now();
    let card = rows(&session.state, ids.here(), &events, &records, now);
    Ok(match older.unwrap_or(false) {
        true => card,
        false => Card {
            rows: card.rows.into_iter().filter(|one| !one.old).collect(),
            older: card.older,
        },
    })
}

/// Brings a task the person took out back into Pick up, on every computer.
#[tauri::command(async)]
pub fn relay_show(
    app: tauri::AppHandle,
    session: tauri::State<'_, Mutex<Session>>,
    task: String,
) -> Answer<()> {
    let id: TaskId = task.parse().map_err(|_| Refusal::of("notATaskId"))?;
    {
        let mut session = held(&session);
        if session.state.relay_passed.contains_key(&id) {
            session.commit(Op::RelayShow { task: id })?;
        }
    }
    let _ = ToWindow::Stirred(None).everywhere(&app);
    Ok(())
}

/// Takes a task out of Pick up, on every computer, until an agent writes on it again.
#[tauri::command(async)]
pub fn relay_pass(
    app: tauri::AppHandle,
    session: tauri::State<'_, Mutex<Session>>,
    task: String,
    seen: String,
) -> Answer<()> {
    let id: TaskId = task.parse().map_err(|_| Refusal::of("notATaskId"))?;
    let seen: jiff::Timestamp = seen.parse().map_err(|_| Refusal::of("relayPassGone"))?;
    {
        let mut session = held(&session);
        if !session.state.tasks.contains_key(&id) {
            return Err(Refusal::of("relayPassGone"));
        }
        session.commit(Op::RelayPass { task: id, seen })?;
    }
    let _ = ToWindow::Stirred(None).everywhere(&app);
    Ok(())
}

#[tauri::command(async)]
pub fn relay_copy(session: tauri::State<'_, Mutex<Session>>, task: String) -> Answer<String> {
    let id: TaskId = task.parse().map_err(|_| Refusal::of("notATaskId"))?;
    let (paths, agents) = taken(&session)?;
    let events = relay::agents_events_newest_first(&paths, &agents);
    let session = held(&session);
    let ids = Ids::of(&session.config);
    handed(&paths, &session.state, ids.here(), &events, id)
        .ok_or_else(|| Refusal::of("relayNotLeft"))
}

fn taken(session: &Mutex<Session>) -> Answer<(Paths, BTreeSet<DeviceId>)> {
    let mut session = held(session);
    session.reload()?;
    Ok((session.paths.clone(), session.state.assistants.clone()))
}

struct Ids {
    agent: Option<DeviceId>,
    machine: DeviceId,
}

impl Ids {
    fn of(config: &Config) -> Self {
        Self {
            agent: config.agent_id.clone(),
            machine: config.device_id.clone(),
        }
    }

    fn here(&self) -> Here<'_> {
        Here {
            agent: self.agent.as_ref(),
            machine: Some(&self.machine),
        }
    }
}

/// Every row worth picking up, the recent ones first; in each part, this computer's and those
/// with something left in git come before the rest, newest first.
pub fn rows(
    state: &State,
    here: Here,
    events: &[Event],
    records: &[Recent],
    now: jiff::Timestamp,
) -> Card {
    let left = relay::open_tasks_left(state, events.iter(), usize::MAX);
    let sifted = relay::sift(state, left, now, |one| {
        records_of(state, here, one, records).any(pending)
    });
    let older = sifted.older.len() + sifted.passed.len();
    let mut all = ordered(state, here, &sifted.recent, records, false);
    all.extend(ordered(state, here, &sifted.older, records, true));
    let mut passed = ordered(state, here, &sifted.passed, records, true);
    for one in &mut passed {
        one.passed = true;
    }
    all.extend(passed);
    Card { rows: all, older }
}

fn ordered(state: &State, here: Here, left: &[Left], records: &[Recent], old: bool) -> Vec<Row> {
    let mut rows: Vec<Row> = left
        .iter()
        .filter_map(|one| row(state, here, one, records, old))
        .collect();
    rows.sort_by_key(|one| !(one.place == Place::Here || one.pending));
    rows
}

/// Something in git not yet safe on the remote: uncommitted changes, commits ahead of an upstream
/// that exists, or, on a branch that never had one, commits the remote's main branch does not hold.
/// A gone upstream was pushed and merged, so only its uncommitted changes count.
pub fn pending(record: &Recent) -> bool {
    record.uncommitted > 0 || (record.ahead > 0 && record.upstream != Upstream::Gone)
}

fn records_of<'r>(
    state: &State,
    here: Here,
    left: &Left,
    records: &'r [Recent],
) -> impl Iterator<Item = &'r Recent> {
    let on = here.computer(state, &left.by);
    let task = left.task;
    records
        .iter()
        .filter(move |one| one.task == Some(task) && one.computer == on)
}

fn record_of<'r>(
    state: &State,
    here: Here,
    left: &Left,
    records: &'r [Recent],
) -> Option<&'r Recent> {
    let on = here.computer(state, &left.by);
    records
        .iter()
        .find(|one| one.task == Some(left.task) && one.computer == on)
}

pub fn handed(
    paths: &Paths,
    state: &State,
    here: Here,
    events: &[Event],
    task: TaskId,
) -> Option<String> {
    let left = relay::open_tasks_left(state, events.iter(), usize::MAX)
        .into_iter()
        .find(|one| one.task == task)?;
    relay::handed(paths, state, here, &left)
}

fn row(state: &State, here: Here, left: &Left, records: &[Recent], old: bool) -> Option<Row> {
    let task = state.tasks.get(&left.task)?;
    let count = task.step_count();
    let record = record_of(state, here, left, records);
    Some(Row {
        task: left.task.to_string(),
        title: task.title.clone(),
        list: task
            .list
            .and_then(|id| state.lists.get(&id))
            .map(|list| list.name.clone()),
        at: left.at.to_string(),
        client: left.via.as_deref().map(agent::client_named),
        place: match here.computer(state, &left.by) {
            Computer::Here => Place::Here,
            Computer::Named(name) => Place::Named { name },
            Computer::Unknown => Place::Unknown,
        },
        done: count.done,
        all: count.all,
        next: relay::next_step(state, task).map(str::to_string),
        stale: task.stated_at.is_some() && relay::stale(state, task),
        git: record.map(git),
        pending: records_of(state, here, left, records).any(pending),
        old,
        passed: false,
    })
}

pub fn git(record: &Recent) -> Git {
    Git {
        branch: record.branch.clone(),
        uncommitted: record.uncommitted,
        ahead: record.ahead,
        upstream: record.upstream,
        checked: record.checked.to_string(),
        cut: record.open_turn.then(|| record.last.to_string()),
    }
}

#[cfg(test)]
#[path = "relaying_test.rs"]
mod tests;
