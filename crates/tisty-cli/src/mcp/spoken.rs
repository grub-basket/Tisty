use serde_json::Value;
use tisty_core::Paths;

use super::Refused;
use tisty_core::api::documents::arriving;
use tisty_core::api::documents::docs;

/// Markdown from anywhere is taken: it is turned into the Tisty language first, what it names
/// exactly is linked, and what that changed rides back on the answer so the person can hear it.
pub(super) fn spoken(
    paths: &Paths,
    tool: &str,
    args: &Value,
    field: &str,
    write: impl FnOnce(&Value) -> Result<Value, Refused>,
) -> Result<Value, Refused> {
    let mut sent = args.clone();
    let mut changed = Vec::new();
    let mut strays = Vec::new();
    unknown_icons(&sent, field, &mut strays);
    turned(&mut sent, field, &mut changed);
    let referenced = super::referencing::link_all(paths, tool, &mut sent, field);
    let before = super::both_ways::before(paths, tool, &sent, field);
    let answer = write(&sent)?;
    let backs = before.map_or_else(Vec::new, |one| {
        super::both_ways::after(paths, tool, &answer, one)
    });
    let answer = heard(answer, &changed);
    Ok(referenced.owing(backs).told(near_named(answer, &strays)))
}

// An icon name Tisty does not draw is written as the word alone; the answer names the nearest.
fn unknown_icons(value: &Value, field: &str, found: &mut Vec<String>) {
    if let Some(said) = value.get(field).and_then(Value::as_str) {
        for name in docs::unknown_icons(said) {
            if !found.contains(&name) {
                found.push(name);
            }
        }
    }
    for nested in NESTED {
        if let Some(Value::Array(all)) = value.get(nested) {
            all.iter().for_each(|one| unknown_icons(one, field, found));
        }
    }
}

fn near_named(mut reply: Value, strays: &[String]) -> Value {
    use tisty_core::model::icon;
    if strays.is_empty() {
        return reply;
    }
    let named: String = strays
        .iter()
        .map(
            |name| match icon::near(name, icon::NEAR_AT_MOST).as_slice() {
                [] => format!(" No icon is called `{name}`, so it stays a word."),
                near => format!(
                    " No icon is called `{name}`, so it stays a word; near it: {}.",
                    near.join(", ")
                ),
            },
        )
        .collect();
    let note = format!(
        "{named} `workspace_help` (`kind: \"markdown\"`, `topic: \"icons/<family or word>\"`) lists the names."
    );
    if let Some(text) = reply["content"][0]["text"].as_str() {
        reply["content"][0]["text"] = Value::String(format!("{text}{note}"));
    }
    reply["structuredContent"]["unknown_icons"] = serde_json::json!(strays);
    reply
}

/// What turning changed rides back on the answer, so the next write comes in the Tisty language.
pub(super) fn heard(mut reply: Value, changed: &[&str]) -> Value {
    if changed.is_empty() {
        return reply;
    }
    let note = format!(
        " It came in another Markdown and was written in the Tisty language: {}. Writing it that way to begin with keeps every word as you meant it; `workspace_help` (`kind: \"markdown\"`) gives each part of it by topic, and {} shows it drawn ({}es/ in Spanish).",
        changed.join(", "),
        super::looking::GUIDE,
        super::looking::GUIDE
    );
    if let Some(text) = reply["content"][0]["text"].as_str() {
        reply["content"][0]["text"] = Value::String(format!("{text}{note}"));
    }
    reply["structuredContent"]["turned"] = serde_json::json!(changed);
    reply["structuredContent"]["guide"] = serde_json::json!(super::looking::GUIDE);
    reply
}

/// One piece of Markdown in the Tisty language, noting what had to change.
pub(super) fn said_in_tisty(said: &str, changed: &mut Vec<&'static str>) -> String {
    let made = arriving::arrived(said);
    for what in made.changed {
        if what != "Windows line endings" && !changed.contains(&what) {
            changed.push(what);
        }
    }
    made.body
}

// A task proposed with its parts, or several at once, carries the same field one level down.
const NESTED: [&str; 2] = ["tasks", "parts"];

fn turned(value: &mut Value, field: &str, changed: &mut Vec<&'static str>) {
    if let Some(said) = value.get(field).and_then(Value::as_str) {
        value[field] = Value::String(said_in_tisty(said, changed));
    }
    for nested in NESTED {
        if let Some(Value::Array(all)) = value.get_mut(nested) {
            all.iter_mut().for_each(|one| turned(one, field, changed));
        }
    }
}
