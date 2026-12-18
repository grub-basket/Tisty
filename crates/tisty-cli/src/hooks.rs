use std::process::ExitCode;

use serde_json::{Value, json};
use tisty_core::api::mcp::hook_table::{Entry, Kind};

const CLAUDE_PLUGIN: &str = "node \"${CLAUDE_PLUGIN_ROOT}/server/hook.mjs\"";
const GEMINI_EXTENSION: &str =
    "node \"${extensionPath}${/}plugins${/}tisty${/}server${/}hook.mjs\"";

pub fn run(args: &[String]) -> ExitCode {
    match args {
        [target] => match laid(target) {
            Some(hooks) => {
                println!("{hooks:#}");
                ExitCode::SUCCESS
            }
            None => refused(),
        },
        _ => refused(),
    }
}

fn refused() -> ExitCode {
    eprintln!("{}", crate::spoken().get("hooks-usage"));
    ExitCode::from(crate::EXIT_ERROR)
}

fn laid(target: &str) -> Option<Value> {
    match target {
        "claude-plugin" => Some(Kind::Claude.hooks(|entry| {
            json!({
                "type": "command",
                "command": said(CLAUDE_PLUGIN, Kind::Claude, entry),
                "timeout": entry.seconds()
            })
        })),
        "gemini-extension" => Some(Kind::Gemini.hooks(|entry| {
            json!({
                "name": format!("tisty-{}", entry.moment),
                "type": "command",
                "command": said(GEMINI_EXTENSION, Kind::Gemini, entry),
                "timeout": entry.seconds() * 1_000
            })
        })),
        "cursor-plugin" => Some(json!({})),
        _ => None,
    }
}

fn said(launcher: &str, kind: Kind, entry: Entry) -> String {
    format!("{launcher} {} {}", kind.client(), entry.moment)
}
