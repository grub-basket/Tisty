use std::collections::{BTreeMap, BTreeSet};

use jiff::{SignedDuration, Timestamp, civil::Date, tz::TimeZone};

use crate::event::DeviceId;
use crate::state::State;

pub const QUIET: &str = "tips";

pub const CATALOG: [&str; 11] = [
    "skill-task",
    "skill-define",
    "skill-idea",
    "skill-daily",
    "skill-bug",
    "skill-report",
    "earlier",
    "quick-capture",
    "natural",
    "palette",
    "brainsty",
];

const SKILL_READERS: [&str; 10] = [
    "claude-code",
    "codex",
    "vscode",
    "gemini-cli",
    "cursor",
    "deepseek-harness",
    "opencode",
    "antigravity",
    "qwen",
    "windsurf",
];

const DAY: SignedDuration = SignedDuration::from_hours(24);
const SETTLING: SignedDuration = SignedDuration::from_hours(24 * 7);
const PACE: SignedDuration = SignedDuration::from_hours(24 * 7);
const AGAIN_AFTER: SignedDuration = SignedDuration::from_hours(24 * 30);
const AT_HOME: SignedDuration = SignedDuration::from_hours(24 * 14);

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Facts {
    pub skills: bool,
    pub quick_off: bool,
    pub agent_task_days: usize,
    pub agent_doc_days: usize,
    pub agent_docs_written: usize,
    pub person_task_days: usize,
    pub person_tasks: usize,
    pub person_dated: usize,
    pub person_bugs: usize,
    pub person_reports: usize,
    pub closed_days: usize,
    pub papers: usize,
    pub ideas: usize,
    pub ideas_by_agent: bool,
    pub via: Option<String>,
}

#[derive(Debug, Clone, Copy)]
pub struct Seen<'a> {
    pub never: &'a [String],
    pub ok: &'a BTreeMap<String, Timestamp>,
    pub shown_at: Option<Timestamp>,
    pub since: Option<Timestamp>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Calling {
    Slash,
    Dollar,
    At,
    Said,
}

pub fn calling(client: &str) -> Calling {
    match client {
        "codex" => Calling::Dollar,
        "opencode" => Calling::At,
        "claude-code" | "vscode" | "antigravity" | "qwen" | "windsurf" => Calling::Slash,
        _ => Calling::Said,
    }
}

pub fn reads_skills(client: &str) -> bool {
    SKILL_READERS.contains(&client)
}

const BUG_WORDS: [&str; 5] = ["bug", "error", "fallo", "falla", "crash"];
const REPORT_WORDS: [&str; 5] = ["informe", "report", "auditoría", "auditoria", "audit"];

fn titled(title: &str, words: &[&str]) -> bool {
    let title = title.to_lowercase();
    words.iter().any(|word| {
        title
            .split(|c: char| !c.is_alphanumeric())
            .any(|one| one.starts_with(word))
    })
}

pub fn is_skill(id: &str) -> bool {
    id.starts_with("skill-")
}

pub fn due(facts: &Facts, seen: Seen<'_>, now: Timestamp) -> Option<&'static str> {
    let since = seen.since.filter(|at| *at <= now)?;
    if now.duration_since(since) < SETTLING {
        return None;
    }
    if seen
        .shown_at
        .is_some_and(|at| at <= now && now.duration_since(at) < PACE)
    {
        return None;
    }
    let at_home = now.duration_since(since) >= AT_HOME;
    CATALOG.into_iter().find(|id| {
        !seen.never.iter().any(|one| one == id)
            && seen
                .ok
                .get(*id)
                .is_none_or(|at| *at > now || now.duration_since(*at) >= AGAIN_AFTER)
            && wanted(id, facts, at_home)
    })
}

fn wanted(id: &str, facts: &Facts, at_home: bool) -> bool {
    let agent_busy = facts.agent_task_days > 0 || facts.agent_doc_days > 0;
    match id {
        "skill-task" => facts.skills && facts.agent_task_days >= 3,
        "skill-define" => facts.skills && facts.agent_doc_days >= 3,
        "skill-idea" => facts.skills && facts.ideas >= 5 && !facts.ideas_by_agent,
        "skill-daily" => facts.skills && agent_busy && facts.closed_days >= 5,
        "skill-bug" => facts.skills && facts.person_bugs >= 3,
        "skill-report" => facts.skills && facts.person_reports >= 2,
        "earlier" => facts.agent_docs_written >= 3,
        "quick-capture" => !facts.quick_off && facts.person_task_days >= 4,
        "natural" => facts.person_tasks >= 10 && facts.person_dated < 2,
        "palette" => at_home && facts.papers >= 20,
        "brainsty" => cfg!(tisty_flag = "brainsty_plugin") && at_home && facts.papers >= 15,
        _ => false,
    }
}

pub fn settled(
    never: &mut Vec<String>,
    ok: &mut BTreeMap<String, Timestamp>,
    id: &str,
    forever: bool,
    now: Timestamp,
) {
    if forever || ok.contains_key(id) {
        ok.remove(id);
        used(never, id);
    } else {
        ok.insert(id.to_string(), now);
    }
}

pub fn used(never: &mut Vec<String>, id: &str) {
    if CATALOG.contains(&id) && !never.iter().any(|one| one == id) {
        never.push(id.to_string());
    }
}

pub fn facts(state: &State, now: Timestamp, tz: &TimeZone) -> Facts {
    let agents = &state.agents;
    let by_agent = |by: &Option<DeviceId>| by.as_ref().is_some_and(|one| agents.contains(one));
    let by_person = |by: &Option<DeviceId>| by.as_ref().is_some_and(|one| !agents.contains(one));
    let within = |at: Timestamp, days: i64| at <= now && now.duration_since(at) < DAY * days as i32;
    let day = |at: Timestamp| tz.to_datetime(at).date();

    let mut agent_task_days = BTreeSet::<Date>::new();
    let mut person_task_days = BTreeSet::<Date>::new();
    let mut closed_days = BTreeSet::<Date>::new();
    let mut agent_doc_days = BTreeSet::<Date>::new();
    let mut via = BTreeMap::<String, usize>::new();
    let mut person_tasks = 0;
    let mut person_dated = 0;
    let mut person_bugs = 0;
    let mut person_reports = 0;
    let mut agent_docs_written = 0;

    for task in state.tasks.values() {
        let made = i64::try_from(task.id.timestamp_ms())
            .ok()
            .and_then(|ms| Timestamp::from_millisecond(ms).ok());
        if by_agent(&task.created_by) {
            if let Some(made) = made.filter(|at| within(*at, 14)) {
                agent_task_days.insert(day(made));
            }
            if let Some(client) = task
                .created_via
                .as_deref()
                .and_then(crate::agent::client_id)
                .filter(|one| reads_skills(one))
            {
                *via.entry(client.to_string()).or_default() += 1;
            }
        }
        if by_person(&task.created_by) {
            person_tasks += 1;
            if task.date.is_some() || task.deadline.is_some() {
                person_dated += 1;
            }
            if let Some(made) = made.filter(|at| within(*at, 14)) {
                person_task_days.insert(day(made));
            }
            if made.is_some_and(|at| within(at, 30)) && titled(&task.title, &BUG_WORDS) {
                person_bugs += 1;
            }
        }
        if let Some(done) = task.completed_at.filter(|at| within(*at, 14)) {
            closed_days.insert(day(done));
        }
    }

    for doc in state.docs.values() {
        if by_agent(&doc.made_by)
            && let Some(made) = doc.made.filter(|at| within(*at, 30))
        {
            agent_doc_days.insert(day(made));
        }
        if by_person(&doc.made_by)
            && doc.page_of.is_none()
            && doc.made.is_some_and(|at| within(at, 30))
            && doc
                .title
                .as_deref()
                .is_some_and(|one| titled(one, &REPORT_WORDS))
        {
            person_reports += 1;
        }
        if by_agent(&doc.wrote_by)
            && let Some(wrote) = doc.wrote.filter(|at| within(*at, 30))
        {
            agent_doc_days.insert(day(wrote));
            if within(wrote, 7) {
                agent_docs_written += 1;
            }
            if let Some(client) = doc
                .wrote_via
                .as_deref()
                .and_then(crate::agent::client_id)
                .filter(|one| reads_skills(one))
            {
                *via.entry(client.to_string()).or_default() += 1;
            }
        }
    }

    Facts {
        skills: false,
        quick_off: false,
        agent_task_days: agent_task_days.len(),
        agent_doc_days: agent_doc_days.len(),
        agent_docs_written,
        person_task_days: person_task_days.len(),
        person_tasks,
        person_dated,
        person_bugs,
        person_reports,
        closed_days: closed_days.len(),
        papers: state
            .docs
            .values()
            .filter(|one| one.page_of.is_none() && !one.archived)
            .count(),
        ideas: 0,
        ideas_by_agent: false,
        via: via
            .into_iter()
            .max_by(|one, other| one.1.cmp(&other.1).then(other.0.cmp(&one.0)))
            .map(|(client, _)| client),
    }
}

#[cfg(test)]
#[path = "tips_test.rs"]
mod tests;
