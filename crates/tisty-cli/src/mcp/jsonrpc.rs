use serde_json::{Value, json};
use tisty_core::witness::{self, Fact};

use super::{VERSIONS, instructions};
use tisty_core::api::documents::address;
use tisty_core::api::mcp::agent;
use tisty_core::api::tasks::task_docs;

static SPEAKING_THROUGH: std::sync::OnceLock<String> = std::sync::OnceLock::new();

pub(super) fn introduced(params: &Value) {
    let said = params
        .get("clientInfo")
        .or_else(|| {
            params
                .get("_meta")
                .and_then(|meta| meta.get("io.modelcontextprotocol/clientInfo"))
        })
        .and_then(|info| info.get("name"))
        .and_then(Value::as_str)
        .and_then(agent::client_said);
    let protocol = params
        .get("protocolVersion")
        .and_then(Value::as_str)
        .unwrap_or("?");
    let mut facts = vec![("protocol", Fact::Id(short(protocol)))];
    if let Some(said) = &said {
        facts.push(("as", Fact::Why(said.clone())));
    }
    witness::note(
        witness::channel::AGENT,
        "a client introduced itself",
        &facts,
    );
    if let Some(said) = said {
        let _ = SPEAKING_THROUGH.set(said);
    }
}

pub(super) fn speaking_as(client: &str) {
    if let Some(said) = agent::client_said(client) {
        let _ = SPEAKING_THROUGH.set(said);
    }
}

/// The name kept from the greeting, or nothing: an unnamed hand is still let in.
pub(super) fn speaking_through() -> Option<String> {
    SPEAKING_THROUGH.get().cloned()
}

/// What the client chose to send is cut, so it cannot fill the log.
pub(super) fn short(said: &str) -> String {
    said.chars().take(64).collect()
}

#[derive(Default)]
pub(super) struct Tally {
    pub(super) calls: usize,
    pub(super) refused: usize,
}

impl Tally {
    pub(super) fn closed(&self) {
        witness::note(
            witness::channel::DOOR,
            "the assistant's door closed",
            &[
                ("calls", Fact::Count(self.calls)),
                ("refused", Fact::Count(self.refused)),
            ],
        );
    }
}

pub(super) fn discovered() -> Value {
    json!({
        "resultType": "complete",
        "supportedVersions": VERSIONS,
        "capabilities": offered(),
        "instructions": instructions(jiff::ZonedDateTime::now().date()),
        "ttlMs": until_the_day_turns(),
        "cacheScope": "public",
        "_meta": { "io.modelcontextprotocol/serverInfo": who() },
    })
}

/// The instructions name today, so a copy kept past midnight would teach the wrong date.
pub(super) fn until_the_day_turns() -> i64 {
    let now = jiff::ZonedDateTime::now();
    now.tomorrow()
        .and_then(|then| then.start_of_day())
        .map(|turn| turn.timestamp().as_millisecond() - now.timestamp().as_millisecond())
        .unwrap_or(0)
        .max(0)
}

pub(super) fn legacy_greeting(params: &Value) -> Value {
    let asked = params
        .get("protocolVersion")
        .and_then(Value::as_str)
        .unwrap_or(VERSIONS[0]);
    let speaking = if VERSIONS.contains(&asked) {
        asked
    } else {
        VERSIONS[0]
    };
    json!({
        "protocolVersion": speaking,
        "capabilities": offered(),
        "serverInfo": who(),
        "instructions": instructions(jiff::ZonedDateTime::now().date()),
    })
}

fn offered() -> Value {
    json!({ "tools": { "listChanged": true }, "prompts": {}, "resources": {} })
}

pub(super) fn who() -> Value {
    json!({ "name": "tisty", "version": env!("CARGO_PKG_VERSION") })
}

pub(super) fn reply(id: Value, result: Value) -> String {
    json!({ "jsonrpc": "2.0", "id": id, "result": result }).to_string()
}

pub(super) fn fault(id: Value, code: i32, message: &str) -> String {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } }).to_string()
}

// A guide is all text: with nothing structured beside it, every client hands the model the text.
pub(super) fn said_alone(text: String) -> Value {
    json!({
        "resultType": "complete",
        "content": [{ "type": "text", "text": text }],
    })
}

pub(super) fn wrong(why: &str) -> Value {
    json!({
        "resultType": "complete",
        "content": [{ "type": "text", "text": why }],
        "isError": true,
    })
}

/// Some clients hand the model the structured answer alone, so a short text travels inside it too.
pub(super) fn told(text: String, structured: Value) -> Value {
    let structured = match structured {
        Value::Object(mut fields) if text.chars().count() <= SAID_WITHIN => {
            fields.entry("said").or_insert_with(|| json!(text));
            Value::Object(fields)
        }
        other => other,
    };
    mirrored(text, structured)
}

/// A text that only lays out the structured answer travels once, never copied into it.
pub(super) fn mirrored(text: String, structured: Value) -> Value {
    json!({
        "resultType": "complete",
        "content": [{ "type": "text", "text": text }],
        "structuredContent": structured,
    })
}

const SAID_WITHIN: usize = 600;

const PRINT_SHOWN: usize = 12;

/// Some clients hand the model the text alone, so what it needs to act on is said after it too.
pub(super) fn with_tail(mut answer: Value, tool: &str) -> Value {
    let Some(shown) = answer.get("structuredContent") else {
        return answer;
    };
    let text = answer
        .pointer("/content/0/text")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let tail = tail_of(shown, text, tool);
    let at = before_the_asks(shown, text);
    if let Some(Value::String(text)) = answer.pointer_mut("/content/0/text") {
        text.insert_str(at, &tail);
    }
    answer
}

/// Tells an agent that called a tool by a name it no longer has which one to use, before any ask.
pub(super) fn with_renamed(mut answer: Value, was: &str, now: &str) -> Value {
    let line = format!("\n\n`{was}` is now `{now}`: call it by the new name.");
    let at = {
        let text = answer
            .pointer("/content/0/text")
            .and_then(Value::as_str)
            .unwrap_or_default();
        match answer.get("structuredContent") {
            Some(shown) => before_the_asks(shown, text),
            None => text.len(),
        }
    };
    if let Some(Value::String(text)) = answer.pointer_mut("/content/0/text") {
        text.insert_str(at, &line);
    }
    answer
}

fn before_the_asks(shown: &Value, text: &str) -> usize {
    SAID_LAST
        .iter()
        .filter_map(|key| shown[*key]["said"].as_str())
        .filter_map(|said| text.rfind(&format!("\n\n{said}")))
        .min()
        .unwrap_or(text.len())
}

// What `with_said` puts after the text is a question or news for the agent, and stays last.
const SAID_LAST: [&str; 3] = ["ask", "references", "updated"];

// The person is shown a title or a link, never an id, so the link comes before the ids.
fn link_of(shown: &Value, tool: &str) -> Option<String> {
    if let Some(link) = shown["link_for_the_person"].as_str() {
        return Some(link.to_string());
    }
    let title = shown["title"].as_str()?;
    if let Some(file) = shown["doc"].as_str() {
        if let Some(task) = task_docs::task_of_file(file) {
            return Some(address::linked(title, &address::of_task(&task.to_string())));
        }
        return Some(address::linked(title, &address::of_file(file)));
    }
    let task = match shown["task"].as_str() {
        Some(task) => task,
        None if tool.starts_with("task_") || tool == "workspace_read" => shown["id"].as_str()?,
        None => return None,
    };
    task.parse::<tisty_core::TaskId>().ok()?;
    Some(address::linked(title, &address::of_task(task)))
}

fn tail_of(shown: &Value, text: &str, tool: &str) -> String {
    let link = link_of(shown, tool).filter(|one| !text.contains(one.as_str()));
    let mut ids = Vec::new();
    if let Some(print) = shown["print"].as_str().filter(|one| a_document_s(one)) {
        let short = &print[..PRINT_SHOWN];
        if !text.contains(short) {
            ids.push(format!("print: {short}"));
        }
    }
    if let Some(note) = shown["note"].as_str().filter(|one| !text.contains(*one)) {
        ids.push(format!("note: {note}"));
    }
    let mut tail = match &link {
        Some(link) => format!("\n\nTo show the person: {link}"),
        None => String::new(),
    };
    if !ids.is_empty() {
        let apart = if link.is_some() { "\n" } else { "\n\n" };
        tail.push_str(&format!("{apart}({})", ids.join(" · ")));
    }
    if let Some(columns) = shown["columns"].as_array() {
        let listed = columns
            .iter()
            .filter_map(|one| {
                let title = one["title"].as_str()?;
                Some(match one["type"].as_str().unwrap_or_default() {
                    "" => title.to_string(),
                    kind => format!("{title} {{{kind}}}"),
                })
            })
            .collect::<Vec<_>>()
            .join(", ");
        if !listed.is_empty() && !text.contains(&listed) {
            tail.push_str(&format!("\n\nIts columns: {listed}."));
        }
    }
    if let (Some(from), Some(to), Some(body)) = (
        shown["around"]["from"].as_u64(),
        shown["around"]["to"].as_u64(),
        shown["around"]["body"].as_str(),
    ) {
        tail.push_str(&format!("\n\nLines {from}-{to} as they read now:\n{body}"));
    }
    tail
}

fn a_document_s(print: &str) -> bool {
    print.len() == 64 && print.bytes().all(|one| one.is_ascii_hexdigit())
}

/// Some clients hand the model the text alone and others the structured answer alone, so a question goes in both.
pub(super) fn with_ask(answer: &mut Value, ask: Value) -> bool {
    with_said(answer, "ask", ask)
}

pub(super) fn with_said(answer: &mut Value, key: &str, said: Value) -> bool {
    let Some(sentence) = said["said"].as_str().map(str::to_string) else {
        return false;
    };
    let Some(shown) = answer
        .get_mut("structuredContent")
        .and_then(Value::as_object_mut)
    else {
        return false;
    };
    shown.insert(key.into(), said);
    if let Some(text) = answer.pointer_mut("/content/0/text")
        && let Some(was) = text.as_str()
    {
        *text = Value::String(format!("{was}\n\n{sentence}"));
    }
    true
}
