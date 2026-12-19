use std::collections::BTreeSet;

use semver::Version;
use serde::{Deserialize, Serialize};

use crate::Refusal;
use crate::api;
use crate::contributes::{self, Contributes, SaidContributes};
use crate::permission::{Class, EVENTS, Narrowing, Rule, rule_of};
use crate::targets;
use crate::theme::{self, SaidTheme, Theme};

const LONGEST_ID: usize = 40;
const LONGEST_NAME: usize = 60;
const LONGEST_DESCRIPTION: usize = 300;
const LONGEST_PLACE: usize = 200;
const LONGEST_HOST: usize = 253;
pub const DIARY: &str = "diary";
const LINKED: &str = "linked.";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Manifest {
    pub id: String,
    pub name: String,
    pub version: Version,
    pub api: Version,
    pub description: Option<String>,
    pub permissions: Vec<Permission>,
    pub linked: Vec<String>,
    pub theme: Option<Theme>,
    pub contributes: Contributes,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Permission {
    pub rule: &'static Rule,
    pub required: bool,
    pub reach: Reach,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Reach {
    Everything,
    List(String),
    Folder(String),
    Diary,
    Hosts(Vec<String>),
    Event(String),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Said {
    id: String,
    name: String,
    version: String,
    api: String,
    #[serde(default)]
    description: Option<String>,
    #[serde(default)]
    permissions: Vec<SaidPermission>,
    #[serde(default)]
    linked: Option<Vec<String>>,
    #[serde(default)]
    theme: Option<SaidTheme>,
    #[serde(default)]
    contributes: Option<SaidContributes>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SaidPermission {
    id: String,
    required: bool,
    #[serde(default)]
    class: Option<String>,
    #[serde(default)]
    list: Option<String>,
    #[serde(default)]
    folder: Option<String>,
    #[serde(default)]
    hosts: Option<Vec<String>>,
    #[serde(default)]
    on: Option<String>,
}

pub fn read(bytes: &[u8]) -> Result<Manifest, Refusal> {
    let said: Said =
        serde_json::from_slice(bytes).map_err(|e| Refusal::Unreadable(e.to_string()))?;
    if !id_well_formed(&said.id) {
        return Err(Refusal::BadId(said.id));
    }
    if !text_well_formed(&said.name, LONGEST_NAME) {
        return Err(Refusal::BadName(said.name));
    }
    if let Some(description) = &said.description
        && !text_well_formed(description, LONGEST_DESCRIPTION)
    {
        return Err(Refusal::BadDescription);
    }
    let version =
        Version::parse(&said.version).map_err(|_| Refusal::BadVersion(said.version.clone()))?;
    let api = api::served(&said.api)?;
    let mut seen = BTreeSet::new();
    let mut permissions = Vec::with_capacity(said.permissions.len());
    for one in said.permissions {
        let permission = permission(one)?;
        let reach = match &permission.reach {
            Reach::Hosts(_) => Reach::Everything,
            other => other.clone(),
        };
        if !seen.insert((permission.rule.id, reach)) {
            return Err(Refusal::Repeated(permission.rule.id.to_owned()));
        }
        permissions.push(permission);
    }
    let linked = linked(&permissions, said.linked.as_deref())?;
    let theme = said.theme.map(theme::read).transpose()?;
    let contributes =
        contributes::read(said.contributes.unwrap_or_default(), &said.id, &permissions)?;
    Ok(Manifest {
        id: said.id,
        name: said.name,
        version,
        api,
        description: said.description,
        permissions,
        linked,
        theme,
        contributes,
    })
}

// The files outside Tisty every `linked.*` permission reaches, named once for all of them.
fn linked(permissions: &[Permission], said: Option<&[String]>) -> Result<Vec<String>, Refusal> {
    let asked = permissions
        .iter()
        .find(|one| one.rule.id.starts_with(LINKED));
    match (asked, said) {
        (None, None) => Ok(Vec::new()),
        (Some(one), None | Some([])) => Err(Refusal::Unfitting {
            id: one.rule.id.to_owned(),
            field: "linked",
        }),
        (None, Some(_)) => Err(Refusal::Unfitting {
            id: LINKED.trim_end_matches('.').to_owned(),
            field: "linked",
        }),
        (Some(_), Some(said)) => targets::read(said),
    }
}

fn permission(said: SaidPermission) -> Result<Permission, Refusal> {
    let rule = rule_of(&said.id).ok_or_else(|| Refusal::UnknownPermission(said.id.clone()))?;
    if let Some(declared) = &said.class
        && Class::named(declared) != Some(rule.class)
    {
        return Err(Refusal::WrongClass {
            id: said.id,
            declared: declared.clone(),
            class: rule.class,
        });
    }
    if rule.optional_only && said.required {
        return Err(Refusal::MustBeOptional(said.id));
    }
    let reach = reach(rule, &said)?;
    Ok(Permission {
        rule,
        required: said.required,
        reach,
    })
}

fn reach(rule: &'static Rule, said: &SaidPermission) -> Result<Reach, Refusal> {
    let given = [
        ("list", said.list.is_some()),
        ("folder", said.folder.is_some()),
        ("hosts", said.hosts.is_some()),
        ("on", said.on.is_some()),
    ];
    let takes = match rule.narrowing {
        Narrowing::Nothing => None,
        Narrowing::OptionalList => Some("list"),
        Narrowing::OptionalFolder => Some("folder"),
        Narrowing::RequiredHosts => Some("hosts"),
        Narrowing::RequiredEvent => Some("on"),
    };
    if let Some((field, _)) = given
        .iter()
        .find(|(field, present)| *present && Some(*field) != takes)
    {
        return Err(Refusal::Unfitting {
            id: rule.id.to_owned(),
            field,
        });
    }
    let unfitting = |field| Refusal::Unfitting {
        id: rule.id.to_owned(),
        field,
    };
    match rule.narrowing {
        Narrowing::Nothing => Ok(Reach::Everything),
        Narrowing::OptionalList => match &said.list {
            None => Ok(Reach::Everything),
            Some(list) if text_well_formed(list, LONGEST_PLACE) => Ok(Reach::List(list.clone())),
            Some(_) => Err(unfitting("list")),
        },
        Narrowing::OptionalFolder => match &said.folder {
            None => Ok(Reach::Everything),
            Some(folder) if folder == DIARY => Ok(Reach::Diary),
            Some(folder) if text_well_formed(folder, LONGEST_PLACE) => {
                Ok(Reach::Folder(folder.clone()))
            }
            Some(_) => Err(unfitting("folder")),
        },
        Narrowing::RequiredHosts => hosts(rule, said.hosts.as_deref().unwrap_or_default()),
        Narrowing::RequiredEvent => said
            .on
            .as_deref()
            .and_then(|on| EVENTS.iter().find(|one| **one == on))
            .map(|on| Reach::Event((*on).to_owned()))
            .ok_or_else(|| unfitting("on")),
    }
}

fn hosts(rule: &'static Rule, said: &[String]) -> Result<Reach, Refusal> {
    if said.is_empty() {
        return Err(Refusal::Unfitting {
            id: rule.id.to_owned(),
            field: "hosts",
        });
    }
    let mut hosts = BTreeSet::new();
    for host in said {
        if !host_well_formed(host) || !hosts.insert(host.clone()) {
            return Err(Refusal::BadHost(host.clone()));
        }
    }
    Ok(Reach::Hosts(hosts.into_iter().collect()))
}

// The id names its folder in `cache/addons/` and its origin in the `tisty-plugin` scheme.
pub fn id_well_formed(id: &str) -> bool {
    (3..=LONGEST_ID).contains(&id.len())
        && id.starts_with(|c: char| c.is_ascii_lowercase())
        && !id.ends_with('-')
        && !id.contains("--")
        && id
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

fn text_well_formed(said: &str, longest: usize) -> bool {
    !said.trim().is_empty()
        && said.trim() == said
        && said.chars().count() <= longest
        && !said
            .chars()
            .any(|c| c.is_control() || hidden_or_reordering(c))
}

// Shown in the install dialog: text that hides or reorders itself could pass for another plugin.
pub(crate) fn hidden_or_reordering(c: char) -> bool {
    matches!(c, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{2069}' | '\u{feff}')
}

// A name alone, lowercase: no scheme, port, wildcard or bare address, so what is approved is what is reached.
fn host_well_formed(host: &str) -> bool {
    let labels: Vec<&str> = host.split('.').collect();
    host.len() <= LONGEST_HOST
        && labels.len() >= 2
        && labels.iter().all(|label| {
            (1..=63).contains(&label.len())
                && !label.starts_with('-')
                && !label.ends_with('-')
                && label
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        })
        && labels
            .last()
            .is_some_and(|top| top.chars().any(|c| c.is_ascii_lowercase()))
}

#[cfg(test)]
#[path = "manifest_test.rs"]
mod tests;
