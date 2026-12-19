use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ulid::Ulid;

use crate::State;
use crate::event::{DeviceId, Event};
use crate::model::DocId;

pub const ASKS_AT_MOST: usize = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Reach {
    Once,
    Always,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Answer {
    pub yes: bool,
    pub reach: Reach,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "step", rename_all = "lowercase")]
pub enum Step {
    Ask { doc: DocId },
    Answer(Answer),
    Spend,
    Unknown,
}

// A known op that fails to parse refuses the whole store, so a step said in an unknown way is read as nothing.
impl From<Value> for Step {
    fn from(said: Value) -> Self {
        let word = |key: &str| said.get(key).and_then(Value::as_str).unwrap_or_default();
        match word("step") {
            "ask" => word("doc")
                .parse::<DocId>()
                .map_or(Self::Unknown, |doc| Self::Ask { doc }),
            "answer" => Self::Answer(Answer {
                yes: said.get("yes").and_then(Value::as_bool) == Some(true),
                reach: match word("reach") {
                    "always" => Reach::Always,
                    _ => Reach::Once,
                },
            }),
            "spend" => Self::Spend,
            _ => Self::Unknown,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Asking {
    pub id: Ulid,
    #[serde(default = "unknown", deserialize_with = "leniently")]
    pub d: Step,
}

fn unknown() -> Step {
    Step::Unknown
}

fn leniently<'de, D: serde::Deserializer<'de>>(said: D) -> Result<Step, D::Error> {
    Value::deserialize(said).map(Step::from)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Asked {
    pub doc: DocId,
    pub by: DeviceId,
    pub at: jiff::Timestamp,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub answer: Option<Answer>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub spent: bool,
}

impl Asked {
    fn waits(&self) -> bool {
        self.answer.is_none()
    }

    pub fn lets_in(&self) -> bool {
        match self.answer {
            Some(Answer {
                yes: true,
                reach: Reach::Always,
            }) => true,
            Some(Answer {
                yes: true,
                reach: Reach::Once,
            }) => !self.spent,
            _ => false,
        }
    }

    fn settles_the_doc(&self) -> bool {
        self.waits() || self.lets_in() || self.answer.is_some_and(|one| !one.yes)
    }
}

// A word that came before the ask it names, from a computer whose clock ran behind, waits for it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Early {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub answer: Option<Answer>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spent_by: Option<DeviceId>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Asks {
    #[serde(default)]
    pub asked: BTreeMap<Ulid, Asked>,
    #[serde(default)]
    pub early: BTreeMap<Ulid, Early>,
}

fn by_an_assistant(state: &State, device: &DeviceId) -> bool {
    state.assistants.contains(device)
}

pub fn may_ask(state: &State, by: &DeviceId, doc: DocId) -> bool {
    let asks = &state.asks.asked;
    let mine = || asks.values().filter(|one| &one.by == by);
    by_an_assistant(state, by)
        && !mine().any(|one| one.doc == doc && one.settles_the_doc())
        && mine().filter(|one| one.waits()).count() < ASKS_AT_MOST
}

// A page holds no pages of its own, so one step up reaches the book.
pub fn asked_for(state: &State, doc: DocId) -> DocId {
    state
        .docs
        .get(&doc)
        .and_then(|kept| kept.page_of)
        .filter(|up| state.docs.contains_key(up))
        .unwrap_or(doc)
}

pub fn let_in(state: &State, by: &DeviceId, doc: DocId) -> Option<(Ulid, Reach)> {
    let book = asked_for(state, doc);
    state
        .asks
        .asked
        .iter()
        .find(|(_, one)| &one.by == by && one.doc == book && one.lets_in())
        .and_then(|(id, one)| Some((*id, one.answer?.reach)))
}

pub(crate) fn stepped(state: &mut State, event: &Event, asking: &Asking) {
    if event.timestamp < super::POLICY_FROM {
        return;
    }
    let id = asking.id;
    let device = &event.device;
    match asking.d {
        Step::Ask { doc } => {
            if state.asks.asked.contains_key(&id) || !may_ask(state, device, doc) {
                return;
            }
            let early = state.asks.early.remove(&id).unwrap_or_default();
            let asked = Asked {
                doc,
                by: device.clone(),
                at: event.timestamp,
                answer: early.answer,
                spent: early.spent_by.as_ref() == Some(device),
            };
            state.asks.asked.insert(id, asked);
        }
        Step::Answer(answer) if !by_an_assistant(state, device) => {
            match state.asks.asked.get_mut(&id) {
                Some(asked) => asked.answer = Some(answer),
                None => state.asks.early.entry(id).or_default().answer = Some(answer),
            }
        }
        Step::Spend if by_an_assistant(state, device) => match state.asks.asked.get_mut(&id) {
            Some(asked) if &asked.by == device => asked.spent = true,
            Some(_) => {}
            None => {
                let early = state.asks.early.entry(id).or_default();
                early.spent_by.get_or_insert(device.clone());
            }
        },
        Step::Answer(_) | Step::Spend | Step::Unknown => {}
    }
}

#[cfg(test)]
#[path = "asks_test.rs"]
mod tests;
