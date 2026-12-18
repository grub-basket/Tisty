use crate::event::{DeviceId, DraftHook, DraftMade};

use super::{Event, GLOBAL, Kind, Tools, Trigger};

pub const DRAFT_FILES_AT_MOST: usize = 32;
// A draft travels and stays in the log, so all its files together stay small.
pub const DRAFT_BYTES_AT_MOST: usize = 256 * 1024;
pub const DRAFTS_WAITING_AT_MOST: usize = 16;
pub const SKILL_FILE: &str = "SKILL.md";
pub const MEMORY: &str = "tisty-memory";
// Codex reads at most this much of its one rules file, so a memory there stays inside it.
pub const ONE_FILE_AT_MOST: usize = 32 * 1024;
pub const ONE_FILE_MEMORY: [&str; 2] = ["codex", "dsh"];
const MEMORY_OPENS: &str = "<!-- tisty-memory -->";
const MEMORY_CLOSES: &str = "<!-- /tisty-memory -->";
const NAME_AT_MOST: usize = 64;
const SKILL_DEPTH_AT_MOST: usize = 4;
const RESERVED: &str = "tisty";
// Copilot CLI reads a file of `instructions/` only with these bytes, the window's own for a rule for all.
pub const COPILOT_ENVELOPE: &str = "---\napplyTo: \"**\"\n---\n";

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Making {
    Rule,
    Skill,
    Hook,
    Memory,
}

impl Making {
    pub const ALL: [Self; 4] = [Self::Rule, Self::Skill, Self::Hook, Self::Memory];

    pub fn word(self) -> &'static str {
        match self {
            Self::Rule => "rule",
            Self::Skill => "skill",
            Self::Hook => "hook",
            Self::Memory => "memory",
        }
    }

    pub fn read(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|one| one.word() == word)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Whom {
    pub here: bool,
    pub assistant: Option<String>,
}

pub fn whoms(making: Making) -> Vec<Whom> {
    let here_with = |levels: &[&str]| {
        levels
            .iter()
            .map(|one| Whom {
                here: true,
                assistant: Some((*one).to_string()),
            })
            .collect::<Vec<_>>()
    };
    match making {
        Making::Rule => here_with(&["claude", "copilot"]),
        Making::Memory => here_with(&["claude", "copilot", "gemini"]),
        Making::Skill => [false, true]
            .into_iter()
            .flat_map(|here| {
                [GLOBAL, "claude", "codex"].map(|level| Whom {
                    here,
                    assistant: Some(level.to_string()),
                })
            })
            .collect(),
        Making::Hook => [false, true]
            .into_iter()
            .map(|here| Whom {
                here,
                assistant: None,
            })
            .collect(),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Undrafted {
    Kind,
    Name,
    Reserved,
    Whom,
    NoFiles,
    TooManyFiles,
    Path(String),
    Empty(String),
    TooLong(String),
    TooManyLines(String),
    TooBig,
    HookLines,
    Hidden(String),
    Secret(String, String),
    Trigger,
    NotWritable(String),
}

pub fn making_of(made: &DraftMade) -> Option<Making> {
    Making::read(&made.kind)
}

pub fn suggested(made: &DraftMade) -> Option<Whom> {
    let making = making_of(made)?;
    let here = match made.whom.as_str() {
        "here" => true,
        "global" => false,
        _ => return None,
    };
    let whom = Whom {
        here,
        assistant: made.assistant.clone(),
    };
    whoms(making).contains(&whom).then_some(whom)
}

pub fn drafted(
    made: &DraftMade,
    shipped: &std::collections::BTreeSet<String>,
) -> Result<(), Undrafted> {
    let making = making_of(made).ok_or(Undrafted::Kind)?;
    named(making, &made.name, shipped)?;
    suggested(made).ok_or(Undrafted::Whom)?;
    texts(making, made)?;
    match (making, &made.hook) {
        (Making::Hook, Some(hook)) => {
            trigger_of(hook)?;
        }
        (Making::Hook, None) | (_, Some(_)) => return Err(Undrafted::Trigger),
        _ => {}
    }
    for whom in whoms(making) {
        documents(made, &whom, &made.computer)?;
    }
    Ok(())
}

fn named(
    making: Making,
    name: &str,
    shipped: &std::collections::BTreeSet<String>,
) -> Result<(), Undrafted> {
    let fits = match making {
        Making::Memory => name.is_empty() || name == MEMORY,
        Making::Hook => super::hook_name(name),
        Making::Rule | Making::Skill => {
            !name.is_empty()
                && name.len() <= NAME_AT_MOST
                && !name.starts_with('-')
                && !name.ends_with('-')
                && name
                    .chars()
                    .all(|one| one.is_ascii_lowercase() || one.is_ascii_digit() || one == '-')
        }
    };
    if !fits {
        return Err(Undrafted::Name);
    }
    let reserved = matches!(making, Making::Rule | Making::Skill)
        && (name == RESERVED
            || name.starts_with(&format!("{RESERVED}-"))
            || (making == Making::Skill && shipped.contains(name)));
    match reserved {
        true => Err(Undrafted::Reserved),
        false => Ok(()),
    }
}

fn skill_paths(files: &[crate::event::DraftFile]) -> Result<(), Undrafted> {
    if files.len() > DRAFT_FILES_AT_MOST {
        return Err(Undrafted::TooManyFiles);
    }
    if files[0].path != SKILL_FILE {
        return Err(Undrafted::Path(files[0].path.clone()));
    }
    let mut seen = std::collections::BTreeSet::new();
    for one in files {
        let deep = one.path.split('/').count() > SKILL_DEPTH_AT_MOST;
        let again = !seen.insert(crate::text::folded(&one.path));
        if !tisty_markdown::front::agent_name(&one.path) || deep || again {
            return Err(Undrafted::Path(one.path.clone()));
        }
    }
    Ok(())
}

fn texts(making: Making, made: &DraftMade) -> Result<(), Undrafted> {
    let files = &made.files;
    match (making, files.len()) {
        (_, 0) => return Err(Undrafted::NoFiles),
        (Making::Skill, _) => skill_paths(files)?,
        (_, 1) => {}
        _ => return Err(Undrafted::TooManyFiles),
    }
    let bytes: usize = files.iter().map(|one| one.text.len()).sum();
    if bytes > DRAFT_BYTES_AT_MOST {
        return Err(Undrafted::TooBig);
    }
    files.iter().try_for_each(|one| text_fits(making, one))
}

fn text_fits(making: Making, one: &crate::event::DraftFile) -> Result<(), Undrafted> {
    let said = || one.path.clone();
    let lines = one.text.lines().count();
    if one.text.trim().is_empty() {
        return Err(Undrafted::Empty(said()));
    }
    if one.text.chars().count() > super::PROPOSAL_AT_MOST {
        return Err(Undrafted::TooLong(said()));
    }
    if lines > super::PROPOSAL_LINES_AT_MOST {
        return Err(Undrafted::TooManyLines(said()));
    }
    if making == Making::Hook && lines > super::HOOK_LINES_AT_MOST {
        return Err(Undrafted::HookLines);
    }
    let code = making == Making::Hook || (making == Making::Skill && !markdown(&one.path));
    let hidden = match code {
        true => one
            .text
            .lines()
            .any(|line| line.chars().any(super::proposal::hides)),
        false => one
            .text
            .chars()
            .any(|c| super::invisible(c) || (c.is_control() && !matches!(c, '\t' | '\n' | '\r'))),
    };
    if hidden {
        return Err(Undrafted::Hidden(said()));
    }
    match crate::agent::secret_in(one.text.as_bytes()) {
        Some(told) => Err(Undrafted::Secret(said(), told.said())),
        None => Ok(()),
    }
}

fn markdown(path: &str) -> bool {
    let leaf = path.rsplit('/').next().unwrap_or(path);
    leaf.rsplit_once('.').is_some_and(|(stem, ext)| {
        !stem.is_empty() && ["md", "markdown", "mdc"].contains(&ext.to_ascii_lowercase().as_str())
    })
}

pub fn trigger_of(hook: &DraftHook) -> Result<Trigger, Undrafted> {
    Ok(Trigger {
        event: Event::read(&hook.event).ok_or(Undrafted::Trigger)?,
        tools: Tools::read(&hook.tools).ok_or(Undrafted::Trigger)?,
        timeout: hook.timeout,
        agents: hook.agents.clone(),
    })
}

fn rule_path(making: Making, assistant: &str, name: &str) -> Option<String> {
    let stem = match making {
        Making::Memory => MEMORY,
        _ => name,
    };
    match assistant {
        "claude" => Some(format!("rules/{stem}.md")),
        "copilot" => Some(format!("instructions/{stem}.instructions.md")),
        "gemini" if making == Making::Memory => Some(format!("{stem}.md")),
        _ => None,
    }
}

// The `agent:` line comes from the closed list here, never from the assistant's words.
pub fn documents(
    made: &DraftMade,
    whom: &Whom,
    me: &DeviceId,
) -> Result<Vec<(String, String)>, Undrafted> {
    let making = making_of(made).ok_or(Undrafted::Kind)?;
    if !whoms(making).contains(whom) {
        return Err(Undrafted::Whom);
    }
    let computer = whom.here.then_some(me);
    let unwritable = |path: &str| Undrafted::NotWritable(path.to_string());
    let carded = |level: &str, kind: Kind, name: &str, text: &str| {
        let body =
            super::doc_of(level, kind, name, text.as_bytes()).map_err(|_| unwritable(name))?;
        super::meant_for(&body, computer).ok_or_else(|| unwritable(name))
    };
    let mut made_here = Vec::new();
    match making {
        Making::Rule | Making::Memory => {
            let assistant = whom.assistant.as_deref().ok_or(Undrafted::Whom)?;
            let path = rule_path(making, assistant, &made.name).ok_or(Undrafted::Whom)?;
            let file = made.files.first().ok_or(Undrafted::NoFiles)?;
            let fronted = tisty_markdown::front::span(&file.text).is_some();
            let text = match assistant == "copilot" && !fronted {
                true => format!("{COPILOT_ENVELOPE}{}", file.text),
                false => file.text.clone(),
            };
            made_here.push((path.clone(), carded(assistant, Kind::Rule, &path, &text)?));
        }
        Making::Skill => {
            let level = whom.assistant.as_deref().ok_or(Undrafted::Whom)?;
            for file in &made.files {
                let name = format!("{}/{}", made.name, file.path);
                made_here.push((name.clone(), carded(level, Kind::Skill, &name, &file.text)?));
            }
        }
        Making::Hook => {
            let trigger = trigger_of(made.hook.as_ref().ok_or(Undrafted::Trigger)?)?;
            let file = made.files.first().ok_or(Undrafted::NoFiles)?;
            let body = super::hook_doc(&made.name, computer, &trigger, &file.text)
                .map_err(|_| Undrafted::Trigger)?;
            made_here.push((made.name.clone(), body));
        }
    }
    for (name, body) in &made_here {
        super::rendered(body).map_err(|_| unwritable(name))?;
    }
    Ok(made_here)
}

// A skill is its folder and a hook its name wherever it runs, so either is taken by any one alike.
pub fn taken_by(
    made: &DraftMade,
    whom: &Whom,
    me: &DeviceId,
    cards: &[(String, super::Card)],
) -> Option<String> {
    let making = making_of(made)?;
    let wanted = documents(made, whom, me).ok()?;
    let wanted: Vec<super::Card> = wanted
        .iter()
        .filter_map(|(_, body)| super::Card::of(body))
        .collect();
    let folded = |card: &super::Card| crate::text::folded(&card.address());
    let skill = |card: &super::Card| crate::text::folded(super::skill_of(&card.name));
    cards
        .iter()
        .find(|(_, one)| {
            wanted.iter().any(|card| match making {
                Making::Hook => one.kind == Kind::Hook && one.name == card.name,
                Making::Skill => {
                    one.kind == Kind::Skill
                        && one.computer == card.computer
                        && skill(one) == skill(card)
                }
                Making::Rule | Making::Memory => {
                    one.computer == card.computer && folded(one) == folded(card)
                }
            })
        })
        .map(|(file, _)| file.clone())
}

pub fn tisty_memory(card: &super::Card) -> bool {
    let leaf = card.name.rsplit('/').next().unwrap_or(&card.name);
    card.kind == Kind::Rule
        && (leaf == format!("{MEMORY}.md") || leaf == format!("{MEMORY}.instructions.md"))
}

pub fn memory_section(text: &str) -> String {
    format!(
        "{MEMORY_OPENS}\n{}\n{MEMORY_CLOSES}",
        text.trim_end_matches('\n')
    )
}

pub fn holds_memory(body: &str) -> bool {
    body.lines().any(|line| line.trim() == MEMORY_OPENS)
}

pub fn draft_print(made: &DraftMade) -> String {
    crate::docs::print_of_text(&serde_json::to_string(made).unwrap_or_default())
}

#[cfg(test)]
#[path = "draft_test.rs"]
mod tests;
