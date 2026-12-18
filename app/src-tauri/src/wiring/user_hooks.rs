use serde_json::{Value, json};
use tisty_core::api::syncing::agents::{Event, Tools};

use super::catalog::{self, Client};
use super::files::{self, Read, Writes};
use super::hook_clients::Wired;
use super::hooks::{self, Kind, Marked};
use super::leads::{Leads, leads};
use super::places::Place;
use super::user_hook_table::{events, placed, retired_tools_of};
use super::{Stuck, json, running};
use tisty_core::api::syncing::agents;

const ANYTHING: &str = "*";
pub(super) const ANY_HOOK: &str = "run-hook --name";
const NAMED_ROOT: &str = "tisty-";

pub struct Hook<'a> {
    pub name: &'a str,
    pub event: Event,
    pub tools: Tools,
    pub timeout: u32,
    pub wsl: Option<&'a str>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentHook {
    pub agent: String,
    pub name: String,
    pub at: String,
    pub takes: bool,
    pub installed: bool,
    /// What Tisty looked for and did not find, so the person knows what makes the agent count as here.
    pub sought: Option<String>,
    pub present: bool,
    pub here: bool,
    pub apart: bool,
    pub unread: bool,
    /// The agent runs it only once the person approves it there too, as Codex does with `/hooks`.
    pub trusted_by_hand: bool,
    pub stuck: Option<String>,
    pub shadow: Option<hooks::Shadow>,
}

// The name sits between flags, so no hook's name can ever read as Tisty's own `hook <client>`.
pub fn mark(name: &str) -> String {
    format!("run-hook --name {name} --agent")
}

fn root(kind: Kind, name: &str) -> Option<String> {
    match kind {
        Kind::Antigravity => Some(format!("tisty-{name}")),
        _ => kind.root().map(str::to_string),
    }
}

fn roots(kind: Kind, text: &str) -> Vec<Option<String>> {
    match kind {
        Kind::Antigravity => json::value(text)
            .and_then(|doc| doc.as_object().cloned())
            .map(|doc| {
                doc.keys()
                    .filter(|key| key.starts_with(NAMED_ROOT))
                    .map(|key| Some(key.clone()))
                    .collect()
            })
            .unwrap_or_default(),
        _ => vec![kind.root().map(str::to_string)],
    }
}

pub fn programs(kind: Kind, text: &str) -> Vec<running::Program> {
    roots(kind, text)
        .iter()
        .flat_map(|root| hooks::runs_of(kind, text, &marked(kind, ANY_HOOK, root.as_deref())))
        .flat_map(|run| run.programs)
        .collect()
}

// Only the program moves: each hook keeps its name, its agents and the words the person approved.
pub fn repointed(kind: Kind, text: &str, place: &Place, said: &[String]) -> Option<String> {
    let mut now = text.to_string();
    for root in roots(kind, text) {
        let marked = marked(kind, ANY_HOOK, root.as_deref());
        let runs = hooks::runs_of(kind, &now, &marked);
        let next = running::repointed(
            &now,
            &runs,
            |one| hooks::named(one, place, said),
            &running::New {
                command: &place.command,
                spoken: &kind.quoted(place),
                windows: hooks::windows(place),
            },
        )?;
        if !hooks::sound_of(kind, &now, &next, &marked) {
            return None;
        }
        now = next;
    }
    Some(now)
}

fn marked<'a>(kind: Kind, mark: &'a str, root: Option<&'a str>) -> Marked<'a> {
    Marked {
        mark,
        root,
        events: events(kind),
    }
}

pub fn takes(kind: Kind, event: Event, tools: Tools) -> bool {
    placed(kind, event, tools).is_some()
}

pub fn with(kind: Kind, text: &str, place: &Place, hook: &Hook) -> Option<String> {
    let at = placed(kind, hook.event, hook.tools)?;
    let (mark, root) = (mark(hook.name), root(kind, hook.name));
    let root = root.as_deref();
    let marked = marked(kind, &mark, root);
    let fits = events(kind)
        .iter()
        .all(|event| running::list_fits(text, root, event));
    if !fits || hooks::ways_of(kind, text, &marked) > 0 || turned_off(text, root) {
        return None;
    }
    if hooks::shadows(kind, text, place, &[at.event]).is_some() {
        return None;
    }
    let entry = entry(kind, place, hook, at.matcher);
    if already(kind, text, &marked, at.event, &entry) {
        return Some(text.to_string());
    }
    let mut now = hooks::taken_out_of(kind, text, &marked, |run| run.all_read, &[])?;
    if now.trim().is_empty() {
        now = hooks::blank(kind);
    }
    let now = hooks::pushed(now, root, vec![(at.event, entry)])?;
    let present = hooks::runs_of(kind, &now, &marked)
        .iter()
        .any(|run| run.all_read);
    (hooks::sound_of(kind, text, &now, &marked) && present).then_some(now)
}

// Codex trusts an entry by its place in the list too, so one already written as it would be stays put.
fn already(kind: Kind, text: &str, marked: &Marked, event: &str, entry: &Value) -> bool {
    let ours = hooks::runs_of(kind, text, marked);
    let listed = json::value(text)
        .and_then(|doc| {
            let holder = match marked.root {
                Some(root) => doc.get(root)?.clone(),
                None => doc,
            };
            holder.get(event)?.as_array().cloned()
        })
        .unwrap_or_default();
    ours.len() == 1 && listed.contains(entry)
}

#[cfg(test)]
pub fn without(kind: Kind, text: &str, name: &str) -> Option<String> {
    taken_away(kind, text, name, None)
}

fn taken_away(kind: Kind, text: &str, name: &str, before: Option<&str>) -> Option<String> {
    let (mark, root) = (mark(name), root(kind, name));
    let marked = marked(kind, &mark, root.as_deref());
    let kept = hooks::listed_before(kind, root.as_deref(), before);
    hooks::taken_out_of(kind, text, &marked, |run| run.all_read, &kept)
}

fn entry(kind: Kind, place: &Place, hook: &Hook, matcher: Option<&str>) -> Value {
    let mut args = vec!["run-hook", "--name", hook.name, "--agent", kind.client()];
    if let Some(id) = hook.wsl {
        args.extend(["--wsl", id]);
    }
    let before = hook.event == Event::BeforeTool;
    let seconds = u64::from(hook.timeout) + agents::hook_run::SLACK.as_secs();
    let named = format!("tisty-{}", hook.name);
    let mut run = kind.run_with(
        place,
        &args,
        seconds,
        kind == Kind::Copilot && before,
        &named,
    );
    let grouped = |run: Value, matcher: Option<&str>| match matcher {
        Some(matcher) => json!({ "matcher": matcher, "hooks": [run] }),
        None => json!({ "hooks": [run] }),
    };
    match kind {
        Kind::Claude | Kind::Codex | Kind::Gemini | Kind::Qwen | Kind::Factory | Kind::Devin => {
            grouped(run, matcher)
        }
        Kind::Antigravity if hook.event.on_tools() => {
            grouped(run, Some(matcher.unwrap_or(ANYTHING)))
        }
        Kind::Antigravity => run,
        Kind::Cursor | Kind::Copilot => {
            if let Some(matcher) = matcher {
                run["matcher"] = json!(matcher);
            }
            run
        }
    }
}

fn turned_off(text: &str, root: Option<&str>) -> bool {
    let Some(root) = root else {
        return false;
    };
    json::value(text).is_some_and(|doc| {
        doc.get(root).and_then(|hook| hook.get("enabled")) == Some(&Value::Bool(false))
    })
}

fn standing_in(kind: Kind, text: &str, place: &Place, name: &str) -> AgentHook {
    let (mark, root) = (mark(name), root(kind, name));
    let root = root.as_deref();
    let marked = marked(kind, &mark, root);
    let runs = hooks::runs_of(kind, text, &marked);
    let read: Vec<_> = runs.iter().filter(|run| run.all_read).collect();
    AgentHook {
        present: !read.is_empty(),
        here: !read.is_empty()
            && read
                .iter()
                .flat_map(|run| &run.programs)
                .all(|one| leads(place, &one.said) == Leads::Here),
        apart: read.len() != runs.len() || turned_off(text, root),
        ..AgentHook::default()
    }
}

struct Asked {
    id: String,
    client: Client,
    kind: Kind,
    place: Place,
}

fn agents_asked(place: &Place, asked: &[String]) -> Vec<Asked> {
    agents_by(place, asked, super::agent_place)
}

type Placer = fn(&Place, &str) -> Option<(String, Place)>;

fn agents_by(place: &Place, asked: &[String], placed: Placer) -> Vec<Asked> {
    let all = catalog::all();
    asked
        .iter()
        .filter_map(|id| {
            let (client_id, place) = placed(place, id)?;
            let client = all.iter().find(|one| one.id == client_id)?.clone();
            let kind = hooks::kind(&client.id)?;
            Some(Asked {
                id: id.clone(),
                client,
                kind,
                place,
            })
        })
        .collect()
}

fn looked(one: &Asked, hook: &Hook) -> (AgentHook, Option<String>) {
    let (client, kind, place) = (&one.client, one.kind, &one.place);
    let at = kind.file(place);
    let shown = at
        .as_ref()
        .map(|it| it.display().to_string())
        .unwrap_or_default();
    let read = at.as_deref().map(files::read);
    let text = match &read {
        Some(Read::Text(text)) => Some(text.clone()),
        Some(Read::Missing) => Some(String::new()),
        Some(Read::Unread) | None => None,
    };
    let mut seen = match &text {
        Some(text) => {
            let mut seen = standing_in(kind, text, place, hook.name);
            if !seen.apart {
                seen.shadow = placed(kind, hook.event, hook.tools)
                    .and_then(|at| hooks::shadows(kind, text, place, &[at.event]));
                seen.apart = seen.shadow.is_some();
            }
            seen
        }
        None => AgentHook::default(),
    };
    seen.agent = one.id.clone();
    seen.name = super::copilot_named(client, place);
    seen.at = shown;
    seen.takes = takes(kind, hook.event, hook.tools);
    seen.installed = client.installed(place);
    seen.sought = (!seen.installed)
        .then(|| client.command().map(str::to_string))
        .flatten();
    seen.unread = text.is_none();
    seen.trusted_by_hand = kind == Kind::Codex;
    (seen, text)
}

pub fn verify(place: &Place, hook: &Hook, asked: &[String]) -> Vec<AgentHook> {
    agents_asked(place, asked)
        .iter()
        .map(|one| looked(one, hook).0)
        .collect()
}

/// Whether any agent asked can take the hook here: one that has its moment and is installed.
pub fn taken(rows: &[AgentHook]) -> bool {
    rows.iter().any(|one| one.takes && one.installed)
}

pub fn register(place: &Place, hook: &Hook, asked: &[String]) -> Result<Vec<AgentHook>, Stuck> {
    let all = agents_asked(place, asked);
    if !place.open {
        return Err(Stuck::Shut);
    }
    let mut writes = Writes::default();
    let mut seen = Vec::new();
    for asked_one in &all {
        let (kind, place) = (asked_one.kind, &asked_one.place);
        let (mut one, text) = looked(asked_one, hook);
        one.stuck = match (text, kind.file(place)) {
            _ if !one.takes => Some("unsupported".to_string()),
            _ if !one.installed => Some("notInstalled".to_string()),
            _ if super::writable(place).is_err() => Some("linked".to_string()),
            (Some(was), Some(at)) => match with(kind, &was, place, hook) {
                Some(now) => writes
                    .change(&at, &was, &now, place.moved_aside(&at))
                    .err()
                    .map(|_| "unwritten".to_string()),
                None if one.apart => Some("apart".to_string()),
                None => Some("puzzling".to_string()),
            },
            _ => Some("unread".to_string()),
        };
        seen.push(one);
    }
    Ok(verify(place, hook, asked)
        .into_iter()
        .zip(seen)
        .map(|(now, was)| AgentHook {
            stuck: was.stuck,
            ..now
        })
        .collect())
}

/// A hook written while an agent's tools had their old names takes the new ones: same yes, same moment.
pub fn renamed(place: &Place, hook: &Hook, asked: &[String]) -> Result<bool, Stuck> {
    if !place.open {
        return Ok(false);
    }
    let mut writes = Writes::default();
    let mut changed = false;
    for one in &agents_asked(place, asked) {
        let (kind, place) = (one.kind, &one.place);
        let (Some(old), Some(at), Some(now_at)) = (
            retired_tools_of(kind, hook.tools),
            kind.file(place),
            placed(kind, hook.event, hook.tools),
        ) else {
            continue;
        };
        if super::writable(place).is_err() {
            continue;
        }
        let Read::Text(was) = files::read(&at) else {
            continue;
        };
        let (mark, root) = (mark(hook.name), root(kind, hook.name));
        let marked = marked(kind, &mark, root.as_deref());
        // Only the entry Tisty wrote then, untouched since: anything else is the person's to change.
        let written = entry(kind, place, hook, Some(old));
        if !already(kind, &was, &marked, now_at.event, &written) {
            continue;
        }
        let Some(now) = with(kind, &was, place, hook).filter(|now| *now != was) else {
            continue;
        };
        writes.change(&at, &was, &now, place.moved_aside(&at))?;
        changed = true;
    }
    Ok(changed)
}

pub fn unregister(place: &Place, name: &str, asked: &[String]) -> Result<(), Stuck> {
    let mut writes = Writes::default();
    for one in &agents_by(place, asked, super::agent_place_left) {
        let (kind, place) = (&one.kind, &one.place);
        if super::writable(place).is_err() {
            continue;
        }
        let Some(at) = kind.file(place) else {
            continue;
        };
        let was = files::text(&at)?;
        if was.is_empty() {
            continue;
        }
        let before = files::before(&at);
        let now = taken_away(*kind, &was, name, before.as_deref())
            .ok_or_else(|| Stuck::HooksPuzzling(at.display().to_string()))?;
        if now == was {
            continue;
        }
        let gone = hooks::alone(*kind) && hooks::emptied(&now);
        let now = hooks::pruned(*kind, now, before.as_deref())
            .ok_or_else(|| Stuck::HooksPuzzling(at.display().to_string()))?;
        let out = super::Out {
            was: &was,
            now,
            before,
            lined: false,
            gone,
        };
        super::taken_away(place, &at, out, &mut writes)?;
    }
    Ok(())
}

#[cfg(test)]
#[path = "user_hooks_test.rs"]
mod tests;
