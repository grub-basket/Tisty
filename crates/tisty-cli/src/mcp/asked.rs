use serde_json::Value;
use tisty_core::model::{DateSpec, Priority};

use super::{Refused, tool_list};

const AT_MOST: &[(&str, usize)] = &[
    ("title", 500),
    ("description", 64_000),
    ("body", 64_000),
    ("content", 64_000),
    ("old", 64_000),
    ("new", 64_000),
    ("source", 512),
    ("label", 200),
    ("step", EACH_AT_MOST),
];

const MANY_AT_MOST: &[(&str, usize)] = &[
    ("tags", 32),
    ("steps", 200),
    ("remind", 32),
    ("add_reminders", 32),
    ("at", 32),
];

const EACH_AT_MOST: usize = 2_000;

pub(super) type Takes = serde_json::Map<String, Value>;

pub(super) fn what_it_takes(name: &str) -> Option<Takes> {
    tool_list::tools_for_vetting()
        .as_array()
        .and_then(|all| all.iter().find(|one| one["name"] == name))
        .and_then(|one| one["inputSchema"]["properties"].as_object())
        .cloned()
}

/// Some clients send `null` for every field they leave out; only a field that says it takes `null` keeps it.
pub(super) fn without_nulls(taken: Option<&Takes>, args: Value) -> Value {
    let Some(taken) = taken else {
        return args;
    };
    quieted(taken, args)
}

fn quieted(taken: &Takes, args: Value) -> Value {
    let Value::Object(said) = args else {
        return args;
    };
    let kept = said
        .into_iter()
        .filter(|(key, sent)| !sent.is_null() || taken.get(key).is_some_and(takes_null))
        .map(|(key, sent)| match (holds_tasks(taken, &key), sent) {
            (true, Value::Array(all)) => {
                let all = all.into_iter().map(|one| quieted(taken, one)).collect();
                (key, Value::Array(all))
            }
            (_, sent) => (key, sent),
        })
        .collect();
    Value::Object(kept)
}

fn holds_tasks(taken: &Takes, key: &str) -> bool {
    matches!(key, "tasks" | "parts") && taken.contains_key(key)
}

fn takes_null(shape: &Value) -> bool {
    let named = |one: &Value| match one {
        Value::String(said) => said == "null",
        Value::Array(all) => all.iter().any(|one| one == "null"),
        _ => false,
    };
    shape.get("type").is_some_and(named)
        || shape
            .get("anyOf")
            .and_then(Value::as_array)
            .is_some_and(|all| all.iter().any(|one| one.get("type").is_some_and(named)))
}

// The keys agents reach for that mean something else here, and where that meaning lives.
fn stray_hint(name: &str, stray: &str) -> &'static str {
    match (name, stray) {
        ("workspace_resume", "task") => {
            " It reads the whole workspace; one task is `workspace_read` with `task`."
        }
        ("workspace_read", "id") => " Send the id as `task` or as `doc`.",
        _ => "",
    }
}

pub(super) fn only_what_it_takes(
    name: &str,
    taken: Option<&Takes>,
    args: &Value,
) -> Result<(), Refused> {
    let (Some(said), Some(taken)) = (args.as_object(), taken) else {
        return Ok(());
    };
    if let Some(stray) = said.keys().find(|key| !taken.contains_key(*key)) {
        let mut known: Vec<&str> = taken.keys().map(String::as_str).collect();
        known.sort_unstable();
        return Err(Refused::Tool(format!(
            "`{stray}` is not something `{name}` takes. It takes: {}.{}",
            known.join(", "),
            stray_hint(name, stray)
        )));
    }
    for (key, sent) in said {
        if sent.is_null() {
            continue;
        }
        let kinds = kinds_of(&taken[key]);
        if kinds.is_empty() || kinds.iter().any(|one| holds(one, sent)) {
            continue;
        }
        // Only the table knows its columns, and the refusal that names them is the one that teaches.
        if name == "doc_edit_table"
            && key == "values"
            && sent.is_array()
            && said.get("action").and_then(Value::as_str) == Some("add_row")
        {
            continue;
        }
        let says = taken[key]
            .get("description")
            .and_then(Value::as_str)
            .map(|one| match one.trim_end().ends_with('.') {
                true => format!(" It takes: {one}"),
                false => format!(" It takes: {one}."),
            })
            .unwrap_or_default();
        return Err(Refused::Tool(format!(
            "`{key}` takes {}, and what came was {}. Nothing was read from it, because reading \
             it another way would be a guess.{says}",
            kinds
                .iter()
                .map(|one| shaped_as(one))
                .collect::<Vec<_>>()
                .join(" or "),
            came_as(sent)
        )));
    }
    Ok(())
}

pub(super) fn kinds_of(shape: &Value) -> Vec<String> {
    let named = |one: &Value| match one {
        Value::String(said) => vec![said.clone()],
        Value::Array(all) => all
            .iter()
            .filter_map(Value::as_str)
            .map(str::to_string)
            .collect(),
        _ => Vec::new(),
    };
    let mut out = shape.get("type").map(named).unwrap_or_default();
    for all in ["anyOf", "oneOf"]
        .into_iter()
        .filter_map(|key| shape.get(key).and_then(Value::as_array))
    {
        for one in all {
            out.extend(one.get("type").map(named).unwrap_or_default());
        }
    }
    out.retain(|one| one != "null");
    out.sort_unstable();
    out.dedup();
    out
}

pub(super) fn holds(wants: &str, sent: &Value) -> bool {
    match wants {
        "string" => sent.is_string(),
        "integer" => {
            sent.is_i64() || sent.is_u64() || sent.as_f64().is_some_and(|one| one.fract() == 0.0)
        }
        "number" => sent.is_number(),
        "boolean" => sent.is_boolean(),
        "array" => sent.is_array(),
        "object" => sent.is_object(),
        _ => true,
    }
}

pub(super) fn shaped_as(wants: &str) -> &'static str {
    match wants {
        "integer" => "a whole number",
        "number" => "a number",
        "boolean" => "true or false",
        "array" => "a list",
        "object" => "a set of fields",
        _ => "text",
    }
}

pub(super) fn came_as(sent: &Value) -> &'static str {
    match sent {
        Value::String(_) => "text",
        Value::Number(_) => "a number",
        Value::Bool(_) => "true or false",
        Value::Array(_) => "a list",
        Value::Object(_) => "a set of fields",
        Value::Null => "nothing",
    }
}

pub(super) fn body_at_most() -> usize {
    AT_MOST
        .iter()
        .find(|(key, _)| *key == "body")
        .map(|(_, most)| *most)
        .unwrap_or(64_000)
}

/// An append-only log rereads a ten-megabyte title forever, and control characters in one
/// would rewrite the terminal it prints on.
pub(super) fn short_and_plain(args: &Value) -> Result<(), Refused> {
    let Some(said) = args.as_object() else {
        return Ok(());
    };
    for (key, most) in AT_MOST {
        let Some(one) = said.get(*key).and_then(Value::as_str) else {
            continue;
        };
        if one.chars().count() > *most {
            return Err(Refused::Tool(format!(
                "`{key}` is longer than the {most} characters Tisty keeps. Shorten it."
            )));
        }
        // A passage copied out of a document written on Windows carries its carriage returns.
        let patch_content =
            *key == "content" && said.get("mode").and_then(Value::as_str) == Some("patch");
        let carriage = matches!(*key, "old" | "new") || patch_content;
        if one
            .chars()
            .any(|c| c.is_control() && c != '\n' && c != '\t' && !(carriage && c == '\r'))
        {
            return Err(Refused::Tool(format!(
                "`{key}` carries control characters. Send plain text."
            )));
        }
    }
    for (key, most) in MANY_AT_MOST {
        let Some(all) = said.get(*key).and_then(Value::as_array) else {
            continue;
        };
        if all.len() > *most {
            return Err(Refused::Tool(format!("`{key}` takes at most {most}.")));
        }
        // Counting them is not enough: one ten-megabyte step is read back forever, and an escape
        // sequence inside one rewrites the terminal that prints it.
        for one in all.iter().filter_map(Value::as_str) {
            if one.chars().count() > EACH_AT_MOST {
                return Err(Refused::Tool(format!(
                    "each of `{key}` is at most {EACH_AT_MOST} characters. Shorten them."
                )));
            }
            if one
                .chars()
                .any(|c| c.is_control() && c != '\n' && c != '\t')
            {
                return Err(Refused::Tool(format!(
                    "`{key}` carries control characters. Send plain text."
                )));
            }
        }
    }
    Ok(())
}

/// Like `listed`, but a list that is not one of strings is refused rather than thinned.
pub(super) fn strings(args: &Value, key: &str) -> Result<Vec<String>, Refused> {
    let Some(given) = args.get(key).filter(|one| !one.is_null()) else {
        return Ok(Vec::new());
    };
    let Some(all) = given.as_array() else {
        return Err(Refused::Tool(format!(
            "`{key}` has to be a list of strings, one per entry."
        )));
    };
    if all.iter().any(|one| !one.is_string()) {
        return Err(Refused::Tool(format!(
            "`{key}` has to be a list of strings, one per entry; one entry is not text."
        )));
    }
    Ok(listed(args, key))
}

pub(super) fn how_many(args: &Value, by_default: u64, at_most: u64) -> usize {
    args.get("limit")
        .and_then(Value::as_u64)
        .unwrap_or(by_default)
        .clamp(1, at_most) as usize
}

pub(super) fn text(args: &Value, key: &str) -> Option<String> {
    args.get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|said| !said.is_empty())
        .map(ToString::to_string)
}

/// A body keeps the indent of its first line, which opens a code block or a nested item.
pub(super) fn body(args: &Value, key: &str) -> Option<String> {
    let said = args.get(key).and_then(Value::as_str)?;
    let said = past_blank_lines(said).trim_end();
    (!said.is_empty()).then(|| said.to_string())
}

pub(super) fn past_blank_lines(said: &str) -> &str {
    let mut from = 0;
    for line in said.split_inclusive('\n') {
        if !line.trim().is_empty() {
            break;
        }
        from += line.len();
    }
    &said[from..]
}

pub(super) fn in_order(on: Option<&DateSpec>, owed: Option<&DateSpec>) -> Result<(), Refused> {
    let (Some(on), Some(owed)) = (on, owed) else {
        return Ok(());
    };
    let today = jiff::ZonedDateTime::now().date();
    if owed.date() < on.date() && owed.date() >= today {
        return Err(Refused::Tool(format!(
            "a deadline of {} falls before {}, the day it would be worked on, and neither day \
             has gone by. Send both in one call with the days the right way round, or leave one \
             out and only the other moves. A deadline already past is a different thing and is \
             taken as it is.",
            owed.date(),
            on.date()
        )));
    }
    Ok(())
}

pub(super) fn day(args: &Value, key: &str) -> Result<Option<DateSpec>, Refused> {
    let Some(said) = text(args, key) else {
        return Ok(None);
    };
    let zone = jiff::tz::TimeZone::system();
    let named = zone.iana_name().unwrap_or("UTC").to_string();
    said.parse::<jiff::civil::Date>()
        .map(|on| Some(DateSpec::all_day(on, named)))
        .map_err(|_| {
            Refused::Tool(format!(
                "`{key}` has to be a plain date like 2026-08-31, not {said:?}. Work out the day \
                 yourself before calling."
            ))
        })
}

pub(super) fn moments(args: &Value, key: &str) -> Result<Vec<DateSpec>, Refused> {
    if args.get(key).is_some_and(|one| {
        one.as_array()
            .is_none_or(|all| !all.iter().all(Value::is_string))
    }) {
        return Err(Refused::Tool(format!(
            "`{key}` takes a list of moments, each a day and an hour like \
             [\"2026-08-31T09:00\"]."
        )));
    }
    let zone = jiff::tz::TimeZone::system();
    let named = zone.iana_name().unwrap_or("UTC").to_string();
    let mut out: Vec<DateSpec> = Vec::new();
    for said in strings(args, key)? {
        let at = ring_at(&said, &zone, key).ok_or_else(|| {
            Refused::Tool(format!(
                "`{key}` takes a day and an hour like 2026-08-31T09:00, not {said:?}. Work \
                     out the moment yourself before calling."
            ))
        })?;
        if at < jiff::ZonedDateTime::now().datetime() {
            return Err(Refused::Tool(format!(
                "`{key}` cannot ring in the past: {said:?} has already gone."
            )));
        }
        let one = DateSpec::floating(at, named.clone());
        if !out.iter().any(|kept| kept.at == one.at) {
            out.push(one);
        }
    }
    Ok(out)
}

// One moment, however it is spelled: a space for the `T`, seconds, `Z` or an offset, or a bare day.
fn ring_at(said: &str, zone: &jiff::tz::TimeZone, key: &str) -> Option<jiff::civil::DateTime> {
    let said = said.trim();
    if let Ok(at) = said.parse::<jiff::Timestamp>() {
        super::read_as::note(format!("`{key}` {said:?} at this computer's time"));
        return Some(zone.to_datetime(at));
    }
    let spelled = said.replacen(' ', "T", 1);
    if spelled.contains('T') {
        return spelled.parse::<jiff::civil::DateTime>().ok();
    }
    let day = said.parse::<jiff::civil::Date>().ok()?;
    super::read_as::note(format!("`{key}` {said:?}, a day alone, at 09:00"));
    Some(day.at(9, 0, 0, 0))
}

pub(super) fn ranked(args: &Value) -> Result<Option<Priority>, Refused> {
    let Some(said) = text(args, "priority") else {
        return Ok(None);
    };
    said.parse::<Priority>().map(Some).map_err(|_| {
        Refused::Tool(format!(
            "`priority` is do, decide, delegate or minor — not {said:?}. Leave it out if nobody \
             said which."
        ))
    })
}

pub(super) fn listed(args: &Value, key: &str) -> Vec<String> {
    args.get(key)
        .and_then(Value::as_array)
        .map(|all| {
            all.iter()
                .filter_map(Value::as_str)
                .map(str::trim)
                .filter(|said| !said.is_empty())
                .map(ToString::to_string)
                .collect()
        })
        .unwrap_or_default()
}
