use std::path::Path;

use tisty_core::api::mcp::local_git;
use tisty_core::api::mcp::local_git::{BASES, ran};

const SHORT_COMMIT: usize = 7;
const BRANCH_AT_MOST: usize = 48;

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Tree {
    pub branch: Option<String>,
    pub commit: Option<String>,
    pub upstream: Option<String>,
    pub tracked: bool,
    pub ahead: u64,
    pub behind: u64,
    pub uncommitted: usize,
}

pub fn here(cwd: &str) -> Option<Tree> {
    let cwd = cwd.trim();
    if cwd.is_empty() || !Path::new(cwd).is_dir() {
        return None;
    }
    let mut tree = read(&status(cwd)?)?;
    if tree.upstream.is_none() && tree.commit.is_some() {
        tree.ahead = off_base(cwd).unwrap_or(0);
    }
    Some(tree)
}

/// Commits on HEAD the remote's main line lacks; a gone upstream is not measured, its squash never lands.
fn off_base(cwd: &str) -> Option<u64> {
    BASES.iter().find_map(|base| {
        let range = format!("{base}..HEAD");
        let said = ran(Path::new(cwd), &["rev-list", "--count", &range])?;
        said.fine().then(|| said.said.trim().parse().ok()).flatten()
    })
}

pub fn read(said: &str) -> Option<Tree> {
    let mut tree = Tree::default();
    let mut headed = false;
    for line in said.lines() {
        if let Some(header) = line.strip_prefix("# ") {
            let (key, value) = header.split_once(' ').unwrap_or((header, ""));
            let value = value.trim();
            match key {
                "branch.oid" => {
                    headed = true;
                    tree.commit = (value != "(initial)" && !value.is_empty())
                        .then(|| value.chars().take(SHORT_COMMIT).collect());
                }
                "branch.head" => {
                    tree.branch =
                        (value != "(detached)" && !value.is_empty()).then(|| value.to_string());
                }
                "branch.upstream" if !value.is_empty() => {
                    tree.upstream = Some(value.to_string());
                }
                "branch.ab" => {
                    tree.tracked = true;
                    let mut counts = value.split_whitespace();
                    tree.ahead = counted(counts.next(), '+');
                    tree.behind = counted(counts.next(), '-');
                }
                _ => {}
            }
        } else if ["1 ", "2 ", "u ", "? "]
            .iter()
            .any(|kind| line.starts_with(kind))
        {
            tree.uncommitted += 1;
        }
    }
    headed.then_some(tree)
}

impl Tree {
    pub fn said(&self) -> String {
        let head = match (&self.branch, &self.commit) {
            (Some(branch), Some(commit)) => format!("{} at {commit}", clipped(branch)),
            (None, Some(commit)) => format!("detached at {commit}"),
            (Some(branch), None) => format!("{}, no commits yet", clipped(branch)),
            (None, None) => "no commits yet".to_string(),
        };
        let mut parts = vec![head, self.uncommitted_said()];
        if self.branch.is_some() && self.commit.is_some() {
            parts.push(self.upstream_said());
        }
        format!("Git in this folder now: {}.", parts.join(", "))
    }

    fn uncommitted_said(&self) -> String {
        match self.uncommitted {
            0 => "nothing uncommitted".to_string(),
            1 => "1 file uncommitted".to_string(),
            many => format!("{many} files uncommitted"),
        }
    }

    fn upstream_said(&self) -> String {
        let off = match self.ahead {
            0 => None,
            1 => Some("1 commit not on the remote's main branch".to_string()),
            many => Some(format!("{many} commits not on the remote's main branch")),
        };
        if self.upstream.is_none() {
            return match off {
                Some(off) => format!("no upstream set, {off}"),
                None => "no upstream set, so pushed or not is unknown".to_string(),
            };
        }
        if !self.tracked {
            return "its upstream is gone".to_string();
        }
        let ahead = match self.ahead {
            0 => None,
            1 => Some("1 commit not pushed".to_string()),
            many => Some(format!("{many} commits not pushed")),
        };
        let behind =
            (self.behind > 0).then(|| format!("{} behind upstream at last fetch", self.behind));
        match (ahead, behind) {
            (None, None) => "nothing to push".to_string(),
            (Some(ahead), None) => ahead,
            (None, Some(behind)) => behind,
            (Some(ahead), Some(behind)) => format!("{ahead}, {behind}"),
        }
    }
}

fn clipped(branch: &str) -> String {
    match branch.char_indices().nth(BRANCH_AT_MOST) {
        Some((at, _)) => format!("{}…", &branch[..at]),
        None => branch.to_string(),
    }
}

fn counted(said: Option<&str>, sign: char) -> u64 {
    said.and_then(|one| one.strip_prefix(sign))
        .and_then(|one| one.parse().ok())
        .unwrap_or(0)
}

pub fn has_commit(cwd: &str, commit: &str) -> Option<bool> {
    local_git::has_commit(Path::new(cwd), commit)
}

fn status(cwd: &str) -> Option<String> {
    let said = ran(
        Path::new(cwd),
        &[
            "--no-optional-locks",
            "status",
            "--porcelain=v2",
            "--branch",
        ],
    )?;
    (said.fine() && !said.cut).then_some(said.said)
}

#[cfg(test)]
#[path = "tree_test.rs"]
mod tests;
