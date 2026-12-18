use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::Serialize;
use tisty_core::api::mcp::local_git::{self, Chosen, Line, Reading};
use tisty_platform::Facts;

use crate::{Answer, Refusal, Session, held};
use tisty_core::api::tasks::record_link;

#[derive(Debug, Serialize)]
#[serde(tag = "found", rename_all = "camelCase")]
pub enum PrCommits {
    NoFolder,
    Read { folder: String, line: Line },
    Missing { folder: String },
    Unread { folder: String },
    NoGit { folder: String },
    Denied { folder: String },
    OtherOwner { folder: String, allow: String },
}

#[derive(Debug, Serialize)]
#[serde(tag = "chosen", rename_all = "camelCase")]
pub enum RepoChosen {
    Kept { folder: String },
    Other { origin: Option<String> },
    NoRepo,
    Denied,
}

const FILES_PAGE: &str =
    "x-apple.systempreferences:com.apple.preference.security?Privacy_FilesAndFolders";

fn cache_of(session: &Mutex<Session>) -> PathBuf {
    held(session).paths.cache().to_path_buf()
}

pub fn commits_in(
    cache: &Path,
    repo: &str,
    branch: Option<&str>,
    commit: Option<&str>,
) -> PrCommits {
    let Some(root) = local_git::found(cache, repo) else {
        return match local_git::denied_in(cache, repo) {
            Some(shut) => PrCommits::Denied {
                folder: shut.display().to_string(),
            },
            None => PrCommits::NoFolder,
        };
    };
    let folder = root.display().to_string();
    match read_twice(|| local_git::commits(&root, branch, commit)) {
        Reading::Read(line) => PrCommits::Read { folder, line },
        Reading::Missing => PrCommits::Missing { folder },
        Reading::Unread => PrCommits::Unread { folder },
        Reading::NoGit => PrCommits::NoGit { folder },
        Reading::Denied => PrCommits::Denied { folder },
        Reading::OtherOwner(allow) => PrCommits::OtherOwner { folder, allow },
    }
}

// A cold first git (its program and the repo not yet in memory) can outlast the wait; asked again,
// it answers warm. Only the app's reading waits twice: the hook keeps its single wait.
pub(crate) fn read_twice(read: impl Fn() -> Reading) -> Reading {
    match read() {
        Reading::Unread => read(),
        other => other,
    }
}

pub fn chosen_in(cache: &Path, repo: &str, folder: &Path) -> Answer<RepoChosen> {
    Ok(match local_git::choose(cache, repo, folder)? {
        Chosen::Kept(root) => RepoChosen::Kept {
            folder: root.display().to_string(),
        },
        Chosen::Other(origin) => RepoChosen::Other { origin },
        Chosen::NoRepo => RepoChosen::NoRepo,
        Chosen::Denied => RepoChosen::Denied,
    })
}

// Tisty never changes the system's own switches; it only opens the page where the person does.
#[tauri::command]
pub fn open_files_settings() -> Answer<()> {
    if tisty_platform::Current::NAME != "macOS" {
        return Err(Refusal::of("cannotOpen"));
    }
    tauri_plugin_opener::open_url(FILES_PAGE, None::<&str>)
        .map_err(|_| Refusal::about("cannotOpen", FILES_PAGE.to_string()))
}

#[tauri::command]
pub async fn pr_commits(
    session: tauri::State<'_, Mutex<Session>>,
    repo: String,
    branch: Option<String>,
    commit: Option<String>,
) -> Answer<PrCommits> {
    let cache = cache_of(&session);
    tauri::async_runtime::spawn_blocking(move || {
        commits_in(&cache, &repo, branch.as_deref(), commit.as_deref())
    })
    .await
    .map_err(|_| Refusal::of("internal"))
}

#[tauri::command]
pub async fn repo_choose(
    session: tauri::State<'_, Mutex<Session>>,
    repo: String,
    folder: String,
) -> Answer<RepoChosen> {
    let cache = cache_of(&session);
    tauri::async_runtime::spawn_blocking(move || chosen_in(&cache, &repo, Path::new(&folder)))
        .await
        .map_err(|_| Refusal::of("internal"))?
}

#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RecordStanding {
    pub said: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub commits: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub branch: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dirty_in: Option<String>,
}

const STANDING_READ_FOR: std::time::Duration = std::time::Duration::from_millis(400);

pub fn standing_in(
    cache: &Path,
    repo: Option<&str>,
    branch: Option<&str>,
    commit: Option<&str>,
    url: Option<&str>,
    deadline: std::time::Instant,
) -> Option<RecordStanding> {
    let linked = url.and_then(record_link::read);
    let repo = linked
        .as_ref()
        .and_then(|one| one.repo.clone())
        .or_else(|| repo.map(str::to_string))?;
    let root = local_git::found(cache, &repo)?;
    let read = local_git::standing(
        &root,
        branch,
        commit,
        linked.and_then(|one| one.number),
        deadline,
    );
    let (said, commits, branch) = match read.said {
        local_git::Said::NotPushed(n) => ("notPushed", Some(n), None),
        local_git::Said::Merged => ("merged", None, None),
        local_git::Said::Gone => ("gone", None, None),
        local_git::Said::Pushed => ("pushed", None, None),
        local_git::Said::Renamed(name) => ("renamed", None, Some(name)),
        local_git::Said::Unchecked => ("unchecked", None, None),
    };
    Some(RecordStanding {
        said,
        commits,
        branch,
        dirty_in: read.dirty_in.map(|at| at.display().to_string()),
    })
}

#[tauri::command]
pub async fn record_standing(
    session: tauri::State<'_, Mutex<Session>>,
    repo: Option<String>,
    branch: Option<String>,
    commit: Option<String>,
    url: Option<String>,
) -> Answer<Option<RecordStanding>> {
    let cache = cache_of(&session);
    tauri::async_runtime::spawn_blocking(move || {
        standing_in(
            &cache,
            repo.as_deref(),
            branch.as_deref(),
            commit.as_deref(),
            url.as_deref(),
            std::time::Instant::now() + STANDING_READ_FOR,
        )
    })
    .await
    .map_err(|_| Refusal::of("internal"))
}

#[cfg(test)]
#[path = "git_reading_test.rs"]
mod tests;
