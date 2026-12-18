use std::sync::Mutex;

use serde::Serialize;
use tisty_core::State;
use tisty_core::api::tasks::mother::{self, StateOf, Waiting};
use tisty_core::api::tasks::up_next::{Ahead, Level, Why};
use tisty_core::model::{Record, RecordKind, StepStage, Task, TaskId};

use crate::{Answer, Refusal, Session, held};
use tisty_core::api::documents::docs;
use tisty_core::api::tasks::record_link;
use tisty_core::api::tasks::task_docs;
use tisty_core::api::tasks::up_next;

/// What the window draws of a step beside its line: the stage the core reads, its open records and its page.
#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct StepLayer {
    pub id: String,
    pub stage: StepStage,
    pub prs: usize,
    /// Its open branches with no pull request yet, told apart from `prs`.
    pub branches: usize,
    pub issues: usize,
    pub pending: usize,
    pub notes: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<StepPage>,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct StepPage {
    pub id: String,
    pub file: String,
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum AheadWhy {
    FailedPr,
    OpenIssue,
    Important,
    Doing,
    Todo,
    SayDone,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AheadStep {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub step: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub part: Option<String>,
    pub why: AheadWhy,
}

/// One part of a whole, composed from the part itself when read: nothing of it is kept on the whole.
#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PartLayer {
    pub id: String,
    pub title: String,
    pub stage: StepStage,
    pub done: usize,
    pub all: usize,
    pub failed: usize,
    pub issues: usize,
    /// Pending items still open, so the line beside the button can say all that is left.
    pub pending: usize,
    /// Steps set aside, said beside an agent's word that the part is done.
    pub discarded: usize,
    pub important: usize,
    pub alert: bool,
    pub for_person: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub waiting: Option<&'static str>,
    pub prs: Vec<Record>,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PreviousTurn {
    pub id: String,
    pub dropped: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub closed: Option<String>,
    pub done: usize,
    pub of: usize,
    pub open_prs: usize,
    pub open_branches: usize,
    pub open_issues: usize,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TurnsLayer {
    pub at: usize,
    pub of: usize,
    pub kept: usize,
    pub skipped: usize,
    pub dropped: usize,
    pub streak: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub previous: Option<PreviousTurn>,
}

/// Whose the state on a routine's shared page is: written by an earlier turn, or not this closed turn's at all.
#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", tag = "of")]
pub enum StateLayer {
    Earlier {
        #[serde(skip_serializing_if = "Option::is_none")]
        at: Option<String>,
    },
    Hidden,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct FinishedLayer {
    pub dropped: bool,
    /// The closing word only when it says how the task ended: a word to drop it never tells a done one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub word: Option<String>,
    pub unticked: Vec<String>,
    pub open_prs: usize,
    pub open_branches: usize,
    pub open_issues: usize,
}

#[derive(Debug, Default, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Layers {
    pub steps: Vec<StepLayer>,
    pub up_next: Vec<AheadStep>,
    /// What the person wrote under the page's closing heading, read only once the task is closed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub closed_with: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub parts: Vec<PartLayer>,
    /// The whole's records a part also holds, told once on the part's side.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub on_parts: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub turns: Option<TurnsLayer>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<StateLayer>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub finished: Option<FinishedLayer>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub linked: Vec<record_link::LinkedPr>,
}

/// A branch with no pull request yet is never counted as an open pull request.
fn open_of(task: &Task, step: tisty_core::model::StepId, kind: RecordKind) -> usize {
    task.records
        .iter()
        .filter(|one| {
            one.step == Some(step) && one.kind == kind && one.stage.open() && !one.is_branch()
        })
        .count()
}

/// The core's order, cut as the window shows it: every important item and every step under way, then only the first not begun, or else the first part left to say done.
fn up_next_of(state: &State, task: &Task) -> Vec<AheadStep> {
    if up_next::up_next(state, task).is_none() {
        return Vec::new();
    }
    let line = up_next::line_of(state, task);
    let todo = line
        .iter()
        .position(|one| one.level() >= Level::Todo)
        .map_or(line.len(), |at| at + 1);
    line.into_iter()
        .take(todo)
        .map(|one| AheadStep {
            step: match one.what {
                Ahead::Step(id) => Some(id.to_string()),
                Ahead::Part(_) => None,
            },
            part: match one.what {
                Ahead::Part(id) => Some(id.to_string()),
                Ahead::Step(_) => None,
            },
            why: match one.why {
                Why::FailedPr => AheadWhy::FailedPr,
                Why::OpenIssue => AheadWhy::OpenIssue,
                Why::Important => AheadWhy::Important,
                Why::Doing => AheadWhy::Doing,
                Why::Todo => AheadWhy::Todo,
                Why::SayDone => AheadWhy::SayDone,
            },
        })
        .collect()
}

pub fn layers_of(state: &State, id: TaskId) -> Option<Layers> {
    let task = state.tasks.get(&id)?;
    let steps = task
        .steps
        .iter()
        .map(|step| StepLayer {
            id: step.id.to_string(),
            stage: task.stage_of(step),
            prs: open_of(task, step.id, RecordKind::Pr),
            branches: task
                .records
                .iter()
                .filter(|one| one.step == Some(step.id) && one.stage.open() && one.is_branch())
                .count(),
            issues: open_of(task, step.id, RecordKind::Issue),
            pending: open_of(task, step.id, RecordKind::Pending),
            notes: task
                .journal()
                .filter(|entry| entry.step == Some(step.id))
                .count(),
            page: state.step_page(id, step.id).map(|page| StepPage {
                id: page.id.to_string(),
                file: page.file.clone(),
            }),
        })
        .collect();
    Some(Layers {
        steps,
        up_next: up_next_of(state, task),
        parts: parts_of(state, id),
        on_parts: on_parts(state, task),
        turns: turns_of(state, task),
        state: state_of(state, task),
        finished: finished_of(task),
        linked: record_link::linked_prs_beside_parts(state, task),
        ..Layers::default()
    })
}

fn part_of(state: &State, line: mother::PartLine) -> PartLayer {
    let part = line.part;
    PartLayer {
        id: part.id.to_string(),
        title: part.title.clone(),
        stage: line.stage,
        done: line.steps.done,
        all: line.steps.all,
        failed: line.failed,
        issues: line.issues,
        pending: part
            .records
            .iter()
            .filter(|one| one.kind == RecordKind::Pending && one.stage.open())
            .count(),
        discarded: line.steps.discarded,
        important: line.important,
        alert: line.alert(),
        for_person: !state.agents_own(part),
        waiting: line.waiting.map(|word| match word {
            Waiting::SaidDone => "saidDone",
            Waiting::SaidNotDoing => "saidNotDoing",
        }),
        prs: part
            .records
            .iter()
            .filter(|one| one.kind == RecordKind::Pr)
            .cloned()
            .collect(),
    }
}

fn parts_of(state: &State, id: TaskId) -> Vec<PartLayer> {
    mother::part_lines(state, id)
        .into_iter()
        .map(|line| part_of(state, line))
        .collect()
}

fn on_parts(state: &State, task: &Task) -> Vec<String> {
    let own: Vec<_> = mother::own_records(state, task)
        .into_iter()
        .map(|one| one.id)
        .collect();
    task.records
        .iter()
        .filter(|one| !own.contains(&one.id))
        .map(|one| one.id.to_string())
        .collect()
}

fn turns_of(state: &State, task: &Task) -> Option<TurnsLayer> {
    let turns = mother::turns(state, task)?;
    Some(TurnsLayer {
        at: turns.at,
        of: turns.of,
        kept: turns.kept,
        skipped: turns.skipped,
        dropped: turns.dropped,
        streak: turns.streak,
        previous: turns.previous.map(|one| PreviousTurn {
            id: one.id.to_string(),
            dropped: one.status == tisty_core::model::Status::Dropped,
            closed: one.closed.map(|at| at.to_string()),
            done: one.done,
            of: one.of,
            open_prs: one.open_prs,
            open_branches: one.open_branches,
            open_issues: one.open_issues,
        }),
    })
}

fn state_of(state: &State, task: &Task) -> Option<StateLayer> {
    match mother::state_of(state, task) {
        StateOf::Own => None,
        StateOf::Earlier(at) => Some(StateLayer::Earlier {
            at: at.map(|one| one.to_string()),
        }),
        StateOf::Hidden => Some(StateLayer::Hidden),
    }
}

fn finished_of(task: &Task) -> Option<FinishedLayer> {
    let finished = mother::finished(task)?;
    Some(FinishedLayer {
        dropped: finished.dropped,
        word: finished.word.map(|one| one.body.clone()),
        unticked: finished
            .unticked
            .iter()
            .map(|one| one.id.to_string())
            .collect(),
        open_prs: finished.open_prs,
        open_branches: finished.open_branches,
        open_issues: finished.open_issues,
    })
}

#[tauri::command(async)]
pub fn task_layers(session: tauri::State<'_, Mutex<Session>>, id: String) -> Answer<Layers> {
    let id: TaskId = id.parse().map_err(|_| Refusal::of("notATaskId"))?;
    let mut session = held(&session);
    session.reload()?;
    let mut layers = layers_of(&session.state, id).ok_or_else(|| Refusal::of("notATaskId"))?;
    // What the task's pages link to, «Notes» among them, is on disk, so it is read here.
    if let Some(task) = session.state.tasks.get(&id) {
        let docs = session.paths.docs();
        layers.linked = record_link::linked_prs_in_pages(&session.state, &docs, task);
    }
    if session
        .state
        .tasks
        .get(&id)
        .is_some_and(|task| !task.is_open())
    {
        layers.closed_with = closed_with(&session.state, &session.paths.docs(), id);
    }
    Ok(layers)
}

fn closed_with(state: &State, docs: &std::path::Path, id: TaskId) -> Option<String> {
    let words = task_docs::of(state, task_docs::owner(state, id))?;
    let page = docs::read(docs, &words.file).ok()?;
    task_docs::closed_with(&page)
}

#[cfg(test)]
#[path = "layers_test.rs"]
mod tests;
