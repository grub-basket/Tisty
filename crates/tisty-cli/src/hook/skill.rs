use std::path::{Path, PathBuf};

use serde::Deserialize;
use tisty_core::api::mcp::hook_table::{SKILL, TYPED};
use tisty_core::api::mcp::skill_runs::{self, By, SkillRun};
use tisty_core::api::syncing::agents::{assistant_root, home_here, told_here};

const MCP_PROMPT: &str = "mcp_prompt";
const CODEX: &str = "codex";
const COPILOT: &str = "copilot";
// Codex names a skill typed by hand with `$name`, anywhere in the message.
const CODEX_SIGIL: u8 = b'$';
// Copilot CLI hands over `/name` already expanded, opening with these words.
const COPILOT_INVOKED: &str = "The user explicitly invoked the \"/";
const COPILOT_INVOKED_RAW: &[u8] = br#"The user explicitly invoked the \"/"#;
const TYPED_AT_MOST: usize = 4;
const NAME_AT_MOST: usize = 64;
const SKILLS: &str = "skills";
const SKILL_FILE: &str = "SKILL.md";
const FOLDERS_UP_AT_MOST: usize = 32;
const SHARED_HOME: &str = "DSH_AGENTS_HOME";
// The skill tool of each agent: Claude Code, Gemini CLI, then Copilot CLI, Qwen Code and OpenCode.
const SKILL_TOOLS: [&str; 3] = ["Skill", "activate_skill", "skill"];

#[derive(Debug, Default, Deserialize)]
struct Heard {
    #[serde(default, alias = "toolName")]
    tool_name: Option<String>,
    #[serde(default)]
    tool_input: Option<Named>,
    // Copilot CLI hands its arguments over as `toolArgs`, an object or JSON inside a string.
    #[serde(default, rename = "toolArgs")]
    tool_args: Option<Args>,
    #[serde(default)]
    command_name: Option<String>,
    #[serde(default)]
    expansion_type: Option<String>,
    #[serde(default)]
    prompt: Option<String>,
    #[serde(default)]
    cwd: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
struct Named {
    #[serde(default)]
    skill: Option<String>,
    #[serde(default)]
    name: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum Args {
    Named(Named),
    Said(String),
    Other(serde::de::IgnoredAny),
}

impl Args {
    fn named(self) -> Option<Named> {
        match self {
            Args::Named(named) => Some(named),
            Args::Said(said) => serde_json::from_str(&said).ok(),
            Args::Other(_) => None,
        }
    }
}

impl Named {
    fn said(self) -> Option<String> {
        self.skill.or(self.name)
    }
}

pub(crate) fn by(moment: &str) -> Option<By> {
    match moment {
        SKILL => Some(By::Agent),
        TYPED => Some(By::Person),
        _ => None,
    }
}

pub(crate) fn named(raw: &[u8], by: By) -> Option<String> {
    let heard: Heard = serde_json::from_slice(raw).ok()?;
    let said = match by {
        // The matcher already picks the skill tool; a call named otherwise is not a skill.
        By::Agent
            if heard
                .tool_name
                .as_deref()
                .is_some_and(|tool| !SKILL_TOOLS.contains(&tool)) =>
        {
            None
        }
        By::Agent => heard
            .tool_input
            .and_then(Named::said)
            .or_else(|| heard.tool_args.and_then(Args::named).and_then(Named::said)),
        By::Person if heard.expansion_type.as_deref() == Some(MCP_PROMPT) => None,
        By::Person => heard.command_name,
    }?;
    Some(said).filter(|one| !one.trim().is_empty())
}

/// Whether a message is worth reading at all: the hook runs on every message, so one with no
/// skill sigil leaves before anything else is read.
pub(crate) fn worth_reading(agent: &str, moment: &str, raw: &[u8]) -> bool {
    if moment != TYPED {
        return true;
    }
    match agent {
        CODEX => raw.contains(&CODEX_SIGIL),
        COPILOT => raw
            .windows(COPILOT_INVOKED_RAW.len())
            .any(|one| one == COPILOT_INVOKED_RAW),
        _ => true,
    }
}

/// The skills a message typed by hand names, read from the agent's own way of naming them.
/// The message itself is never kept: only a name that fits a skill.
pub(crate) fn typed(agent: &str, raw: &[u8]) -> Vec<String> {
    let said = |heard: &Heard| heard.prompt.clone().unwrap_or_default();
    match agent {
        CODEX | COPILOT => {
            let Ok(heard) = serde_json::from_slice::<Heard>(raw) else {
                return Vec::new();
            };
            let names = match agent {
                CODEX => dollar_named(&said(&heard)),
                _ => invoked(&said(&heard)).into_iter().collect(),
            };
            let cwd = heard.cwd.unwrap_or_default();
            names
                .into_iter()
                .filter(|name| installed(agent, &cwd, name))
                .collect()
        }
        _ => named(raw, By::Person).into_iter().collect(),
    }
}

fn dollar_named(prompt: &str) -> Vec<String> {
    let mut all: Vec<String> = Vec::new();
    let mut before: Option<char> = None;
    for (at, one) in prompt.char_indices() {
        let opens = one == '$'
            && before.is_none_or(|was| !(was.is_alphanumeric() || "$\\_-".contains(was)));
        before = Some(one);
        if !opens {
            continue;
        }
        let name: String = prompt[at + 1..]
            .chars()
            .take_while(|it| it.is_ascii_alphanumeric() || *it == '-' || *it == '_')
            .collect();
        // A plugin's skill, `$plugin:skill`, is not the skill its plugin happens to share a name with.
        let namespaced = prompt[at + 1 + name.len()..].starts_with(':');
        if !namespaced && fits(&name) && !all.contains(&name) {
            all.push(name);
            if all.len() == TYPED_AT_MOST {
                break;
            }
        }
    }
    all
}

fn invoked(prompt: &str) -> Option<String> {
    let rest = prompt.trim_start().strip_prefix(COPILOT_INVOKED)?;
    let (name, after) = rest.split_once('"')?;
    (after.starts_with(" skill") && fits(name)).then(|| name.to_string())
}

// A name joins a folder path, so it holds nothing that could climb out of it.
fn fits(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= NAME_AT_MOST
        && !name.starts_with(['-', '_'])
        && name
            .chars()
            .all(|one| one.is_ascii_alphanumeric() || one == '-' || one == '_')
}

fn installed(agent: &str, cwd: &str, name: &str) -> bool {
    if !fits(name) {
        return false;
    }
    skill_folders(agent, cwd)
        .iter()
        .any(|folder| folder.join(name).join(SKILL_FILE).is_file())
}

fn skill_folders(agent: &str, cwd: &str) -> Vec<PathBuf> {
    let (mine, project): (&[&str], &[&str]) = match agent {
        CODEX => (&[".agents"], &[".agents", ".codex"]),
        _ => (&[".agents", ".claude"], &[".github", ".claude", ".agents"]),
    };
    let told = told_here();
    let mut all = Vec::new();
    // Tisty lays the skills it shares with Codex where this variable says, when it says.
    if let Some(shared) = told.get(SHARED_HOME) {
        all.push(shared.join(SKILLS));
    }
    if let Some(home) = home_here().filter(|home| home.is_absolute()) {
        if let Some(root) = assistant_root(&home, &told, agent) {
            all.push(root.join(SKILLS));
            if agent == CODEX {
                all.push(root.join(SKILLS).join(".system"));
            }
        }
        all.extend(mine.iter().map(|one| home.join(one).join(SKILLS)));
    }
    all.extend(project_folders(Path::new(cwd), project));
    all
}

// The project's skills sit in the folder the agent runs in or above it, up to the repository's root.
fn project_folders(cwd: &Path, kinds: &[&str]) -> Vec<PathBuf> {
    if !cwd.is_absolute() {
        return Vec::new();
    }
    let mut all = Vec::new();
    for folder in cwd.ancestors().take(FOLDERS_UP_AT_MOST) {
        all.extend(kinds.iter().map(|one| folder.join(one).join(SKILLS)));
        if folder.join(".git").exists() {
            break;
        }
    }
    all
}

pub(crate) fn kept(cache: &Path, agent: &str, raw: &[u8], by: By, at: i128) {
    let skills = match by {
        By::Person => typed(agent, raw),
        By::Agent => named(raw, by).into_iter().collect(),
    };
    if skills.is_empty() {
        return;
    }
    let Ok(at) = jiff::Timestamp::from_nanosecond(at) else {
        return;
    };
    for skill in skills {
        if let Some(run) = SkillRun::of(at, agent, &skill, by) {
            skill_runs::kept(cache, &run);
        }
    }
}

#[cfg(test)]
#[path = "skill_test.rs"]
mod tests;
