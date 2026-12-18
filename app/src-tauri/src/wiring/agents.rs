use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use tisty_core::agents::{self, Card, GLOBAL, Gate, Kind, Ledger, Place as Spot, Target};

use super::shared_skills;

pub const ICON: &str = tisty_core::agents::ICON;
pub const HUE: &str = "purple";
pub const FOLDER: &str = tisty_core::agents::FOLDER;
pub const GLOBAL_FOLDER: &str = "Global";

// Cursor comes last: it reads the shared folder too, and the order decides who owns copies already written there.
const SHARED_SKILLS_READERS: [&str; 5] = ["codex", "copilot", "gemini", "dsh", "cursor"];
const GEMINI_RULES: &str = "tisty-rules.md";
const GEMINI_MEMORY: &str = "GEMINI.md";
const GEMINI_TISTY_MEMORY: &str = "tisty-memory.md";
const CODEX_OVERRIDE: &str = "AGENTS.override.md";
const TISTY_PLUGIN: &str = "tisty@";
const JSON_AT_MOST: u64 = 4 * 1024 * 1024;

fn record(at: &Path) -> Result<serde_json::Value, PathBuf> {
    let Ok(meta) = std::fs::symlink_metadata(at) else {
        return Ok(serde_json::Value::Null);
    };
    let text = std::fs::metadata(at)
        .ok()
        .filter(|it| it.len() <= JSON_AT_MOST && !meta.is_dir())
        .and_then(|_| std::fs::read_to_string(at).ok())
        .ok_or(at)?;
    let text = text.trim_start_matches('\u{feff}').trim();
    match text.is_empty() {
        true => Ok(serde_json::Value::Null),
        false => serde_json::from_str(text).map_err(|_| at.to_path_buf()),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Assistant {
    pub id: &'static str,
    pub name: &'static str,
    main: Option<&'static str>,
    rule_dir: Option<&'static str>,
}

pub const ASSISTANTS: [Assistant; 6] = [
    Assistant {
        id: "claude",
        name: "Claude",
        main: Some("CLAUDE.md"),
        rule_dir: Some("rules"),
    },
    Assistant {
        id: "codex",
        name: "Codex",
        main: Some("AGENTS.md"),
        rule_dir: None,
    },
    Assistant {
        id: "copilot",
        name: "Copilot",
        main: Some("copilot-instructions.md"),
        rule_dir: Some("instructions"),
    },
    Assistant {
        id: "gemini",
        name: "Gemini",
        main: Some(GEMINI_RULES),
        rule_dir: None,
    },
    Assistant {
        id: "cursor",
        name: "Cursor",
        main: None,
        rule_dir: None,
    },
    Assistant {
        id: "dsh",
        name: "DeepSeek Harness",
        main: Some("AGENTS.md"),
        rule_dir: None,
    },
];

pub fn assistant(id: &str) -> Option<&'static Assistant> {
    ASSISTANTS.iter().find(|one| one.id == id)
}

pub fn room_of(level: &str) -> Option<&'static str> {
    match level == GLOBAL {
        true => Some(GLOBAL_FOLDER),
        false => assistant(level).map(|one| one.name),
    }
}

/// The one rules file an assistant reads, when it reads no folder of rules beside it.
pub fn single_rule(id: &str) -> Option<&'static str> {
    assistant(id).filter(|one| one.rule_dir.is_none())?.main
}

pub fn main_rule(id: &str) -> Option<&'static str> {
    assistant(id)?.main
}

/// The first name a new rule of `level` can take that no document holds yet: the main file while it is free, then one in its rules folder.
pub fn fresh_rule(level: &str, taken: impl Fn(&str) -> bool) -> Option<String> {
    let numbered = |stem: &str, ext: &str| {
        (1..)
            .map(|n| match n {
                1 => format!("{stem}{ext}"),
                _ => format!("{stem}-{n}{ext}"),
            })
            .find(|name| !taken(name))
    };
    let one = assistant(level)?;
    if let Some(main) = one.main.filter(|main| !taken(main)) {
        return Some(main.to_string());
    }
    let ext = match one.id {
        "copilot" => ".instructions.md",
        _ => ".md",
    };
    numbered(&format!("{}/rule", one.rule_dir?), ext)
}

#[derive(Debug, Clone, Default)]
pub struct Homes {
    home: PathBuf,
    told: tisty_core::agents::Told,
    /// A WSL distro's root: nothing is written outside it, and what is written there is read by Linux.
    fence: Option<PathBuf>,
}

impl Homes {
    pub fn here() -> Option<Self> {
        Self::told(
            tisty_core::agents::home_here()?,
            tisty_core::agents::told_here(),
        )
    }

    fn told(
        home: PathBuf,
        told: impl IntoIterator<Item = (&'static str, PathBuf)>,
    ) -> Option<Self> {
        home.is_absolute().then(|| Self {
            home,
            told: told
                .into_iter()
                .filter(|(_, at)| at.is_absolute())
                .collect(),
            fence: None,
        })
    }

    #[cfg(test)]
    pub fn with(home: &Path, told: &[(&'static str, &Path)]) -> Self {
        Self::told(
            home.to_path_buf(),
            told.iter().map(|(named, at)| (*named, at.to_path_buf())),
        )
        .unwrap_or_default()
    }

    pub fn root(&self, id: &str) -> Option<PathBuf> {
        tisty_core::agents::assistant_root(&self.home, &self.told, id)
    }

    fn shared(&self) -> PathBuf {
        self.told
            .get("DSH_AGENTS_HOME")
            .cloned()
            .unwrap_or_else(|| self.home.join(".agents"))
    }

    pub fn detected(&self) -> Vec<&'static Assistant> {
        ASSISTANTS
            .iter()
            .filter(|one| self.root(one.id).is_some_and(|at| at.is_dir()))
            .collect()
    }

    // Codex, Copilot, Gemini, the DeepSeek Harness and Cursor all read `~/.agents/skills`; the first
    // one here owns it, so it is written once.
    fn shared_owner(&self, detected: &[&Assistant]) -> Option<&'static str> {
        SHARED_SKILLS_READERS
            .into_iter()
            .find(|id| detected.iter().any(|one| one.id == *id))
    }

    fn shared_reader(&self, detected: &[&Assistant]) -> Option<&'static str> {
        self.shared_owner(detected)
            .or_else(|| super::skill_readers::detected_shared(self))
    }

    /// Whether the plugin brings Claude Code's hooks; the file that could not be read when nothing can tell.
    pub fn plugin_brings_hooks(&self) -> Result<bool, PathBuf> {
        let Some(root) = self.root("claude") else {
            return Ok(false);
        };
        let added = plugins_added(&root)?;
        if added.is_empty() {
            return Ok(false);
        }
        let settings = record(&root.join("settings.json"))?;
        Ok(added.iter().any(|one| turned_on(&settings, one)))
    }

    pub fn extension_brings_hooks(&self) -> Result<bool, PathBuf> {
        match self.root("gemini") {
            Some(root) => super::gemini_extension::brings_hooks(&root, &self.home),
            None => Ok(false),
        }
    }

    pub fn of(home: &Path) -> Option<Self> {
        Self::told(home.to_path_buf(), [])
    }

    pub fn in_distro(home: &Path, root: &Path) -> Option<Self> {
        let homes = Self::of(home).filter(|_| home.starts_with(root))?;
        Some(Self {
            fence: Some(root.to_path_buf()),
            ..homes
        })
    }

    pub(crate) fn home(&self) -> &Path {
        &self.home
    }

    pub(crate) fn within(&self, at: &Path) -> bool {
        self.fence.as_ref().is_none_or(|root| at.starts_with(root))
    }

    fn skills_of(&self, id: &str) -> Option<(PathBuf, PathBuf)> {
        let root = match id {
            "codex" | "dsh" => self.shared(),
            _ => self.root(id)?,
        };
        Some((root.clone(), root.join("skills")))
    }
}

fn plugins_added(root: &Path) -> Result<Vec<String>, PathBuf> {
    let installed = record(&root.join("plugins").join("installed_plugins.json"))?;
    let for_the_person = |installs: &serde_json::Value| {
        installs
            .as_array()
            .into_iter()
            .flatten()
            .any(|one| one.get("scope").and_then(serde_json::Value::as_str) == Some("user"))
    };
    let all = installed
        .get("plugins")
        .and_then(serde_json::Value::as_object);
    Ok(all
        .into_iter()
        .flatten()
        .filter(|(key, installs)| key.starts_with(TISTY_PLUGIN) && for_the_person(installs))
        .map(|(key, _)| key.clone())
        .collect())
}

fn turned_on(settings: &serde_json::Value, plugin: &str) -> bool {
    let said = settings.get("enabledPlugins").and_then(|it| it.get(plugin));
    said != Some(&false.into())
}

fn under(at: &Path, name: &str) -> PathBuf {
    name.split('/')
        .fold(at.to_path_buf(), |at, step| at.join(step))
}

pub fn spots(homes: &Homes, one: &Assistant) -> Vec<Spot> {
    let Some(root) = homes.root(one.id) else {
        return Vec::new();
    };
    let spot = |kind: Kind, at: PathBuf, name: &str| Spot {
        assistant: one.id.to_string(),
        kind,
        at,
        name: name.to_string(),
    };
    let mut all = Vec::new();
    if let Some(main) = one.main.filter(|main| *main != GEMINI_RULES) {
        all.push(spot(Kind::Rule, root.join(main), main));
    }
    if one.id == "codex" {
        all.push(spot(Kind::Rule, root.join(CODEX_OVERRIDE), CODEX_OVERRIDE));
    }
    if let Some(dir) = one.rule_dir {
        all.push(spot(Kind::Rule, root.join(dir), dir));
    }
    if one.id == "gemini" {
        all.push(spot(Kind::Memory, root.join(GEMINI_MEMORY), GEMINI_MEMORY));
    }
    if one.id == "claude" {
        all.extend(
            memories(&root)
                .into_iter()
                .map(|(at, name)| spot(Kind::Memory, at, &name)),
        );
    }
    if let Some((_, skills)) = homes.skills_of(one.id) {
        all.push(spot(Kind::Skill, skills, ""));
    }
    all
}

pub fn spots_here(homes: &Homes) -> Vec<Spot> {
    let detected = homes.detected();
    let mut all: Vec<Spot> = detected.iter().flat_map(|one| spots(homes, one)).collect();
    if homes.shared_owner(&detected).is_none()
        && homes.shared_reader(&detected).is_some()
        && let Some((_, skills)) = homes.skills_of(shared_skills::LEVEL)
    {
        all.push(Spot {
            assistant: shared_skills::LEVEL.to_string(),
            kind: Kind::Skill,
            at: skills,
            name: String::new(),
        });
    }
    all
}

// Only each project's memory folder: the rest of `projects` is session transcripts, never the person's rules.
fn memories(root: &Path) -> Vec<(PathBuf, String)> {
    let Ok(projects) = std::fs::read_dir(root.join("projects")) else {
        return Vec::new();
    };
    let mut found: Vec<(PathBuf, String)> = projects
        .flatten()
        .filter_map(|one| {
            let project = one.file_name().to_string_lossy().into_owned();
            let at = one.path().join("memory");
            at.is_dir()
                .then(|| (at, format!("projects/{project}/memory")))
        })
        .collect();
    found.sort();
    found
}

pub fn target_of(homes: &Homes, card: &Card) -> Option<(PathBuf, PathBuf)> {
    let one = assistant(&card.level)?;
    let root = homes.root(one.id)?;
    match card.kind {
        Kind::Skill => {
            let (root, skills) = homes.skills_of(one.id)?;
            Some((root, under(&skills, &card.name)))
        }
        Kind::Rule => {
            let main = one.main == Some(card.name.as_str());
            let in_dir = one.rule_dir.is_some_and(|dir| {
                card.name
                    .strip_prefix(dir)
                    .is_some_and(|rest| rest.starts_with('/'))
            });
            let override_md = one.id == "codex" && card.name == CODEX_OVERRIDE;
            let memory = one.id == "gemini" && card.name == GEMINI_TISTY_MEMORY;
            (main || in_dir || override_md || memory)
                .then(|| (root.clone(), under(&root, &card.name)))
        }
        Kind::Memory => {
            let fits = match one.id {
                "claude" => {
                    let steps: Vec<&str> = card.name.split('/').collect();
                    steps.len() >= 4 && steps[0] == "projects" && steps[2] == "memory"
                }
                "gemini" => card.name == GEMINI_MEMORY,
                _ => false,
            };
            fits.then(|| (root.clone(), under(&root, &card.name)))
        }
        Kind::Hook => None,
    }
}

pub type Readers = BTreeSet<String>;

/// Whether some assistant on this computer would read the document at all.
pub fn lands_here(homes: &Homes, readers: &Readers, card: &Card) -> bool {
    !landings(homes, readers, card).is_empty()
}

/// One file a document is written into on this computer.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Landing {
    assistant: &'static str,
    root: PathBuf,
    at: PathBuf,
    envelope: Option<&'static str>,
}

fn landing(assistant: &'static str, root: PathBuf, at: PathBuf) -> Landing {
    Landing {
        assistant,
        root,
        at,
        envelope: None,
    }
}

const SHARED_GEMINI: &str = "shared-";
const COPILOT_ENVELOPE: &str = "---\napplyTo: \"**\"\n---\n";
const ANTIGRAVITY_ENVELOPE: &str = "---\ntrigger: always_on\n---\n";
const RULE_STEM_AT_MOST: usize = 64;

struct RuleHome {
    reader: &'static str,
    envelope: Option<&'static str>,
    place: fn(&Homes, &str) -> Option<(PathBuf, PathBuf)>,
}

fn own_root(homes: &Homes, id: &str) -> Option<PathBuf> {
    homes
        .detected()
        .into_iter()
        .find(|one| one.id == id)
        .and_then(|one| homes.root(one.id))
}

fn claude_rule(homes: &Homes, stem: &str) -> Option<(PathBuf, PathBuf)> {
    let root = own_root(homes, "claude")?;
    let at = root.join("rules").join(format!("{stem}.md"));
    Some((root, at))
}

fn copilot_rule(homes: &Homes, stem: &str) -> Option<(PathBuf, PathBuf)> {
    let root = own_root(homes, "copilot")?;
    let at = root
        .join("instructions")
        .join(format!("{stem}.instructions.md"));
    Some((root, at))
}

fn gemini_rule(homes: &Homes, stem: &str) -> Option<(PathBuf, PathBuf)> {
    let root = own_root(homes, "gemini")?;
    let at = root.join(format!("{SHARED_GEMINI}{stem}.md"));
    Some((root, at))
}

fn antigravity_rule(homes: &Homes, stem: &str) -> Option<(PathBuf, PathBuf)> {
    let root = homes.root("gemini")?.join("config");
    if !root.is_dir() || !homes.within(&root) {
        return None;
    }
    let at = root.join("rules").join(format!("{stem}.md"));
    Some((root, at))
}

const RULE_HOMES: [RuleHome; 4] = [
    RuleHome {
        reader: "claude",
        envelope: None,
        place: claude_rule,
    },
    RuleHome {
        reader: "copilot",
        envelope: Some(COPILOT_ENVELOPE),
        place: copilot_rule,
    },
    RuleHome {
        reader: "gemini",
        envelope: None,
        place: gemini_rule,
    },
    RuleHome {
        reader: "antigravity",
        envelope: Some(ANTIGRAVITY_ENVELOPE),
        place: antigravity_rule,
    },
];

pub fn rule_stem(name: &str) -> Option<&str> {
    let stem = name.strip_suffix(".md")?;
    let fits = !stem.is_empty()
        && stem.len() <= RULE_STEM_AT_MOST
        && stem
            .chars()
            .all(|one| one.is_ascii_lowercase() || one.is_ascii_digit() || one == '-');
    fits.then_some(stem)
}

fn shared_rule_landings(homes: &Homes, card: &Card) -> Vec<Landing> {
    let Some(stem) = rule_stem(&card.name) else {
        return Vec::new();
    };
    RULE_HOMES
        .iter()
        .filter_map(|home| {
            let (root, at) = (home.place)(homes, stem)?;
            Some(Landing {
                envelope: home.envelope,
                ..landing(home.reader, root, at)
            })
        })
        .collect()
}

pub fn lands_at(homes: &Homes, readers: &Readers, card: &Card) -> Vec<PathBuf> {
    landings(homes, readers, card)
        .into_iter()
        .map(|one| one.at)
        .collect()
}

pub fn rule_lands_at(homes: &Homes, card: &Card, at: &Path) -> bool {
    shared_rule_landings(homes, card)
        .iter()
        .any(|one| agents::same_file(&one.at, at))
}

fn landings(homes: &Homes, readers: &Readers, card: &Card) -> Vec<Landing> {
    let detected = homes.detected();
    if card.level == GLOBAL && card.kind == Kind::Rule {
        return shared_rule_landings(homes, card);
    }
    let Some(one) = assistant(&card.level) else {
        if card.level != GLOBAL || card.kind != Kind::Skill {
            return Vec::new();
        }
        let mut out = everywhere(homes, &detected, card);
        out.extend(
            dedicated(homes, card)
                .into_iter()
                .filter(|one| readers.contains(one.assistant)),
        );
        return out;
    };
    let Some(reader) = reader(homes, &detected, card, one) else {
        return Vec::new();
    };
    target_of(homes, card)
        .map(|(root, at)| landing(reader, root, at))
        .into_iter()
        .collect()
}

fn reader(
    homes: &Homes,
    detected: &[&'static Assistant],
    card: &Card,
    one: &'static Assistant,
) -> Option<&'static str> {
    if detected.iter().any(|known| known.id == one.id) {
        return Some(one.id);
    }
    shared_skills::shared(card)
        .then(|| homes.shared_reader(detected))
        .flatten()
}

pub fn readers_here(homes: &Homes, readers: &Readers) -> Vec<&'static str> {
    let detected = homes.detected();
    let mut ids: Vec<&'static str> = detected.iter().map(|one| one.id).collect();
    ids.extend(
        homes
            .shared_reader(&detected)
            .filter(|id| !ids.contains(id)),
    );
    ids.extend(
        super::skill_readers::detected_dedicated(homes)
            .into_iter()
            .map(|(id, _, _)| id)
            .filter(|id| readers.contains(*id)),
    );
    ids
}

pub fn reader_of(homes: &Homes, card: &Card) -> Option<&'static str> {
    reader(homes, &homes.detected(), card, assistant(&card.level)?)
}

pub fn own(card: &Card, assistant: &str) -> bool {
    card.level == assistant || shared_skills::shared(card)
}

fn dedicated(homes: &Homes, card: &Card) -> Vec<Landing> {
    super::skill_readers::detected_dedicated(homes)
        .into_iter()
        .map(|(assistant, root, skills)| landing(assistant, root, under(&skills, &card.name)))
        .collect()
}

fn shipped_landings(homes: &Homes, readers: &Readers, card: &Card) -> Vec<Landing> {
    let mut out = landings(homes, readers, card);
    if card.level != GLOBAL || card.kind != Kind::Skill {
        return out;
    }
    for one in dedicated(homes, card) {
        if !out.iter().any(|it| it.at == one.at) {
            out.push(one);
        }
    }
    out
}

fn everywhere(homes: &Homes, detected: &[&'static Assistant], card: &Card) -> Vec<Landing> {
    let owner = homes.shared_reader(detected);
    let alone = owner.filter(|id| !detected.iter().any(|one| one.id == *id));
    detected
        .iter()
        .map(|one| one.id)
        .chain(alone)
        .filter_map(|id| {
            let shared = Some(id) == owner;
            if !shared && SHARED_SKILLS_READERS.contains(&id) {
                return None;
            }
            let (root, skills) = homes.skills_of(match shared {
                true => shared_skills::LEVEL,
                false => id,
            })?;
            Some(landing(id, root, under(&skills, &card.name)))
        })
        .collect()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Placed {
    pub target: Target,
    pub files: Vec<String>,
    pub lead_in: Option<Lead>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lead {
    pub target: Target,
    pub line: String,
    legacy: bool,
}

impl Lead {
    pub fn key(&self) -> Option<&str> {
        (!self.legacy).then_some(self.line.as_str())
    }
}

pub fn wordless(piece: &agents::Admitted) -> bool {
    agents::rendered(piece.body())
        .is_ok_and(|bytes| String::from_utf8_lossy(&bytes).trim().is_empty())
}

pub fn targets(homes: &Homes, gate: &Gate, ledger: &Ledger) -> Vec<Placed> {
    placed(homes, gate, ledger)
}

pub fn folder_of<'a>(card: &Card, at: &'a Path) -> &'a Path {
    let steps = match card.kind {
        Kind::Skill => card.name.split('/').count().saturating_sub(1),
        _ => 0,
    };
    at.ancestors().nth(steps).unwrap_or(at)
}

/// What one choice covers: a rule or memory is its file, a skill is its whole folder.
fn unit_of(card: &Card, at: &Path) -> String {
    agents::path_key(folder_of(card, at))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Theirs {
    Asks,
    Kept,
}

pub fn theirs_of(
    ledger: &Ledger,
    card: &Card,
    at: &Path,
    assistant: &str,
) -> Option<(PathBuf, Theirs)> {
    if card.kind != Kind::Skill || super::skill_readers::dedicated_id(assistant).is_none() {
        return None;
    }
    let folder = folder_of(card, at).to_path_buf();
    let key = agents::path_key(&folder);
    let ours = ledger
        .written_files()
        .any(|(at, _)| within(&agents::path_key(at), &key));
    let there = std::fs::read_dir(&folder).is_ok_and(|mut all| all.next().is_some());
    if ours || !there {
        return None;
    }
    match ledger.kept_theirs(&folder) {
        Some(true) => Some((folder, Theirs::Kept)),
        Some(false) => None,
        None => Some((folder, Theirs::Asks)),
    }
}

pub fn theirs_in(homes: &Homes, gate: &Gate, ledger: &Ledger, reader: &str) -> Vec<String> {
    let Some((id, _, skills)) = super::skill_readers::detected_dedicated(homes)
        .into_iter()
        .find(|(id, _, _)| *id == reader)
    else {
        return Vec::new();
    };
    let names: BTreeSet<String> = gate
        .admitted()
        .iter()
        .filter(|one| !agents::builtin(one.file()))
        .map(agents::Admitted::card)
        .filter(|card| card.level == GLOBAL && card.kind == Kind::Skill)
        .filter(|card| {
            theirs_of(ledger, card, &under(&skills, &card.name), id)
                .is_some_and(|(_, stands)| stands == Theirs::Asks)
        })
        .map(|card| agents::skill_of(&card.name).to_string())
        .collect();
    names.into_iter().collect()
}

/// Whose file it is: the files of one skill stand together, any other document stands alone.
fn source_of(file: &str, card: &Card, alike: &BTreeSet<String>) -> String {
    let level = match alike.contains(file) {
        true => shared_skills::LEVEL,
        false => card.level.as_str(),
    };
    match card.kind {
        Kind::Skill => format!(
            "{level}/{}/{}",
            card.computer.as_ref().map_or("", |one| one.0.as_str()),
            agents::skill_of(&card.name).to_lowercase()
        ),
        _ => file.to_string(),
    }
}

type Sources = BTreeMap<String, BTreeSet<String>>;

fn claims<'a>(
    homes: &Homes,
    readers: &Readers,
    docs: impl Iterator<Item = (&'a str, &'a Card)>,
    alike: &BTreeSet<String>,
) -> BTreeMap<String, Sources> {
    let mut units: BTreeMap<String, Sources> = BTreeMap::new();
    for (file, card) in docs.filter(|(file, _)| !agents::builtin(file)) {
        for one in landings(homes, readers, card) {
            units
                .entry(unit_of(card, &one.at))
                .or_default()
                .entry(source_of(file, card, alike))
                .or_default()
                .insert(file.to_string());
        }
    }
    units
}

/// The places this document would write, the files that go with it, and those that would write the same places.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Sides {
    pub places: Vec<(String, String)>,
    pub mine: BTreeSet<String>,
    pub rivals: BTreeMap<String, BTreeSet<String>>,
}

impl Sides {
    pub fn rival_files(&self) -> BTreeSet<String> {
        self.rivals.values().flatten().cloned().collect()
    }
}

// One left out on this computer is nobody's rival.
pub fn sides(homes: &Homes, gate: &Gate, file: &str) -> Sides {
    let standing = gate
        .for_here()
        .filter(|(one, _)| *one == file || gate.seen(one) != Some(agents::Seen::DeclinedHere));
    let mut out = Sides {
        mine: BTreeSet::from([file.to_string()]),
        ..Sides::default()
    };
    for (place, sources) in claims(homes, gate.readers(), standing, &shared_skills::alike(gate)) {
        let Some(source) = sources
            .iter()
            .find(|(_, files)| files.contains(file))
            .map(|(source, _)| source.clone())
        else {
            continue;
        };
        for (other, files) in sources {
            match other == source {
                true => out.mine.extend(files),
                false => out.rivals.entry(other).or_default().extend(files),
            }
        }
        out.places.push((place, source));
    }
    out
}

/// Files where a document that still waits for the person would be written.
pub fn awaited(homes: &Homes, gate: &Gate) -> BTreeSet<String> {
    gate.for_here()
        .filter(|(file, _)| gate.seen(file) == Some(agents::Seen::WaitingHere))
        .flat_map(|(_, card)| landings(homes, gate.readers(), card))
        .map(|one| agents::path_key(&one.at))
        .collect()
}

/// Who writes a place: one side, or nobody until the person chooses.
#[derive(Debug, PartialEq, Eq)]
enum Stand {
    Goes(String),
    Asks,
}

type Written<'a> = Vec<(String, &'a BTreeSet<String>)>;

// What this computer last wrote and is still there: another document never takes it over without the person's choice.
fn written(ledger: &Ledger) -> Written<'_> {
    ledger
        .written_files()
        .filter(|(at, _)| !ledger.stays(at) && std::fs::symlink_metadata(at).is_ok())
        .map(|(at, files)| (agents::path_key(at), files))
        .collect()
}

fn within(at: &str, place: &str) -> bool {
    at.strip_prefix(place)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with(['/', '\\']))
}

// Two sides of one place ask, whichever came first, until the person chose between those very two.
fn stand(ledger: &Ledger, written: &Written, place: &str, sources: &Sources) -> Stand {
    let weighed = |chosen: &&str| {
        sources
            .keys()
            .all(|one| one == chosen || ledger.chosen_over(place, one))
    };
    if let Some(chosen) = ledger
        .chosen(place)
        .filter(|it| sources.contains_key(*it))
        .filter(weighed)
    {
        return Stand::Goes(chosen.to_string());
    }
    let mut all = sources.iter();
    let (Some((source, files)), None) = (all.next(), all.next()) else {
        return Stand::Asks;
    };
    let credited: BTreeSet<&String> = written
        .iter()
        .filter(|(at, _)| within(at, place))
        .flat_map(|(_, files)| files.iter())
        .filter(|file| !agents::builtin(file))
        .collect();
    match credited.is_empty() || files.iter().any(|file| credited.contains(file)) {
        true => Stand::Goes(source.clone()),
        false => Stand::Asks,
    }
}

#[derive(Debug, Default)]
pub struct Stands {
    places: BTreeMap<String, Stand>,
    alike: BTreeSet<String>,
    readers: Readers,
}

pub fn stands(homes: &Homes, gate: &Gate, ledger: &Ledger) -> Stands {
    let admitted = gate
        .admitted()
        .iter()
        .filter(|one| one.card().kind != Kind::Memory)
        .map(|one| (one.file(), one.card()));
    let written = written(ledger);
    let alike = shared_skills::alike(gate);
    let places = claims(homes, gate.readers(), admitted, &alike)
        .into_iter()
        .map(|(place, sources)| {
            let stand = stand(ledger, &written, &place, &sources);
            (place, stand)
        })
        .collect();
    Stands {
        places,
        alike,
        readers: gate.readers().clone(),
    }
}

/// How a document let in here stands in the places it would write.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stance {
    Goes,
    Asks,
    Aside,
}

pub fn stance(homes: &Homes, gate: &Gate, ledger: &Ledger, file: &str) -> Stance {
    let Some(card) = gate.card_here(file) else {
        return Stance::Goes;
    };
    let stands = stands(homes, gate, ledger);
    let source = source_of(file, card, &stands.alike);
    let here: Vec<&Stand> = landings(homes, &stands.readers, card)
        .iter()
        .filter_map(|one| stands.places.get(&unit_of(card, &one.at)))
        .collect();
    let aside = |one: &&Stand| matches!(one, Stand::Goes(it) if *it != source);
    if here.contains(&&Stand::Asks) {
        return Stance::Asks;
    }
    match !here.is_empty() && here.iter().all(aside) {
        true => Stance::Aside,
        false => Stance::Goes,
    }
}

impl Stands {
    /// Whether another document was chosen over this one for what it once wrote at this path.
    pub fn aside_at(&self, homes: &Homes, card: &Card, file: &str, at: &Path) -> bool {
        let source = source_of(file, card, &self.alike);
        landings(homes, &self.readers, card)
            .iter()
            .filter(|one| agents::same_file(&one.at, at))
            .any(|one| {
                let stand = self.places.get(&unit_of(card, &one.at));
                matches!(stand, Some(Stand::Goes(it)) if *it != source)
            })
    }

    /// Whether this path waits for the person to choose which document writes it.
    pub fn asks_at(&self, homes: &Homes, card: &Card, at: &Path) -> bool {
        landings(homes, &self.readers, card)
            .iter()
            .filter(|one| agents::same_file(&one.at, at))
            .any(|one| self.places.get(&unit_of(card, &one.at)) == Some(&Stand::Asks))
    }
}

pub fn placed(homes: &Homes, gate: &Gate, ledger: &Ledger) -> Vec<Placed> {
    let applied = ledger.applied();
    let stands = stands(homes, gate, ledger);
    let spare = |one: &agents::Admitted| {
        stands.alike.contains(one.file()) && one.card().level != shared_skills::LEVEL
    };
    let mut pieces: Vec<&agents::Admitted> = gate.admitted().iter().collect();
    pieces.sort_by_key(|one| (spare(one), !applied.contains(one.file()), one.file()));
    let mut out: BTreeMap<String, (Placed, bool)> = BTreeMap::new();
    // The same skill brought twice is one skill, never written twice.
    let mut seen = BTreeSet::new();
    for piece in pieces {
        let card = piece.card();
        let shipped = agents::builtin(piece.file());
        let places = match shipped {
            true => shipped_landings(homes, &stands.readers, card),
            false => landings(homes, &stands.readers, card),
        };
        for one in places {
            if !homes.within(&one.at) {
                continue;
            }
            let source = source_of(piece.file(), card, &stands.alike);
            let stand = stands
                .places
                .get(&unit_of(card, &one.at))
                .filter(|_| !shipped && card.kind != Kind::Memory);
            if matches!(stand, Some(Stand::Goes(it)) if *it != source) {
                continue;
            }
            let theirs = (!shipped)
                .then(|| theirs_of(ledger, card, &one.at, one.assistant))
                .flatten();
            let asks = stand == Some(&Stand::Asks) || theirs.is_some();
            let key = agents::path_key(&one.at);
            if !seen.insert((key.clone(), source)) {
                continue;
            }
            let envelope = one.envelope;
            let (placed, held) = out.entry(key).or_insert_with(|| {
                let mut target = gate.target(ledger, one.root, one.at, one.assistant);
                target.distro = homes.fence.is_some();
                target.envelope = envelope;
                let placed = Placed {
                    target,
                    files: Vec::new(),
                    lead_in: None,
                };
                (placed, false)
            });
            placed.target.put(piece);
            placed.files.push(piece.file().to_string());
            *held |= asks;
        }
    }
    let twins = shared_skills::twins(gate);
    out.into_values()
        .map(|(mut placed, held)| {
            if held {
                placed.target.hold();
            }
            if let Some(off) = paused_twin(homes, gate, ledger, &twins, &placed.files) {
                placed.target.assistant = off;
            }
            placed.lead_in = lead_of(&placed.target).map(|lead| Lead {
                target: gate.target(
                    ledger,
                    lead.target.root.clone(),
                    lead.target.at.clone(),
                    "gemini",
                ),
                ..lead
            });
            placed
        })
        .collect()
}

fn paused_twin(
    homes: &Homes,
    gate: &Gate,
    ledger: &Ledger,
    twins: &[BTreeSet<String>],
    files: &[String],
) -> Option<String> {
    let group = twins
        .iter()
        .find(|group| files.iter().any(|file| group.contains(file)))?;
    let detected = homes.detected();
    group
        .iter()
        .filter_map(|file| gate.card_here(file))
        .map(|card| card.level.clone())
        .find(|level| detected.iter().any(|one| one.id == level) && !ledger.syncs(level))
}

/// The card of the file an assistant reads at this path, when it is one of its rules or skills.
pub fn card_at(homes: &Homes, at: &Path) -> Option<(&'static str, Kind, String)> {
    let named = |at: &Path, root: &Path| {
        at.strip_prefix(root).ok().map(|rest| {
            rest.components()
                .map(|step| step.as_os_str().to_string_lossy().into_owned())
                .collect::<Vec<_>>()
                .join("/")
        })
    };
    let detected = homes.detected();
    let shared_alone =
        homes.shared_owner(&detected).is_none() && homes.shared_reader(&detected).is_some();
    let ids = detected.iter().map(|one| one.id);
    let ids = ids.chain(shared_alone.then_some(shared_skills::LEVEL));
    ids.filter_map(assistant).find_map(|one| {
        let root = homes.root(one.id)?;
        let (_, skills) = homes.skills_of(one.id)?;
        let (kind, name) = match named(at, &skills) {
            Some(name) => (Kind::Skill, name),
            None => (Kind::Rule, named(at, &root)?),
        };
        let card = Card {
            level: one.id.to_string(),
            kind,
            name: name.clone(),
            endings: agents::Endings::Lf,
            bom: false,
            open_end: false,
            computer: None,
            trigger: None,
        };
        let (_, there) = target_of(homes, &card)?;
        agents::same_file(&there, at).then_some((one.id, kind, name))
    })
}

pub fn cursor_twin(homes: &Homes, at: &Path) -> Option<(PathBuf, PathBuf)> {
    let (_, skills) = homes.skills_of("cursor")?;
    let rest = at.strip_prefix(&skills).ok()?;
    let first = rest.components().next()?;
    let (_, shared) = homes.skills_of("codex")?;
    Some((skills.join(first), shared.join(rest)))
}

// Cursor reads the shared folder, so a Global skill no longer lands in its own.
pub fn left_for_shared(homes: &Homes, card: &Card, at: &Path) -> bool {
    card.level == GLOBAL && card.kind == Kind::Skill && cursor_twin(homes, at).is_some()
}

pub fn owner_of(homes: &Homes, at: &Path) -> Option<(&'static str, PathBuf)> {
    if let Some(found) = super::skill_readers::dedicated_owner(homes, at) {
        return Some(found);
    }
    let detected = homes.detected();
    if at.starts_with(homes.shared()) {
        return homes
            .shared_reader(&detected)
            .map(|id| (id, homes.shared()));
    }
    detected.into_iter().find_map(|one| {
        homes
            .root(one.id)
            .filter(|root| at.starts_with(root))
            .map(|root| (one.id, root))
    })
}

pub fn readers_of(homes: &Homes, at: &Path, owner: &str) -> Vec<&'static str> {
    if !at.starts_with(homes.shared()) {
        return assistant(owner)
            .map(|one| one.id)
            .or_else(|| super::skill_readers::reader_id(owner))
            .into_iter()
            .collect();
    }
    let mut ids: Vec<&'static str> = homes
        .detected()
        .into_iter()
        .filter(|one| SHARED_SKILLS_READERS.contains(&one.id))
        .map(|one| one.id)
        .collect();
    ids.extend(super::skill_readers::detected_shared_all(homes));
    ids
}

pub fn copies(homes: &Homes, readers: &Readers, card: &Card) -> Vec<(PathBuf, Vec<&'static str>)> {
    landings(homes, readers, card)
        .iter()
        .map(|one| {
            (
                folder_of(card, &one.at).to_path_buf(),
                readers_of(homes, &one.at, one.assistant),
            )
        })
        .collect()
}

pub fn shown_home(homes: &Homes, at: &Path) -> String {
    match at.strip_prefix(homes.home()) {
        Ok(rest) if rest.as_os_str().is_empty() => "~".to_string(),
        Ok(rest) => Path::new("~").join(rest).to_string_lossy().into_owned(),
        Err(_) => at.to_string_lossy().into_owned(),
    }
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Reach {
    pub missed: Vec<&'static str>,
    pub unasked: Vec<&'static str>,
    pub absent: Vec<&'static str>,
}

fn rule_reach(homes: &Homes, card: &Card) -> Reach {
    let reached: BTreeSet<&'static str> = shared_rule_landings(homes, card)
        .iter()
        .map(|one| one.assistant)
        .collect();
    let antigravity = homes
        .root("gemini")
        .is_some_and(|root| root.join("config").is_dir())
        .then_some("antigravity");
    let missed = homes
        .detected()
        .iter()
        .map(|one| one.id)
        .chain(antigravity)
        .filter(|id| !reached.contains(id))
        .collect();
    Reach {
        missed,
        ..Reach::default()
    }
}

pub fn reach(homes: &Homes, readers: &Readers, card: &Card) -> Reach {
    if card.kind == Kind::Rule && card.level == GLOBAL {
        return rule_reach(homes, card);
    }
    if card.kind != Kind::Skill {
        return Reach::default();
    }
    let detected = homes.detected();
    let dedicated: Vec<&'static str> = super::skill_readers::detected_dedicated(homes)
        .into_iter()
        .map(|(id, _, _)| id)
        .collect();
    let here: Vec<&'static str> = detected
        .iter()
        .map(|one| one.id)
        .chain(super::skill_readers::detected_shared_all(homes))
        .chain(dedicated.iter().copied())
        .collect();
    let reached: BTreeSet<&'static str> = landings(homes, readers, card)
        .iter()
        .flat_map(|one| readers_of(homes, &one.at, one.assistant))
        .collect();
    let global = card.level == GLOBAL;
    let unasked: Vec<&'static str> = dedicated
        .iter()
        .copied()
        .filter(|id| global && !readers.contains(*id))
        .collect();
    let missed = here
        .into_iter()
        .filter(|id| !reached.contains(id) && !unasked.contains(id))
        .collect();
    let own_folders = std::iter::once("claude").chain(
        super::skill_readers::DEDICATED_SKILL_READERS
            .iter()
            .map(|one| one.id),
    );
    let absent = own_folders
        .filter(|id| global && !detected.iter().any(|one| one.id == *id) && !dedicated.contains(id))
        .collect();
    Reach {
        missed,
        unasked,
        absent,
    }
}

// A copy Tisty wrote stays its to take away even after its agent left this computer or moved its folder.
pub fn owner_any(homes: &Homes, at: &Path) -> Option<(&'static str, PathBuf)> {
    if let Some(found) =
        super::skill_readers::dedicated_owner(homes, at).or_else(|| owner_of(homes, at))
    {
        return Some(found);
    }
    if at.starts_with(homes.shared()) {
        let owner =
            super::skill_readers::detected_shared(homes).unwrap_or(SHARED_SKILLS_READERS[0]);
        return Some((owner, homes.shared()));
    }
    ASSISTANTS.iter().find_map(|one| {
        homes
            .root(one.id)
            .filter(|root| at.starts_with(root))
            .map(|root| (one.id, root))
    })
}

// The agent writes its memory itself, so Tisty never offers to take it away.
pub fn agents_own(homes: &Homes, at: &Path) -> bool {
    let gemini = homes
        .root("gemini")
        .is_some_and(|root| at == root.join(GEMINI_MEMORY));
    let claude = homes
        .root("claude")
        .is_some_and(|root| at.starts_with(root.join("projects")));
    gemini || claude
}

// Gemini reads Tisty's rules only through the line in its own file.
pub fn lead_of(rules: &Target) -> Option<Lead> {
    if rules.assistant != "gemini" || rules.at.parent() != Some(rules.root.as_path()) {
        return None;
    }
    let file = rules.at.file_name()?.to_str()?;
    let legacy = file == GEMINI_RULES;
    let shared = file == GEMINI_TISTY_MEMORY
        || file
            .strip_prefix(SHARED_GEMINI)
            .and_then(rule_stem)
            .is_some();
    if !legacy && !shared {
        return None;
    }
    let mut target = rules.clone();
    target.at = rules.root.join(GEMINI_MEMORY);
    target.envelope = None;
    Some(Lead {
        target,
        line: format!("@{file}"),
        legacy,
    })
}

#[cfg(test)]
pub fn lead_in_line() -> String {
    format!("@{GEMINI_RULES}")
}

fn tisty_lead(line: &str) -> bool {
    line.strip_prefix('@').is_some_and(|file| {
        file == GEMINI_RULES
            || file
                .strip_prefix(SHARED_GEMINI)
                .and_then(rule_stem)
                .is_some()
    })
}

pub fn memory_said(found: &agents::Found) -> bool {
    if found.assistant != "gemini" {
        return true;
    }
    std::fs::read_to_string(&found.at).map_or(true, |text| {
        text.lines()
            .map(|line| line.trim().trim_start_matches('\u{feff}'))
            .any(|line| !line.is_empty() && !tisty_lead(line))
    })
}

#[cfg(test)]
#[path = "agents_gated.rs"]
pub(crate) mod gated;

#[cfg(test)]
#[path = "agents_test.rs"]
mod tests;
