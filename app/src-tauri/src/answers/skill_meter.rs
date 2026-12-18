use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::Mutex;

use tisty_core::api::mcp::skill_runs::{self, By, SkillRun};
use tisty_core::api::syncing::agents::{self, Card, Kind, Ledger};

use super::agents_sync::{bodies, here};
use crate::wiring::agents::{self as places, Homes};
use crate::{Answer, Session, held, wiring};

const SKILL_FILE: &str = "SKILL.md";
const DAYS: i64 = 30;
const CHARS_PER_TOKEN: usize = 4;
const NAME_AT_MOST: usize = 128;
const NAME_KEPT: &str = "_-.:@";
// Antigravity's own reads and Cursor stay unseen: Tisty reads no transcripts.
const SEEN_BY: [&str; 6] = ["claude", "codex", "copilot", "gemini", "qwen", "opencode"];

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SkillMeter {
    pub skill: String,
    pub uses: u32,
    pub by_agent: u32,
    pub by_person: u32,
    pub last: Option<jiff::Timestamp>,
    pub used_days: u32,
    pub unseen_in: Vec<String>,
    pub always_tokens: u32,
    pub on_use_tokens: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Installed {
    pub skill: String,
    pub called: BTreeSet<String>,
    pub readers: BTreeSet<String>,
    pub always_tokens: u32,
    pub on_use_tokens: u32,
}

pub(super) fn installed(session: &Session, homes: &Homes) -> Vec<Installed> {
    let me = session.store.device().clone();
    let readers = Ledger::open(session.paths.data(), &here()).readers();
    let mut all: Vec<Installed> = Vec::new();
    for (_, body) in bodies(session) {
        let Some(card) = Card::of(&body) else {
            continue;
        };
        let mine = card.computer.as_ref().is_none_or(|one| *one == me);
        if card.kind != Kind::Skill || !mine || !skill_file(&card) {
            continue;
        }
        let read_by: BTreeSet<String> = places::copies(homes, &readers, &card)
            .into_iter()
            .flat_map(|(_, ids)| ids)
            .map(str::to_string)
            .collect();
        let one = installed_of(&card, &body, read_by);
        match all
            .iter_mut()
            .find(|seen| key(&seen.skill) == key(&one.skill))
        {
            Some(seen) => {
                seen.called.extend(one.called);
                seen.readers.extend(one.readers);
            }
            None => all.push(one),
        }
    }
    all
}

fn skill_file(card: &Card) -> bool {
    card.name.contains('/')
        && card
            .name
            .rsplit('/')
            .next()
            .is_some_and(|leaf| leaf.eq_ignore_ascii_case(SKILL_FILE))
}

pub(super) fn installed_of(card: &Card, body: &str, readers: BTreeSet<String>) -> Installed {
    let skill = agents::skill_of(&card.name).to_string();
    let label = agents::shown(body).map(|shown| shown.label);
    let called = [Some(skill.as_str()), label.as_deref()]
        .into_iter()
        .flatten()
        .map(key)
        .filter(|one| !one.is_empty())
        .collect();
    let about = agents::own_front(body).about.unwrap_or_default();
    Installed {
        skill,
        called,
        readers,
        always_tokens: tokens(&about),
        on_use_tokens: tokens(own_words(body)),
    }
}

fn own_words(body: &str) -> &str {
    let past = tisty_markdown::front::span(body).map_or(0, |at| at.end);
    let words = &body[past..];
    let own = tisty_markdown::front::span(words).map_or(0, |at| at.end);
    words[own..].trim()
}

fn tokens(said: &str) -> u32 {
    let chars = said.trim().chars().count();
    u32::try_from(chars.div_ceil(CHARS_PER_TOKEN)).unwrap_or(u32::MAX)
}

pub(super) fn key(said: &str) -> String {
    said.trim()
        .trim_start_matches('/')
        .chars()
        .filter(|one| one.is_ascii_alphanumeric() || NAME_KEPT.contains(*one))
        .take(NAME_AT_MOST)
        .collect::<String>()
        .to_lowercase()
}

// Only a skill Tisty keeps is matched, so the person's own slash commands never count.
pub(super) fn measured(
    installed: &[Installed],
    runs: &[SkillRun],
    zone: &jiff::tz::TimeZone,
) -> Vec<SkillMeter> {
    let mut by: BTreeMap<usize, Vec<&SkillRun>> = BTreeMap::new();
    for run in runs {
        let named = key(&run.skill);
        if let Some(at) = installed.iter().position(|one| one.called.contains(&named)) {
            by.entry(at).or_default().push(run);
        }
    }
    installed
        .iter()
        .enumerate()
        .map(|(at, one)| meter(one, by.get(&at).map_or(&[][..], Vec::as_slice), zone))
        .collect()
}

fn meter(one: &Installed, runs: &[&SkillRun], zone: &jiff::tz::TimeZone) -> SkillMeter {
    let counted = |many: usize| u32::try_from(many).unwrap_or(u32::MAX);
    let days: BTreeSet<String> = runs
        .iter()
        .map(|run| {
            run.at
                .to_zoned_datetime(zone.clone())
                .strftime("%Y-%m-%d")
                .to_string()
        })
        .collect();
    let unseen: BTreeSet<String> = one
        .readers
        .iter()
        .filter(|id| !SEEN_BY.contains(&id.as_str()))
        .map(|id| super::agent_docs::named(id))
        .collect();
    SkillMeter {
        skill: one.skill.clone(),
        uses: counted(runs.len()),
        by_agent: counted(runs.iter().filter(|run| run.by == By::Agent).count()),
        by_person: counted(runs.iter().filter(|run| run.by == By::Person).count()),
        last: runs.iter().map(|run| run.at).max(),
        used_days: counted(days.len()),
        unseen_in: unseen.into_iter().collect(),
        always_tokens: one.always_tokens,
        on_use_tokens: one.on_use_tokens,
    }
}

pub(super) fn uses(cache: &Path, now: jiff::Timestamp, on: bool) -> Vec<SkillRun> {
    // Also while Tisty stays open for weeks with nothing measured.
    skill_runs::swept(cache, now);
    let since = now.checked_sub(jiff::SignedDuration::from_hours(24 * DAYS));
    match (on, since) {
        (true, Ok(since)) => skill_runs::read(cache, since),
        _ => Vec::new(),
    }
}

#[tauri::command(async)]
pub fn agent_skill_meters(session: tauri::State<'_, Mutex<Session>>) -> Answer<Vec<SkillMeter>> {
    let homes = super::agents_sync::homes()?;
    let (installed, cache, on) = {
        let session = held(&session);
        if !Ledger::open(session.paths.data(), &here()).consented() {
            return Ok(Vec::new());
        }
        (
            installed(&session, &homes),
            session.paths.cache().to_path_buf(),
            session.config.skill_use(),
        )
    };
    let runs = uses(&cache, jiff::Timestamp::now(), on);
    Ok(measured(&installed, &runs, &jiff::tz::TimeZone::system()))
}

#[tauri::command(async)]
pub fn agent_skill_use(session: tauri::State<'_, Mutex<Session>>) -> bool {
    held(&session).config.skill_use()
}

#[tauri::command(async)]
pub fn agent_skill_use_set(
    session: tauri::State<'_, Mutex<Session>>,
    on: bool,
) -> Answer<Vec<wiring::Refreshed>> {
    skill_use_kept(&session, on, super::wired::round_here)
}

pub(super) fn skill_use_kept(
    session: &Mutex<Session>,
    on: bool,
    round: impl FnOnce(&Mutex<Session>) -> Vec<wiring::Refreshed>,
) -> Answer<Vec<wiring::Refreshed>> {
    // Let go before the round, which takes the session again for each thing it reads.
    held(session).keep(|config| config.skill_use = (!on).then_some(false))?;
    Ok(round(session))
}

#[cfg(test)]
#[path = "skill_meter_test.rs"]
mod tests;
