use std::path::{Path, PathBuf};

use tisty_core::api::mcp::local_git::{origin, ran, root_of};
use tisty_core::api::tasks::record_link::{self, is_full_commit, repo_named};
use tisty_core::api::tasks::relay::record::is_branch;

use super::call::Answer;
use super::command::{Folder, Happened, Published};
use crate::mcp::{Did, Seen};
use tisty_core::api::mcp::local_git;

const NOTES: &str = "task_note";

const GH_HOST: &str = "github.com";
const ORIGIN: &str = "origin";
const MAIN_LINES: [&str; 2] = ["main", "master"];

pub struct Read {
    pub seen: Seen,
    pub root: Option<PathBuf>,
}

pub fn read(published: &[Published], cwd: &str, answer: &Answer) -> Vec<Read> {
    if answer.failed {
        return Vec::new();
    }
    published
        .iter()
        .filter_map(|one| one_read(one, cwd, answer))
        .collect()
}

fn one_read(one: &Published, cwd: &str, answer: &Answer) -> Option<Read> {
    let root = placed(cwd, &one.folder).and_then(|at| root_of(&at));
    let did = match one.happened {
        Happened::Pushed => Did::Pushed,
        Happened::Opened => Did::Opened,
        Happened::Merged => Did::Merged,
        Happened::Armed => Did::Armed,
    };
    let url = match did {
        Did::Opened => answer.out.as_deref().and_then(printed_pull),
        _ => one
            .url
            .as_deref()
            .filter(|url| is_pull(url))
            .map(str::to_string),
    }
    .map(|url| record_link::without_someone(&url));
    let guessed = !one.every
        && (matches!(did, Did::Pushed | Did::Opened) || (url.is_none() && one.number.is_none()));
    let branch = match &one.branch {
        Some(named) => Some(named.clone()),
        // `gh pr merge -d` has already gone back to main, which is no pull request's branch.
        None if guessed => root.as_deref().and_then(head_branch).filter(|head| {
            matches!(did, Did::Pushed | Did::Opened) || !on_main_line(root.as_deref(), head)
        }),
        None => None,
    }
    .filter(|branch| is_branch(branch));
    let repo = match (&url, &one.repo, &one.remote) {
        (Some(url), _, _) => record_link::repo_of(url),
        (None, Some(named), _) => gh_repo(named),
        (None, None, Some(remote)) if did == Did::Pushed && remote != ORIGIN => None,
        (None, None, None)
            if did == Did::Pushed && !to_origin(root.as_deref(), branch.as_deref()) =>
        {
            None
        }
        _ => root.as_deref().and_then(origin::of),
    };
    let url = url.or_else(|| {
        let number = one.number?;
        Some(format!("https://{}/pull/{number}", repo.as_deref()?))
    });
    let commit = match (did, &root, &branch) {
        (Did::Pushed | Did::Opened, Some(root), Some(branch)) => {
            let from = one.from.as_deref().unwrap_or(branch);
            let tip = tip(root, from);
            if tip.is_none() && did == Did::Pushed && tag_named(root, from) {
                return None;
            }
            tip
        }
        _ => None,
    };
    let main_line = did == Did::Pushed
        && branch
            .as_deref()
            .is_some_and(|branch| on_main_line(root.as_deref(), branch));
    Some(Read {
        seen: Seen {
            did,
            url,
            repo,
            branch,
            commit,
            main_line,
        },
        root,
    })
}

// A worktree comes and goes: the index keeps the checkout it hangs from, and only for its own origin.
pub fn remembered(cache: &Path, repo: &str, root: &Path) {
    let _ = local_git::learned(cache, repo, root);
}

/// A record written from inside a clone tells Tisty where its repo lives, as a push does.
pub fn on_record(cache: &Path, tool: &str, raw: &[u8]) {
    if tool != NOTES || super::call::refused(raw) {
        return;
    }
    let call = super::call::Call::read(raw);
    let Some(repo) = call.record_repo() else {
        return;
    };
    let cwd = Path::new(call.cwd().trim());
    if cwd.as_os_str().is_empty() || !cwd.is_dir() {
        return;
    }
    if let Some(root) = root_of(cwd) {
        remembered(cache, &repo, &root);
    }
}

fn placed(cwd: &str, folder: &Folder) -> Option<PathBuf> {
    if folder.lost {
        return None;
    }
    let mut at = PathBuf::from(cwd.trim());
    for to in &folder.moves {
        let to = Path::new(to);
        at = match to.is_absolute() {
            true => to.to_path_buf(),
            false if at.as_os_str().is_empty() => return None,
            false => at.join(to),
        };
    }
    (!at.as_os_str().is_empty()).then_some(at)
}

fn gh_repo(named: &str) -> Option<String> {
    let named = named.trim().trim_end_matches('/');
    let full = match named.matches('/').count() {
        1 => format!("{GH_HOST}/{named}"),
        _ => named.to_string(),
    };
    repo_named(&full)
}

fn is_pull(url: &str) -> bool {
    record_link::read(url).is_some_and(|link| link.repo.is_some() && link.number.is_some())
        && !url.to_ascii_lowercase().contains("/issues/")
}

fn printed_pull(out: &str) -> Option<String> {
    out.split_whitespace()
        .map(|word| word.trim_matches(|one: char| matches!(one, '<' | '>' | '(' | ')' | '"')))
        .rfind(|word| word.starts_with("https://") && is_pull(word))
        .map(str::to_string)
}

// A push naming no remote goes, as git sends it, to pushRemote, remote.pushDefault or the branch's remote.
fn to_origin(root: Option<&Path>, branch: Option<&str>) -> bool {
    let Some(root) = root else {
        return true;
    };
    let keys = match branch {
        Some(branch) => vec![
            format!("branch.{branch}.pushRemote"),
            "remote.pushDefault".to_string(),
            format!("branch.{branch}.remote"),
        ],
        None => vec!["remote.pushDefault".to_string()],
    };
    keys.iter()
        .find_map(|key| {
            let said = ran(root, &["config", "--get", key])?;
            let remote = said.said.trim().to_string();
            (said.fine() && !remote.is_empty()).then_some(remote)
        })
        .is_none_or(|remote| remote == ORIGIN)
}

fn head_branch(root: &Path) -> Option<String> {
    let said = ran(root, &["symbolic-ref", "--short", "-q", "HEAD"])?;
    said.fine()
        .then(|| said.said.trim().to_string())
        .filter(|branch| !branch.is_empty())
}

fn tip(root: &Path, from: &str) -> Option<String> {
    let asked = match from {
        "HEAD" => "HEAD^{commit}".to_string(),
        named => format!("refs/heads/{named}^{{commit}}"),
    };
    let said = ran(root, &["rev-parse", "--verify", "--quiet", &asked])?;
    let commit = said.said.trim().to_ascii_lowercase();
    (said.fine() && is_full_commit(&commit)).then_some(commit)
}

fn tag_named(root: &Path, from: &str) -> bool {
    let asked = format!("refs/tags/{from}");
    from != "HEAD"
        && ran(root, &["rev-parse", "--verify", "--quiet", &asked]).is_some_and(|said| said.fine())
}

fn on_main_line(root: Option<&Path>, branch: &str) -> bool {
    let named = root.and_then(|root| {
        let said = ran(
            root,
            &["symbolic-ref", "--short", "-q", "refs/remotes/origin/HEAD"],
        )?;
        said.fine()
            .then(|| said.said.trim().trim_start_matches("origin/").to_string())
            .filter(|one| !one.is_empty())
    });
    match named {
        Some(main) => main == branch,
        None => MAIN_LINES.contains(&branch),
    }
}

#[cfg(test)]
#[path = "publish_test.rs"]
mod tests;
