#[cfg(test)]
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::own_store::{self, OwnStore};

mod calls;
mod columns;

pub use calls::{Call, Calls};

const FOLDER: &str = "hook-runs";
const OPEN: &str = "open";
const LINES: &str = "jsonl";
const COLUMNS: &str = "cols";
const KEPT_DAYS: i64 = 30;
const TOOL_AT_MOST: usize = 64;
const NAME_AT_MOST: usize = 128;
const OPEN_AT_MOST: u64 = 4 * 1024;
const PRINT_AT_MOST: usize = 12;
const VERSION: u32 = 1;
const OVER_AFTER: Duration = Duration::from_secs(10);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Outcome {
    Ran,
    Failed,
    TimedOut,
    CutByAgent,
    Changed,
    Unregistered,
    NotAllowed,
    NoInterpreter,
    NotStarted,
    DistroUnread,
    TurnedOff,
}

impl Outcome {
    pub fn unchecked(self) -> bool {
        self != Self::Ran
    }

    pub fn word(self) -> &'static str {
        match self {
            Self::Ran => "ran",
            Self::Failed => "failed",
            Self::TimedOut => "timed-out",
            Self::CutByAgent => "cut-by-agent",
            Self::Changed => "changed",
            Self::Unregistered => "unregistered",
            Self::NotAllowed => "not-allowed",
            Self::NoInterpreter => "no-interpreter",
            Self::NotStarted => "not-started",
            Self::DistroUnread => "distro-unread",
            Self::TurnedOff => "turned-off",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Run {
    pub v: u32,
    pub id: String,
    pub at: jiff::Timestamp,
    pub hook: String,
    pub agent: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub distro: Option<String>,
    pub event: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool: Option<String>,
    pub outcome: Outcome,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub took_ms: Option<u64>,
    pub timeout_s: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub budget_ms: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub published: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    /// Whether it stopped a `before-tool` call or handed a `stop` turn back; left out where Tisty sees no effect.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub acted: Option<bool>,
    /// Whether, when it acted, it gave the agent a reason of its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spoke: Option<bool>,
    /// The script's own time, apart from Tisty's start around it in `took_ms`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub script_ms: Option<u64>,
}

impl Run {
    pub fn asked(at: jiff::Timestamp, hook: &str, agent: &str, event: &str) -> Self {
        Self {
            v: VERSION,
            id: ulid::Ulid::generate().to_string(),
            at,
            hook: bounded(hook, NAME_AT_MOST),
            agent: bounded(agent, NAME_AT_MOST),
            distro: None,
            event: bounded(event, NAME_AT_MOST),
            tool: None,
            outcome: Outcome::CutByAgent,
            code: None,
            took_ms: None,
            timeout_s: 0,
            budget_ms: None,
            published: None,
            version: None,
            acted: None,
            spoke: None,
            script_ms: None,
        }
    }

    pub fn with_tool(mut self, tool: Option<&str>) -> Self {
        self.tool = tool
            .map(|one| bounded(one, TOOL_AT_MOST))
            .filter(|one| !one.is_empty());
        self
    }

    fn over_by(&self) -> Option<jiff::Timestamp> {
        let allowed = Duration::from_secs(u64::from(self.timeout_s))
            + crate::agents::hook_run::SLACK
            + OVER_AFTER;
        self.at
            .checked_add(jiff::SignedDuration::try_from(allowed).ok()?)
            .ok()
    }
}

/// The yes a call ran under, by the first characters of that yes's print.
pub fn version_of(print: &str) -> Option<String> {
    Some(bounded(print, PRINT_AT_MOST)).filter(|one| !one.is_empty())
}

fn bounded(said: &str, most: usize) -> String {
    said.chars()
        .filter(|one| one.is_ascii_alphanumeric() || "_-.:@".contains(*one))
        .take(most)
        .collect()
}

pub struct Open {
    at: PathBuf,
}

// Left as `cut-by-agent` before the script starts: if the agent kills Tisty, it is the only trace.
pub fn begin(cache: &Path, run: &Run) -> Option<Open> {
    let folder = store(cache).folder().join(OPEN);
    std::fs::create_dir_all(&folder).ok()?;
    let at = folder.join(format!("{}.json", bounded(&run.id, NAME_AT_MOST)));
    let said = serde_json::to_vec(run).ok()?;
    std::fs::write(&at, said).ok()?;
    Some(Open { at })
}

pub fn end(cache: &Path, open: Option<Open>, run: &Run) {
    if !kept(cache, run) {
        return;
    }
    if let Some(open) = open {
        let _ = std::fs::remove_file(open.at);
    }
}

fn store(cache: &Path) -> OwnStore {
    OwnStore::of(cache, FOLDER)
}

pub fn kept(cache: &Path, run: &Run) -> bool {
    let Ok(mut line) = serde_json::to_string(run) else {
        return false;
    };
    line.push('\n');
    store(cache).appended(&day_file(run.at), line.as_bytes(), |folder| {
        pruned(folder, run.at);
    })
}

pub fn swept(cache: &Path, now: jiff::Timestamp) {
    for (at, run) in open_runs(cache) {
        if run.over_by().is_none_or(|over| over > now) {
            continue;
        }
        // Whoever renames it first keeps it, so two sweeps never keep one call twice.
        let claimed = at.with_extension(format!("swept-{}", std::process::id()));
        if std::fs::rename(&at, &claimed).is_ok() && kept(cache, &run) {
            let _ = std::fs::remove_file(claimed);
        }
    }
}

fn day_files(cache: &Path, since: jiff::Timestamp) -> Vec<PathBuf> {
    store(cache).files_from(LINES, &day_file(since))
}

fn overdue_open(cache: &Path, now: jiff::Timestamp) -> impl Iterator<Item = Run> {
    open_runs(cache)
        .into_iter()
        .map(|(_, run)| run)
        .filter(move |run| run.over_by().is_some_and(|over| over <= now))
}

pub fn read(cache: &Path, since: jiff::Timestamp) -> Vec<Run> {
    let days = day_files(cache, since);
    let now = jiff::Timestamp::now();
    let mut runs: Vec<Run> = in_parallel(&days, |day| day_runs(day).unwrap_or_default())
        .into_iter()
        .flatten()
        .chain(overdue_open(cache, now))
        .filter(|run| run.at >= since)
        .collect();
    runs.sort_by(|one, other| one.at.cmp(&other.at).then(one.id.cmp(&other.id)));
    runs.dedup_by(|one, other| one.id == other.id);
    runs
}

/// The calls `read` gives, in columns: a closed day comes from its `.cols`, written from its lines once.
pub fn read_calls(cache: &Path, since: jiff::Timestamp) -> Calls {
    let days = day_files(cache, since);
    let now = jiff::Timestamp::now();
    let today = day_file(now);
    let mut calls = Calls::default();
    for day in in_parallel(&days, |day| day_calls(day, &today)) {
        calls.append(&day, since);
    }
    let mut open = Calls::default();
    for run in overdue_open(cache, now) {
        open.push(&run);
    }
    calls.append(&open, since);
    calls.settled();
    calls
}

// A month of a hook on every tool is half a million lines; the window keeps at most a month of days.
fn in_parallel<T: Send>(days: &[PathBuf], each: impl Fn(&Path) -> T + Sync) -> Vec<T> {
    std::thread::scope(|scope| {
        let each = &each;
        let reading: Vec<_> = days
            .iter()
            .map(|day| {
                std::thread::Builder::new()
                    .spawn_scoped(scope, move || each(day))
                    .map_err(|_| each(day))
            })
            .collect();
        reading
            .into_iter()
            .map(|one| match one {
                Ok(parsing) => parsing
                    .join()
                    .unwrap_or_else(|panic| std::panic::resume_unwind(panic)),
                Err(parsed) => parsed,
            })
            .collect()
    })
}

fn day_text(day: &Path) -> Option<String> {
    std::fs::read_to_string(day).ok()
}

fn runs_of(text: &str) -> Vec<Run> {
    text.lines()
        .filter_map(|line| serde_json::from_str::<Run>(line).ok())
        .collect()
}

fn day_runs(day: &Path) -> Option<Vec<Run>> {
    day_text(day).map(|text| runs_of(&text))
}

fn columns_of(day: &Path) -> PathBuf {
    day.with_extension(COLUMNS)
}

// The lines stay the truth: a day still being written, or one whose lines grew since, is read from them.
fn day_calls(day: &Path, today: &str) -> Calls {
    let closed = day
        .file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name < today);
    let covered = std::fs::metadata(day).map(|meta| meta.len()).ok();
    if closed && let Some(covered) = covered {
        let kept = std::fs::read(columns_of(day)).ok();
        if let Some(calls) = kept.and_then(|bytes| columns::read(&bytes, covered)) {
            return calls;
        }
    }
    let Some(text) = day_text(day) else {
        return Calls::default();
    };
    let mut calls = Calls::of(&runs_of(&text));
    calls.sorted();
    if closed {
        let written = u64::try_from(text.len())
            .ok()
            .and_then(|covered| columns::written(&calls, covered));
        if let Some(bytes) = written {
            keep_columns(day, &bytes);
        }
    }
    calls
}

fn keep_columns(day: &Path, bytes: &[u8]) {
    static WRITING: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let at = columns_of(day);
    let writing = at.with_extension(format!(
        "{COLUMNS}-{}-{}",
        std::process::id(),
        WRITING.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    let kept = std::fs::write(&writing, bytes).and_then(|()| std::fs::rename(&writing, &at));
    if kept.is_err() {
        let _ = std::fs::remove_file(writing);
    }
}

fn open_runs(cache: &Path) -> Vec<(PathBuf, Run)> {
    std::fs::read_dir(store(cache).folder().join(OPEN))
        .into_iter()
        .flatten()
        .flatten()
        .map(|one| one.path())
        .filter(|one| one.extension().is_some_and(|ext| ext == "json"))
        .filter(|one| std::fs::metadata(one).is_ok_and(|meta| meta.len() <= OPEN_AT_MOST))
        .filter_map(|one| {
            let run = serde_json::from_slice::<Run>(&std::fs::read(&one).ok()?).ok()?;
            Some((one, run))
        })
        .collect()
}

fn day_file(at: jiff::Timestamp) -> String {
    own_store::day_file(at, LINES)
}

fn pruned(folder: &Path, now: jiff::Timestamp) {
    let Ok(oldest) = now.checked_sub(jiff::SignedDuration::from_hours(24 * KEPT_DAYS)) else {
        return;
    };
    OwnStore::at(folder.to_path_buf()).removed_before(&day_file(oldest), |path| {
        let dated = path
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.starts_with(|first: char| first.is_ascii_digit()));
        dated && path.is_file()
    });
}

#[cfg(test)]
#[path = "hook_runs_test.rs"]
mod tests;
