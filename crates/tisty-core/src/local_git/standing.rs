use std::collections::HashMap;
use std::path::{Component, Path, PathBuf};
use std::time::Instant;

use super::origin::common;
use super::run::{BASES, Ran, is_hash, ran_until};
use crate::relay::record::is_branch;

const LOCAL_BASES: [&str; 2] = ["refs/heads/main", "refs/heads/master"];
const SUBJECTS_LOOKED_AT: &str = "-400";
const HEADS: &str = "refs/heads/";
const REMOTE: &str = "refs/remotes/origin/";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Said {
    NotPushed(u64),
    Merged,
    Gone,
    Pushed,
    Renamed(String),
    Unchecked,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Standing {
    pub said: Said,
    pub dirty_in: Option<PathBuf>,
}

impl Standing {
    fn only(said: Said) -> Self {
        Self {
            said,
            dirty_in: None,
        }
    }
}

pub fn checkout_of(root: &Path) -> PathBuf {
    common(root)
        .map(|dot| plain(&dot))
        .filter(|dot| dot.file_name().is_some_and(|name| name == ".git"))
        .and_then(|dot| dot.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| root.to_path_buf())
}

fn plain(path: &Path) -> PathBuf {
    let mut kept = PathBuf::new();
    for part in path.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir if kept.file_name().is_some() => {
                kept.pop();
            }
            other => kept.push(other),
        }
    }
    kept
}

struct Ref {
    at: String,
    upstream: String,
    track: String,
    worktree: String,
}

impl Ref {
    fn ahead_of(&self, remote: &str) -> Option<u64> {
        if self.upstream != remote {
            return None;
        }
        let track = self.track.trim_start_matches('[').trim_end_matches(']');
        Some(
            track
                .split(',')
                .find_map(|one| one.trim().strip_prefix("ahead "))
                .and_then(|n| n.parse().ok())
                .unwrap_or(0),
        )
    }
}

type Run<'a> = dyn Fn(&[&str]) -> Option<Ran> + 'a;

/// Read by the branch's name, never by the commit kept with it, which a later push leaves behind.
pub fn standing(
    root: &Path,
    branch: Option<&str>,
    commit: Option<&str>,
    number: Option<u64>,
    deadline: Instant,
) -> Standing {
    let root = checkout_of(root);
    let branch = branch.map(str::trim).filter(|one| is_branch(one));
    let commit = commit.map(str::trim).filter(|one| is_hash(one));
    let run =
        |args: &[&str]| ran_until(&root, args, deadline).filter(|said| said.fine() && !said.cut);
    let Some(refs) = refs(&run, branch) else {
        return Standing::only(Said::Unchecked);
    };
    let bases: Vec<&str> = BASES
        .iter()
        .chain(LOCAL_BASES.iter())
        .copied()
        .filter(|name| refs.contains_key(*name))
        .collect();
    let named = |kind: &str| branch.and_then(|one| refs.get(&format!("{kind}{one}")));
    let (local, remote) = (named(HEADS), named(REMOTE));
    let dirty_in = local
        .filter(|one| !one.worktree.is_empty())
        .map(|one| PathBuf::from(&one.worktree))
        .filter(|at| dirty(at, deadline));
    let standing = |said| Standing {
        said,
        dirty_in: dirty_in.clone(),
    };
    let tracked = branch.and_then(|one| local?.ahead_of(&format!("{REMOTE}{one}")));
    if let Some(ahead) = tracked.filter(|n| *n > 0) {
        return standing(Said::NotPushed(ahead));
    }
    if let Some(number) = number
        && squashed(&run, &bases, number)
    {
        return standing(Said::Merged);
    }
    let Some(tip) = local.or(remote) else {
        return standing(match commit {
            Some(commit) => moved(&run, commit),
            None => Said::Unchecked,
        });
    };
    let mut only_here = vec![tip.at.as_str(), "--not"];
    only_here.extend(bases.iter().copied());
    let Some(off_base) = counted(&run, &only_here) else {
        return standing(Said::Unchecked);
    };
    let fresh = bases
        .iter()
        .any(|base| refs.get(*base).is_some_and(|one| one.at == tip.at));
    let said = match (off_base, local, remote) {
        (0, _, _) if fresh => Said::Unchecked,
        (0, _, _) if !bases.is_empty() => Said::Merged,
        (_, Some(_), Some(_)) if tracked.is_some() => Said::Pushed,
        (_, Some(local), Some(remote)) => {
            match counted(&run, &[local.at.as_str(), "--not", remote.at.as_str()]) {
                Some(0) => Said::Pushed,
                Some(ahead) => Said::NotPushed(ahead),
                None => Said::Unchecked,
            }
        }
        (_, Some(local), None) if local.track == "[gone]" => Said::Gone,
        (ahead, Some(_), None) => Said::NotPushed(ahead),
        (_, None, _) => Said::Pushed,
    };
    standing(said)
}

/// Where a commit lives, as git on this computer knows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommitAt {
    Missing,
    OnlyHere,
    Remote,
    Unchecked,
}

/// Whether the clone knows `commit` and whether any remote branch holds it, as of its last fetch.
pub fn commit_at(root: &Path, commit: &str, deadline: Instant) -> CommitAt {
    let commit = commit.trim();
    if !is_hash(commit) {
        return CommitAt::Unchecked;
    }
    let root = checkout_of(root);
    let object = format!("{commit}^{{commit}}");
    let Some(known) = ran_until(
        &root,
        &["rev-parse", "--verify", "--quiet", &object],
        deadline,
    )
    .filter(|one| !one.cut) else {
        return CommitAt::Unchecked;
    };
    match known.code {
        Some(0) => {}
        // Exit 1 is git saying it has no such commit; anything else (not a repo, say) is not an answer.
        Some(1) => return CommitAt::Missing,
        _ => return CommitAt::Unchecked,
    }
    let Some(held) = ran_until(
        &root,
        &["branch", "-r", "--contains", commit, "--format=%(refname)"],
        deadline,
    )
    .filter(|one| one.fine() && !one.cut) else {
        return CommitAt::Unchecked;
    };
    match held
        .said
        .lines()
        .map(str::trim)
        .any(|one| !one.is_empty() && !one.ends_with("/HEAD"))
    {
        true => CommitAt::Remote,
        false => CommitAt::OnlyHere,
    }
}

fn refs(run: &Run, branch: Option<&str>) -> Option<HashMap<String, Ref>> {
    let mut asked: Vec<String> = BASES
        .iter()
        .chain(LOCAL_BASES.iter())
        .map(|one| (*one).to_string())
        .collect();
    if let Some(branch) = branch {
        asked.push(format!("{HEADS}{branch}"));
        asked.push(format!("{REMOTE}{branch}"));
    }
    let mut args = vec![
        "for-each-ref",
        "--format=%(objectname)%00%(refname)%00%(upstream)%00%(upstream:track)%00%(worktreepath)",
    ];
    args.extend(asked.iter().map(String::as_str));
    let said = run(&args)?;
    Some(
        said.said
            .lines()
            .filter_map(|line| {
                let mut parts = line.split('\0');
                let at = parts.next()?.trim();
                let name = parts.next()?.trim();
                let upstream = parts.next().unwrap_or_default().trim();
                let track = parts.next().unwrap_or_default().trim();
                let worktree = parts.next().unwrap_or_default().trim();
                (is_hash(at) && asked.iter().any(|one| one == name)).then(|| {
                    let found = Ref {
                        at: at.to_string(),
                        upstream: upstream.to_string(),
                        track: track.to_string(),
                        worktree: worktree.to_string(),
                    };
                    (name.to_string(), found)
                })
            })
            .collect(),
    )
}

fn counted(run: &Run, range: &[&str]) -> Option<u64> {
    let mut args = vec!["rev-list", "--count"];
    args.extend_from_slice(range);
    run(&args)?.said.trim().parse().ok()
}

// A squash merge leaves no ancestry behind, only the subject it was given, ending in "(#N)".
fn squashed(run: &Run, bases: &[&str], number: u64) -> bool {
    if bases.is_empty() {
        return false;
    }
    let mut args = vec!["log", "--format=%s", SUBJECTS_LOOKED_AT];
    args.extend_from_slice(bases);
    let tail = format!("(#{number})");
    run(&args).is_some_and(|said| said.said.lines().any(|one| one.trim_end().ends_with(&tail)))
}

fn moved(run: &Run, commit: &str) -> Said {
    let Some(said) = run(&[
        "branch",
        "--all",
        "--contains",
        commit,
        "--format=%(refname)",
    ]) else {
        return Said::Unchecked;
    };
    let held: Vec<&str> = said.said.lines().map(str::trim).collect();
    if held
        .iter()
        .any(|one| BASES.contains(one) || LOCAL_BASES.contains(one))
    {
        return Said::Merged;
    }
    held.iter()
        .find_map(|one| {
            one.strip_prefix(HEADS)
                .or_else(|| one.strip_prefix(REMOTE))
                .filter(|name| *name != "HEAD")
        })
        .map_or(Said::Unchecked, |name| Said::Renamed(name.to_string()))
}

fn dirty(worktree: &Path, deadline: Instant) -> bool {
    worktree.is_dir()
        && ran_until(worktree, &["status", "--porcelain"], deadline)
            .filter(Ran::fine)
            .is_some_and(|said| !said.said.trim().is_empty())
}

#[cfg(test)]
#[path = "standing_test.rs"]
mod tests;
