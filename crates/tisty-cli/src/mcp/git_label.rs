use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use tisty_core::Paths;
use tisty_core::api::mcp::local_git::{
    CommitAt, Said, Standing, commit_at, found, learned, origin, root_of, standing,
};
use tisty_core::api::tasks::record_link;
use tisty_core::model::{Record, RecordKind, TaskId};

static WARNED: Mutex<BTreeSet<TaskId>> = Mutex::new(BTreeSet::new());
static HELD_COMMITS: Mutex<BTreeSet<(TaskId, String)>> = Mutex::new(BTreeSet::new());
// The folder this server runs in and its origin, read once: it does not move while the server lives.
static HERE: OnceLock<Option<(PathBuf, String)>> = OnceLock::new();

const READ_FOR: Duration = Duration::from_millis(400);
const RECORDS_READ: usize = 3;
pub(crate) const AS_OF: &str = "git on this computer, as of its last `git fetch`";
pub(crate) const LEARNS: &str = "Tisty learns a repo's folder when this MCP server runs inside a \
                                 clone of it, or when the hook sees a record written from one; the \
                                 person can also pick it in the window.";

#[derive(Debug, Clone, Default)]
pub(crate) struct Asked {
    pub repo: Option<String>,
    pub branch: Option<String>,
    pub commit: Option<String>,
    pub url: Option<String>,
}

impl Asked {
    pub fn of(record: &Record) -> Self {
        Self {
            repo: record.repo.clone(),
            branch: record.branch.clone(),
            commit: record.commit.clone(),
            url: record.url.clone(),
        }
    }

    fn linked(&self) -> Option<record_link::Link> {
        self.url.as_deref().and_then(record_link::read)
    }
}

/// What a reading came to: git was read, or why it could not be. Nothing to look at is `None`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Looked {
    Read(Read),
    Unread(Unread),
}

/// A record's branch as git reads it, and where its commit lives when it names one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Read {
    pub standing: Standing,
    pub commit: Option<(String, CommitAt)>,
}

impl Read {
    fn only(standing: Standing) -> Self {
        Self {
            standing,
            commit: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Unread {
    NoFolder(String),
    NoRepo,
    Allowance,
}

impl Unread {
    pub fn why(&self) -> String {
        match self {
            Self::NoFolder(repo) => format!("no folder known on this computer for {repo}"),
            Self::NoRepo => "the record names no `repo`, and no `url` names one".to_string(),
            Self::Allowance => format!("{RECORDS_READ} records are read per answer"),
        }
    }

    /// What it takes for the next reading to look.
    pub fn way(&self) -> &'static str {
        match self {
            Self::NoFolder(_) => LEARNS,
            Self::NoRepo => {
                "`task_note` with the record's `ref` and `repo` (`host/owner/name`) names it."
            }
            Self::Allowance => "`workspace_read` with the record's `ref` reads that one.",
        }
    }

    pub fn kept(&self) -> Value {
        let mut kept = json!({
            "said": "not_read",
            "why": match self {
                Self::NoFolder(_) => "no_folder",
                Self::NoRepo => "no_repo",
                Self::Allowance => "allowance",
            },
        });
        if let Self::NoFolder(repo) = self {
            kept["repo"] = json!(repo);
        }
        kept
    }
}

/// One allowance for a whole answer: three records at most, read within 400 ms.
pub(crate) struct Reader {
    cache: PathBuf,
    deadline: Instant,
    left: usize,
    explained: BTreeSet<Unread>,
}

impl Reader {
    pub fn new(paths: &Paths) -> Self {
        Self {
            cache: paths.cache().to_path_buf(),
            deadline: deadline(),
            left: RECORDS_READ,
            explained: BTreeSet::new(),
        }
    }

    pub fn record(&mut self, record: &Record) -> Option<Looked> {
        match record.kind == RecordKind::Pr && record.stage.open() {
            true => self.read(&Asked::of(record)),
            false => None,
        }
    }

    pub fn read(&mut self, asked: &Asked) -> Option<Looked> {
        if asked.branch.is_none() && asked.commit.is_none() && asked.url.is_none() {
            return None;
        }
        let linked = asked.linked();
        let Some(repo) = linked
            .as_ref()
            .and_then(|one| one.repo.clone())
            .or_else(|| asked.repo.clone())
        else {
            return Some(Looked::Unread(Unread::NoRepo));
        };
        let Some(root) = folder(&self.cache, &repo) else {
            return Some(Looked::Unread(Unread::NoFolder(repo)));
        };
        let Some(left) = self.left.checked_sub(1) else {
            return Some(Looked::Unread(Unread::Allowance));
        };
        self.left = left;
        if Instant::now() >= self.deadline {
            return Some(Looked::Read(Read::only(Standing {
                said: Said::Unchecked,
                dirty_in: None,
            })));
        }
        let standing = standing(
            &root,
            asked.branch.as_deref(),
            asked.commit.as_deref(),
            linked.and_then(|one| one.number),
            self.deadline,
        );
        let commit = asked
            .commit
            .as_deref()
            .map(|one| (one.to_string(), commit_at(&root, one, self.deadline)));
        Some(Looked::Read(Read { standing, commit }))
    }

    /// "not read" with its reason the first time in an answer, and alone after that.
    pub fn unread_label(&mut self, unread: &Unread) -> String {
        match self.explained.insert(unread.clone()) {
            true => format!("not read: {}", unread.why()),
            false => "not read".to_string(),
        }
    }
}

/// The folder of `repo` on this computer: the one kept for it, or the server's own when it is a clone of it.
pub(crate) fn folder(cache: &Path, repo: &str) -> Option<PathBuf> {
    found(cache, repo).or_else(|| here(cache, repo))
}

// The server's own folder stands in for one Tisty does not know yet, only when it is a clone of that repo.
fn here(cache: &Path, repo: &str) -> Option<PathBuf> {
    let (root, origin) = HERE
        .get_or_init(|| {
            let root = root_of(&std::env::current_dir().ok()?)?;
            let origin = origin::of(&root)?;
            Some((root, origin))
        })
        .as_ref()?;
    (origin == repo)
        .then(|| learned(cache, repo, root))
        .flatten()
}

pub(crate) fn label(read: &Read) -> String {
    let mut said = standing_label(&read.standing);
    if let Some((commit, at)) = &read.commit
        && let Some(place) = commit_place(*at)
    {
        said.push_str(&format!("; its commit `{}` {place}", short(commit)));
    }
    said
}

/// Where a commit lives, said only when that is not a remote branch.
pub(crate) fn commit_place(at: CommitAt) -> Option<&'static str> {
    match at {
        CommitAt::Missing => Some("is not in this clone"),
        CommitAt::OnlyHere => Some("is only on this computer"),
        CommitAt::Remote | CommitAt::Unchecked => None,
    }
}

pub(crate) fn short(commit: &str) -> &str {
    commit.get(..7).unwrap_or(commit)
}

fn standing_label(read: &Standing) -> String {
    let said = match &read.said {
        Said::NotPushed(n) => format!("on this computer: {n} commit(s) not pushed"),
        Said::Merged => "merged into main".to_string(),
        Said::Gone => "gone from the remote: probably merged or closed".to_string(),
        Said::Pushed => "pushed".to_string(),
        Said::Renamed(name) => format!("the branch is now named {name}"),
        Said::Unchecked => "not checked".to_string(),
    };
    match &read.dirty_in {
        Some(at) => format!(
            "{said}; uncommitted changes in the worktree {}",
            at.display()
        ),
        None => said,
    }
}

pub(crate) fn kept(read: &Read) -> Value {
    let mut kept = standing_kept(&read.standing);
    if let Some((_, at)) = &read.commit {
        match at {
            CommitAt::Missing => kept["commit"] = json!("missing"),
            CommitAt::OnlyHere => kept["commit"] = json!("only_here"),
            CommitAt::Remote | CommitAt::Unchecked => {}
        }
    }
    kept
}

fn standing_kept(read: &Standing) -> Value {
    let mut kept = json!({
        "said": match &read.said {
            Said::NotPushed(_) => "not_pushed",
            Said::Merged => "merged",
            Said::Gone => "gone",
            Said::Pushed => "pushed",
            Said::Renamed(_) => "renamed",
            Said::Unchecked => "unchecked",
        },
    });
    match &read.said {
        Said::NotPushed(n) => kept["commits"] = json!(n),
        Said::Renamed(name) => kept["branch"] = json!(name),
        _ => {}
    }
    if let Some(at) = &read.dirty_in {
        kept["dirty_in"] = json!(at.display().to_string());
    }
    kept
}

/// One reading's allowance, from now.
pub(crate) fn deadline() -> Instant {
    Instant::now() + read_for()
}

/// Whether a commit the clone does not know was already held once on this task; the first asking holds it.
pub(crate) fn held_before(task: TaskId, commit: &str) -> bool {
    HELD_COMMITS
        .lock()
        .is_ok_and(|mut held| !held.insert((task, commit.to_string())))
}

// A test on a busy machine sets its own allowance; the person's stays at 400 ms.
fn read_for() -> Duration {
    std::env::var("TISTY_GIT_READ_MS")
        .ok()
        .and_then(|said| said.trim().parse().ok())
        .map_or(READ_FOR, Duration::from_millis)
}

pub(crate) fn left_here(read: &Read) -> bool {
    matches!(read.standing.said, Said::NotPushed(_)) || read.standing.dirty_in.is_some()
}

pub(crate) fn added(mut answer: Value, line: &str, git: Value) -> Value {
    if let Some(text) = answer["content"][0]["text"].as_str() {
        answer["content"][0]["text"] = json!(format!("{text}{line}"));
    }
    if let Some(said) = answer["structuredContent"]["said"].as_str() {
        answer["structuredContent"]["said"] = json!(format!("{said}{line}"));
    }
    if answer["structuredContent"].is_object() {
        answer["structuredContent"]["git"] = git;
    }
    answer
}

impl Reader {
    /// Whether git was read, so the line saying when it was read belongs under the list.
    pub fn on_line(&mut self, record: &Record, said: &mut String, kept: &mut Value) -> bool {
        match self.record(record) {
            Some(Looked::Read(read)) => {
                said.push_str(&format!(" — git: {}", label(&read)));
                kept["git"] = self::kept(&read);
                true
            }
            // Its reason is told once per answer, in the JSON as in the text.
            Some(Looked::Unread(unread)) => {
                kept["git"] = match self.explained.contains(&unread) {
                    true => json!({ "said": "not_read" }),
                    false => unread.kept(),
                };
                said.push_str(&format!(" — git: {}", self.unread_label(&unread)));
                false
            }
            None => false,
        }
    }
}

/// A `why` counts only once the warning was shown, so what is open is seen before it is waved off.
pub(crate) fn warned_before(task: TaskId) -> bool {
    WARNED.lock().is_ok_and(|warned| warned.contains(&task))
}

pub(crate) fn warned(task: TaskId) {
    if let Ok(mut warned) = WARNED.lock() {
        warned.insert(task);
    }
}

pub(crate) fn filed(paths: &Paths, asked: Option<Asked>, answer: Value) -> Value {
    match asked.and_then(|one| Reader::new(paths).read(&one)) {
        Some(Looked::Read(read)) => {
            let line = format!(" Git: {} ({AS_OF}).", label(&read));
            added(answer, &line, kept(&read))
        }
        Some(Looked::Unread(unread)) => {
            let line = format!(" Git: not read: {}. {}", unread.why(), unread.way());
            added(answer, &line, unread.kept())
        }
        None => answer,
    }
}

/// Records git could not be read for, by reason and five at most each: each reason said once, with what lets the next reading look.
pub(crate) fn unread_said(named: Vec<(String, &Unread)>) -> String {
    let mut by_why: BTreeMap<&Unread, Vec<String>> = BTreeMap::new();
    for (name, unread) in named {
        by_why.entry(unread).or_default().push(name);
    }
    let ways: BTreeSet<&str> = by_why.keys().map(|one| one.way()).collect();
    let said: Vec<String> = by_why
        .iter()
        .map(|(unread, names)| {
            let mut shown: Vec<String> = names.iter().take(super::NAMED_AT_MOST).cloned().collect();
            if names.len() > super::NAMED_AT_MOST {
                shown.push(format!("and {} more", names.len() - super::NAMED_AT_MOST));
            }
            format!("{} ({})", shown.join(", "), unread.why())
        })
        .collect();
    format!(
        " Git was not read for {}, so nothing here says whether that work is published; \
         this is not refused for it. {}",
        said.join("; "),
        ways.into_iter().collect::<Vec<_>>().join(" ")
    )
}

#[cfg(test)]
#[path = "git_label_test.rs"]
mod tests;
