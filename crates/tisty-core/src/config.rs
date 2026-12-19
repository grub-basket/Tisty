use std::path::Path;

use serde::{Deserialize, Serialize};
use ulid::Ulid;

use crate::{
    Error, Result,
    event::DeviceId,
    paths::Paths,
    store,
    witness::{self, Fact, channel},
};

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "lowercase", tag = "how", content = "at")]
pub enum Sync {
    Local,
    Folder(std::path::PathBuf),
    Cloud(CloudAt),
    /// A way a later build knows and this one does not. Kept exactly as it was read: refusing
    /// it would stop this build opening at all, and dropping it would take the choice away.
    #[serde(untagged)]
    Unknown(toml::Value),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CloudAt {
    pub provider: String,
    /// The provider's own id for the account, which outlives a change of address.
    pub account: String,
    pub email: String,
}

pub const GOOGLE: &str = "google";
pub const ONEDRIVE: &str = "onedrive";
pub const WEBDAV: &str = "webdav";
pub const GOOGLE_SHOWN: &str = "Google Drive";
pub const ONEDRIVE_SHOWN: &str = "OneDrive";
pub const WEBDAV_SHOWN: &str = "WebDAV";

/// The provider as a person reads it; one this build does not know is named by its own id.
pub fn shown_of(provider: &str) -> &str {
    match provider {
        GOOGLE => GOOGLE_SHOWN,
        ONEDRIVE => ONEDRIVE_SHOWN,
        WEBDAV => WEBDAV_SHOWN,
        other => other,
    }
}

const LATER_CLOUDS: [&str; 2] = [ONEDRIVE, WEBDAV];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bound<'a> {
    Cloud {
        provider: &'static str,
        email: &'a str,
    },
    Folder(&'a str),
    Alone,
}

/// Where a moved word says the machine went; a later cloud reads as a folder named after it, as 1.30 sees it.
pub fn bound(to: &str) -> Bound<'_> {
    match to.split_once(':') {
        Some(("cloud", email)) => Bound::Cloud {
            provider: GOOGLE,
            email,
        },
        Some(("folder", named)) => LATER_CLOUDS
            .iter()
            .find_map(|provider| {
                let email = named
                    .strip_prefix(shown_of(provider))?
                    .strip_prefix(" · ")?;
                // An account with no address, one signed in by phone, is written with none after the dot.
                (email.is_empty() || addressed(email)).then_some(Bound::Cloud { provider, email })
            })
            .unwrap_or(Bound::Folder(named)),
        _ => Bound::Alone,
    }
}

fn addressed(email: &str) -> bool {
    email.contains('@') && !email.contains(['/', '\\', ' '])
}

impl CloudAt {
    // The provider's id for the account outlives a change of address, so the email never decides.
    pub fn same_account(&self, other: &CloudAt) -> bool {
        self.provider == other.provider && self.account == other.account
    }

    pub fn shown(&self) -> &str {
        shown_of(&self.provider)
    }

    // 1.30 reads any `cloud:` as Google Drive, so a later provider is told as a folder named after it.
    pub fn word(&self) -> String {
        match self.provider.as_str() {
            GOOGLE => format!("cloud:{}", self.email),
            _ => match addressed(&self.email) {
                true => format!("folder:{} · {}", self.shown(), self.email),
                false => format!("folder:{} · ", self.shown()),
            },
        }
    }
}

impl Sync {
    pub fn cloud(at: CloudAt) -> Self {
        Self::Cloud(at)
    }

    pub fn folder(at: impl Into<std::path::PathBuf>) -> Self {
        Self::Folder(at.into())
    }

    pub fn alone() -> Self {
        Self::Local
    }

    pub fn place(&self) -> Option<&Path> {
        match self {
            Self::Folder(at) => Some(at),
            Self::Local | Self::Cloud(_) | Self::Unknown(_) => None,
        }
    }

    pub fn shares(&self) -> bool {
        self.place().is_some()
    }

    /// As every machine there names it alike: a folder's path differs from one machine to the next.
    pub fn named_alike(&self) -> String {
        match self {
            Self::Cloud(at) => format!("cloud:{}:{}", at.provider, at.account),
            Self::Folder(_) => "folder".to_string(),
            Self::Local | Self::Unknown(_) => "alone".to_string(),
        }
    }

    /// How it syncs, by kind alone, for a report: never a folder, an account or an address.
    pub fn kind_said(&self) -> String {
        match self {
            Self::Local => "this machine alone".into(),
            Self::Folder(_) => "a shared folder".into(),
            Self::Cloud(at) if at.provider.bytes().all(|one| one.is_ascii_lowercase()) => {
                format!("cloud {}", shown_of(&at.provider))
            }
            Self::Cloud(_) => "a cloud".into(),
            Self::Unknown(_) => "a way this build does not know".into(),
        }
    }

    pub fn leaving(&self) -> Leaving {
        match self {
            Self::Local => Leaving::Free,
            Self::Folder(_) => Leaving::Place,
            Self::Cloud(_) => Leaving::Cloud,
            Self::Unknown(_) => Leaving::Later,
        }
    }

    pub fn remembered(&self) -> Option<Was> {
        match self {
            Self::Local => None,
            Self::Folder(at) => Some(Was::Folder(at.clone())),
            Self::Cloud(at) => Some(Was::Cloud(at.clone())),
            Self::Unknown(raw) => Some(Was::Later(raw.clone())),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Leaving {
    Free,
    Place,
    /// Only through the move that first brings everything here (C-6), never by choosing another way.
    Cloud,
    Later,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Was {
    Folder(std::path::PathBuf),
    Cloud(CloudAt),
    Later(toml::Value),
}

/// Stamped by its restore, so one a later restore left standing no longer matches.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PutAway {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub restored_at: Option<jiff::Timestamp>,
    pub way: toml::Value,
}

impl Was {
    pub fn folder(&self) -> Option<&Path> {
        match self {
            Self::Folder(at) => Some(at),
            Self::Cloud(_) | Self::Later(_) => None,
        }
    }

    pub fn is_later(&self) -> bool {
        matches!(self, Self::Later(_))
    }
}

fn has_more_than_how_and_at(raw: &toml::Value) -> bool {
    raw.as_table()
        .is_some_and(|table| table.keys().any(|key| key != "how" && key != "at"))
}

/// A way this build has a name for and cannot make sense of is broken, not new, and saying so
/// out loud is the old behaviour worth keeping: only a name it has never heard is kept aside.
impl<'de> Deserialize<'de> for Sync {
    fn deserialize<D: serde::Deserializer<'de>>(one: D) -> std::result::Result<Self, D::Error> {
        use serde::de::Error;
        let raw = toml::Value::deserialize(one)?;
        match raw.get("how").and_then(toml::Value::as_str) {
            Some("local") => Ok(Self::Local),
            // What a later build adds to a folder is kept whole, not dropped on the next save.
            Some("folder") if has_more_than_how_and_at(&raw) => Ok(Self::Unknown(raw)),
            Some("folder") => raw
                .get("at")
                .and_then(toml::Value::as_str)
                .map(|at| Self::Folder(at.into()))
                .ok_or_else(|| D::Error::custom("syncing with a folder and no folder named")),
            Some("cloud") if has_more_than_how_and_at(&raw) => Ok(Self::Unknown(raw)),
            Some("cloud") => Ok(cloud_at(&raw)),
            _ => Ok(Self::Unknown(raw)),
        }
    }
}

// A cloud named any other way than this build writes it is a later build's, kept whole and never refused.
fn cloud_at(raw: &toml::Value) -> Sync {
    raw.get("at")
        .and_then(|at| at.clone().try_into::<CloudAt>().ok())
        .map_or_else(|| Sync::Unknown(raw.clone()), Sync::Cloud)
}

fn said_once(named: &str) -> bool {
    static SAID: std::sync::Mutex<Option<std::collections::BTreeSet<String>>> =
        std::sync::Mutex::new(None);
    let mut held = SAID.lock().unwrap_or_else(|e| e.into_inner());
    held.get_or_insert_with(Default::default)
        .insert(named.to_string())
}

impl Config {
    pub fn muted(&self) -> &[String] {
        self.quiet.as_deref().unwrap_or_default()
    }

    pub fn asks_open_task(&self) -> bool {
        self.asks_open_task != Some(false)
    }

    pub fn turn_hooks(&self) -> bool {
        self.turn_hooks != Some(false)
    }

    pub fn skill_use(&self) -> bool {
        self.skill_use != Some(false)
    }

    pub fn history_days(&self) -> u32 {
        crate::history::days_kept(self.history_days)
    }

    // A task's page holds what a document does, so a file is taken up to the same ceiling on either.
    pub fn copies_up_to(&self) -> u64 {
        crate::attach::COPIED_IN_DOC
    }

    /// Without a shared folder there is nowhere else, whatever the setting says.
    pub fn holds(&self) -> Holds {
        match self.sync.as_ref().is_some_and(Sync::shares) {
            true => self.holds.unwrap_or_default(),
            false => Holds::Everywhere,
        }
    }

    /// Below it everything travels as it always did.
    pub fn only_shared_above(&self) -> u64 {
        crate::attach::COPIED_UP_TO
    }

    pub fn once_shared(&self) -> Option<Was> {
        match (&self.shared_was, &self.shared_was_later) {
            (Some(at), _) => Some(Was::Folder(at.clone())),
            (None, Some(put)) if put.restored_at == self.restored_at => {
                match put.way.clone().try_into::<Sync>() {
                    Ok(Sync::Cloud(at)) => Some(Was::Cloud(at)),
                    _ => Some(Was::Later(put.way.clone())),
                }
            }
            (None, _) => None,
        }
    }

    pub fn remember_shared(&mut self, was: Option<Was>) {
        (self.shared_was, self.shared_was_later) = match was {
            Some(Was::Folder(at)) => (Some(at), None),
            Some(Was::Cloud(at)) => (
                None,
                toml::Value::try_from(Sync::Cloud(at))
                    .ok()
                    .map(|way| PutAway {
                        restored_at: self.restored_at,
                        way,
                    }),
            ),
            Some(Was::Later(way)) => (
                None,
                Some(PutAway {
                    restored_at: self.restored_at,
                    way,
                }),
            ),
            None => (None, None),
        };
    }

    pub fn shares(&self) -> bool {
        self.sync.as_ref().is_some_and(Sync::shares)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Closing {
    Hide,
    Quit,
}

/// The look the person chose; absent, the window follows the computer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    Light,
    Dark,
}

impl std::str::FromStr for Theme {
    type Err = ();

    fn from_str(said: &str) -> std::result::Result<Self, ()> {
        match said {
            "light" => Ok(Self::Light),
            "dark" => Ok(Self::Dark),
            _ => Err(()),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Calendar {
    Google,
    Outlook,
    OutlookWork,
    Apple,
}

impl std::str::FromStr for Calendar {
    type Err = ();

    fn from_str(said: &str) -> std::result::Result<Self, ()> {
        match said {
            "google" => Ok(Self::Google),
            "outlook" => Ok(Self::Outlook),
            "outlook-work" => Ok(Self::OutlookWork),
            "apple" => Ok(Self::Apple),
            _ => Err(()),
        }
    }
}

/// Where a large attachment lives once there is a shared folder to keep it in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Holds {
    Everywhere,
    Mine,
    #[default]
    Shared,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Config {
    pub device_id: DeviceId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inst: Option<String>,
    /// A second writer on this machine, for whatever files tasks on your behalf. Its own
    /// directory keeps undo apart: this machine never undoes what the agent wrote.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent_id: Option<DeviceId>,
    /// The agent this machine has already spoken for in its own history, so it is said once.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent_vouched: Option<DeviceId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub called: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub locale: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub editor: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub opened_by: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on_close: Option<Closing>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub theme: Option<Theme>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub backed_up_at: Option<jiff::Timestamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub restored_at: Option<jiff::Timestamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shared_was: Option<std::path::PathBuf>,
    /// Beside `shared_was`, never in it: every build since 1.24 reads that key as a path.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shared_was_later: Option<PutAway>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sync: Option<Sync>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub synced_at: Option<jiff::Timestamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub heard_at: Option<jiff::Timestamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quiet: Option<Vec<String>>,
    /// Plugins from outside Tisty may load on this computer. Off unless the person turns it on here.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plugins_community: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checked_at: Option<jiff::Timestamp>,
    /// What the last look found. Kept so that closing the window does not take the offer with it:
    /// the check only runs once a day, and without this the notice would vanish until tomorrow.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub found_version: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub found_in_the_shop: Option<bool>,
    /// The last look that got an answer; `checked_at` also marks a look nobody answered.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub update_heard_at: Option<jiff::Timestamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attach_up_to: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub holds: Option<Holds>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guide: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sown: Option<bool>,
    /// Asked for, never arrived at: a copy is only ever walked onto the candidates' track by
    /// somebody saying so here, and a manifest cannot do it on its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub candidates: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auto_updates: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auto_tried: Option<String>,
    /// Off only once somebody says so: a copy looks for updates on its own until then.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub update_look: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub update_source: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub update_feeds: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub update_published: Option<jiff::Timestamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub here_since: Option<jiff::Timestamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asked_for_a_star: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asked_to_wire: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asked_to_wake: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub urgent: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub calendar: Option<Calendar>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub knock_heard: Option<jiff::Timestamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub door_chosen: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quick_keys: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub idea_keys: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tags_read: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dressed: Option<bool>,
    /// The place's history this machine took without asking, so it never takes that one again on its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub took_quietly: Option<String>,
    /// The fingerprint whose phrase was typed back here, so a phrase changed since is asked for again.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phrase_confirmed: Option<String>,
    /// The cloud whose key another machine handed this one, so the keychain is asked only for a key that is there.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key_handed: Option<String>,
    /// Only `Some(false)` is ever written: an answer asks about the open task unless the person said no.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asks_open_task: Option<bool>,
    /// Read raw by `tisty hook`, which runs on every edit; only `Some(false)` is written.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub turn_hooks: Option<bool>,
    /// Read raw by `tisty hook` and the MCP, which count each skill used; only `Some(false)` is written.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skill_use: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub relay: Option<crate::relay::record::Consent>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub relay_wiped_by: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub history_days: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tips_seen: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tip_shown_at: Option<jiff::Timestamp>,
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub tips_ok: std::collections::BTreeMap<String, jiff::Timestamp>,
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub homes: std::collections::BTreeMap<String, crate::machine::Home>,
    /// What a later build wrote and this one has no name for. Serde drops what it cannot name
    /// and `save` writes the struct whole, so without this one run of an older build erases it.
    /// Last, because a table in TOML swallows every key that follows it.
    #[serde(flatten)]
    pub rest: toml::Table,
}

impl Config {
    pub fn load_or_init(paths: &Paths) -> Result<Self> {
        if let Some(existing) = Self::load(&paths.config_file())? {
            if !store::is_device_name(&existing.device_id.0) && said_once(&existing.device_id.0) {
                witness::error(
                    channel::CONFIG,
                    "this machine is named in a way a device directory cannot be, so its history travels nowhere",
                    &[("at", Fact::Id(existing.device_id.0.clone()))],
                );
            }
            return Ok(existing);
        }

        let config = Self {
            device_id: DeviceId(new_device_id()),
            inst: crate::machine::here(),
            agent_id: None,
            agent_vouched: None,
            called: None,
            locale: None,
            editor: None,
            quiet: None,
            plugins_community: None,
            checked_at: None,
            found_version: None,
            found_in_the_shop: None,
            update_heard_at: None,
            attach_up_to: None,
            holds: None,
            opened_by: None,
            on_close: None,
            theme: None,
            backed_up_at: None,
            restored_at: None,
            shared_was: None,
            shared_was_later: None,
            sync: None,
            synced_at: None,
            heard_at: None,
            guide: None,
            sown: Some(false),
            candidates: None,
            auto_updates: None,
            auto_tried: None,
            update_look: None,
            update_source: None,
            update_feeds: None,
            update_published: None,
            here_since: Some(jiff::Timestamp::now()),
            asked_for_a_star: None,
            asked_to_wire: None,
            asked_to_wake: None,
            urgent: None,
            calendar: None,
            knock_heard: None,
            door_chosen: None,
            quick_keys: None,
            idea_keys: None,
            tags_read: None,
            dressed: None,
            took_quietly: None,
            phrase_confirmed: None,
            key_handed: None,
            asks_open_task: None,
            turn_hooks: None,
            skill_use: None,
            relay: None,
            relay_wiped_by: None,
            history_days: None,
            tips_seen: None,
            tip_shown_at: None,
            tips_ok: std::collections::BTreeMap::new(),
            homes: std::collections::BTreeMap::new(),
            rest: toml::Table::new(),
        };
        config.save(paths)?;
        Ok(config)
    }

    pub fn load(file: &Path) -> Result<Option<Self>> {
        let mut read = Self::read(file)?;
        if let Some(config) = read.as_mut()
            && crate::machine::settled(config, crate::machine::here().as_deref())
            && let Err(why) = toml::to_string_pretty(config)
                .map_err(Error::from)
                .and_then(|text| store::write_atomic(file, text.as_bytes()))
        {
            witness::warn(
                channel::CONFIG,
                "this computer's name could not be saved, and is worked out again next time",
                &[("why", Fact::Why(why.to_string()))],
            );
        }
        Ok(read)
    }

    fn read(file: &Path) -> Result<Option<Self>> {
        match std::fs::read_to_string(file) {
            Ok(text) => {
                let mut config: Self = toml::from_str(&text)?;
                config.sown.get_or_insert(true);
                Ok(Some(config))
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(Error::Io(e)),
        }
    }

    pub fn save(&self, paths: &Paths) -> Result<()> {
        std::fs::create_dir_all(paths.config())?;
        if let Err(e) = crate::paths::ours_alone(paths.config()) {
            witness::warn(
                channel::CONFIG,
                "config folder not made private",
                &[
                    ("at", Fact::Path(paths.config().to_path_buf())),
                    ("why", Fact::Why(e.to_string())),
                ],
            );
        }
        store::write_atomic(
            &paths.config_file(),
            toml::to_string_pretty(self)?.as_bytes(),
        )
    }
}

const TREES: [&str; 64] = [
    "abeto",
    "acacia",
    "alamo",
    "alerce",
    "algarrobo",
    "aliso",
    "almendro",
    "arce",
    "arrayan",
    "avellano",
    "azahar",
    "boj",
    "brezo",
    "cactus",
    "canelo",
    "carrasco",
    "castano",
    "cedro",
    "cerezo",
    "cipres",
    "ciruelo",
    "coihue",
    "drago",
    "encina",
    "enebro",
    "espino",
    "eucalipto",
    "fresno",
    "ginkgo",
    "granado",
    "haya",
    "helecho",
    "hiedra",
    "higuera",
    "jacaranda",
    "jazmin",
    "laurel",
    "lavanda",
    "lentisco",
    "lila",
    "madrono",
    "magnolio",
    "manzano",
    "membrillo",
    "menta",
    "mirto",
    "moral",
    "musgo",
    "nogal",
    "olivo",
    "olmo",
    "orquidea",
    "palmera",
    "peral",
    "pino",
    "quillay",
    "roble",
    "romero",
    "salvia",
    "sauce",
    "tejo",
    "tomillo",
    "trebol",
    "yuca",
];

pub fn nicknamed(device: &str) -> String {
    use sha2::{Digest, Sha256};
    let said = Sha256::digest(device.as_bytes());
    let word = TREES[(said[0] as usize) % TREES.len()];
    let number = (u16::from(said[1]) * 100 / 256) + 1;
    format!("{word} {number}")
}

pub fn new_device_id() -> String {
    let ulid = Ulid::generate().to_string().to_lowercase();
    format!("dev_{}", &ulid[ulid.len() - 8..])
}

#[cfg(test)]
#[path = "config_test.rs"]
mod tests;
