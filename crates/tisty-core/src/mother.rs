use std::collections::BTreeSet;

use jiff::Timestamp;

use crate::model::{
    LogEntry, Record, RecordKind, RecordStage, Status, Step, StepCount, StepStage, Task, TaskId,
};
use crate::state::State;

pub fn parts_of(state: &State, whole: TaskId) -> Vec<&Task> {
    let mut parts: Vec<&Task> = state.parts_of(whole).filter(|one| !one.hidden).collect();
    parts.sort_by(|one, other| one.order.cmp(&other.order).then(one.id.cmp(&other.id)));
    parts
}

fn written(part: &Task) -> bool {
    part.steps
        .iter()
        .any(|one| one.done || one.said || one.paged || one.dropped.is_some())
        // A note marked important is a decision or a block, as on a step: it begins nothing.
        || part.journal().any(|one| part.important(one.id).is_none())
        || !part.records.is_empty()
}

pub fn part_stage(part: &Task) -> StepStage {
    match part.status {
        Status::Done => StepStage::Done,
        Status::Dropped => StepStage::Discarded,
        // Said done or said not doing, the part waits on the person's word either way.
        Status::Open if part.resolved.is_some() => StepStage::Said,
        Status::Open if written(part) => StepStage::Doing,
        Status::Open => StepStage::Todo,
    }
}

/// Open, with no word on it, every step ticked or said done (one at least, not only discarded) and
/// nothing left on it: no failed pull request, open issue, pending item or mark. All it waits for is
/// the agent's word that it is done.
pub fn all_ticked(part: &Task) -> bool {
    let count = part.step_count();
    let left = |one: &Record| match one.kind {
        RecordKind::Pr => one.stage == RecordStage::Failed,
        RecordKind::Issue | RecordKind::Pending => one.stage.open(),
    };
    part.is_open()
        && part.resolved.is_none()
        && count.all > 0
        && count.done + count.said > 0
        && !part.steps.iter().any(Step::open)
        && !part.records.iter().any(left)
        && marked(part) == 0
}

/// A failed pull request or an open pending item says the work is not done; the rest is only not published.
pub fn against_done(one: &Record) -> bool {
    match one.kind {
        RecordKind::Pr => one.stage == RecordStage::Failed,
        RecordKind::Pending => one.stage.open(),
        RecordKind::Issue => false,
    }
}

pub fn unpublished(task: &Task) -> impl Iterator<Item = &Record> {
    task.records
        .iter()
        .filter(|one| one.stage.open() && !against_done(one))
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Unpublished {
    pub branches: usize,
    pub prs: usize,
    pub issues: usize,
}

impl Unpublished {
    pub fn of(task: &Task) -> Self {
        unpublished(task).fold(Self::default(), |mut held, one| {
            match one.kind {
                RecordKind::Pr if one.is_branch() => held.branches += 1,
                RecordKind::Pr => held.prs += 1,
                _ => held.issues += 1,
            }
            held
        })
    }

    pub fn said_done(task: &Task) -> Self {
        match waiting(task) {
            Some(Waiting::SaidDone) => Self::of(task),
            _ => Self::default(),
        }
    }

    pub fn any(&self) -> bool {
        self.branches + self.prs + self.issues > 0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Waiting {
    SaidDone,
    SaidNotDoing,
}

pub fn waiting(part: &Task) -> Option<Waiting> {
    let word = part.resolved.as_ref().filter(|_| part.is_open())?;
    Some(match word.drop {
        true => Waiting::SaidNotDoing,
        false => Waiting::SaidDone,
    })
}

#[derive(Debug, Clone)]
pub struct PartLine<'a> {
    pub part: &'a Task,
    pub stage: StepStage,
    pub steps: StepCount,
    pub failed: usize,
    pub issues: usize,
    pub important: usize,
    pub agents: bool,
    pub waiting: Option<Waiting>,
    /// Journal notes marked important: the decisions and blocks the part keeps.
    pub key: usize,
    /// Said done, what is open on it but only not published.
    pub unpublished: Unpublished,
    /// The agent's part with every step ticked and nothing left, not said done yet.
    pub say_done: bool,
}

impl PartLine<'_> {
    pub fn alert(&self) -> bool {
        self.part.is_open() && self.failed + self.issues + self.important > 0
    }

    fn rank(&self) -> u8 {
        match (self.alert(), self.stage) {
            (true, _) => 0,
            (false, StepStage::Doing) => 1,
            (false, StepStage::Said) => 2,
            (false, StepStage::Todo) => 3,
            (false, StepStage::Done) => 4,
            (false, StepStage::Discarded) => 5,
        }
    }
}

/// The journal notes marked important, newest first: a decision or a block, never an alert.
pub fn key_notes(task: &Task) -> Vec<&LogEntry> {
    let mut notes: Vec<&LogEntry> = task
        .journal()
        .filter(|one| task.important(one.id).is_some())
        .collect();
    notes.sort_by_key(|one| std::cmp::Reverse(one.at));
    notes
}

/// A note's first line that says something, as the index names it.
pub fn first_line_of(body: &str) -> String {
    body.lines()
        .map(str::trim)
        .find(|one| !one.is_empty())
        .unwrap_or_default()
        .to_string()
}

/// The label a line opens with, as a decision or a warning is written by hand: one to three
/// words in capitals, or a run in bold, then a colon («OJO:», «ROOT CAUSE:», «**Decisión:**»).
/// Read by its shape, so it holds in any language; it only ever names, never marks.
pub fn label_of(line: &str) -> Option<&str> {
    let said = line.trim_start();
    let said = ["- ", "* ", "+ "]
        .iter()
        .find_map(|bullet| said.strip_prefix(bullet))
        .unwrap_or(said)
        .trim_start();
    if let Some(rest) = said.strip_prefix("**") {
        let (inside, after) = rest.split_once("**")?;
        let label = match (inside.strip_suffix(':'), after.starts_with(':')) {
            (Some(label), _) => label,
            (None, true) => inside,
            (None, false) => return None,
        }
        .trim();
        let short = !label.is_empty() && label.split_whitespace().count() <= LABEL_WORDS + 1;
        return short.then_some(label);
    }
    let (head, _) = said.split_once(':')?;
    let words: Vec<&str> = head.split_whitespace().collect();
    let shouted = |word: &&str| {
        word.chars().filter(|one| one.is_alphabetic()).count() >= 2
            && word
                .chars()
                .all(|one| one.is_uppercase() || one == '-' || one == '/')
    };
    ((1..=LABEL_WORDS).contains(&words.len()) && words.iter().all(shouted)).then_some(head.trim())
}

const LABEL_WORDS: usize = 3;

// A mark counts while what it marks is still to do.
fn marked(part: &Task) -> usize {
    part.marks
        .keys()
        .filter(|target| {
            part.step(**target).is_some_and(Step::open)
                || part.record(**target).is_some_and(|one| one.stage.open())
        })
        .count()
}

pub fn part_line<'a>(state: &State, part: &'a Task) -> PartLine<'a> {
    let count = |hit: &dyn Fn(&Record) -> bool| part.records.iter().filter(|one| hit(one)).count();
    PartLine {
        part,
        stage: part_stage(part),
        steps: part.step_count(),
        failed: count(&|one| one.kind == RecordKind::Pr && one.stage == RecordStage::Failed),
        issues: count(&|one| one.kind == RecordKind::Issue && one.stage == RecordStage::Open),
        important: marked(part),
        agents: state.agents_own(part),
        waiting: waiting(part),
        key: key_notes(part).len(),
        unpublished: Unpublished::said_done(part),
        say_done: !part.folded() && state.agents_own(part) && all_ticked(part),
    }
}

pub fn part_lines(state: &State, whole: TaskId) -> Vec<PartLine<'_>> {
    let mut lines: Vec<PartLine> = parts_of(state, whole)
        .into_iter()
        .map(|part| part_line(state, part))
        .collect();
    lines.sort_by_key(PartLine::rank);
    lines
}

fn key(record: &Record) -> Option<(&str, &str)> {
    Some((record.repo.as_deref()?, record.url.as_deref()?))
}

// The same pull request noted on the whole and on a part is told once, on the part's side.
pub fn own_records<'a>(state: &State, whole: &'a Task) -> Vec<&'a Record> {
    let held: BTreeSet<(&str, &str)> = parts_of(state, whole.id)
        .into_iter()
        .flat_map(|part| part.records.iter())
        .filter_map(key)
        .collect();
    whole
        .records
        .iter()
        .filter(|one| key(one).is_none_or(|both| !held.contains(&both)))
        .collect()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreviousTurn {
    pub id: TaskId,
    pub status: Status,
    pub closed: Option<Timestamp>,
    pub done: usize,
    pub of: usize,
    pub open_prs: usize,
    pub open_branches: usize,
    pub open_issues: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Turns {
    pub at: usize,
    pub of: usize,
    pub kept: usize,
    pub skipped: usize,
    pub dropped: usize,
    pub streak: usize,
    pub previous: Option<PreviousTurn>,
}

// A pull request record with no link is a branch, so it is counted apart from the open PRs.
fn open_records(task: &Task, pr: bool) -> usize {
    task.records
        .iter()
        .filter(|one| one.stage.open() && !one.is_branch() && (one.kind == RecordKind::Pr) == pr)
        .count()
}

fn open_branches(task: &Task) -> usize {
    task.records
        .iter()
        .filter(|one| one.stage.open() && one.is_branch())
        .count()
}

pub fn turns(state: &State, task: &Task) -> Option<Turns> {
    let series = crate::series::series(state, task.id)?;
    let at = series.turns.iter().position(|one| one.id == task.id)?;
    let previous = at
        .checked_sub(1)
        .and_then(|before| state.tasks.get(&series.turns[before].id))
        .map(|before| PreviousTurn {
            id: before.id,
            status: before.status,
            closed: before.completed_at.filter(|_| !before.is_open()),
            done: before.step_count().done,
            of: before.step_count().all,
            open_prs: open_records(before, true),
            open_branches: open_branches(before),
            open_issues: open_records(before, false),
        });
    Some(Turns {
        at: at + 1,
        of: series.turns.len(),
        kept: series.kept,
        skipped: series.skipped,
        dropped: series.dropped,
        streak: series.streak,
        previous,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StateOf {
    Own,
    Earlier(Option<Timestamp>),
    Hidden,
}

// A routine's turns share one page, so its state is a turn's own only if that turn wrote it.
pub fn state_of(state: &State, task: &Task) -> StateOf {
    if task.repeat.is_none() && task.after.is_none() {
        return StateOf::Own;
    }
    if !task.is_open() {
        return StateOf::Hidden;
    }
    if task.stated_at.is_some() {
        return StateOf::Own;
    }
    let written = crate::series::series(state, task.id).and_then(|series| {
        series
            .turns
            .iter()
            .filter_map(|one| state.tasks.get(&one.id)?.stated_at)
            .max()
    });
    match written {
        Some(at) => StateOf::Earlier(Some(at)),
        None => StateOf::Own,
    }
}

#[derive(Debug, Clone)]
pub struct Finished<'a> {
    pub closed: Option<Timestamp>,
    pub dropped: bool,
    pub word: Option<&'a LogEntry>,
    pub pr: Option<&'a str>,
    pub branch: Option<&'a str>,
    pub steps: StepCount,
    pub unticked: Vec<&'a Step>,
    pub discarded: Vec<&'a Step>,
    pub open_prs: usize,
    pub open_branches: usize,
    pub open_issues: usize,
}

pub fn finished(task: &Task) -> Option<Finished<'_>> {
    if task.is_open() {
        return None;
    }
    let resolved = task.resolved.as_ref();
    Some(Finished {
        closed: task.completed_at,
        dropped: task.is_dropped(),
        word: resolved
            .filter(|said| said.drop == task.is_dropped())
            .and_then(|said| task.entry(said.entry))
            .filter(|one| !one.body.trim().is_empty()),
        pr: resolved.and_then(|said| said.pr.as_deref()),
        branch: resolved.and_then(|said| said.branch.as_deref()),
        steps: task.step_count(),
        unticked: task
            .steps
            .iter()
            .filter(|one| !one.done && one.dropped.is_none())
            .collect(),
        discarded: task
            .steps
            .iter()
            .filter(|one| one.dropped.is_some())
            .collect(),
        open_prs: open_records(task, true),
        open_branches: open_branches(task),
        open_issues: open_records(task, false),
    })
}

#[cfg(test)]
#[path = "mother_test.rs"]
mod tests;
