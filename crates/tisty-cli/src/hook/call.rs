use serde::Deserialize;
use serde::de::IgnoredAny;
use serde_json::Value;
use tisty_core::api::mcp::local_git;
use tisty_core::api::tasks::record_link;

const CREATING: [&str; 6] = [
    "Write",
    "Create",
    "write_file",
    "create",
    "write_to_file",
    "write",
];
const SHELLS: [&str; 10] = [
    "Bash",
    "PowerShell",
    "Shell",
    "Execute",
    "exec",
    "run_command",
    "run_shell_command",
    "bash",
    "powershell",
    "shell",
];
const PATCH: &str = "apply_patch";
const ADDS_FILE: &str = "*** Add File: ";
const PATCHED: [&str; 4] = [
    ADDS_FILE,
    "*** Update File: ",
    "*** Delete File: ",
    "*** Move to: ",
];
const CARD: &str = "mcp__ccd_session__start_session";
const OWN_INITIATIVE: &str = "own_initiative";
const IMPORTS: &str = "import_doc";

#[derive(Debug, PartialEq, Eq)]
pub enum Leaving {
    File(String),
    Command(String),
    Card,
    Nothing,
}

/// The call an agent is about to make: what a file would hold is skipped, never kept.
#[derive(Debug, Default)]
pub struct Call {
    input: Input,
    command: Option<Value>,
    file_path: Option<Value>,
    cwd: String,
}

#[derive(Debug, Default, Deserialize)]
struct Sent {
    #[serde(default)]
    tool_input: Option<Args>,
    #[serde(default, rename = "toolArgs")]
    tool_args: Option<Args>,
    #[serde(default, rename = "toolCall")]
    tool_call: Option<ToolCall>,
    #[serde(default)]
    command: Option<Value>,
    #[serde(default)]
    file_path: Option<Value>,
    #[serde(default)]
    cwd: Option<Value>,
}

#[derive(Debug, Default, Deserialize)]
struct ToolCall {
    #[serde(default)]
    args: Option<Args>,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum Args {
    Input(Box<Input>),
    // Copilot hands its arguments over as JSON inside a string.
    Said(String),
    Other(IgnoredAny),
}

#[derive(Debug, Default, Deserialize)]
struct Input {
    #[serde(default)]
    file_path: Option<Value>,
    #[serde(default, rename = "filePath")]
    file_path_camel: Option<Value>,
    #[serde(default, alias = "Path")]
    path: Option<Value>,
    #[serde(default, alias = "TargetFile")]
    target_file: Option<Value>,
    #[serde(default)]
    notebook_path: Option<Value>,
    #[serde(default, alias = "CommandLine")]
    command: Option<Value>,
    #[serde(default, alias = "Cwd")]
    working_directory: Option<Value>,
    #[serde(default)]
    dir_path: Option<Value>,
    #[serde(default, alias = "workdir")]
    directory: Option<Value>,
    #[serde(default)]
    initiation: Option<Value>,
    #[serde(default)]
    input: Option<Value>,
    #[serde(default, alias = "patchText")]
    patch: Option<Value>,
    #[serde(default)]
    task: Option<Value>,
    #[serde(default)]
    action: Option<Value>,
    #[serde(default)]
    outcome: Option<Value>,
    #[serde(default)]
    record: Option<Value>,
    #[serde(default)]
    branch: Option<Value>,
    #[serde(default)]
    pr: Option<Value>,
    // Antigravity's `call_mcp_tool` holds the MCP tool's own arguments one level down.
    #[serde(default, rename = "Arguments")]
    arguments: Option<Args>,
}

const ANSWERED: [&str; 6] = [
    "tool_response",
    "tool_output",
    "toolResult",
    "tool_result",
    "response",
    "result",
];
const NESTED: [&str; 4] = ["text", "content", "structuredContent", "result"];
const NESTED_AT_MOST: u8 = 4;

pub fn created(raw: &[u8]) -> Option<String> {
    let all: Value = serde_json::from_slice(raw).ok()?;
    ANSWERED
        .iter()
        .find_map(|key| all.get(*key))
        .and_then(|said| id_in(said, 0))
}

pub fn refused(raw: &[u8]) -> bool {
    let Ok(all) = serde_json::from_slice::<Value>(raw) else {
        return false;
    };
    ANSWERED
        .iter()
        .find_map(|key| all.get(*key))
        .is_some_and(|said| said.get("isError").and_then(Value::as_bool) == Some(true))
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Answer {
    pub failed: bool,
    pub out: Option<String>,
}

const FAILED_KINDS: [&str; 3] = ["failure", "denied", "rejected"];
const EXIT_CODES: [&str; 3] = ["exit_code", "exitCode", "exit"];

// Only a client that hands stdout apart is read: an error can print another pull request's address.
pub fn answer(raw: &[u8]) -> Answer {
    let Ok(all) = serde_json::from_slice::<Value>(raw) else {
        return Answer::default();
    };
    let Some(said) = ANSWERED.iter().find_map(|key| all.get(*key)) else {
        return Answer::default();
    };
    let flag = |key: &str| said.get(key).and_then(Value::as_bool) == Some(true);
    let exited = EXIT_CODES
        .iter()
        .find_map(|key| said.get(*key).and_then(Value::as_i64))
        .is_some_and(|code| code != 0);
    let kind = said
        .get("resultType")
        .and_then(Value::as_str)
        .is_some_and(|kind| FAILED_KINDS.contains(&kind));
    let error = said.get("error").is_some_and(|error| match error {
        Value::Null | Value::Bool(false) => false,
        Value::String(text) => !text.trim().is_empty(),
        _ => true,
    });
    Answer {
        failed: flag("isError") || flag("interrupted") || exited || kind || error,
        out: said
            .get("stdout")
            .and_then(Value::as_str)
            .map(str::to_string),
    }
}

fn id_in(said: &Value, depth: u8) -> Option<String> {
    if depth > NESTED_AT_MOST {
        return None;
    }
    match said {
        Value::String(text) => serde_json::from_str::<Value>(text)
            .ok()
            .and_then(|inner| id_in(&inner, depth + 1)),
        Value::Array(all) => all.iter().find_map(|one| id_in(one, depth + 1)),
        Value::Object(map) => map
            .get("id")
            .and_then(Value::as_str)
            .map(str::to_string)
            .or_else(|| {
                NESTED
                    .iter()
                    .find_map(|key| map.get(*key).and_then(|it| id_in(it, depth + 1)))
            }),
        _ => None,
    }
}

impl Call {
    pub fn read(raw: &[u8]) -> Self {
        let sent: Sent = serde_json::from_slice(raw).unwrap_or_default();
        let called = sent.tool_call.and_then(|call| call.args);
        let input = match sent.tool_input.or(sent.tool_args).or(called) {
            Some(Args::Input(input)) => *input,
            Some(Args::Said(said)) => serde_json::from_str(&said).unwrap_or_default(),
            Some(Args::Other(_)) | None => Input::default(),
        };
        let cwd = resolve_cwd(
            text(&input.working_directory),
            text(&input.dir_path).or(text(&input.directory)),
            text(&sent.cwd),
        );
        Self {
            input: mcp_arguments(input),
            command: sent.command,
            file_path: sent.file_path,
            cwd,
        }
    }

    pub fn leaving(&self, tool: Option<&str>) -> Leaving {
        match tool {
            Some(tool) if CREATING.contains(&tool) => self.file(),
            Some(tool) if SHELLS.contains(&tool) => command(&self.input.command),
            Some(PATCH) => self.added(),
            Some(CARD) if text(&self.input.initiation) == Some(OWN_INITIATIVE) => Leaving::Card,
            Some(_) => Leaving::Nothing,
            // Cursor hands a terminal command over on its own, with no tool named.
            None => command(&self.command),
        }
    }

    pub fn edited(&self) -> Vec<&str> {
        let input = &self.input;
        let named = [
            &input.file_path,
            &input.file_path_camel,
            &input.path,
            &input.target_file,
            &input.notebook_path,
            &self.file_path,
        ]
        .into_iter()
        .filter_map(text);
        let patched = [&input.command, &input.input, &input.patch]
            .into_iter()
            .filter_map(text)
            .flat_map(str::lines)
            .filter_map(|line| PATCHED.iter().find_map(|one| line.strip_prefix(one)));
        named
            .chain(patched)
            .map(str::trim)
            .filter(|path| !path.is_empty())
            .collect()
    }

    pub fn task(&self) -> Option<&str> {
        text(&self.input.task)
    }

    pub fn outcome(&self) -> Option<&str> {
        text(&self.input.outcome)
    }

    /// Whether the call itself named where its work landed: a branch or a pull request.
    pub fn names_where_it_landed(&self) -> bool {
        [&self.input.branch, &self.input.pr]
            .into_iter()
            .filter_map(text)
            .any(|one| !one.trim().is_empty())
    }

    /// The repo a record names, by its link first as the server reads it; a client may send it as JSON text.
    pub fn record_repo(&self) -> Option<String> {
        let record = match self.input.record.as_ref()? {
            Value::String(said) => serde_json::from_str(said).ok()?,
            other => other.clone(),
        };
        let field = |key: &str| record.get(key).and_then(Value::as_str).map(str::trim);
        field("url")
            .and_then(record_link::repo_of)
            .or_else(|| field("repo").and_then(record_link::repo_named))
            .filter(|repo| local_git::is_repo(repo))
    }

    pub fn imported(&self) -> Option<&str> {
        (text(&self.input.action) == Some(IMPORTS))
            .then(|| text(&self.input.path))
            .flatten()
    }

    pub fn command(&self) -> Option<&str> {
        text(&self.input.command).or(text(&self.command))
    }

    pub fn cwd(&self) -> &str {
        &self.cwd
    }

    // Codex writes a new file through a patch, which names it on a line of its own.
    fn added(&self) -> Leaving {
        let input = &self.input;
        let named = [&input.command, &input.input, &input.patch]
            .into_iter()
            .filter_map(text)
            .flat_map(str::lines)
            .find_map(|line| line.strip_prefix(ADDS_FILE))
            .map(str::trim)
            .filter(|path| !path.is_empty());
        named.map_or(Leaving::Nothing, |it| Leaving::File(it.to_string()))
    }

    fn file(&self) -> Leaving {
        let input = &self.input;
        [
            &input.file_path,
            &input.file_path_camel,
            &input.path,
            &input.target_file,
        ]
        .into_iter()
        .find_map(text)
        .map_or(Leaving::Nothing, |it| Leaving::File(it.to_string()))
    }
}

// An MCP call's own arguments stand in for the call's, which only name the server and tool.
fn mcp_arguments(mut input: Input) -> Input {
    match input.arguments.take() {
        Some(Args::Input(inner)) => *inner,
        Some(Args::Said(said)) => serde_json::from_str(&said).unwrap_or(input),
        Some(Args::Other(_)) | None => input,
    }
}

fn resolve_cwd(
    working_directory: Option<&str>,
    dir_path: Option<&str>,
    base: Option<&str>,
) -> String {
    if let Some(dir) = working_directory {
        return dir.to_string();
    }
    let Some(dir) = dir_path.map(str::trim) else {
        return base.unwrap_or_default().to_string();
    };
    if dir.is_empty() || dir == "." {
        return base.unwrap_or_default().to_string();
    }
    if is_rooted(dir) {
        return dir.to_string();
    }
    let Some(base) = base.filter(|one| !one.is_empty()) else {
        return String::new();
    };
    let sep = if base.contains('\\') && !base.contains('/') {
        '\\'
    } else {
        '/'
    };
    format!("{}{sep}{dir}", base.trim_end_matches(['/', '\\']))
}

fn is_rooted(path: &str) -> bool {
    let bytes = path.as_bytes();
    path.starts_with(['/', '\\'])
        || path == "~"
        || path.starts_with("~/")
        || path.starts_with("~\\")
        || (bytes.len() >= 3
            && bytes[0].is_ascii_alphabetic()
            && bytes[1] == b':'
            && matches!(bytes[2], b'/' | b'\\'))
}

fn text(said: &Option<Value>) -> Option<&str> {
    said.as_ref()?.as_str()
}

fn command(said: &Option<Value>) -> Leaving {
    text(said).map_or(Leaving::Nothing, |it| Leaving::Command(it.to_string()))
}

#[cfg(test)]
#[path = "call_test.rs"]
mod tests;
