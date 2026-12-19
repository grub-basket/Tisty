use std::collections::BTreeSet;
use std::path::{Component, Path, PathBuf};

use crate::Refusal;
use crate::manifest::hidden_or_reordering;

pub const MOST: usize = 128;
const LONGEST: usize = 240;

// Tisty's table of variables that move an app's own folder, and the literal names a pattern needs past each.
pub const APP_HOMES: &[(&str, usize)] = &[
    ("CLAUDE_CONFIG_DIR", 1),
    ("CODEX_HOME", 1),
    ("COPILOT_HOME", 1),
    ("DSH_HOME", 1),
    ("DSH_AGENTS_HOME", 1),
    ("GEMINI_CLI_HOME", 2),
];

// What says what runs, and what holds a credential: no pattern reaches it, however wide.
pub const DENIED: &[&str] = &[
    "settings.json",
    "settings.local.json",
    "hooks.json",
    "mcp.json",
    ".mcp.json",
    "config.toml",
    "config.json",
    "installed_plugins.json",
    "auth.json",
    ".credentials.json",
    "credentials.json",
    "credentials",
    "oauth_creds.json",
    "token.json",
    ".env",
    ".bashrc",
    ".bash_profile",
    ".profile",
    ".zshrc",
    ".zprofile",
    ".netrc",
    ".git-credentials",
    ".npmrc",
    ".pypirc",
    "id_rsa",
    "id_dsa",
    "id_ecdsa",
    "id_ed25519",
];

pub const DENIED_FOLDERS: &[&str] = &[
    ".ssh",
    ".gnupg",
    ".aws",
    ".azure",
    ".kube",
    ".docker",
    ".password-store",
    "gcloud",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Base {
    Home,
    Wsl,
    Env(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Step {
    Name(String),
    One,
    Below,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pattern {
    pub base: Base,
    steps: Vec<Step>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Case {
    Kept,
    Folded,
}

pub struct Bases<'a> {
    pub home: Option<&'a Path>,
    pub wsl: &'a [PathBuf],
    pub env: &'a dyn Fn(&str) -> Option<PathBuf>,
    pub case: Case,
}

pub fn read(said: &[String]) -> Result<Vec<String>, Refusal> {
    if said.len() > MOST {
        return Err(Refusal::TooManyTargets(MOST));
    }
    let mut seen = BTreeSet::new();
    for one in said {
        if parse(one).is_none() {
            return Err(Refusal::BadTarget(one.clone()));
        }
        if !seen.insert(one.to_lowercase()) {
            return Err(Refusal::BadTarget(one.clone()));
        }
    }
    Ok(said.to_vec())
}

pub fn parse(said: &str) -> Option<Pattern> {
    if said.chars().count() > LONGEST
        || said
            .chars()
            .any(|c| c.is_control() || hidden_or_reordering(c))
    {
        return None;
    }
    let mut parts = said.split('/');
    let base = base(parts.next()?)?;
    let steps = parts.map(step).collect::<Option<Vec<_>>>()?;
    let literal_first = match &base {
        Base::Env(name) => app_home(name)?,
        Base::Home | Base::Wsl => 2,
    };
    let fixed = steps
        .iter()
        .take_while(|one| matches!(one, Step::Name(_)))
        .count();
    let wild = steps.iter().any(|one| !matches!(one, Step::Name(_)));
    let below_last = steps
        .iter()
        .position(|one| *one == Step::Below)
        .is_none_or(|at| at + 1 == steps.len());
    let named_file = match steps.last()? {
        Step::Name(name) => !denied(name, Case::Folded),
        Step::One | Step::Below => true,
    };
    let kept_out = steps
        .iter()
        .any(|one| matches!(one, Step::Name(name) if folder_denied(name, Case::Folded)));
    (!steps.is_empty()
        && below_last
        && named_file
        && !kept_out
        && (!wild || fixed >= literal_first))
        .then_some(Pattern { base, steps })
}

fn base(said: &str) -> Option<Base> {
    match said {
        "{home}" => Some(Base::Home),
        "{wsl}" => Some(Base::Wsl),
        _ => {
            let name = said.strip_prefix("{env:")?.strip_suffix('}')?;
            app_home(name).map(|_| Base::Env(name.to_owned()))
        }
    }
}

fn app_home(name: &str) -> Option<usize> {
    APP_HOMES
        .iter()
        .find(|(one, _)| *one == name)
        .map(|(_, literal_first)| *literal_first)
}

fn step(said: &str) -> Option<Step> {
    match said {
        "*" => Some(Step::One),
        "**" => Some(Step::Below),
        _ => named(said).then(|| Step::Name(said.to_owned())),
    }
}

// A name stays a name on every system: no separator, drive, home shortcut, wildcard, or Windows trailing dot or blank.
fn named(said: &str) -> bool {
    !said.is_empty()
        && said != "."
        && said != ".."
        && !said.ends_with(['.', ' '])
        && !said.contains(['\\', ':', '~', '*', '?', '"', '<', '>', '|', '{', '}'])
}

pub fn denied(name: &str, case: Case) -> bool {
    DENIED.iter().any(|one| same(one, name, case))
}

pub fn folder_denied(name: &str, case: Case) -> bool {
    DENIED_FOLDERS.iter().any(|one| same(one, name, case))
}

fn same(one: &str, other: &str, case: Case) -> bool {
    match case {
        Case::Kept => one == other,
        Case::Folded => one.to_lowercase() == other.to_lowercase(),
    }
}

// Judged on the path as resolved on disk, never on what a plugin said: the caller resolves links first.
pub fn allows(patterns: &[String], at: &Path, bases: &Bases<'_>) -> bool {
    let Some(name) = at.file_name().and_then(|one| one.to_str()) else {
        return false;
    };
    if denied(name, Case::Folded) || !at.is_absolute() {
        return false;
    }
    patterns.iter().filter_map(|one| parse(one)).any(|pattern| {
        roots(&pattern.base, bases)
            .iter()
            .any(|root| fits(&pattern.steps, root, at, bases.case))
    })
}

fn roots(base: &Base, bases: &Bases<'_>) -> Vec<PathBuf> {
    let found = match base {
        Base::Home => bases.home.map(Path::to_path_buf).into_iter().collect(),
        Base::Wsl => bases.wsl.to_vec(),
        Base::Env(name) => (bases.env)(name)
            .filter(|root| !too_wide(name, root, bases))
            .into_iter()
            .collect(),
    };
    found.into_iter().filter(|one| one.is_absolute()).collect()
}

// A variable that should name one app's folder but names the home folder, above it or a drive gives nothing.
fn too_wide(name: &str, root: &Path, bases: &Bases<'_>) -> bool {
    app_home(name) == Some(1)
        && (root.parent().is_none()
            || bases
                .home
                .is_some_and(|home| below(root, home, bases.case).is_some()))
}

fn fits(steps: &[Step], root: &Path, at: &Path, case: Case) -> bool {
    let Some(rest) = below(root, at, case) else {
        return false;
    };
    !rest.iter().any(|one| folder_denied(one, Case::Folded)) && matches(steps, &rest, case)
}

fn below(root: &Path, at: &Path, case: Case) -> Option<Vec<String>> {
    let mut root = root.components();
    let mut at = at.components();
    for one in root.by_ref() {
        let other = at.next()?;
        if !same(
            &one.as_os_str().to_string_lossy(),
            &other.as_os_str().to_string_lossy(),
            case,
        ) {
            return None;
        }
    }
    at.map(|one| match one {
        Component::Normal(name) => name.to_str().map(str::to_owned),
        _ => None,
    })
    .collect()
}

fn matches(steps: &[Step], rest: &[String], case: Case) -> bool {
    match (steps.split_first(), rest.split_first()) {
        (None, None) => true,
        (Some((Step::Below, _)), _) => !rest.is_empty(),
        (Some((Step::One, steps)), Some((_, rest))) => matches(steps, rest, case),
        (Some((Step::Name(name), steps)), Some((one, rest))) => {
            same(name, one, case) && matches(steps, rest, case)
        }
        _ => false,
    }
}

#[cfg(test)]
#[path = "targets_test.rs"]
mod tests;
