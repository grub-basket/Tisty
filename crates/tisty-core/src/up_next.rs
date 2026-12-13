use std::cmp::Reverse;

use jiff::Timestamp;

use crate::model::{Record, RecordKind, RecordStage, Step, StepId, StepStage, Task, TaskId};
use crate::state::State;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    Important,
    Doing,
    Todo,
    SayDone,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Why {
    FailedPr,
    OpenIssue,
    Important,
    Doing,
    Todo,
    /// Every step of the part is ticked and nothing on it is left: only the agent's word is missing.
    SayDone,
}

impl Why {
    pub fn said(self) -> &'static str {
        match self {
            Why::FailedPr => "failed pr",
            Why::OpenIssue => "open issue",
            Why::Important => "important",
            Why::Doing => "doing",
            Why::Todo => "todo",
            Why::SayDone => "say_done",
        }
    }

    pub fn level(self) -> Level {
        match self {
            Why::FailedPr | Why::OpenIssue | Why::Important => Level::Important,
            Why::Doing => Level::Doing,
            Why::Todo => Level::Todo,
            Why::SayDone => Level::SayDone,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ahead {
    Step(StepId),
    Part(TaskId),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InLine {
    pub what: Ahead,
    pub why: Why,
}

impl InLine {
    pub fn level(&self) -> Level {
        self.why.level()
    }
}

// Whether this record is one that raises its step or part to `why`.
fn raises(task: &Task, one: &Record, why: Why) -> bool {
    match why {
        Why::FailedPr => one.kind == RecordKind::Pr && one.stage == RecordStage::Failed,
        Why::OpenIssue => one.kind == RecordKind::Issue && one.stage == RecordStage::Open,
        Why::Important => one.stage.open() && task.important(one.id).is_some(),
        Why::Doing | Why::Todo | Why::SayDone => false,
    }
}

// The first alert these records raise, the worst first.
fn raised<'a>(task: &Task, records: impl Iterator<Item = &'a Record> + Clone) -> Option<Why> {
    [Why::FailedPr, Why::OpenIssue, Why::Important]
        .into_iter()
        .find(|why| records.clone().any(|one| raises(task, one, *why)))
}

// A failed pull request or an open issue raises its step until it is fixed, solved or discarded.
fn alerting(task: &Task, step: &Step) -> Option<Why> {
    let own = task.records.iter().filter(|one| one.step == Some(step.id));
    raised(task, own).or_else(|| task.important(step.id).map(|_| Why::Important))
}

/// A task's own steps by level, each level in its order: what a part's level and alert are read
/// from. The order the work moved in is `line_of`'s, which reads the step pages too.
pub fn in_line(task: &Task) -> Vec<InLine> {
    let mut line = own_steps(task);
    line.sort_by_key(InLine::level);
    line
}

/// By level; within the work under way, what moved last comes first. The sort is stable, so
/// alerts, steps to do and parts to say done keep their order, and so does what never moved.
fn ranked(line: &mut [InLine], worked: impl Fn(Ahead) -> Option<Timestamp>) {
    line.sort_by_cached_key(|one| {
        let moved = (one.level() == Level::Doing)
            .then(|| worked(one.what))
            .flatten();
        (one.level(), Reverse(moved))
    });
}

// A page is written apart from the log, so its time is its own.
fn page_written(kept: &crate::model::Kept) -> Option<Timestamp> {
    kept.wrote.into_iter().chain(kept.made).max()
}

/// When the work on one entry of a task's line last moved: on a step, its notes, records and page;
/// on a part, its notes, records, steps, step pages, page, state and close. Never the day it was
/// made, so entries nothing moved on keep the task's order. A record that changes stage counts by
/// the note beside it.
pub fn worked_at(state: &State, task: &Task, what: Ahead) -> Option<Timestamp> {
    match what {
        Ahead::Step(step) => task
            .journal()
            .filter(|one| one.step == Some(step))
            .map(|one| one.at)
            .chain(
                task.records
                    .iter()
                    .filter(|one| one.step == Some(step))
                    .map(|one| one.at),
            )
            .chain(
                crate::task_docs::step_pages_of(state, task.id)
                    .filter(|kept| kept.step_of == Some(step))
                    .filter_map(page_written),
            )
            .max(),
        Ahead::Part(id) => state.tasks.get(&id).and_then(|part| {
            part.journal()
                .map(|one| one.at)
                .chain(part.records.iter().map(|one| one.at))
                .chain(part.steps_moved_at)
                .chain(part.stated_at)
                .chain(part.completed_at)
                .chain(crate::task_docs::step_pages_of(state, part.id).filter_map(page_written))
                .chain(crate::task_docs::of(state, part.id).and_then(page_written))
                .max()
        }),
    }
}

// A step ticked or said done with a failed PR or an open issue on it is not finished: the alert
// raises it again. A mark alone does not, and a discarded step never comes back.
fn ticked_alert(task: &Task, step: &Step) -> Option<Why> {
    if step.open() || step.dropped.is_some() {
        return None;
    }
    let own = task.records.iter().filter(|one| one.step == Some(step.id));
    raised(task, own).filter(|why| matches!(why, Why::FailedPr | Why::OpenIssue))
}

fn own_steps(task: &Task) -> Vec<InLine> {
    task.steps
        .iter()
        .filter_map(|step| {
            let why = match step.open() {
                true => alerting(task, step).unwrap_or(match task.stage_of(step) {
                    StepStage::Doing => Why::Doing,
                    _ => Why::Todo,
                }),
                false => ticked_alert(task, step)?,
            };
            Some(InLine {
                what: Ahead::Step(step.id),
                why,
            })
        })
        .collect()
}

/// Own steps and the agent's open parts in one line. Within the work under way, what moved last
/// comes first; within every other level, and among entries that moved at once or never, the
/// task's own steps come first, then its parts, each in its order.
pub fn line_of(state: &State, task: &Task) -> Vec<InLine> {
    let mut line = own_steps(task);
    line.extend(
        crate::mother::parts_of(state, task.id)
            .into_iter()
            .filter_map(|part| {
                part_why(state, part).map(|why| InLine {
                    what: Ahead::Part(part.id),
                    why,
                })
            }),
    );
    ranked(&mut line, |what| worked_at(state, task, what));
    line
}

// A record of the part's own, on no step it still holds, raises the part as one on a step would.
fn loose(part: &Task) -> impl Iterator<Item = &Record> + Clone {
    part.records
        .iter()
        .filter(|one| one.step.is_none_or(|step| part.step(step).is_none()))
}

fn part_alert(part: &Task) -> Option<Why> {
    raised(part, loose(part))
}

/// A part competes at the level of its own up next; the person's, the hidden ones and those
/// waiting on the person's word are theirs to move, so they never come up. One with every step
/// ticked and nothing left on it waits behind the real work, there to be said done.
pub fn part_why(state: &State, part: &Task) -> Option<Why> {
    if !part.is_open() || part.folded() || part.resolved.is_some() || !state.agents_own(part) {
        return None;
    }
    let first = in_line(part).first().map(|one| one.why);
    let best = [first, part_alert(part)]
        .into_iter()
        .flatten()
        .min_by_key(|why| why.level());
    if best.is_none() && crate::mother::all_ticked(part) {
        return Some(Why::SayDone);
    }
    Some(best.unwrap_or(match crate::mother::part_stage(part) {
        StepStage::Todo => Why::Todo,
        _ => Why::Doing,
    }))
}

pub fn up_next(state: &State, task: &Task) -> Option<InLine> {
    if !task.is_open() {
        return None;
    }
    line_of(state, task).into_iter().next()
}

/// What moved last among the alerts and the work under way, with when, only when it is not what is
/// up next: a step ticked, a part not begun or one left to say done never comes up here.
pub fn last_worked(state: &State, task: &Task) -> Option<(InLine, Timestamp)> {
    if !task.is_open() {
        return None;
    }
    let line = line_of(state, task);
    let first = *line.first()?;
    let moved: Vec<(InLine, Timestamp)> = line
        .into_iter()
        .filter(|one| one.level() <= Level::Doing)
        .filter_map(|one| worked_at(state, task, one.what).map(|at| (one, at)))
        .collect();
    let latest = moved.iter().map(|(_, at)| *at).max()?;
    if worked_at(state, task, first.what) == Some(latest) {
        return None;
    }
    moved.into_iter().find(|(_, at)| *at == latest)
}

/// The record that raises an entry to an alert, with the task that holds it: on the step for a
/// step; for a part, on its own step up next, or else on no step of it. A mark on a step itself
/// is no record, so it names none.
pub fn raised_by<'a>(
    state: &'a State,
    task: &'a Task,
    ahead: InLine,
) -> Option<(&'a Task, &'a Record)> {
    let why = ahead.why;
    let on_step = |holder: &'a Task, step: StepId| {
        holder
            .records
            .iter()
            .find(|one| one.step == Some(step) && raises(holder, one, why))
            .map(|one| (holder, one))
    };
    match ahead.what {
        Ahead::Step(step) => on_step(task, step),
        Ahead::Part(id) => {
            let part = state.tasks.get(&id)?;
            in_line(part)
                .first()
                .filter(|first| first.why == why)
                .and_then(|first| match first.what {
                    Ahead::Step(step) => on_step(part, step),
                    Ahead::Part(_) => None,
                })
                .or_else(|| {
                    loose(part)
                        .find(|one| raises(part, one, why))
                        .map(|one| (part, one))
                })
        }
    }
}

/// The step up next, for the answers that name a step; when a part is up next they name none.
pub fn up_next_step<'a>(state: &State, task: &'a Task) -> Option<&'a Step> {
    match up_next(state, task)?.what {
        Ahead::Step(id) => task.step(id),
        Ahead::Part(_) => None,
    }
}

#[cfg(test)]
#[path = "up_next_test.rs"]
mod tests;
