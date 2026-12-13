// A task read in layers answers as an index, one not kept in layers as a whole: these read either.
use serde_json::Value;

// The answer whole, or the `result` of one.
fn result(said: &Value) -> &Value {
    said.get("result").unwrap_or(said)
}

// What a tool answered in structure, whether handed the whole answer, its `result` or that structure.
pub fn content(said: &Value) -> &Value {
    let held = result(said);
    held.get("structuredContent").unwrap_or(held)
}

pub fn text(said: &Value) -> &str {
    result(said)["content"][0]["text"]
        .as_str()
        .unwrap_or_default()
}

pub fn layered(said: &Value) -> bool {
    text(said).contains("This index holds the state, steps and records")
        || content(said).get("finished").is_some()
}

pub fn stage(step: &Value) -> &str {
    if let Some(stage) = step["stage"].as_str() {
        return stage;
    }
    match () {
        () if step["done"] == true => "done",
        () if step["said_done"] == true => "said",
        () => "todo",
    }
}

pub fn ticked(step: &Value) -> bool {
    stage(step) == "done"
}

pub fn said_done(step: &Value) -> bool {
    stage(step) == "said"
}

pub fn steps(said: &Value) -> Vec<Value> {
    content(said)["steps"]
        .as_array()
        .cloned()
        .unwrap_or_default()
}

pub fn step<'a>(said: &'a Value, text: &str) -> &'a Value {
    content(said)["steps"]
        .as_array()
        .and_then(|all| all.iter().find(|one| one["text"] == text))
        .unwrap_or_else(|| panic!("no step {text:?}: {said}"))
}

pub fn done_texts(said: &Value) -> Vec<String> {
    steps(said)
        .iter()
        .filter(|one| ticked(one))
        .filter_map(|one| one["text"].as_str().map(str::to_string))
        .collect()
}

// A part that said it was done reads `waiting` in one form and the stage `said` in the other.
pub fn part_waits(part: &Value) -> bool {
    part["stage"] == "waiting" || part["stage"] == "said" || part["waiting"].is_string()
}

// The page's words: its body in the classic read, or what opening its file brings in the layered one.
pub fn page_body(said: &Value, open: impl FnOnce(&str) -> Value) -> String {
    let document = &content(said)["document"];
    if let Some(body) = document["body"].as_str() {
        return body.to_string();
    }
    let file = document["file"]
        .as_str()
        .unwrap_or_else(|| panic!("no page in {said}"));
    let opened = open(file);
    let kept = content(&opened);
    kept["body"]
        .as_str()
        .map(str::to_string)
        .unwrap_or_else(|| panic!("the page did not open whole: {opened}"))
}
