use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::Refusal;
use crate::manifest::{Permission, hidden_or_reordering};

// The page that answers a plugin's commands and bar items: it runs behind the window, never shown.
pub const MAIN_ENTRY: &str = "index.html";

const MOST_COMMANDS: usize = 30;
const MOST_VIEWS: usize = 5;
const MOST_BARS: usize = 20;
const MOST_BLOCKS: usize = 10;
const LONGEST_KEY: usize = 40;
const LONGEST_TITLE: usize = 60;
const LONGEST_ENTRY: usize = 200;

pub const ICONS: &[&str] = &[
    "puzzle", "grid", "list", "chart", "calendar", "star", "bolt", "book", "layout", "code",
    "table", "kanban", "flag", "tag", "clock", "map", "bell",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Bar {
    Doc,
    Tasks,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Command {
    pub id: String,
    pub title: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct View {
    pub id: String,
    pub title: String,
    pub icon: String,
    pub entry: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BarItem {
    pub id: String,
    pub title: String,
    #[serde(rename = "where")]
    pub at: Bar,
    pub command: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Block {
    pub language: String,
    pub title: String,
    pub entry: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Contributes {
    #[serde(default)]
    pub commands: Vec<Command>,
    #[serde(default)]
    pub views: Vec<View>,
    #[serde(default)]
    pub bars: Vec<BarItem>,
    #[serde(default)]
    pub blocks: Vec<Block>,
}

impl Contributes {
    pub fn is_empty(&self) -> bool {
        self.commands.is_empty()
            && self.views.is_empty()
            && self.bars.is_empty()
            && self.blocks.is_empty()
    }

    pub fn entries(&self) -> BTreeSet<&str> {
        let main = (!self.commands.is_empty()).then_some(MAIN_ENTRY);
        main.into_iter()
            .chain(self.views.iter().map(|one| one.entry.as_str()))
            .chain(self.blocks.iter().map(|one| one.entry.as_str()))
            .collect()
    }
}

#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SaidContributes {
    #[serde(default)]
    commands: Vec<SaidCommand>,
    #[serde(default)]
    views: Vec<SaidView>,
    #[serde(default)]
    bars: Vec<SaidBar>,
    #[serde(default)]
    blocks: Vec<SaidBlock>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SaidCommand {
    id: String,
    title: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SaidView {
    id: String,
    title: String,
    icon: String,
    entry: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SaidBar {
    id: String,
    title: String,
    #[serde(rename = "where")]
    at: Bar,
    command: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SaidBlock {
    language: String,
    title: String,
    entry: String,
}

pub(crate) fn read(
    said: SaidContributes,
    plugin: &str,
    permissions: &[Permission],
) -> Result<Contributes, Refusal> {
    let asked = |permission: &'static str, kind: &'static str, present: bool| {
        if present && !permissions.iter().any(|one| one.rule.id == permission) {
            return Err(Refusal::ContributionUnasked { kind, permission });
        }
        Ok(())
    };
    asked("ui.commands", "commands", !said.commands.is_empty())?;
    asked("ui.views", "views", !said.views.is_empty())?;
    asked("ui.bars", "bars", !said.bars.is_empty())?;
    asked("ui.blocks", "blocks", !said.blocks.is_empty())?;

    let commands = keyed(said.commands, "commands", MOST_COMMANDS, |one| {
        let title = title(one.title, "commands", &one.id)?;
        Ok((one.id.clone(), Command { id: one.id, title }))
    })?;
    let views = keyed(said.views, "views", MOST_VIEWS, |one| {
        if !ICONS.contains(&one.icon.as_str()) {
            return Err(bad("views", &one.id, "its icon is not one Tisty draws"));
        }
        let title = title(one.title, "views", &one.id)?;
        let entry = entry(one.entry, "views", &one.id)?;
        Ok((
            one.id.clone(),
            View {
                id: one.id,
                title,
                icon: one.icon,
                entry,
            },
        ))
    })?;
    let bars = keyed(said.bars, "bars", MOST_BARS, |one| {
        if !commands.iter().any(|command| command.id == one.command) {
            return Err(bad(
                "bars",
                &one.id,
                "it runs a command the plugin does not declare",
            ));
        }
        let title = title(one.title, "bars", &one.id)?;
        Ok((
            one.id.clone(),
            BarItem {
                id: one.id,
                title,
                at: one.at,
                command: one.command,
            },
        ))
    })?;
    let blocks = keyed(said.blocks, "blocks", MOST_BLOCKS, |one| {
        if !language_well_formed(&one.language, plugin) {
            return Err(bad(
                "blocks",
                &one.language,
                "its language is not the plugin's id, or its id, a colon and a name",
            ));
        }
        let title = title(one.title, "blocks", &one.language)?;
        let entry = entry(one.entry, "blocks", &one.language)?;
        Ok((
            one.language.clone(),
            Block {
                language: one.language,
                title,
                entry,
            },
        ))
    })?;
    Ok(Contributes {
        commands,
        views,
        bars,
        blocks,
    })
}

fn keyed<S, T>(
    said: Vec<S>,
    kind: &'static str,
    most: usize,
    one: impl Fn(S) -> Result<(String, T), Refusal>,
) -> Result<Vec<T>, Refusal> {
    if said.len() > most {
        return Err(Refusal::TooManyContributions { kind, most });
    }
    let mut seen = BTreeSet::new();
    let mut read = Vec::with_capacity(said.len());
    for each in said {
        let (key, value) = one(each)?;
        if kind != "blocks" && !key_well_formed(&key) {
            return Err(bad(
                kind,
                &key,
                "its id is not 1 to 40 lowercase letters, digits and single dashes",
            ));
        }
        if !seen.insert(key.clone()) {
            return Err(bad(kind, &key, "it is declared twice"));
        }
        read.push(value);
    }
    Ok(read)
}

fn bad(kind: &'static str, key: &str, why: &'static str) -> Refusal {
    Refusal::BadContribution {
        kind,
        key: key.to_owned(),
        why,
    }
}

fn title(said: String, kind: &'static str, key: &str) -> Result<String, Refusal> {
    let fine = !said.trim().is_empty()
        && said.trim() == said
        && said.chars().count() <= LONGEST_TITLE
        && !said
            .chars()
            .any(|c| c.is_control() || hidden_or_reordering(c));
    if fine {
        Ok(said)
    } else {
        Err(bad(
            kind,
            key,
            "its title is empty, too long or carries control characters",
        ))
    }
}

fn entry(said: String, kind: &'static str, key: &str) -> Result<String, Refusal> {
    let fine = said.len() <= LONGEST_ENTRY
        && said.ends_with(".html")
        && said.split('/').all(|segment| {
            !segment.is_empty()
                && !segment.starts_with('.')
                && segment
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
        });
    if fine {
        Ok(said)
    } else {
        Err(bad(
            kind,
            key,
            "its entry is not an .html page of the package",
        ))
    }
}

fn key_well_formed(key: &str) -> bool {
    (1..=LONGEST_KEY).contains(&key.len())
        && key.starts_with(|c: char| c.is_ascii_lowercase())
        && !key.ends_with('-')
        && !key.contains("--")
        && key
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

// Named after the plugin, a block never takes over a language Tisty or another plugin draws.
fn language_well_formed(language: &str, plugin: &str) -> bool {
    match language.split_once(':') {
        None => language == plugin,
        Some((owner, name)) => owner == plugin && key_well_formed(name),
    }
}

#[cfg(test)]
#[path = "contributes_test.rs"]
mod tests;
