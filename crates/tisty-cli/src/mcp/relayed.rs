use tisty_core::api::tasks::relay::record::Upstream;
use tisty_core::{DeviceId, State};

use super::when;
use crate::hook::relay::Relayed;
use tisty_core::api::mcp::agent;

const BRANCH_AT_MOST: usize = 48;
const COUNTED_EARLY_SECONDS: i64 = 60;

pub(crate) fn said(state: &State, relayed: &Relayed) -> Vec<String> {
    let row = &relayed.row;
    if settled(relayed) {
        return Vec::new();
    }
    let computer = state.named.get(&DeviceId(relayed.by.clone())).map_or_else(
        || "another computer".to_string(),
        |named| named.name.clone(),
    );
    let client = row
        .client
        .as_deref()
        .map_or_else(|| "an agent".to_string(), agent::client_named);
    let head = match (&row.branch, &row.commit) {
        (Some(branch), Some(commit)) => format!("{} at {commit}", clipped(branch)),
        (None, Some(commit)) => format!("a detached HEAD at {commit}"),
        (Some(branch), None) => format!("{}, no commits yet", clipped(branch)),
        (None, None) => "a repository with no commits yet".to_string(),
    };
    let mut first = format!(
        "On {computer} at {}, {client} left {head}: {}, {}",
        when(row.last),
        uncommitted(row.uncommitted),
        upstream(row.upstream, row.ahead, row.behind)
    );
    if row.last.duration_since(row.checked).as_secs() > COUNTED_EARLY_SECONDS {
        first.push_str(&format!(
            "; its git figures were counted at {}",
            when(row.checked)
        ));
    }
    if row.open_turn() {
        first.push_str("; its turn had not ended when last heard");
    }
    first.push('.');
    if relayed.more > 0 {
        first.push_str(&format!(
            " Tisty holds {} more for this repository from other branches or computers.",
            relayed.more
        ));
    }
    let mut lines = vec![first];
    lines.extend(here(relayed));
    lines
}

fn settled(relayed: &Relayed) -> bool {
    let row = &relayed.row;
    relayed.more == 0
        && same_place(relayed)
        && row.uncommitted == 0
        && row.upstream == Upstream::Set
        && row.ahead == 0
        && row.behind == 0
        && !row.open_turn()
}

fn same_place(relayed: &Relayed) -> bool {
    relayed.here_has == Some(true)
        && relayed.row.commit.is_some()
        && relayed.here_commit == relayed.row.commit
        && relayed.here_branch == relayed.row.branch
}

fn here(relayed: &Relayed) -> Option<String> {
    let theirs = relayed.row.commit.as_deref()?;
    match relayed.here_has? {
        false => Some(format!("Here: this computer does not have {theirs}.")),
        true if same_place(relayed) => Some(
            match relayed.here_branch {
                Some(_) => "Here: the same branch and commit.",
                None => "Here: the same commit, detached.",
            }
            .to_string(),
        ),
        true => {
            let branch = relayed
                .here_branch
                .as_deref()
                .map_or_else(|| "a detached HEAD".to_string(), clipped);
            Some(match relayed.here_commit.as_deref() {
                Some(commit) => {
                    format!("Here: on {branch} at {commit}; this computer has {theirs} too.")
                }
                None => {
                    format!("Here: on {branch}, no commits yet; this computer has {theirs} too.")
                }
            })
        }
    }
}

fn uncommitted(count: u32) -> String {
    match count {
        0 => "nothing uncommitted".to_string(),
        1 => "1 file uncommitted".to_string(),
        many => format!("{many} files uncommitted"),
    }
}

fn upstream(upstream: Upstream, ahead: u32, behind: u32) -> String {
    match upstream {
        Upstream::None => match ahead {
            0 => "no upstream set".to_string(),
            1 => "no upstream set, 1 commit not on the remote's main branch".to_string(),
            many => format!("no upstream set, {many} commits not on the remote's main branch"),
        },
        Upstream::Gone => "its upstream was gone".to_string(),
        Upstream::Set => {
            let ahead = match ahead {
                0 => "nothing to push".to_string(),
                1 => "1 commit not pushed".to_string(),
                many => format!("{many} commits not pushed"),
            };
            match behind {
                0 => ahead,
                many => format!("{ahead}, {many} behind its upstream at its last fetch"),
            }
        }
    }
}

fn clipped(branch: &str) -> String {
    match branch.char_indices().nth(BRANCH_AT_MOST) {
        Some((at, _)) => format!("{}…", &branch[..at]),
        None => branch.to_string(),
    }
}

#[cfg(test)]
#[path = "relayed_test.rs"]
mod tests;
