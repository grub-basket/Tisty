use std::path::PathBuf;

use serde_json::{Value, json};
use tisty_core::api::mcp::hook_table::{BEFORE, Entry};

use super::hooks::{Kind, windows};
use super::places::Place;

pub(super) trait Wired {
    fn file(self, place: &Place) -> Option<PathBuf>;
    fn entries(self, place: &Place) -> Vec<(&'static str, Value)>;
    fn run_with(
        self,
        place: &Place,
        args: &[&str],
        seconds: u64,
        never_fails: bool,
        named: &str,
    ) -> Value;
    fn spoken(self, place: &Place, args: &[&str]) -> String;
    fn quoted(self, place: &Place) -> String;
}

impl Wired for Kind {
    fn file(self, place: &Place) -> Option<PathBuf> {
        place.resolve(match self {
            Kind::Devin if windows(place) => "appdata:devin/config.json",
            Kind::Devin => "config:devin/config.json",
            Kind::Claude => "~/.claude/settings.json",
            Kind::Cursor => "~/.cursor/hooks.json",
            Kind::Gemini => "~/.gemini/settings.json",
            Kind::Copilot => "~/.copilot/hooks/tisty.json",
            Kind::Codex => "~/.codex/hooks.json",
            // Antigravity CLI reads hooks here, never from its own settings.json.
            Kind::Antigravity => "~/.gemini/config/hooks.json",
            Kind::Qwen => "~/.qwen/settings.json",
            Kind::Factory => "~/.factory/hooks.json",
        })
    }

    fn entries(self, place: &Place) -> Vec<(&'static str, Value)> {
        self.laid(|entry| run(self, place, entry, entry.seconds()))
    }

    fn run_with(
        self,
        place: &Place,
        args: &[&str],
        seconds: u64,
        never_fails: bool,
        named: &str,
    ) -> Value {
        match self {
            Kind::Claude => json!({
                "type": "command", "command": place.command, "args": args, "timeout": seconds
            }),
            Kind::Cursor => json!({ "command": self.spoken(place, args), "timeout": seconds }),
            Kind::Gemini | Kind::Qwen => json!({
                "name": named, "type": "command",
                "command": self.spoken(place, args), "timeout": seconds * 1_000
            }),
            Kind::Codex | Kind::Antigravity | Kind::Factory | Kind::Devin => json!({
                "type": "command", "command": self.spoken(place, args), "timeout": seconds
            }),
            // Copilot refuses the call when this hook fails, so it goes through a shell that never does.
            Kind::Copilot if never_fails => {
                let said = self.spoken(place, args);
                let (shell, never_fails) = match windows(place) {
                    true => ("powershell", format!("{said}; exit 0")),
                    false => ("bash", format!("{said} || true")),
                };
                let mut run = json!({ "type": "command", "timeoutSec": seconds });
                run[shell] = json!(never_fails);
                run
            }
            Kind::Copilot => json!({
                "type": "command", "exec": place.command, "args": args, "timeoutSec": seconds
            }),
        }
    }

    fn spoken(self, place: &Place, args: &[&str]) -> String {
        format!("{} {}", self.quoted(place), args.join(" "))
    }

    // On Windows Codex, Antigravity, Qwen Code and Factory Droid run hooks through cmd.exe, others through PowerShell; macOS and WSL2 use a POSIX shell.
    fn quoted(self, place: &Place) -> String {
        match (windows(place), self) {
            (true, Kind::Codex | Kind::Antigravity | Kind::Qwen | Kind::Factory | Kind::Devin) => {
                format!("\"{}\"", place.command)
            }
            (true, _) => format!("& '{}'", place.command.replace('\'', "''")),
            (false, _) => format!("'{}'", place.command.replace('\'', "'\\''")),
        }
    }
}

pub(super) fn run(kind: Kind, place: &Place, entry: Entry, seconds: u64) -> Value {
    let args = ["hook", kind.client(), entry.moment];
    let named = format!("tisty-{}", entry.moment);
    kind.run_with(place, &args, seconds, entry.moment == BEFORE, &named)
}

#[cfg(test)]
#[path = "hook_clients_test.rs"]
mod tests;
