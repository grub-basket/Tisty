use serde_json::Value;
use tisty_core::api::sharing::secrets_out::{Cut, all_cut, links_cut};

const NESTED: [&str; 2] = ["tasks", "parts"];

pub(super) fn args_without_secrets(name: &str, mut args: Value) -> (Value, Vec<String>) {
    let mut dropped = Vec::new();
    match name {
        "task_create" => task_cut(&mut args, &mut dropped),
        "task_update" => field_cut(&mut args, "description", all_cut, &mut dropped),
        "task_note" => {
            field_cut(&mut args, "body", all_cut, &mut dropped);
            if let Some(record) = args.get_mut("record") {
                field_cut(record, "body", all_cut, &mut dropped);
            }
        }
        "doc_create" => field_cut(&mut args, "body", links_cut, &mut dropped),
        "doc_edit" => {
            let cut = match args
                .get("doc")
                .and_then(Value::as_str)
                .is_some_and(of_a_task)
            {
                true => all_cut,
                false => links_cut,
            };
            field_cut(&mut args, "content", cut, &mut dropped);
        }
        _ => {}
    }
    (args, dropped)
}

fn of_a_task(doc: &str) -> bool {
    doc.parse::<tisty_core::model::TaskId>().is_ok() || doc.starts_with("t_")
}

fn task_cut(task: &mut Value, dropped: &mut Vec<String>) {
    if let Some(source) = task.get("source").and_then(Value::as_str) {
        let (kept, secrets) = super::sourced::kept(source);
        task["source"] = Value::String(kept);
        noted(dropped, secrets);
    }
    field_cut(task, "description", all_cut, dropped);
    for key in NESTED {
        if let Some(many) = task.get_mut(key).and_then(Value::as_array_mut) {
            many.iter_mut().for_each(|one| task_cut(one, dropped));
        }
    }
}

fn field_cut(args: &mut Value, key: &str, cut: fn(&str) -> Cut, dropped: &mut Vec<String>) {
    let Some(said) = args.get(key).and_then(Value::as_str) else {
        return;
    };
    let Cut {
        text,
        dropped: these,
    } = cut(said);
    if !these.is_empty() {
        args[key] = Value::String(text);
        noted(dropped, these);
    }
}

fn noted(dropped: &mut Vec<String>, these: Vec<String>) {
    for one in these {
        if !dropped.contains(&one) {
            dropped.push(one);
        }
    }
}

pub(super) fn told_dropped(mut answer: Value, dropped: &[String]) -> Value {
    if dropped.is_empty() {
        return answer;
    }
    let note = format!(
        " A secret was taken out before writing, and no copy of it is kept: {}. If it is a live \
         credential, tell the person to revoke it.",
        dropped.join(", ")
    );
    if let Some(text) = answer["content"][0]["text"].as_str() {
        answer["content"][0]["text"] = Value::String(format!("{text}{note}"));
    }
    if answer["structuredContent"].is_object() {
        answer["structuredContent"]["secrets_dropped"] = serde_json::json!(dropped);
    }
    answer
}
