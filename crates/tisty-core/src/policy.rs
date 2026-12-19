use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::State;
use crate::event::{DeviceId, Event};

/// A `doc.policy` dated before this decides nothing, so a log replayed by any build lands the same way.
pub const POLICY_FROM: jiff::Timestamp = jiff::Timestamp::constant(1_801_440_000, 0);

pub const POLICY_SINCE: &str = "1.61.0";

pub const DOC: &str = "doc";
pub const DIARY: &str = "diary";
pub const IDEAS: &str = "ideas";

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Agents {
    Closed,
    Ask,
    Open,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Share {
    Never,
    Yes,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Plugins {
    Hidden,
    Own,
    Visible,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Indices {
    pub brain: bool,
    pub alike: bool,
    pub review: bool,
    pub forgotten: bool,
}

impl Indices {
    pub const ALL: Self = Self {
        brain: true,
        alike: true,
        review: true,
        forgotten: true,
    };
    pub const NONE: Self = Self {
        brain: false,
        alike: false,
        review: false,
        forgotten: false,
    };
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Policy {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agents: Option<Agents>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub share: Option<Share>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plugins: Option<Plugins>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub indices: Option<Indices>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<bool>,
}

impl Policy {
    fn laid_over(self, under: Self) -> Self {
        Self {
            agents: self.agents.or(under.agents),
            share: self.share.or(under.share),
            plugins: self.plugins.or(under.plugins),
            indices: self.indices.or(under.indices),
            notes: self.notes.or(under.notes),
        }
    }
}

// A known op that fails to parse refuses the whole store, so an axis said in an unknown way reads as its most closed value.
impl From<Value> for Policy {
    fn from(said: Value) -> Self {
        let axis = |key: &str| said.get(key).filter(|one| !one.is_null());
        let word = |key: &str| axis(key).map(|one| one.as_str().unwrap_or_default());
        Self {
            agents: word("agents").map(|one| match one {
                "open" => Agents::Open,
                "ask" => Agents::Ask,
                _ => Agents::Closed,
            }),
            share: word("share").map(|one| match one {
                "yes" => Share::Yes,
                _ => Share::Never,
            }),
            plugins: word("plugins").map(|one| match one {
                "visible" => Plugins::Visible,
                "own" => Plugins::Own,
                _ => Plugins::Hidden,
            }),
            indices: axis("indices").map(indices_said),
            notes: axis("notes").map(|one| one.as_bool() == Some(true)),
        }
    }
}

fn indices_said(said: &Value) -> Indices {
    let Some(names) = said.as_array() else {
        return Indices::NONE;
    };
    let mut counted = Indices::NONE;
    for name in names {
        match name.as_str() {
            Some("brain") => counted.brain = true,
            Some("alike") => counted.alike = true,
            Some("review") => counted.review = true,
            Some("forgotten") => counted.forgotten = true,
            _ => return Indices::NONE,
        }
    }
    counted
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "Value")]
pub struct Word(pub Policy);

impl From<Value> for Word {
    fn from(said: Value) -> Self {
        Self(Policy::from(said))
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Declared {
    pub kind: String,
    #[serde(default)]
    pub d: Word,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Policies {
    #[serde(default)]
    pub kinds: BTreeMap<String, Policy>,
    #[serde(default)]
    pub told_by_doc_policy: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Effective {
    pub agents: Agents,
    pub share: Share,
    pub plugins: Plugins,
    pub indices: Indices,
    pub notes: bool,
}

pub fn floor(kind: &str) -> Effective {
    match kind {
        DIARY => Effective {
            agents: Agents::Closed,
            share: Share::Never,
            plugins: Plugins::Own,
            indices: Indices::NONE,
            notes: false,
        },
        IDEAS => Effective {
            agents: Agents::Open,
            share: Share::Never,
            plugins: Plugins::Visible,
            indices: Indices {
                forgotten: false,
                ..Indices::ALL
            },
            notes: true,
        },
        _ => Effective {
            agents: Agents::Open,
            share: Share::Yes,
            plugins: Plugins::Visible,
            indices: Indices::ALL,
            notes: true,
        },
    }
}

pub fn of(state: &State, kind: &str) -> Effective {
    let under = floor(kind);
    let said = state.policies.kinds.get(kind).copied().unwrap_or_default();
    Effective {
        agents: said.agents.unwrap_or(under.agents),
        share: said.share.unwrap_or(under.share),
        plugins: said.plugins.unwrap_or(under.plugins),
        indices: said.indices.unwrap_or(under.indices),
        notes: said.notes.unwrap_or(under.notes),
    }
}

fn by_a_person(state: &State, device: &DeviceId) -> bool {
    !state.assistants.contains(device)
}

pub(crate) fn applied(state: &mut State, event: &Event) {
    match &event.op {
        crate::Op::DiaryAgents { open } => diary_let(state, event, *open),
        crate::Op::DocPolicy(said) => declared(state, event, &said.kind, &said.d),
        _ => {}
    }
}

fn declared(state: &mut State, event: &Event, kind: &str, word: &Word) {
    let kind = kind.trim();
    if kind.is_empty() || event.timestamp < POLICY_FROM || !by_a_person(state, &event.device) {
        return;
    }
    let was = state.policies.kinds.get(kind).copied().unwrap_or_default();
    state
        .policies
        .kinds
        .insert(kind.to_owned(), word.0.laid_over(was));
    state.policies.told_by_doc_policy = true;
    diary_door_settled(state);
}

fn diary_let(state: &mut State, event: &Event, open: bool) {
    if !by_a_person(state, &event.device) {
        return;
    }
    let agents = match open {
        true => Agents::Open,
        false => Agents::Closed,
    };
    let said = state.policies.kinds.entry(DIARY.to_owned()).or_default();
    said.agents = Some(agents);
    diary_door_settled(state);
}

fn diary_door_settled(state: &mut State) {
    state.diary_open = of(state, DIARY).agents == Agents::Open;
}

pub fn held_by(state: &State, here: &DeviceId) -> Vec<DeviceId> {
    if state.policies.told_by_doc_policy {
        return Vec::new();
    }
    state
        .not_yet_on(POLICY_SINCE)
        .into_iter()
        .filter(|device| device != here)
        .collect()
}

#[cfg(test)]
#[path = "policy_test.rs"]
mod tests;
