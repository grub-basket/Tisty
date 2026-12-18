use serde_json::Value;
use tisty_core::model::TaskId;
use tisty_core::{Paths, State};

use tisty_core::api::documents::docs;
pub(super) use tisty_core::api::documents::out_of_sight::{
    OUT_OF_SIGHT, in_sight, masked, unmasked,
};
use tisty_core::api::tasks::task_docs;

const TASK: &str = tisty_markdown::refs::TASK;

fn mentions(value: &Value) -> bool {
    match value {
        Value::String(text) => text.contains(TASK),
        Value::Array(many) => many.iter().any(mentions),
        Value::Object(all) => all.values().any(mentions),
        _ => false,
    }
}

fn masked_all(state: &State, value: &mut Value) {
    match value {
        Value::String(text) => {
            if let Some(out) = masked(state, text) {
                *text = out;
            }
        }
        Value::Array(many) => many.iter_mut().for_each(|one| masked_all(state, one)),
        Value::Object(all) => {
            let aims_out_of_sight = all
                .get("target")
                .and_then(Value::as_str)
                .and_then(|to| to.strip_prefix(TASK))
                .is_some_and(|id| !in_sight(state, id));
            if aims_out_of_sight && all.contains_key("label") {
                all.insert("label".into(), Value::String(OUT_OF_SIGHT.into()));
            }
            all.values_mut().for_each(|one| masked_all(state, one));
        }
        _ => {}
    }
}

pub(super) fn text_masked(paths: &Paths, text: String) -> String {
    if !text.contains(TASK) {
        return text;
    }
    let Ok(state) = tisty_core::cache::project(&paths.store(), paths.cache()) else {
        return text;
    };
    masked(&state, &text).unwrap_or(text)
}

pub(super) fn answer_masked(paths: &Paths, mut said: Value) -> Value {
    if !mentions(&said) {
        return said;
    }
    let Ok(state) = tisty_core::cache::project(&paths.store(), paths.cache()) else {
        return said;
    };
    masked_all(&state, &mut said);
    said
}

// Tisty's own guides name example tasks that were never there, and must reach the agent as written.
pub(super) fn reads_the_persons_words(name: &str) -> bool {
    name != "workspace_help"
}

fn rewritten_keys(name: &str) -> &'static [&'static str] {
    match name {
        "doc_edit" => &["content", "old"],
        "task_update" => &["description"],
        "task_note" => &["body"],
        "task_edit_steps" => &["text"],
        _ => &[],
    }
}

pub(super) fn args_unmasked(paths: &Paths, name: &str, mut args: Value) -> Value {
    let keys = rewritten_keys(name);
    let sends_a_mask = keys
        .iter()
        .filter_map(|key| args.get(*key).and_then(Value::as_str))
        .any(|text| text.contains(OUT_OF_SIGHT));
    if !sends_a_mask {
        return args;
    }
    let Ok(state) = tisty_core::cache::project(&paths.store(), paths.cache()) else {
        return args;
    };
    let Some(was) = rewritten(paths, &state, name, &args) else {
        return args;
    };
    for key in keys {
        let Some(sent) = args.get(*key).and_then(Value::as_str) else {
            continue;
        };
        if let Some(back) = unmasked(&state, sent, &was) {
            args[*key] = Value::String(back);
        }
    }
    args
}

fn rewritten(paths: &Paths, state: &State, name: &str, args: &Value) -> Option<String> {
    let said = |key: &str| args.get(key).and_then(Value::as_str);
    if name == "doc_edit" {
        let which = said("doc")?;
        let file = match which.parse::<TaskId>() {
            Ok(task) => {
                let owner = task_docs::owner(state, task);
                task_docs::of(state, owner)?.file.clone()
            }
            Err(_) => which.to_string(),
        };
        return docs::read(&paths.docs(), &file).ok();
    }
    let task = state.tasks.get(&said("task")?.parse::<TaskId>().ok()?)?;
    let one_of = |all: Vec<(String, &str)>, key: &str| match said(key)
        .and_then(|asked| all.iter().find(|(id, _)| id == asked))
    {
        Some((_, text)) => text.to_string(),
        None => all
            .iter()
            .map(|(_, text)| *text)
            .collect::<Vec<_>>()
            .join("\n"),
    };
    Some(match name {
        "task_update" => task.description.clone().unwrap_or_default(),
        "task_note" => one_of(
            task.log
                .iter()
                .map(|one| (one.id.to_string(), one.body.as_str()))
                .collect(),
            "note",
        ),
        _ => one_of(
            task.steps
                .iter()
                .map(|one| (one.id.to_string(), one.text.as_str()))
                .collect(),
            "step",
        ),
    })
}
