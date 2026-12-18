use std::collections::BTreeMap;

use tisty_core::model::TaskId;
use tisty_core::{Config, List, Paths, State};

use crate::row::Row;
use crate::summing::{self, Coming, Counted, Habit};
use crate::{Answer, View};
use tisty_core::api::mcp::agent;
use tisty_core::api::tasks::pace;
use tisty_core::api::tasks::standing;

#[derive(serde::Serialize, Debug, Clone, PartialEq, Eq)]
pub struct Whole {
    pub title: String,
    pub open: usize,
    pub closed: usize,
    /// Open but put out of sight: not shown, still let go when the whole is closed.
    pub away: usize,
    pub working: bool,
}

pub fn wholes(state: &State) -> BTreeMap<String, Whole> {
    let mut all: BTreeMap<TaskId, Whole> = BTreeMap::new();
    for part in state.tasks.values() {
        let Some(whole) = part.part_of.and_then(|id| state.tasks.get(&id)) else {
            continue;
        };
        let counted = all.entry(whole.id).or_insert_with(|| Whole {
            title: whole.title.clone(),
            open: 0,
            closed: 0,
            away: 0,
            working: whole.is_open() && !whole.folded() && whole.resolved.is_none(),
        });
        match (part.is_open(), part.folded()) {
            (true, true) => counted.away += 1,
            (true, false) => counted.open += 1,
            (false, false) => counted.closed += 1,
            (false, true) => {}
        }
    }
    all.into_iter()
        .map(|(id, one)| (id.to_string(), one))
        .collect()
}

#[derive(serde::Serialize)]
pub struct Snapshot {
    pub tasks: Vec<Row>,
    pub total: usize,
    pub soonest: std::collections::BTreeMap<String, Vec<Row>>,
    pub ahead: Vec<Coming>,
    pub routines: Vec<Habit>,
    pub lists: Vec<List>,
    pub shelved: Vec<List>,
    pub tags: Vec<Counted>,
    pub counts: std::collections::BTreeMap<String, usize>,
    pub locale: Option<String>,
    pub agents: std::collections::BTreeMap<String, String>,
    pub agent_tag: &'static str,
    pub hosts: std::collections::BTreeMap<String, String>,
    pub machines: std::collections::BTreeMap<String, String>,
    pub machine_here: String,
    pub clients: std::collections::BTreeMap<String, String>,
    pub wholes: std::collections::BTreeMap<String, Whole>,
    pub standings: std::collections::BTreeMap<String, standing::Standing>,
    pub paces: std::collections::BTreeMap<String, pace::Paced>,
    pub held_up: std::collections::BTreeMap<String, bool>,
}

/// What the window and the phone paint the tasks from: one column, its lists and its counts.
pub fn taken(
    state: &State,
    paths: &Paths,
    config: &Config,
    locale: Option<String>,
    view: Option<View>,
    today: jiff::civil::Date,
) -> Answer<Snapshot> {
    let wanted = view.as_ref().is_some_and(|one| one.soonest);
    let (tasks, total) = summing::a_column(state, view, today)?;
    let soonest = if wanted {
        summing::soonest_in(state, today)
    } else {
        Default::default()
    };
    let shown = || tasks.iter().chain(soonest.values().flatten()).copied();
    let standings = summing::standings(state, today, shown());
    let held_up = summing::held_up(paths, state, shown());
    let wholes = wholes(state);
    let paces = summing::paces(&wholes, today, tasks.iter().copied());

    Ok(Snapshot {
        tasks: tasks.into_iter().map(Row::of).collect(),
        total,
        soonest: soonest
            .into_iter()
            .map(|(list, held)| (list, held.into_iter().map(Row::of).collect()))
            .collect(),
        ahead: summing::coming(state, today),
        routines: summing::recurring(state, today),
        lists: state.ordered_lists().into_iter().cloned().collect(),
        shelved: state.shelved_lists().into_iter().cloned().collect(),
        tags: summing::tags_in_use(state),
        counts: summing::tally(state, today),
        locale,
        agents: named_agents(state),
        agent_tag: tisty_core::model::AGENT_TAG,
        hosts: state
            .hosts
            .iter()
            .map(|(agent, machine)| (agent.0.clone(), machine.0.clone()))
            .collect(),
        machines: state
            .devices
            .iter()
            .filter(|one| !state.assistants.contains(one))
            .map(|one| (one.0.clone(), tisty_core::config::nicknamed(&one.0)))
            .collect(),
        machine_here: config.device_id.0.clone(),
        clients: named_clients(state),
        wholes,
        standings,
        paces,
        held_up,
    })
}

fn named_clients(state: &tisty_core::State) -> std::collections::BTreeMap<String, String> {
    state
        .tasks
        .values()
        .flat_map(|task| {
            task.created_via
                .iter()
                .chain(task.resolved.iter().filter_map(|one| one.via.as_ref()))
                .chain(task.log.iter().filter_map(|entry| entry.via.as_ref()))
        })
        .map(|via| (via.clone(), agent::client_named(via)))
        .collect()
}

fn named_agents(state: &tisty_core::State) -> std::collections::BTreeMap<String, String> {
    state
        .agents
        .iter()
        .chain(state.assistants.iter())
        .map(|one| (one.0.clone(), tisty_core::config::nicknamed(&one.0)))
        .collect()
}

#[cfg(test)]
#[path = "photo_test.rs"]
mod tests;
