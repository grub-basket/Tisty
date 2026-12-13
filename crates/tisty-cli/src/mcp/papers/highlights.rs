use serde_json::{Map, Value, json};
use tisty_core::docs::{Heading, Marked};

use super::super::jsonrpc::mirrored;
use super::super::{Refused, WHOLE_UP_TO};

const NOT_WITH: [&str; 4] = ["from", "to", "chars", "cursor"];

pub(super) fn asked(args: &Value) -> Result<bool, Refused> {
    if !args.get("marks").and_then(Value::as_bool).unwrap_or(false) {
        return Ok(false);
    }
    match NOT_WITH.into_iter().find(|key| args.get(*key).is_some()) {
        Some(key) => Err(Refused::Tool(format!(
            "`view: \"marks\"` reads the whole document, or one `section`, so it takes no `{key}`. \
             Nothing was read."
        ))),
        None => Ok(true),
    }
}

// Where an entry is told beside a passage, and how many times its words stand.
fn about(one: &Marked) -> String {
    let mut about = Vec::new();
    if let Some(entry) = &one.entry {
        about.push(format!("{}, {}", entry.at, entry.by));
    }
    if one.times > 1 {
        about.push(format!("×{}", one.times));
    }
    match about.is_empty() {
        true => String::new(),
        false => format!(" ({})", about.join(", ")),
    }
}

fn kept_mark(one: &Marked, passage: &str, clipped: bool) -> Value {
    let mut mark = json!({ "line": one.line, "said": passage });
    if clipped {
        mark["cut"] = json!(true);
    }
    if let Some(entry) = &one.entry {
        mark["at"] = json!(entry.at);
        mark["by"] = json!(entry.by);
    }
    if one.times > 1 {
        mark["times"] = json!(one.times);
    }
    mark
}

/// `task_page` reads a task's page as its short read: its signatures left out, its callouts that
/// matter in, each passage with its entry, and its labelled lines apart.
pub(super) fn answered(
    body: &str,
    args: &Value,
    named: &str,
    warned: &str,
    mut kept: Map<String, Value>,
    task_page: bool,
) -> Result<Value, Refused> {
    let outline = tisty_core::docs::outlined(body);
    let (from, to) = match super::super::sectioned::asked(body, args)? {
        Some(section) => {
            tisty_core::docs::section_lines(body, section.at).unwrap_or((1, usize::MAX))
        }
        None => (1, usize::MAX),
    };
    let inside = |one: &Marked| (from..=to).contains(&one.line);
    let (found, labels): (Vec<Marked>, Vec<Marked>) = match task_page {
        true => {
            let page = tisty_core::docs::page_marks(body);
            (
                page.marks.into_iter().filter(inside).collect(),
                page.labels.into_iter().filter(inside).collect(),
            )
        }
        false => (
            tisty_core::docs::highlighted(body)
                .into_iter()
                .map(|one| Marked {
                    line: one.line,
                    said: one.said,
                    entry: None,
                    times: 1,
                })
                .filter(inside)
                .collect(),
            Vec::new(),
        ),
    };
    let mut room = WHOLE_UP_TO;
    let mut groups: Vec<Value> = Vec::new();
    let mut said = String::new();
    let mut shown = 0;
    for one in &found {
        let (passage, clipped) = match one.said.char_indices().nth(WHOLE_UP_TO) {
            Some((at, _)) => (format!("{}…", &one.said[..at]), true),
            None => (one.said.clone(), false),
        };
        let cost = passage.chars().count();
        if cost > room && shown > 0 {
            break;
        }
        room = room.saturating_sub(cost);
        shown += 1;
        let under = section_of(&outline, one.line);
        let opens = groups
            .last()
            .is_none_or(|last| last["at"] != json!(under.map(|h| h.at)));
        if opens {
            let mut group = json!({ "marks": [] });
            if let Some(head) = under {
                group["at"] = json!(head.at);
                group["section"] = json!(head.title);
                said.push_str(&format!("\n\n{} (at {})", head.title, head.at));
            } else {
                group["at"] = Value::Null;
            }
            groups.push(group);
        }
        if let Some(Value::Array(marks)) = groups.last_mut().map(|last| &mut last["marks"]) {
            marks.push(kept_mark(one, &passage, clipped));
        }
        said.push_str(&format!("\n{}: {passage}{}", one.line, about(one)));
    }
    // Lines that only open with a label are told apart, by their shape alone, after what was marked.
    let mut labelled = Vec::new();
    let mut labels_said = String::new();
    for one in &labels {
        let cost = one.said.chars().count();
        if cost > room {
            break;
        }
        room -= cost;
        labelled.push(kept_mark(one, &one.said, false));
        labels_said.push_str(&format!("\n{}: {}{}", one.line, one.said, about(one)));
    }
    for group in &mut groups {
        if group["at"].is_null()
            && let Some(fields) = group.as_object_mut()
        {
            fields.remove("at");
        }
    }
    let left = found.len() - shown + labels.len() - labelled.len();
    kept.insert("marks".into(), json!(groups));
    let head = match (found.is_empty(), task_page) {
        (true, false) => format!("{warned}Nothing in {named} is highlighted or bold."),
        (true, true) => format!(
            "{warned}Nothing in {named} is highlighted, bold or in an important, warning or \
             caution callout, its entries' signatures aside."
        ),
        (false, false) => format!(
            "{warned}What {named} highlights or sets in bold, {shown} passage(s) by section, each \
             with its line:{said}"
        ),
        (false, true) => format!(
            "{warned}What {named} marks on purpose (highlight, bold, an important, warning or \
             caution callout; its entries' signatures aside), {shown} passage(s) by section, each \
             with its line and the entry it sits in:{said}"
        ),
    };
    let head = match labelled.is_empty() {
        true => head,
        false => {
            kept.insert("labels".into(), json!(labelled));
            format!(
                "{head}\n\nLines of its notes that open with a label no one marked, read by their \
                 shape alone (`label`), {}:{labels_said}",
                labelled.len()
            )
        }
    };
    let tail = match left {
        0 => String::new(),
        n => {
            kept.insert("marks_left".into(), json!(n));
            format!("\n\n{n} more past these: ask for them a `section` at a time.")
        }
    };
    Ok(mirrored(format!("{head}{tail}"), Value::Object(kept)))
}

fn section_of(outline: &[Heading], line: usize) -> Option<&Heading> {
    outline
        .iter()
        .rev()
        .find(|head| head.line <= line && line <= head.to.max(head.line))
}

#[cfg(test)]
#[path = "highlights_test.rs"]
mod tests;
