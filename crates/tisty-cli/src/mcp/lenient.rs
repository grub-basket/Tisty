use serde_json::{Value, json};
use tisty_core::{Paths, State, TaskId};

use super::read_as::note;
use tisty_core::api::tasks::task_docs;

const DONE: [&str; 3] = ["completed", "complete", "finished"];
const NOT_DOING: [&str; 5] = ["cancelled", "canceled", "wont_do", "won't_do", "won't do"];

// Keys the shape check would refuse, read first when only one meaning fits.
pub(super) fn keyed(name: &str, mut args: Value) -> Value {
    let Some(map) = args.as_object_mut() else {
        return args;
    };
    match name {
        "workspace_search" if !map.contains_key("after") => {
            if let Some(offset) = map.remove("offset") {
                map.insert("after".into(), offset);
                note("`offset` as `after`".into());
            }
        }
        "workspace_read" if !map.contains_key("task") && !map.contains_key("doc") => {
            let meant = match map.get("id").and_then(Value::as_str).map(str::trim) {
                Some(said) if said.parse::<TaskId>().is_ok() => "task",
                Some(said) if doc_id_shaped(said) => "doc",
                _ => return args,
            };
            if let Some(id) = map.remove("id") {
                map.insert(meant.into(), id);
                note(format!("`id` as `{meant}`"));
            }
        }
        _ => {}
    }
    args
}

pub(super) fn as_meant(paths: &Paths, name: &str, mut args: Value) -> Value {
    aliased(name, &mut args);
    trailed(name, &mut args);
    recorded(name, &mut args);
    projected(name, &mut args);
    fielded(name, &mut args);
    let keys = task_keys(name);
    let pages = doc_keys(name);
    let tasks_unread = keys.iter().any(|key| unread_task(&args, key));
    let docs_unread = pages.iter().any(|key| unread_doc(&args, key));
    if (tasks_unread || docs_unread)
        && let Ok((state, _)) = super::opened(paths)
    {
        for key in keys {
            titled(&state, name, key, &mut args);
        }
        for key in pages {
            doc_titled(paths, &state, name, key, &mut args);
        }
    }
    args
}

fn aliased(name: &str, args: &mut Value) {
    let (key, read): (&str, fn(&str) -> Option<&'static str>) = match name {
        "task_resolve" => ("outcome", |said| {
            let said = said.trim().to_ascii_lowercase();
            if DONE.contains(&said.as_str()) {
                Some("done")
            } else if NOT_DOING.contains(&said.as_str()) {
                Some("not_doing")
            } else {
                None
            }
        }),
        "doc_edit_table" => ("action", |said| {
            (said.trim() == "set_cell").then_some("set")
        }),
        // Without `scope` the search is already `either`: «all» can mean nothing else.
        "workspace_search" => ("scope", |said| (said.trim() == "all").then_some("either")),
        "workspace_read" => ("view", |said| (said.trim() == "outline").then_some("card")),
        _ => return,
    };
    let Some(said) = args.get(key).and_then(Value::as_str).map(str::to_string) else {
        return;
    };
    if let Some(meant) = read(&said) {
        args[key] = json!(meant);
        note(format!("`{key}: \"{said}\"` as \"{meant}\""));
    }
}

// `only` filters nothing but a task's trail; beside a `doc` its own refusal says so.
fn trailed(name: &str, args: &mut Value) {
    let bare = args.get("view").is_none() && args.get("doc").is_none();
    if name != "workspace_read" || !bare || args.get("only").is_none() {
        return;
    }
    args["view"] = json!("trail");
    note("`only` with `view: \"trail\"`".into());
}

fn recorded(name: &str, args: &mut Value) {
    if name != "task_note" {
        return;
    }
    let Some(record) = args.get_mut("record").and_then(Value::as_object_mut) else {
        return;
    };
    if !record.contains_key("title")
        && let Some(body) = record.remove("body")
    {
        record.insert("title".into(), body);
        note("`record.body` as its `title` (the note's `body` says why)".into());
    }
    let new = !record.contains_key("url") && !record.contains_key("ref");
    if !record.contains_key("stage") && record.contains_key("kind") && new {
        record.insert("stage".into(), json!("open"));
        note("a new `record` without `stage` as \"open\"".into());
    }
}

fn projected(name: &str, args: &mut Value) {
    let project = args.get("mode").and_then(Value::as_str) == Some("project");
    if name != "workspace_search" || !project || args.get("part_of").is_some() {
        return;
    }
    if let Some(query) = args.as_object_mut().and_then(|all| all.remove("query")) {
        args["part_of"] = query;
        note("`query` as the parent task, `part_of`".into());
    }
}

// The index calls the notes `journal`, the page `document` and splits the records in two; the foot
// carries the notes' weights. The words a reader reaches for first.
fn fielded(name: &str, args: &mut Value) {
    if name != "workspace_read" {
        return;
    }
    let Some(asked) = args.get_mut("fields").and_then(Value::as_array_mut) else {
        return;
    };
    let mut read = Vec::with_capacity(asked.len());
    for one in asked.drain(..) {
        let meant: &[&str] = match one.as_str().map(str::trim) {
            Some("notes") => &["journal"],
            Some("page") => &["document"],
            Some("records") => &["prs", "issues"],
            Some("weights") => &["said"],
            _ => {
                read.push(one);
                continue;
            }
        };
        let said = meant
            .iter()
            .map(|key| format!("\"{key}\""))
            .collect::<Vec<_>>();
        note(format!("`fields: {one}` as {}", said.join(", ")));
        read.extend(meant.iter().map(|key| json!(key)));
    }
    *asked = read;
}

fn task_keys(name: &str) -> &'static [&'static str] {
    match name {
        "task_update" => &["task", "part_of"],
        "task_create" => &["part_of"],
        "task_edit_steps" => &["task", "to"],
        "task_note" | "task_resolve" | "workspace_read" | "file_transfer" => &["task"],
        "workspace_search" => &["part_of"],
        _ => &[],
    }
}

fn unread_task(args: &Value, key: &str) -> bool {
    args.get(key)
        .and_then(Value::as_str)
        .is_some_and(|said| !said.trim().is_empty() && said.trim().parse::<TaskId>().is_err())
}

fn titled(state: &State, name: &str, key: &str, args: &mut Value) {
    let Some(said) = args.get(key).and_then(Value::as_str).map(str::to_string) else {
        return;
    };
    if !unread_task(args, key) || super::mistaken::named_document(state, said.trim()).is_some() {
        return;
    }
    if let Some(id) = only_one_called(state, &said, reads_only(name)) {
        args[key] = json!(id.to_string());
        note(format!("`{key}: {said:?}` as the one task titled so"));
    }
}

// A write on a title that an archived task shares could land on the wrong one, so it waits for the id.
pub(super) fn only_one_called(state: &State, said: &str, reading: bool) -> Option<TaskId> {
    match super::mistaken::tasks_titled(state, said).as_slice() {
        [one] if reading || one.is_open() => Some(one.id),
        _ => None,
    }
}

// Only the keys a tool reads as a document: `after` is a step on `task_edit_steps` and a count on `workspace_search`.
fn doc_keys(name: &str) -> &'static [&'static str] {
    match name {
        "workspace_read" | "doc_edit" | "doc_edit_table" => &["doc"],
        "workspace_search" => &["doc"],
        "doc_create" => &["page_of", "translation_of"],
        "doc_organize" => &["docs", "parent", "page_of", "after", "before", "order"],
        "doc_annotate" => &["docs", "instead"],
        "file_transfer" => &["doc", "page_of"],
        _ => &[],
    }
}

fn unread_doc(args: &Value, key: &str) -> bool {
    match args.get(key) {
        Some(Value::String(said)) => could_be_a_title(said),
        Some(Value::Array(many)) => many.iter().filter_map(Value::as_str).any(could_be_a_title),
        _ => false,
    }
}

// A doc id or a task id already says what it means, and the state is not opened for it.
fn could_be_a_title(said: &str) -> bool {
    let said = said.trim();
    !said.is_empty() && !doc_id_shaped(said) && said.parse::<TaskId>().is_err()
}

// Ids read like q7ntmzbm-0001: eight letters or digits, a dash, four digits.
fn doc_id_shaped(said: &str) -> bool {
    said.split_once('-').is_some_and(|(head, tail)| {
        head.len() == 8
            && head
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
            && tail.len() == 4
            && tail.bytes().all(|b| b.is_ascii_digit())
    })
}

fn doc_titled(paths: &Paths, state: &State, name: &str, key: &str, args: &mut Value) {
    let reading = reads_only(name);
    match args.get_mut(key) {
        Some(Value::Array(many)) => many
            .iter_mut()
            .for_each(|one| one_doc_titled(paths, state, reading, key, one)),
        Some(one) => one_doc_titled(paths, state, reading, key, one),
        None => {}
    }
}

fn one_doc_titled(paths: &Paths, state: &State, reading: bool, key: &str, said: &mut Value) {
    let Some(text) = said.as_str().map(str::to_string) else {
        return;
    };
    let text = text.trim();
    if !could_be_a_title(text) || super::mistaken::named_document(state, text).is_some() {
        return;
    }
    // A reserved name, not a title: with no sheet yet it stays as said, for the first append to make one.
    if super::ideas::reserved(text) {
        if let Some((kept, _)) = super::ideas::sheet(paths, state) {
            *said = json!(kept.file);
            note(format!("`{key}: {text:?}` as the person's Ideas sheet"));
        }
        return;
    }
    if let Some(kept) = super::mistaken::the_one_doc_titled(state, text, reading)
        && !task_docs::behind(state).contains_key(text)
    {
        *said = json!(kept.file);
        note(format!("`{key}: {text:?}` as the one document titled so"));
    }
}

fn reads_only(name: &str) -> bool {
    matches!(name, "workspace_read" | "workspace_search")
}
