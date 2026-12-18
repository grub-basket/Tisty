use std::collections::HashMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::own_store::{self, OwnStore};

const FOLDER: &str = "skill-runs";
const LINES: &str = "jsonl";
const KEPT_DAYS: i64 = 30;
const NAME_AT_MOST: usize = 128;
const VERSION: u32 = 1;
const SAME_CALL_WITHIN: jiff::SignedDuration =
    jiff::SignedDuration::from_secs(crate::hook_table::TURN_SECONDS as i64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum By {
    Agent,
    Person,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SkillRun {
    pub v: u32,
    pub at: jiff::Timestamp,
    pub agent: String,
    pub skill: String,
    pub by: By,
}

impl SkillRun {
    pub fn of(at: jiff::Timestamp, agent: &str, skill: &str, by: By) -> Option<Self> {
        let skill = bounded(skill);
        (!skill.is_empty()).then(|| Self {
            v: VERSION,
            at,
            agent: bounded(agent),
            skill,
            by,
        })
    }
}

fn bounded(said: &str) -> String {
    said.trim()
        .trim_start_matches('/')
        .chars()
        .filter(|one| one.is_ascii_alphanumeric() || "_-.:@".contains(*one))
        .take(NAME_AT_MOST)
        .collect()
}

pub fn kept(cache: &Path, run: &SkillRun) -> bool {
    let Ok(mut line) = serde_json::to_string(run) else {
        return false;
    };
    line.push('\n');
    OwnStore::of(cache, FOLDER).appended(&day_file(run.at), line.as_bytes(), |folder| {
        pruned(folder, run.at);
    })
}

pub fn read(cache: &Path, since: jiff::Timestamp) -> Vec<SkillRun> {
    let days = OwnStore::of(cache, FOLDER).files_from(LINES, &day_file(since));
    let mut runs: Vec<SkillRun> = days
        .iter()
        .filter_map(|day| std::fs::read_to_string(day).ok())
        .flat_map(|text| {
            text.lines()
                .filter_map(|line| serde_json::from_str::<SkillRun>(line).ok())
                .collect::<Vec<_>>()
        })
        .filter(|run| run.at >= since)
        .collect();
    runs.sort_by_key(|one| one.at);
    once_each(runs)
}

// The plugin's hooks and Tisty's can both hear one call; lines hold no session, so it is told on reading.
fn once_each(runs: Vec<SkillRun>) -> Vec<SkillRun> {
    let mut last_kept: HashMap<(String, String, By), jiff::Timestamp> = HashMap::new();
    runs.into_iter()
        .filter(|run| {
            let key = (run.agent.clone(), run.skill.clone(), run.by);
            let heard_twice = last_kept
                .get(&key)
                .is_some_and(|kept| run.at.duration_since(*kept) < SAME_CALL_WITHIN);
            if !heard_twice {
                last_kept.insert(key, run.at);
            }
            !heard_twice
        })
        .collect()
}

fn day_file(at: jiff::Timestamp) -> String {
    own_store::day_file(at, LINES)
}

/// What is older than thirty days goes, even when nothing is measured and no new day file prunes it.
pub fn swept(cache: &Path, now: jiff::Timestamp) {
    pruned(OwnStore::of(cache, FOLDER).folder(), now);
}

fn pruned(folder: &Path, now: jiff::Timestamp) {
    let Ok(oldest) = now.checked_sub(jiff::SignedDuration::from_hours(24 * KEPT_DAYS)) else {
        return;
    };
    OwnStore::at(folder.to_path_buf()).removed_before(&day_file(oldest), |path| {
        path.extension().is_some_and(|ext| ext == LINES)
    });
}

#[cfg(test)]
#[path = "skill_runs_test.rs"]
mod tests;
