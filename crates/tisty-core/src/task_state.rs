use jiff::Timestamp;

use crate::event::{DeviceId, Op, PageChange, Paged};
use crate::model::{LogEntry, Task, TaskId};
use crate::state::State;

pub const HEADING: &str = "core.taskPage.state";

pub fn headings() -> &'static [&'static str] {
    crate::i18n::headings(HEADING)
}

// Every pickup of the task reads it whole, so it says what stands and nothing of how it got there.
pub const STATE_AT_MOST: usize = 3_000;

const WRITTEN_ALONGSIDE_SECONDS: i64 = 10 * 60;

pub fn named(section: &str) -> bool {
    headings()
        .iter()
        .any(|one| one.strip_prefix("## ") == Some(section.trim()))
}

pub fn section(body: &str) -> Option<&str> {
    crate::closing::held(body, headings()).map(|(_, words)| &body[words])
}

pub fn heading_in(body: &str) -> Option<&'static str> {
    headings()
        .iter()
        .find(|one| crate::closing::held(body, &[**one]).is_some())
        .map(|one| one.trim_start_matches("## "))
}

pub fn said(body: &str) -> Option<&str> {
    section(body)
        .map(str::trim)
        .filter(|words| !words.is_empty())
}

const BLOCKED: [&str; 3] = ["bloqueada:", "bloqueado:", "blocked:"];

pub fn first_line(paths: &crate::Paths, state: &crate::State, task: &Task) -> Option<String> {
    let stated = task.stated_at?;
    let owner = crate::task_docs::owner(state, task.id);
    let kept = crate::task_docs::of(state, owner)?;
    let root = paths.docs();
    let at = crate::docs::resolve(&root, &kept.file).ok()?;
    let told = std::fs::metadata(&at).ok()?;
    let stamp = Stamp {
        stated,
        len: told.len(),
        modified: told.modified().ok(),
    };
    if let Some(line) = remembered(&at, &stamp) {
        return line;
    }
    let body = crate::docs::read(&root, &kept.file).ok()?;
    let line = first_of(&body);
    remember(at, stamp, line.clone());
    line
}

fn first_of(body: &str) -> Option<String> {
    let first = said(body)?.lines().map(str::trim).find(|one| {
        !one.is_empty()
            && heading_words(one).is_none()
            && crate::assistant_notes::signed(one).is_empty()
    })?;
    Some(crate::view::clipped(first))
}

/// A snapshot asks for every shown page's state, so a page read once is not read again until it moves.
#[derive(Clone, PartialEq, Eq)]
struct Stamp {
    stated: Timestamp,
    len: u64,
    modified: Option<std::time::SystemTime>,
}

type Read = std::collections::HashMap<std::path::PathBuf, (Stamp, Option<String>)>;

const READ_AT_MOST: usize = 4_096;

fn read() -> std::sync::MutexGuard<'static, Read> {
    static READ: std::sync::OnceLock<std::sync::Mutex<Read>> = std::sync::OnceLock::new();
    READ.get_or_init(Default::default)
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn remembered(at: &std::path::Path, stamp: &Stamp) -> Option<Option<String>> {
    read()
        .get(at)
        .filter(|(was, _)| was == stamp)
        .map(|(_, line)| line.clone())
}

fn remember(at: std::path::PathBuf, stamp: Stamp, line: Option<String>) {
    let mut read = read();
    if read.len() >= READ_AT_MOST {
        read.clear();
    }
    read.insert(at, (stamp, line));
}

fn heading_words(line: &str) -> Option<&str> {
    let marks = line.chars().take_while(|one| *one == '#').count();
    let rest = &line[marks..];
    ((1..=6).contains(&marks) && rest.starts_with([' ', '\t'])).then(|| rest.trim())
}

pub fn untitled(state: &str) -> &str {
    let state = state.trim_start();
    let (first, rest) = state.split_once('\n').unwrap_or((state, ""));
    match heading_words(first.trim_end()).is_some_and(named) && !rest.trim().is_empty() {
        true => rest,
        false => state,
    }
}

pub fn blocked(line: &str) -> bool {
    let bare = crate::text::folded(line.trim_start_matches(['*', '_', ' ', '>', '-']));
    BLOCKED.iter().any(|one| bare.starts_with(one))
}

pub fn held_up(paths: &crate::Paths, state: &crate::State, task: &Task) -> bool {
    task.is_open() && first_line(paths, state, task).is_some_and(|line| blocked(&line))
}

const TELLING: [&str; 5] = [
    "core.taskPage.description",
    "core.taskPage.steps",
    "core.taskPage.notes",
    "core.taskPage.assistantNotes",
    "core.routinePage.everyRound",
];

fn spoken_in(body: &str) -> Option<&'static str> {
    let heads: Vec<&str> = body.lines().map(str::trim_end).collect();
    let said = |lang: &str| -> Vec<&'static str> {
        TELLING
            .iter()
            .map(|key| crate::i18n::t(lang, key))
            .collect()
    };
    let heard = |lang: &str| {
        TELLING
            .iter()
            .filter(|key| heads.contains(&crate::i18n::heading(lang, key).as_str()))
            .count()
    };
    // Two languages can share a heading word (Notes is English and French), so the one with the most wins.
    let most = crate::i18n::languages().map(heard).max().unwrap_or(0);
    if most == 0 {
        return None;
    }
    let mut holding: Vec<&'static str> = crate::i18n::languages()
        .filter(|lang| heard(lang) == most)
        .collect();
    holding.dedup_by(|later, earlier| said(later) == said(earlier));
    match holding.as_slice() {
        [only] => Some(*only),
        _ => None,
    }
}

pub fn stated(body: &str, state: &str, lang: &str) -> String {
    let line = if body.contains("\r\n") { "\r\n" } else { "\n" };
    let state = crate::assistant_notes::kept_inside(untitled(&state.replace("\r\n", "\n")).trim())
        .replace('\n', line);
    if let Some((_, words)) = crate::closing::held(body, headings()) {
        let head = body[..words.start].trim_end_matches(['\n', '\r']);
        let rest = &body[words.end..];
        let tail = if rest.is_empty() { "" } else { line };
        return format!("{head}{line}{line}{state}{line}{tail}{rest}");
    }
    let heading = crate::i18n::heading(spoken_in(body).unwrap_or(lang), HEADING);
    let before = crate::closing::held(body, crate::task_docs::notes())
        .or_else(|| crate::closing::held(body, crate::assistant_notes::headings()))
        .map(|(head, _)| head.start);
    match before {
        Some(at) => {
            let top = body[..at].trim_end_matches(['\n', '\r']);
            format!(
                "{top}{line}{line}{heading}{line}{line}{state}{line}{line}{}",
                &body[at..]
            )
        }
        None => {
            let top = body.trim_end_matches(['\n', '\r']);
            format!("{top}{line}{line}{heading}{line}{line}{state}{line}")
        }
    }
}

pub(crate) fn paged(task: &mut Task, d: &Paged, at: Timestamp, by: &DeviceId) {
    let into = named(&d.section);
    match &d.change {
        PageChange::Removed if into => unstated(task),
        PageChange::Renamed { from } if named(from) && !into => unstated(task),
        PageChange::Added | PageChange::Written | PageChange::Renamed { .. } if into => {
            task.stated_at = Some(at);
            task.stated_by = Some(by.clone());
        }
        _ => {}
    }
}

fn unstated(task: &mut Task) {
    task.stated_at = None;
    task.stated_by = None;
}

pub(crate) fn steps_moved(op: &Op) -> Option<TaskId> {
    match op {
        Op::StepAdd { id, .. }
        | Op::StepDone { id, .. }
        | Op::StepUndone { id, .. }
        | Op::StepSaid { id, .. }
        | Op::StepUnsaid { id, .. }
        | Op::StepText { id, .. }
        | Op::StepRemove { id, .. }
        | Op::StepDrop { id, .. }
        | Op::StepUndrop { id, .. } => Some(*id),
        _ => None,
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Since {
    pub steps: bool,
    pub notes: usize,
    /// Parts that moved after the state was written, beyond the minutes it was written alongside.
    pub parts: usize,
}

impl Since {
    pub fn old(self) -> bool {
        self.steps || self.notes > 0 || self.parts > 0
    }
}

/// The last time anything moved on the task: made, a log entry, closed, its state or its steps.
pub fn last_moved(task: &Task) -> Timestamp {
    let made =
        Timestamp::from_millisecond(task.id.timestamp_ms() as i64).unwrap_or(Timestamp::UNIX_EPOCH);
    task.log
        .iter()
        .map(|one| one.at)
        .chain(task.completed_at)
        .chain(task.stated_at)
        .chain(task.steps_moved_at)
        .fold(made, std::cmp::max)
}

/// What moved on the task after its state was written; a mother's state also ages with its parts.
/// A part has no one device behind its moves, so one that moved within the minutes after the state
/// reads as written alongside it, whoever moved it.
pub fn since(state: &State, task: &Task) -> Option<Since> {
    let at = task.stated_at?;
    let alongside = |one: &LogEntry| {
        one.by.is_some()
            && one.by == task.stated_by
            && one.at.duration_since(at).as_secs() <= WRITTEN_ALONGSIDE_SECONDS
    };
    Some(Since {
        steps: task.steps_moved_at.is_some_and(|moved| moved > at),
        notes: task
            .journal()
            .filter(|one| one.at > at && !alongside(one))
            .count(),
        // A part holds no parts, so only a task of its own is looked over for them.
        parts: match task.part_of {
            Some(_) => Vec::new(),
            None => crate::mother::parts_of(state, task.id),
        }
        .into_iter()
        .filter(|part| last_moved(part).duration_since(at).as_secs() > WRITTEN_ALONGSIDE_SECONDS)
        .count(),
    })
}

#[cfg(test)]
#[path = "task_state_test.rs"]
mod tests;
