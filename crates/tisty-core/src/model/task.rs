use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use ulid::Ulid;

use super::{DateSpec, ListId, Tag};

pub type TaskId = Ulid;
pub type StepId = Ulid;
pub type LogId = Ulid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Open,
    Done,
    Dropped,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Reading {
    Story,
    Routine,
    Trace,
}

/// Why a task is not for erasing: only a closed trace goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stays {
    Open,
    Story,
    Routine,
    Parts,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("priority must be do, decide, delegate or minor")]
pub struct InvalidPriority;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "Wire", into = "Wire")]
pub enum Priority {
    Do,
    Decide,
    Delegate,
    #[default]
    Unset,
    Minor,
}

#[derive(Serialize, Deserialize)]
#[serde(untagged)]
enum Wire {
    Named(String),
    Level(u8),
}

impl Priority {
    pub fn name(self) -> &'static str {
        match self {
            Self::Do => "do",
            Self::Decide => "decide",
            Self::Delegate => "delegate",
            Self::Minor => "minor",
            Self::Unset => "unset",
        }
    }

    pub fn set(self) -> bool {
        self != Self::Unset
    }
}

impl std::str::FromStr for Priority {
    type Err = InvalidPriority;

    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        match raw {
            "do" => Ok(Self::Do),
            "decide" => Ok(Self::Decide),
            "delegate" => Ok(Self::Delegate),
            "minor" | "wont" => Ok(Self::Minor),
            "unset" => Ok(Self::Unset),
            _ => Err(InvalidPriority),
        }
    }
}

impl TryFrom<Wire> for Priority {
    type Error = InvalidPriority;

    fn try_from(wire: Wire) -> Result<Self, Self::Error> {
        match wire {
            Wire::Named(name) => name.parse(),
            Wire::Level(1..=4) => Ok(Self::Unset),
            Wire::Level(_) => Err(InvalidPriority),
        }
    }
}

impl From<Priority> for Wire {
    fn from(p: Priority) -> Self {
        Wire::Named(p.name().to_string())
    }
}

/// Checked where a step is written, never when the log is read: a longer one already kept stays.
pub const STEP_AT_MOST: usize = 100;

pub fn step_fits(text: &str) -> bool {
    text.chars().count() <= STEP_AT_MOST
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Step {
    pub id: StepId,
    pub text: String,
    pub done: bool,
    pub order: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub by_agent: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub said: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dropped: Option<Dropped>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub paged: bool,
}

impl Step {
    // A word was given for the words it read, not for what the step says now.
    pub fn reword(&mut self, text: &str) {
        self.said &= self.text == text;
        self.text = text.to_string();
    }

    pub fn open(&self) -> bool {
        !self.done && !self.said && self.dropped.is_none()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Dropped {
    pub why: String,
    pub at: Timestamp,
    pub by: crate::event::DeviceId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub via: Option<String>,
}

// Read in this order: a tick and a word outrank the work going on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum StepStage {
    Todo,
    Doing,
    Done,
    Said,
    Discarded,
}

pub type RecordId = Ulid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RecordKind {
    Pr,
    Issue,
    Pending,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RecordStage {
    Open,
    Failed,
    Fixed,
    Merged,
    Solved,
    Discarded,
}

impl RecordKind {
    pub fn takes(self, stage: RecordStage) -> bool {
        match self {
            Self::Pr => !matches!(stage, RecordStage::Solved),
            Self::Issue | Self::Pending => matches!(
                stage,
                RecordStage::Open | RecordStage::Solved | RecordStage::Discarded
            ),
        }
    }
}

impl RecordStage {
    pub fn open(self) -> bool {
        !matches!(self, Self::Merged | Self::Solved | Self::Discarded)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Record {
    pub id: RecordId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub step: Option<StepId>,
    pub kind: RecordKind,
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    pub stage: RecordStage,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repo: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub branch: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commit: Option<String>,
    pub at: Timestamp,
    pub by: crate::event::DeviceId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub via: Option<String>,
}

impl Record {
    /// A pull request record with no link yet is a branch: nothing is published as a PR until
    /// its `url` comes.
    pub fn is_branch(&self) -> bool {
        self.kind == RecordKind::Pr && self.url.is_none()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Marked {
    pub at: Timestamp,
    pub by: crate::event::DeviceId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub via: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LogEntry {
    pub id: LogId,
    pub at: Timestamp,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tz: Option<String>,
    pub body: String,
    /// Projected from the event's `by`, never written to the log.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by: Option<crate::event::DeviceId>,
    /// The client the assistant spoke through, from the event's `via`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub via: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub replaces: Option<LogId>,
    /// The step this note is about; without one it belongs to the whole task.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub step: Option<StepId>,
}

impl LogEntry {
    pub fn zoned(&self) -> jiff::ZonedDateTime {
        let zone = self
            .tz
            .as_deref()
            .and_then(|name| jiff::tz::TimeZone::get(name).ok())
            .unwrap_or_else(jiff::tz::TimeZone::system);
        self.at.to_zoned_datetime(zone)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Resolved {
    pub at: Timestamp,
    pub by: crate::event::DeviceId,
    pub entry: LogId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub via: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub drop: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub branch: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pr: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Owner {
    Person,
    Agent,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Handed {
    pub at: Timestamp,
    pub by: crate::event::DeviceId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entry: Option<LogId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub via: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Task {
    pub id: TaskId,
    pub title: String,
    pub status: Status,
    pub priority: Priority,
    pub order: String,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub log: Vec<LogEntry>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub steps: Vec<Step>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub date: Option<DateSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deadline: Option<DateSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub list: Option<ListId>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<Tag>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub reminders: Vec<DateSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repeat: Option<crate::model::Repeat>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<TaskId>,
    /// The task this one is a part of: one level, and a task that holds parts is never one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub part_of: Option<TaskId>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub hidden: bool,
    /// Projected from the event's `by`, never written to the log.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_by: Option<crate::event::DeviceId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resolved: Option<Resolved>,
    /// An agent asked the person to reopen it, closed as done; it stays closed until they answer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reopen_asked: Option<Resolved>,
    /// The person answered an asking to reopen by leaving it closed: asking again is not an agent's.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub left_closed: bool,
    /// Who wrote the drop, projected at replay from the event's device, never written to the log:
    /// an agent's drop is not the person's decision.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dropped_by: Option<Owner>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// The zone the closing event was written in, so an hour reads back where it happened.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub closed_in: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub filled: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grown_at: Option<Timestamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub completed_at: Option<Timestamp>,
    /// The layer the person chose, story or trace; absent, the weight decides.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub read_as: Option<Reading>,
    /// The person let an assistant fill this one in: say it is done, describe it, plan and
    /// tick its steps — what an assistant may do on a task it filed itself.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub open_to_agents: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub for_person: bool,
    /// Absent, who filed it and `for_person` say whose it is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner: Option<Owner>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub handed: Option<Handed>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner_asked: Option<Resolved>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub kept_mine: bool,
    /// Projected at replay, never written to the log.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub others_wrote: bool,
    /// The client the assistant that filed this task spoke through, from the event's `via`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_via: Option<String>,
    /// When its page's state section was last written, as the trail tells it on every machine.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stated_at: Option<Timestamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stated_by: Option<crate::event::DeviceId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub steps_moved_at: Option<Timestamp>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub records: Vec<Record>,
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub marks: std::collections::BTreeMap<Ulid, Marked>,
    /// Written on by a build that reads it as an index over pages of its steps.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub layered: bool,

    #[serde(default, skip_serializing_if = "Volume::is_empty")]
    pub volume: Volume,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Volume {
    #[serde(default, skip_serializing_if = "is_zero")]
    pub steps: usize,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub steps_done: usize,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub steps_said: usize,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub steps_discarded: usize,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub journal: usize,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub described: bool,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub prose: usize,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub refs: usize,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub grew: usize,
}

/// Ticked, said done by an agent and waiting on the person, and all of them: one count for every view.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct StepCount {
    pub done: usize,
    pub said: usize,
    pub all: usize,
    pub discarded: usize,
}

fn is_zero(n: &usize) -> bool {
    *n == 0
}

impl Volume {
    fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

impl Task {
    pub fn left_to_person(&self) -> bool {
        match self.owner {
            Some(owner) => owner == Owner::Person,
            None => self.for_person,
        }
    }

    /// The date a closure is attributed to. A backfilled turn was stamped the day it was marked,
    /// and belongs to the day it covered instead.
    pub fn counted_on(&self, zone: &jiff::tz::TimeZone) -> Option<jiff::civil::Date> {
        match (self.filled, self.date.as_ref()) {
            (true, Some(due)) => Some(due.at.date()),
            _ => Some(self.completed_at?.to_zoned_datetime(zone.clone()).date()),
        }
    }

    pub fn new(id: TaskId, title: impl Into<String>, order: impl Into<String>) -> Self {
        Self {
            id,
            title: title.into(),
            status: Status::Open,
            priority: Priority::default(),
            order: order.into(),
            description: None,
            log: Vec::new(),
            steps: Vec::new(),
            date: None,
            deadline: None,
            list: None,
            tags: Vec::new(),
            reminders: Vec::new(),
            repeat: None,
            after: None,
            part_of: None,
            hidden: false,
            created_by: None,
            resolved: None,
            reopen_asked: None,
            left_closed: false,
            dropped_by: None,
            source: None,
            closed_in: None,
            filled: false,
            grown_at: None,
            completed_at: None,
            read_as: None,
            open_to_agents: false,
            for_person: false,
            owner: None,
            handed: None,
            owner_asked: None,
            kept_mine: false,
            others_wrote: false,
            created_via: None,
            stated_at: None,
            stated_by: None,
            steps_moved_at: None,
            records: Vec::new(),
            marks: std::collections::BTreeMap::new(),
            layered: false,
            volume: Volume::default(),
        }
    }

    pub fn is_open(&self) -> bool {
        self.status == Status::Open
    }

    pub fn is_archived(&self) -> bool {
        !self.is_open()
    }

    // A closed task never gets the write that migrates it, so it reads as a closed mother as it is.
    pub fn read_in_layers(&self) -> bool {
        self.layered || self.is_archived()
    }

    pub fn is_dropped(&self) -> bool {
        self.status == Status::Dropped
    }

    /// Dropped by an agent, so the person never decided it.
    pub fn dropped_by_agent(&self) -> bool {
        self.is_dropped() && self.dropped_by == Some(Owner::Agent)
    }

    pub fn folded(&self) -> bool {
        self.hidden || self.is_dropped()
    }

    pub fn step_count(&self) -> StepCount {
        StepCount {
            done: self.volume.steps_done,
            said: self.volume.steps_said,
            all: self.volume.steps,
            discarded: self.volume.steps_discarded,
        }
    }

    pub fn journal_count(&self) -> usize {
        self.volume.journal
    }

    pub fn references(&self) -> Vec<crate::refs::Ref> {
        self.references_with(&[])
    }

    /// What the task's own words link to, its page and its steps' pages among them.
    pub fn references_with(&self, pages: &[String]) -> Vec<crate::refs::Ref> {
        let bodies = self
            .description
            .as_deref()
            .into_iter()
            .chain(self.log.iter().map(|entry| entry.body.as_str()))
            .chain(pages.iter().map(String::as_str));

        let mut all: Vec<crate::refs::Ref> = Vec::new();
        for one in bodies.flat_map(crate::refs::extract) {
            // A step anchor points inside this very task, so it is not something the task left.
            if one.target.starts_with('#') {
                continue;
            }
            // Two labels for one target are one trace: the label is how it was written, not what it is.
            if all
                .iter()
                .any(|held| held.kind == one.kind && held.target == one.target)
            {
                continue;
            }
            all.push(one);
        }
        all
    }

    pub fn retally(&mut self) {
        let written: usize = self
            .description
            .iter()
            .map(|body| substance(body))
            .chain(self.log.iter().map(|entry| substance(&entry.body)))
            .sum();

        let dropped = self.steps.iter().filter(|s| s.dropped.is_some()).count();
        self.volume = Volume {
            steps: self.steps.len() - dropped,
            steps_done: self.steps.iter().filter(|s| s.done).count(),
            // A closed task waits on nobody, so a word left on it is no longer to confirm.
            steps_said: match self.is_open() {
                true => self.steps.iter().filter(|s| s.said && !s.done).count(),
                false => 0,
            },
            steps_discarded: dropped,
            journal: self
                .log
                .iter()
                .filter(|e| !e.body.trim().is_empty())
                .count(),
            described: self.description.is_some(),
            prose: written.min(PROSE_CAP),
            refs: self.references().len(),
            grew: self.volume.grew,
        };
    }

    /// One stretch of adding counts once, as the trail tells it once; ticking is no growth.
    pub fn grew_at(&mut self, at: Timestamp) {
        let apart = self.grown_at.is_none_or(|was| {
            (at.as_second() - was.as_second()).abs() >= crate::paged::WRITING_FOR
        });
        if apart {
            self.volume.grew += 1;
        }
        // The quiet that ends a stretch counts from its last addition, so one long sitting is one.
        self.grown_at = Some(self.grown_at.map_or(at, |was| was.max(at)));
    }

    pub fn step(&self, id: StepId) -> Option<&Step> {
        self.steps.iter().find(|s| s.id == id)
    }

    pub fn stage_of(&self, step: &Step) -> StepStage {
        if step.done {
            return StepStage::Done;
        }
        if step.dropped.is_some() {
            return StepStage::Discarded;
        }
        if step.said && self.is_open() {
            return StepStage::Said;
        }
        // A note marked important is a decision or a block, often written before the step begins.
        let noted = self
            .journal()
            .any(|entry| entry.step == Some(step.id) && self.important(entry.id).is_none());
        let recorded = self.records.iter().any(|one| one.step == Some(step.id));
        match step.paged || noted || recorded {
            true => StepStage::Doing,
            false => StepStage::Todo,
        }
    }

    /// A step with a page, records, notes or a drop holds more than its line: taking the line off must not remove it.
    pub fn step_kept(&self, step: StepId) -> bool {
        self.step(step)
            .is_some_and(|one| one.paged || one.dropped.is_some())
            || self.journal().any(|entry| entry.step == Some(step))
            || self.records.iter().any(|one| one.step == Some(step))
    }

    pub fn record(&self, id: RecordId) -> Option<&Record> {
        self.records.iter().find(|one| one.id == id)
    }

    pub fn important(&self, target: Ulid) -> Option<&Marked> {
        self.marks.get(&target)
    }

    pub fn entry(&self, id: LogId) -> Option<&LogEntry> {
        self.log.iter().find(|e| e.id == id)
    }

    pub fn journal(&self) -> impl Iterator<Item = &LogEntry> {
        self.log.iter().filter(|e| !e.body.trim().is_empty())
    }

    /// Read from the notes that replace them, so the order notes arrive in never matters.
    pub fn replaced(&self) -> std::collections::BTreeSet<LogId> {
        self.log.iter().filter_map(|e| e.replaces).collect()
    }

    pub fn weight(&self) -> usize {
        self.volume.weight()
    }

    pub fn reading(&self) -> Reading {
        if self.repeat.is_some() || self.after.is_some() {
            return Reading::Routine;
        }
        match self.read_as {
            Some(Reading::Story) => Reading::Story,
            Some(Reading::Trace) => Reading::Trace,
            _ if self.weight() >= STORY_AT => Reading::Story,
            _ => Reading::Trace,
        }
    }

    /// The weight as the person reads it: a conversion lands on its layer's side of the
    /// threshold, and everything else weighs what it wrote. For ordering, never for counting.
    pub fn heft(&self) -> usize {
        match self.reading() {
            Reading::Story => self.weight().max(STORY_AT),
            Reading::Trace => self.weight().min(STORY_AT - 1),
            Reading::Routine => self.weight(),
        }
    }

    /// Only a closed trace is erased; a story is hidden, and converting it is the person's
    /// deliberate step. Whether it is folded away plays no part.
    pub fn erasable(&self) -> Result<(), Stays> {
        if self.is_open() {
            return Err(Stays::Open);
        }
        match self.reading() {
            Reading::Trace => Ok(()),
            Reading::Story => Err(Stays::Story),
            Reading::Routine => Err(Stays::Routine),
        }
    }
}

const PROSE_CAP: usize = 8;

pub const STORY_AT: usize = 3;

fn substance(body: &str) -> usize {
    match body.split_whitespace().count() {
        0..=7 => 0,
        8..=29 => 1,
        30..=99 => 2,
        _ => 3,
    }
}

impl Volume {
    pub fn weight(&self) -> usize {
        // A step set aside was still written, so dropping one never makes a story a trace.
        let plan = match self.steps + self.steps_discarded {
            0..=2 => 0,
            3..=7 => 1,
            _ => 2,
        };
        let refs = match self.refs {
            0 => 0,
            1..=2 => 1,
            _ => 2,
        };
        // A task returned to more than three times reads as a story, however short each visit.
        (self.prose + plan + refs).max(self.grew.saturating_sub(1))
    }
}

#[cfg(test)]
#[path = "task_test.rs"]
mod tests;

#[cfg(test)]
#[path = "task_trace_tests.rs"]
mod trace_tests;
