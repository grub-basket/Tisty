use std::path::PathBuf;

use serde_json::{Map, Value};
use tisty_core::api::mcp::hook_table::{self, BEFORE, SHELL, SKILL, START, STOP, TOOL};

use super::files::{self, Read};
use super::hooks::{Hooks, Stray};
use super::leads::{Leads, leads};
use super::places::Place;

pub const CLIENT: &str = "opencode";

const AT: &str = "~/.config/opencode/plugins/tisty.js";
const PROGRAM: &str = "const TISTY = ";
const SECONDS: &str = "const SECONDS = ";
const MARK: &str = "[\"hook\", \"opencode\", moment]";
const BODY: &str = include_str!("opencode_plugin.js");

pub fn file(place: &Place) -> Option<PathBuf> {
    place.resolve(AT)
}

#[cfg(test)]
pub fn written(command: &str) -> String {
    written_with(command, true)
}

// With skill use off the plugin holds no `skill` moment, and its script never asks about a skill.
pub fn written_with(command: &str, skill_use: bool) -> String {
    let skill = skill_use.then_some(SKILL);
    let seconds: Map<String, Value> = [START, BEFORE, TOOL, SHELL, STOP]
        .into_iter()
        .chain(skill)
        .map(|moment| (moment.to_string(), hook_table::seconds(moment).into()))
        .collect();
    format!(
        "{PROGRAM}{};\n{SECONDS}{};\n\n{BODY}",
        Value::from(command),
        Value::Object(seconds),
    )
}

pub fn program(text: &str) -> Option<String> {
    let first = text.lines().next()?;
    let said = first.strip_prefix(PROGRAM)?.strip_suffix(';')?;
    let program: String = serde_json::from_str(said).ok()?;
    text.contains(MARK).then_some(program)
}

// Whether the plugin as written asks about skills, read from its timeouts.
fn skilled(text: &str) -> bool {
    text.lines()
        .find_map(|line| line.strip_prefix(SECONDS)?.strip_suffix(';'))
        .and_then(|said| serde_json::from_str::<Map<String, Value>>(said).ok())
        .is_some_and(|seconds| seconds.contains_key(SKILL))
}

fn current(text: &str, program: &str) -> bool {
    text == written_with(program, true) || text == written_with(program, false)
}

pub fn hooked(text: &str) -> bool {
    program(text).is_some()
}

pub fn apart(text: &str) -> bool {
    !text.trim().is_empty() && !hooked(text)
}

pub fn seen(place: &Place) -> Option<Hooks> {
    let at = file(place)?;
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
    let Some(program) = program(&text) else {
        return Some(Hooks {
            at: shown,
            apart: apart(&text),
            ..Hooks::default()
        });
    };
    let led = leads(place, &program);
    let stray = led.astray().then(|| Stray {
        said: program.clone(),
        gone: led == Leads::Gone,
    });
    Some(Hooks {
        on: true,
        at: shown,
        lacks_before: !current(&text, &program),
        stray: stray.into_iter().collect(),
        ..Hooks::default()
    })
}

#[cfg(test)]
pub fn with(text: &str, place: &Place) -> Option<String> {
    with_skill_use(text, place, true)
}

pub fn with_skill_use(text: &str, place: &Place, skill_use: bool) -> Option<String> {
    (!apart(text)).then(|| written_with(&place.command, skill_use))
}

#[cfg(test)]
pub fn refreshed(text: &str, place: &Place) -> Option<String> {
    refreshed_skill_use(text, place, true)
}

pub fn refreshed_skill_use(text: &str, place: &Place, skill_use: bool) -> Option<String> {
    let program = program(text).filter(|program| *program == place.command)?;
    let now = written_with(&program, skill_use);
    (text != now).then_some(now)
}

// Repointing keeps whether the plugin asked about skills: only the program changes.
pub fn repointed(text: &str, place: &Place, said: &[String]) -> Option<String> {
    let program = program(text)?;
    (said.contains(&program) && leads(place, &program).astray())
        .then(|| written_with(&place.command, skilled(text)))
}

#[cfg(test)]
#[path = "opencode_plugin_test.rs"]
mod tests;
