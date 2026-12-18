use serde_json::{Value, json};
use tisty_core::model::{StepCount, Task};
use tisty_core::{Paths, State};

use super::super::asked::{how_many, text};
use super::super::chores::seen_task;
use super::super::jsonrpc::mirrored;
use super::super::{Refused, opened};
use super::SIFTS;
use tisty_core::api::tasks::mother;
use tisty_core::api::tasks::task_state;
use tisty_core::api::tasks::up_next;

const PARTS_BY_DEFAULT: u64 = 50;
const PARTS_AT_MOST: u64 = 100;
const UP_NEXT_SHOWN: usize = 80;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Stage {
    Blocked,
    UnderWay,
    Waiting,
    NotStarted,
}

impl Stage {
    pub(super) fn said(self) -> &'static str {
        match self {
            Stage::Blocked => "blocked",
            Stage::UnderWay => "under_way",
            Stage::Waiting => "waiting",
            Stage::NotStarted => "not_started",
        }
    }

    fn told(self) -> &'static str {
        match self {
            Stage::Blocked => "blocked",
            Stage::UnderWay => "under way",
            Stage::Waiting => "waiting on the person",
            Stage::NotStarted => "not started",
        }
    }
}

pub(super) fn asked(args: &Value) -> bool {
    text(args, "part_of").is_some()
        && text(args, "query").is_none()
        && ["scope", "lines"]
            .iter()
            .all(|key| args.get(*key).is_none())
        && SIFTS
            .iter()
            .all(|key| *key == "part_of" || args.get(*key).is_none())
}

pub(super) fn stage(task: &Task, state_line: Option<&str>) -> Stage {
    if state_line.is_some_and(task_state::blocked) {
        return Stage::Blocked;
    }
    if task.resolved.is_some() {
        return Stage::Waiting;
    }
    let count = task.step_count();
    // A part worked only through notes or records reads as begun, as its mother's index says.
    let written =
        task.part_of.is_some() && mother::part_stage(task) == tisty_core::model::StepStage::Doing;
    match count.done + count.said > 0 || state_line.is_some() || written {
        true => Stage::UnderWay,
        false => Stage::NotStarted,
    }
}

pub(super) fn state_line(paths: &Paths, state: &State, task: &Task) -> Option<String> {
    task_state::first_line(paths, state, task)
}

pub(in crate::mcp) struct Progress {
    stage: Stage,
    count: StepCount,
    up_next: Option<String>,
    open: bool,
    state: Option<String>,
    old: Option<task_state::Since>,
}

pub(in crate::mcp) fn progress(paths: &Paths, state: &State, task: &Task) -> Progress {
    let line = state_line(paths, state, task);
    Progress {
        stage: stage(task, line.as_deref()),
        count: task.step_count(),
        up_next: up_next::up_next_step(state, task).map(|step| match step.open() {
            true => cut(step.text.trim()),
            false => format!("{} (ticked)", cut(step.text.trim())),
        }),
        open: task.steps.iter().any(|step| step.open()),
        old: task_state::since(state, task).filter(|since| line.is_some() && since.old()),
        state: line,
    }
}

impl Progress {
    pub(in crate::mcp) fn how_far(&self) -> String {
        let mut said = self.stage.told().to_string();
        let StepCount {
            done,
            said: word,
            all,
            discarded,
        } = self.count;
        match (self.open, all, word) {
            (_, 0, _) => {}
            (false, all, 0) => {
                said.push_str(&format!(", all {all} steps ticked{}", set_aside(discarded)))
            }
            (_, all, _) => {
                said.push_str(&format!(
                    ", {done} of {all} steps ticked{}{}",
                    word_waiting(word),
                    set_aside(discarded)
                ));
                if let Some(up_next) = &self.up_next {
                    said.push_str(&format!(", up next {up_next:?}"));
                }
            }
        }
        said
    }

    pub(in crate::mcp) fn told(&self) -> String {
        self.told_beside(None)
    }

    pub(in crate::mcp) fn told_beside(&self, edits: Option<&str>) -> String {
        let mut said = self.how_far();
        match &self.state {
            Some(line) => {
                said.push_str(&format!("; state: {line}"));
                let moved = match self.old.is_some_and(|since| since.parts > 0) {
                    true => "its steps, notes or parts",
                    false => "its steps or notes",
                };
                match (self.old.is_some(), edits) {
                    (true, None) => said.push_str(&format!(" (older than {moved})")),
                    (true, Some(edits)) => said.push_str(&format!(
                        " (older than {moved}, and than the last edits in this folder, {edits})"
                    )),
                    (false, Some(edits)) => said.push_str(&format!(
                        " (older than the last edits in this folder, {edits})"
                    )),
                    (false, None) => {}
                }
            }
            None => {
                if let Some(edits) = edits {
                    said.push_str(&format!(
                        "; no state written, last edits in this folder {edits}"
                    ));
                }
            }
        }
        said
    }

    pub(in crate::mcp) fn put(&self, into: &mut Value) {
        into["stage"] = json!(self.stage.said());
        counted(into, self.count);
        if let Some(line) = &self.state {
            into["state"] = json!(line);
        }
        if self.old.is_some() {
            into["state_old"] = json!(true);
        }
    }
}

fn counted(into: &mut Value, count: StepCount) {
    if count.all > 0 {
        into["steps"] = json!([count.done, count.all]);
    }
    if count.said > 0 {
        into["steps_said"] = json!(count.said);
    }
}

pub(in crate::mcp) fn word_waiting(said: usize) -> String {
    match said {
        0 => String::new(),
        said => format!(", {said} said done and waiting on the person"),
    }
}

pub(in crate::mcp) fn set_aside(discarded: usize) -> String {
    match discarded {
        0 => String::new(),
        discarded => format!(", {discarded} discarded"),
    }
}

fn cut(step: &str) -> String {
    match step.char_indices().nth(UP_NEXT_SHOWN) {
        Some((at, _)) => format!("{}…", &step[..at]),
        None => step.to_string(),
    }
}

pub(in crate::mcp) use tisty_core::api::tasks::task_state::last_moved;

pub(in crate::mcp) fn view(paths: &Paths, args: &Value) -> Result<Value, Refused> {
    let (state, _) = opened(paths)?;
    let said = text(args, "part_of").unwrap_or_default();
    let (whole_id, whole) = seen_task(&state, &said)?;
    let most = how_many(args, PARTS_BY_DEFAULT, PARTS_AT_MOST);
    let past = args.get("after").and_then(Value::as_u64).unwrap_or(0) as usize;
    let parts: Vec<&Task> = state
        .tasks
        .values()
        .filter(|one| one.part_of == Some(whole_id) && !one.folded())
        .collect();
    let closed = parts.iter().filter(|one| !one.is_open()).count();
    let mut open: Vec<(Stage, jiff::Timestamp, &Task, Option<String>)> = parts
        .iter()
        .filter(|one| one.is_open())
        .map(|one| {
            let line = state_line(paths, &state, one);
            (stage(one, line.as_deref()), last_moved(one), *one, line)
        })
        .collect();
    open.sort_by_key(|(stage, moved, task, _)| (*stage, std::cmp::Reverse(*moved), task.id));
    let mut counts = serde_json::Map::new();
    for stage in [
        Stage::Blocked,
        Stage::UnderWay,
        Stage::Waiting,
        Stage::NotStarted,
    ] {
        counts.insert(
            stage.said().into(),
            json!(open.iter().filter(|one| one.0 == stage).count()),
        );
    }
    let total = open.len();
    let shown: Vec<&(Stage, jiff::Timestamp, &Task, Option<String>)> =
        open.iter().skip(past).take(most).collect();
    let rows: Vec<Value> = shown
        .iter()
        .map(|(stage, moved, task, line)| row(*stage, *moved, task, line.as_deref()))
        .collect();
    let mut kept = json!({
        "project": { "id": whole.id.to_string(), "title": whole.title },
        "stages": counts,
        "closed": closed,
        "parts": rows,
        "total": total,
    });
    if past + rows.len() < total {
        kept["next"] = json!(format!(
            "`after` {} brings the next of the {total} open parts.",
            past + rows.len()
        ));
    }
    let lines: Vec<String> = shown
        .iter()
        .map(|(stage, moved, task, line)| {
            let steps = match task.step_count() {
                StepCount { all: 0, .. } => String::new(),
                StepCount {
                    done,
                    said,
                    all,
                    discarded,
                } => {
                    format!(
                        ", {done}/{all} steps{}{}",
                        word_waiting(said),
                        set_aside(discarded)
                    )
                }
            };
            let said = line
                .as_deref()
                .map(|one| format!("\n  {one}"))
                .unwrap_or_default();
            format!(
                "{} — {:?} [{}], last moved {}{steps}{said}",
                stage.told(),
                task.title,
                task.id,
                day(*moved)
            )
        })
        .collect();
    let text = format!(
        "{:?} has {total} open part(s): {}; {closed} closed.\n{}",
        whole.title,
        [
            Stage::Blocked,
            Stage::UnderWay,
            Stage::Waiting,
            Stage::NotStarted
        ]
        .iter()
        .map(|stage| format!(
            "{} {}",
            open.iter().filter(|one| one.0 == *stage).count(),
            stage.told()
        ))
        .collect::<Vec<_>>()
        .join(", "),
        lines.join("\n")
    );
    super::super::each::said_once(&mut kept, &["parts"]);
    Ok(mirrored(text, kept))
}

fn row(stage: Stage, moved: jiff::Timestamp, task: &Task, line: Option<&str>) -> Value {
    let mut one = json!({
        "id": task.id.to_string(),
        "title": task.title,
        "stage": stage.said(),
        "moved": day(moved),
    });
    counted(&mut one, task.step_count());
    if let Some(line) = line {
        one["state"] = json!(line);
    }
    one
}

pub(super) fn day(at: jiff::Timestamp) -> String {
    at.to_zoned_datetime(jiff::tz::TimeZone::system())
        .date()
        .to_string()
}

#[cfg(test)]
#[path = "project_test.rs"]
mod tests;
