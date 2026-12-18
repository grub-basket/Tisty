use serde_json::Value;

pub use tisty_core::api::mcp::hook_table::Kind;
#[cfg(test)]
use tisty_core::api::mcp::hook_table::PROSE_WRITTEN;
use tisty_core::api::mcp::hook_table::SKILL_MOMENTS;
pub(super) use tisty_core::api::mcp::hook_table::{BEFORE, HOOKS, SHELL};

use super::files::{self, Read};
use super::hook_clients::Wired;
use super::json;
use super::leads::{Leads, leads};
use super::places::{Os, Place};
use super::restoring;
use super::running::{self, New, Program, Run, Spoken};

#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Hooks {
    pub on: bool,
    pub at: String,
    /// The Tisty plugin brings its own hooks, which live in the plugin and never in this file.
    pub plugged: bool,
    pub plugin_unknown: bool,
    pub unread: bool,
    /// Run in a way of the person's own, so Tisty neither changes it nor adds hers beside it.
    pub apart: bool,
    /// Added before the hook that asks first existed, or with it taken out by hand.
    pub lacks_before: bool,
    pub stray: Vec<Stray>,
    pub shadow: Option<Shadow>,
    pub ran: Option<jiff::Timestamp>,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Shadow {
    pub why: Why,
    pub event: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Why {
    Settings,
    Legacy,
    Emptied,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Stray {
    pub said: String,
    pub gone: bool,
}

pub fn kind(client: &str) -> Option<Kind> {
    Kind::named(client)
}

pub(super) fn windows(place: &Place) -> bool {
    place.os == Os::Windows && place.distro.is_none()
}

pub fn seen(kind: Kind, place: &Place) -> Option<Hooks> {
    let at = kind.file(place)?;
    let shown = at.display().to_string();
    let text = match files::read(&at) {
        Read::Text(text) => text,
        Read::Missing => String::new(),
        Read::Unread => {
            return Some(Hooks {
                at: shown,
                unread: true,
                ..Hooks::default()
            });
        }
    };
    let stray = stray(kind, &text, place);
    let own_way = apart(kind, &text);
    let shadow = match own_way {
        true => None,
        false => shadows(kind, &text, place, kind.events()),
    };
    Some(Hooks {
        on: hooked(kind, &text),
        at: shown,
        apart: own_way || shadow.is_some(),
        lacks_before: lacks_before(kind, &text),
        stray,
        shadow,
        ..Hooks::default()
    })
}

fn lacks_before(kind: Kind, text: &str) -> bool {
    let runs = runs(kind, text);
    [BEFORE, SHELL]
        .iter()
        .any(|moment| !runs.iter().any(|run| run.all_read && run.moment == *moment))
}

pub fn hooked(kind: Kind, text: &str) -> bool {
    runs(kind, text).iter().any(|run| run.all_read)
}

pub fn apart(kind: Kind, text: &str) -> bool {
    own_ways(kind, text) > 0 || (kind == Kind::Antigravity && named_apart(kind, text))
}

pub fn apart_here(kind: Kind, text: &str, place: &Place) -> bool {
    apart(kind, text) || shadows(kind, text, place, kind.events()).is_some()
}

pub(super) fn shadows(kind: Kind, text: &str, place: &Place, events: &[&str]) -> Option<Shadow> {
    factory::shadows(kind, text, place, events)
}

// Antigravity names each hook: Tisty run from a hook of another name, or Tisty's turned off by hand, is the person's way.
fn named_apart(kind: Kind, text: &str) -> bool {
    let Some(Value::Object(doc)) = json::value(text) else {
        return false;
    };
    let mark = kind.mark();
    doc.iter()
        .any(|(name, hook)| match kind.root() == Some(name.as_str()) {
            true => hook.get("enabled") == Some(&Value::Bool(false)),
            false => {
                let said = hook.to_string();
                said.to_lowercase().contains("tisty") && said.contains(&mark)
            }
        })
}

/// Which entries are whose: Tisty's own by `hook <client>`, each of the person's hooks by its own mark.
pub(super) struct Marked<'a> {
    pub mark: &'a str,
    pub root: Option<&'a str>,
    pub events: &'a [&'static str],
}

fn own<R>(kind: Kind, then: impl FnOnce(&Marked) -> R) -> R {
    let mark = kind.mark();
    then(&Marked {
        mark: &mark,
        root: kind.root(),
        events: kind.events(),
    })
}

fn own_ways(kind: Kind, text: &str) -> usize {
    own(kind, |marked| ways_of(kind, text, marked))
}

pub(super) fn ways_of(kind: Kind, text: &str, marked: &Marked) -> usize {
    let runs = runs_of(kind, text, marked);
    runs.iter().filter(|run| !run.all_read).count()
}

fn runs(kind: Kind, text: &str) -> Vec<Run> {
    own(kind, |marked| runs_of(kind, text, marked))
}

pub(super) fn runs_of(kind: Kind, text: &str, marked: &Marked) -> Vec<Run> {
    let spoken = Spoken {
        mark: marked.mark,
        root: marked.root,
        posix: kind == Kind::Claude,
    };
    running::found(text, marked.events, &spoken)
}

fn stray(kind: Kind, text: &str, place: &Place) -> Vec<Stray> {
    let mut all: Vec<Stray> = Vec::new();
    let own = runs(kind, text).into_iter().flat_map(|run| run.programs);
    for program in own.chain(super::user_hooks::programs(kind, text)) {
        let leads = leads(place, &program.said);
        if leads.astray() && !all.iter().any(|one| one.said == program.said) {
            all.push(Stray {
                said: program.said,
                gone: leads == Leads::Gone,
            });
        }
    }
    all
}

pub(super) fn named(program: &Program, place: &Place, named: &[String]) -> bool {
    named.contains(&program.said) && leads(place, &program.said).astray()
}

pub fn without(kind: Kind, text: &str) -> Option<String> {
    taken_out(kind, text, |run| run.all_read)
}

pub fn without_those(
    kind: Kind,
    text: &str,
    place: &Place,
    said: &[String],
    before: Option<&str>,
) -> Option<String> {
    let kept = listed_before(kind, kind.root(), before);
    own(kind, |marked| {
        taken_out_of(
            kind,
            text,
            marked,
            |run| run.all_read && run.programs.iter().all(|one| named(one, place, said)),
            &kept,
        )
    })
}

fn taken_out(kind: Kind, text: &str, which: impl Fn(&Run) -> bool) -> Option<String> {
    own(kind, |marked| taken_out_of(kind, text, marked, which, &[]))
}

/// Taking the hooks away for good, so what Tisty added around them goes too and what was there before stays.
pub fn taken_away(kind: Kind, text: &str, before: Option<&str>) -> Option<String> {
    let kept = listed_before(kind, kind.root(), before);
    let now = own(kind, |marked| {
        taken_out_of(kind, text, marked, |run| run.all_read, &kept)
    })?;
    pruned(kind, now, before)
}

// None when taking the bare root away would touch anything else, so nothing is written and no copy is dropped.
pub fn pruned(kind: Kind, text: String, before: Option<&str>) -> Option<String> {
    let Some(HOOKS) = kind.root() else {
        return Some(text);
    };
    let now = restoring::pruned(text.clone(), HOOKS, before);
    let sound = now == text || own(kind, |marked| sound_of(kind, &text, &now, marked));
    sound.then_some(now)
}

pub(super) fn listed_before(
    kind: Kind,
    root: Option<&str>,
    before: Option<&str>,
) -> Vec<&'static str> {
    let Some(before) = before else {
        return Vec::new();
    };
    kind.events()
        .iter()
        .copied()
        .filter(|event| running::list(before, root, event).is_some())
        .collect()
}

pub fn left_in(kind: Kind, text: &str) -> bool {
    !runs(kind, text).is_empty()
        || apart(kind, text)
        || !super::user_hooks::programs(kind, text).is_empty()
}

pub(super) fn taken_out_of(
    kind: Kind,
    text: &str,
    marked: &Marked,
    which: impl Fn(&Run) -> bool,
    kept: &[&str],
) -> Option<String> {
    let mut now = text.to_string();
    while let Some(run) = runs_of(kind, &now, marked)
        .into_iter()
        .find(|run| which(run))
    {
        now = match run.only_in_list() && kept.contains(&run.event) {
            true => running::emptied_of(&now, &run)?,
            false => running::taken_out(&now, &run)?,
        };
    }
    match marked.root {
        Some(root) if root != HOOKS && emptied_root(&now, root) => {
            now = json::unset_top(&now, root)?;
        }
        Some(_) => {}
        None => now = factory::emptied_lists_gone(text, now, marked.events, kept)?,
    }
    sound_of(kind, text, &now, marked).then_some(now)
}

// A hook named Tisty's with nothing left in it would still stand in the person's file.
fn emptied_root(text: &str, root: &str) -> bool {
    let bare = |it: &Value| it.as_object().is_some_and(serde_json::Map::is_empty);
    json::value(text).is_some_and(|doc| doc.get(root).is_some_and(bare))
}

pub fn repointed(kind: Kind, text: &str, place: &Place, said: &[String]) -> Option<String> {
    let now = running::repointed(
        text,
        &runs(kind, text),
        |one| named(one, place, said),
        &New {
            command: &place.command,
            spoken: &kind.quoted(place),
            windows: windows(place),
        },
    )?;
    sound(kind, text, &now).then_some(now)
}

#[cfg(test)]
pub fn with(kind: Kind, text: &str, place: &Place) -> Option<String> {
    with_skill_use(kind, text, place, true)
}

pub fn with_skill_use(kind: Kind, text: &str, place: &Place, skill_use: bool) -> Option<String> {
    let skill_use = skill_use && skills_fit(kind, text);
    let fits = kind
        .table()
        .iter()
        .filter(|entry| skill_use || !SKILL_MOMENTS.contains(&entry.moment))
        .all(|entry| running::list_fits(text, kind.root(), entry.event));
    if !fits || apart_here(kind, text, place) {
        return None;
    }
    let mut now = without(kind, text)?;
    if now.trim().is_empty() {
        now = blank(kind);
    }
    let wanted = kind
        .entries(place)
        .into_iter()
        .zip(kind.table())
        .filter(|(_, entry)| skill_use || !SKILL_MOMENTS.contains(&entry.moment))
        .map(|(one, _)| one)
        .collect();
    let now = pushed(now, kind.root(), wanted)?;
    (sound(kind, text, &now) && hooked(kind, &now)).then_some(now)
}

// A skill event the person holds as something other than a list is theirs: Tisty writes the rest and leaves it.
pub(super) fn skills_fit(kind: Kind, text: &str) -> bool {
    kind.table()
        .iter()
        .filter(|entry| SKILL_MOMENTS.contains(&entry.moment))
        .all(|entry| running::list_fits(text, kind.root(), entry.event))
}

pub(super) fn blank(kind: Kind) -> String {
    match kind {
        Kind::Cursor | Kind::Copilot => "{\n  \"version\": 1\n}\n".to_string(),
        _ => "{\n}\n".to_string(),
    }
}

pub(super) fn pushed(
    text: String,
    root: Option<&str>,
    entries: Vec<(&'static str, Value)>,
) -> Option<String> {
    let mut now = text;
    for (event, entry) in entries {
        let piece = serde_json::to_string_pretty(&entry).ok()?;
        now = match running::list(&now, root, event) {
            Some(at) => json::push(&now, at, &piece)?,
            None => {
                let laid: Vec<String> = piece.lines().map(|line| format!("  {line}")).collect();
                let list = format!("[\n{}\n]", laid.join("\n"));
                match root {
                    Some(root) => json::set(&now, root, event, &list)?,
                    None => json::set_top(&now, event, &list)?,
                }
            }
        };
    }
    Some(now)
}

fn sound(kind: Kind, was: &str, now: &str) -> bool {
    own(kind, |marked| sound_of(kind, was, now, marked))
}

pub(super) fn sound_of(kind: Kind, was: &str, now: &str, marked: &Marked) -> bool {
    let kept = json::same_but(was, now, |doc| {
        doc.remove("version");
        let named = marked.events.iter().copied();
        let Some(root) = marked.root else {
            named.for_each(|event| others_alone(marked.mark, doc, event));
            return;
        };
        if let Some(Value::Object(hooks)) = doc.get_mut(root) {
            named.for_each(|event| others_alone(marked.mark, hooks, event));
        }
        let bare = |it: &Value| it.as_object().is_some_and(serde_json::Map::is_empty);
        if doc.get(root).is_some_and(bare) {
            doc.remove(root);
        }
    });
    kept && ways_of(kind, was, marked) == ways_of(kind, now, marked)
}

// Read back apart from what cut it, so whatever is not Tisty's has to be there still.
fn others_alone(mark: &str, hooks: &mut serde_json::Map<String, Value>, event: &str) {
    let Some(Value::Array(groups)) = hooks.get_mut(event) else {
        return;
    };
    groups.retain_mut(|group| {
        let Some(Value::Array(inner)) = group.get_mut(HOOKS) else {
            return !ours(group, mark);
        };
        inner.retain(|one| !ours(one, mark));
        !inner.is_empty()
    });
    if groups.is_empty() {
        hooks.remove(event);
    }
}

pub(super) fn ours(run: &Value, mark: &str) -> bool {
    let fields =
        ["command", "commandWindows", "exec", "bash", "powershell"].map(|named| run.get(named));
    let args = run.get("args").and_then(Value::as_array);
    let said: Vec<&str> = fields
        .into_iter()
        .flatten()
        .chain(args.into_iter().flatten())
        .filter_map(Value::as_str)
        .collect();
    let said = said.join(" ");
    said.to_lowercase().contains("tisty") && said.contains(mark)
}

pub fn emptied(text: &str) -> bool {
    serde_json::from_str::<serde_json::Map<String, Value>>(text).is_ok_and(|doc| {
        doc.iter().all(|(key, value)| match key.as_str() {
            "version" => true,
            HOOKS => value.as_object().is_some_and(serde_json::Map::is_empty),
            _ => false,
        })
    })
}

pub fn alone(kind: Kind) -> bool {
    kind == Kind::Copilot
}

#[cfg(test)]
pub fn refreshed(kind: Kind, text: &str, place: &Place) -> Option<String> {
    refreshed_skill_use(kind, text, place, true)
}

pub fn refreshed_skill_use(
    kind: Kind,
    text: &str,
    place: &Place,
    skill_use: bool,
) -> Option<String> {
    written::refreshed(kind, text, place, skill_use)
}

#[path = "factory_hooks.rs"]
mod factory;

#[path = "hooks_written.rs"]
mod written;

#[cfg(test)]
#[path = "hooks_test.rs"]
mod tests;

#[cfg(test)]
#[path = "qwen_hooks_test.rs"]
mod qwen_tests;

#[cfg(test)]
#[path = "devin_hooks_test.rs"]
mod devin_tests;

#[cfg(test)]
#[path = "hooks_golden_test.rs"]
mod golden_tests;
