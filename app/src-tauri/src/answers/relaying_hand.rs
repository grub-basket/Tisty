use std::path::{Path, PathBuf};
use std::sync::Mutex;

use tisty_core::api::tasks::relay::Computer;
use tisty_core::api::tasks::relay::record::{self, Recent, Upstream};

use crate::{Answer, Session, held};

const MAIN_BRANCHES: [&str; 2] = ["main", "master"];
const WIP: &str = "wip: relay";
const ORIGIN_HEAD: &str = "refs/remotes/origin/HEAD";

#[derive(Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Line {
    pub folder: String,
    pub branch: Option<String>,
    pub main: bool,
    pub commands: Vec<String>,
}

#[tauri::command(async)]
pub fn relay_hand_lines(session: tauri::State<'_, Mutex<Session>>) -> Answer<Option<Vec<Line>>> {
    let session = held(&session);
    let kept = record::kept(&session.paths, &session.state);
    Ok(kept.on.then(|| lines(&kept.here)))
}

pub fn lines(records: &[Recent]) -> Vec<Line> {
    let mut newest: Vec<&Recent> = records.iter().collect();
    newest.sort_by_key(|one| std::cmp::Reverse(one.last));
    let mut seen: Vec<&Path> = Vec::new();
    let mut found = Vec::new();
    for one in newest {
        let (Computer::Here, Some(folder)) = (&one.computer, &one.folder) else {
            continue;
        };
        if seen.contains(&folder.as_path()) {
            continue;
        }
        seen.push(folder);
        let main = on_main(folder, one.branch.as_deref());
        let commands = commands(folder, one, main);
        if !commands.is_empty() {
            found.push(Line {
                folder: folder.display().to_string(),
                branch: one.branch.clone(),
                main,
                commands,
            });
        }
    }
    found
}

pub fn on_main(folder: &Path, branch: Option<&str>) -> bool {
    let Some(branch) = branch else {
        return false;
    };
    match default_branch(folder) {
        Some(default) => default == branch,
        None => MAIN_BRANCHES.contains(&branch),
    }
}

pub fn default_branch(folder: &Path) -> Option<String> {
    let said = std::fs::read_to_string(common_dir(folder)?.join(ORIGIN_HEAD)).ok()?;
    said.trim()
        .strip_prefix("ref: refs/remotes/origin/")
        .map(str::to_string)
        .filter(|one| record::is_branch(one))
}

fn common_dir(folder: &Path) -> Option<PathBuf> {
    let dot = folder.join(".git");
    if dot.is_dir() {
        return Some(dot);
    }
    let said = std::fs::read_to_string(&dot).ok()?;
    let at = joined(
        folder,
        said.lines()
            .find_map(|line| line.trim().strip_prefix("gitdir:"))?
            .trim(),
    );
    let common = std::fs::read_to_string(at.join("commondir"))
        .ok()
        .map(|said| joined(&at, said.trim()));
    Some(common.unwrap_or(at))
}

fn joined(base: &Path, said: &str) -> PathBuf {
    match Path::new(said).is_absolute() {
        true => PathBuf::from(said),
        false => base.join(said),
    }
}

pub fn commands(folder: &Path, record: &Recent, main: bool) -> Vec<String> {
    let folder = folder.display().to_string();
    let pending = record.uncommitted > 0 || record.ahead > 0 || record.upstream != Upstream::Set;
    if folder.contains('\'') {
        return match pending {
            true => vec!["git status".to_string()],
            false => Vec::new(),
        };
    }
    let run = |rest: &str| format!("git -C '{folder}' {rest}");
    let Some(branch) = record.branch.as_deref().filter(|_| !main) else {
        return match pending {
            true => vec![run("status")],
            false => Vec::new(),
        };
    };
    let mut said = Vec::new();
    if record.uncommitted > 0 {
        said.push(run("add -A"));
        said.push(run(&format!("commit -m '{WIP}'")));
    }
    match record.upstream {
        Upstream::Set if record.ahead > 0 || record.uncommitted > 0 => said.push(run("push")),
        Upstream::Set => {}
        Upstream::None | Upstream::Gone => said.push(run(&format!("push -u origin '{branch}'"))),
    }
    said
}

#[cfg(test)]
#[path = "relaying_hand_test.rs"]
mod tests;
