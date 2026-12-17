use std::collections::HashMap;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use serde::Serialize;

use super::run::{is_hash, ran, ran_with};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Fit {
    Clean,
    Conflicts,
    AlreadyIn,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Lines {
    pub new: u64,
    pub in_base: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Merging {
    pub fit: Fit,
    pub ahead: Option<u64>,
    pub lines: Option<Lines>,
}

impl Merging {
    pub fn merged() -> Self {
        Self {
            fit: Fit::AlreadyIn,
            ahead: Some(0),
            lines: None,
        }
    }
}

/// Whether the tip goes onto the base and how much of it already did, from this computer's git alone.
pub fn merging(root: &Path, base: &str, tip: &str, ahead: Option<u64>) -> Merging {
    match ahead {
        Some(0) => Merging {
            fit: Fit::AlreadyIn,
            ahead,
            lines: None,
        },
        _ => Merging {
            fit: fit_of(root, base, tip),
            ahead,
            lines: lines_in(root, base, tip),
        },
    }
}

// A repo of its own that borrows the person's objects alone, so no driver or filter their config names runs.
struct Scratch(PathBuf);

impl Scratch {
    fn new(format: &str) -> Option<Self> {
        let at = std::env::temp_dir().join(format!("tisty-merge-{}", ulid::Ulid::generate()));
        std::fs::create_dir(&at).ok()?;
        let made = Self(at);
        crate::paths::ours_alone(&made.0).ok()?;
        let config = match format {
            "sha1" => "[core]\n\trepositoryformatversion = 0\n\tbare = true\n",
            "sha256" => {
                "[core]\n\trepositoryformatversion = 1\n\tbare = true\n[extensions]\n\tobjectformat = sha256\n"
            }
            _ => return None,
        };
        std::fs::create_dir(made.0.join("objects")).ok()?;
        std::fs::create_dir(made.0.join("refs")).ok()?;
        std::fs::write(made.0.join("HEAD"), "ref: refs/heads/scratch\n").ok()?;
        std::fs::write(made.0.join("config"), config).ok()?;
        std::fs::write(made.0.join("empty"), "").ok()?;
        Some(made)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn git_path(root: &Path, name: &str) -> Option<PathBuf> {
    let said = ran(root, &["rev-parse", "--git-path", name])?;
    let found = said.said.trim();
    (said.fine() && !found.is_empty()).then(|| root.join(found))
}

// A shallow clone's history ends where its own `shallow` file says, not at a missing parent.
fn shallow_kept(root: &Path, scratch: &Scratch) -> Option<()> {
    let shallow = git_path(root, "shallow")?;
    match shallow.is_file() {
        true => std::fs::copy(shallow, scratch.0.join("shallow"))
            .ok()
            .map(drop),
        false => Some(()),
    }
}

// A merge whose tree is the base's own brings nothing: what the branch holds came in by another squash.
fn fit_of(root: &Path, base: &str, tip: &str) -> Fit {
    let (Some(objects), Some(format), Some(ours), Some(theirs)) = (
        git_path(root, "objects"),
        format_of(root),
        peeled(root, base, "commit"),
        peeled(root, tip, "commit"),
    ) else {
        return Fit::Unknown;
    };
    let Some(scratch) = Scratch::new(&format) else {
        return Fit::Unknown;
    };
    if shallow_kept(root, &scratch).is_none() {
        return Fit::Unknown;
    }
    let empty = scratch.0.join("empty");
    // Attributes may still name a driver: with none defined here, git falls back to its own text merge.
    let Some(said) = ran_with(
        &scratch.0,
        &[
            "merge-tree",
            "--write-tree",
            "--no-messages",
            &ours,
            &theirs,
        ],
        &[
            ("GIT_DIR", scratch.0.as_os_str()),
            ("GIT_ALTERNATE_OBJECT_DIRECTORIES", objects.as_os_str()),
            ("GIT_ATTR_SOURCE", OsStr::new(&ours)),
            ("GIT_CONFIG_GLOBAL", empty.as_os_str()),
            ("GIT_CONFIG_NOSYSTEM", OsStr::new("1")),
            ("GIT_CONFIG_COUNT", OsStr::new("0")),
            ("GIT_CONFIG_PARAMETERS", OsStr::new("")),
        ],
    ) else {
        return Fit::Unknown;
    };
    let tree = said.said.lines().next().map(str::trim).unwrap_or_default();
    if !is_hash(tree) {
        return Fit::Unknown;
    }
    match said.code {
        Some(0) => match peeled(root, &ours, "tree") {
            Some(own) if own == tree => Fit::AlreadyIn,
            Some(_) => Fit::Clean,
            None => Fit::Unknown,
        },
        Some(1) => Fit::Conflicts,
        _ => Fit::Unknown,
    }
}

fn format_of(root: &Path) -> Option<String> {
    let said = ran(root, &["rev-parse", "--show-object-format"])?;
    said.fine().then(|| said.said.trim().to_string())
}

fn peeled(root: &Path, name: &str, kind: &str) -> Option<String> {
    let asked = format!("{name}^{{{kind}}}");
    let said = ran(root, &["rev-parse", "--verify", "--quiet", &asked])?;
    let found = said.said.trim();
    (said.fine() && is_hash(found)).then(|| found.to_string())
}

fn lines_in(root: &Path, base: &str, tip: &str) -> Option<Lines> {
    let said = ran(root, &["merge-base", base, tip])?;
    let from = said.said.trim();
    if !said.fine() || !is_hash(from) {
        return None;
    }
    let ours = added(root, from, tip)?;
    let theirs = added(root, from, base)?;
    let mut lines = Lines { new: 0, in_base: 0 };
    for (key, count) in &ours {
        lines.new += count;
        lines.in_base += theirs.get(key).map_or(0, |one| (*one).min(*count));
    }
    Some(lines)
}

type Added = HashMap<(String, String), u64>;

fn added(root: &Path, from: &str, to: &str) -> Option<Added> {
    let said = ran(
        root,
        &[
            "-c",
            "core.quotepath=false",
            "diff-tree",
            "-p",
            "--no-color",
            "--no-ext-diff",
            "--no-textconv",
            "--no-renames",
            "--unified=0",
            "--src-prefix=a/",
            "--dst-prefix=b/",
            from,
            to,
            "--",
        ],
    )?;
    (said.fine() && !said.cut).then(|| added_in(&said.said))
}

pub fn added_in(diff: &str) -> Added {
    let mut found = Added::new();
    let mut file: Option<&str> = None;
    let mut heading = false;
    for line in diff.lines() {
        if line.starts_with("diff --git ") {
            heading = true;
            file = None;
        } else if heading && let Some(named) = line.strip_prefix("+++ ") {
            file = named.strip_prefix("b/");
        } else if line.starts_with("@@") {
            heading = false;
        } else if !heading
            && let (Some(file), Some(text)) = (file, line.strip_prefix('+'))
            && !text.trim().is_empty()
        {
            *found
                .entry((file.to_string(), text.trim().to_string()))
                .or_default() += 1;
        }
    }
    found
}

#[cfg(test)]
#[path = "merging_test.rs"]
mod tests;
