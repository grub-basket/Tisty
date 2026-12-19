use std::path::{Path, PathBuf};

use tisty_platform::{Current, FileIdentity, Folders, Permissions, Roots};

use crate::{Error, Result, event::DeviceId};

pub const DATA_ENV: &str = "TISTY_DATA";
pub const CONFIG_ENV: &str = "TISTY_CONFIG";
pub const CACHE_ENV: &str = "TISTY_CACHE";
pub const PROFILE_ENV: &str = "TISTY_PROFILE";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Paths {
    data: PathBuf,
    config: PathBuf,
    cache: PathBuf,
    paired: bool,
}

impl Paths {
    pub fn resolve() -> Result<Self> {
        let under = profile();
        let told = |key| env_path(key).is_some();
        let (data, config, cache) = match [DATA_ENV, CONFIG_ENV, CACHE_ENV].map(env_path) {
            [Some(data), Some(config), Some(cache)] => (data, config, cache),
            [data, config, cache] => {
                let own = Current.defaults().ok_or(Error::NoHomeDirectory)?;
                (
                    data.unwrap_or(own.data),
                    config.unwrap_or(own.config),
                    cache.unwrap_or(own.cache),
                )
            }
        };
        Ok(Self {
            data: aside(data, under.as_deref()),
            config: aside(config, under.as_deref()),
            cache: aside(cache, under.as_deref()),
            paired: !told(DATA_ENV) || told(CONFIG_ENV),
        })
    }

    /// The store the person chose is the one at the platform's own place, however the path was
    /// arrived at: `TISTY_DATA` pointing right back at it does not make it somebody else's,
    /// while a sandbox or a temporary directory is nobody's list.
    pub fn the_persons_own(&self) -> bool {
        let Some(Roots { data: own, .. }) = Current.defaults() else {
            return false;
        };
        let settled = |at: &Path| at.canonicalize().unwrap_or_else(|_| at.to_path_buf());
        settled(&self.data) == settled(&own)
    }

    pub fn swept_on_leaving(&self) -> Vec<PathBuf> {
        let shared = Current
            .shared_home()
            .is_some_and(|root| self.config.starts_with(root));
        let mut swept = match shared {
            true => vec![self.cache.clone()],
            false => vec![self.config_file(), self.cache.clone()],
        };
        swept.extend(crate::witness::kept_files(self));
        swept.push(self.private().join("runs.json"));
        swept.push(self.drafts());
        swept.push(self.plugin_stores());
        // The week a folder's machines are taken up unchecked ends with whoever left, as it did in the cache.
        swept.push(self.data.join(crate::vouched::ADOPTING));
        swept
    }

    pub fn shims() -> Vec<PathBuf> {
        let Some(home) = Current.home() else {
            return Vec::new();
        };
        ["tisty-mcp", "tisty"]
            .iter()
            .map(|one| home.join(".local").join("bin").join(one))
            .filter(|at| at.symlink_metadata().is_ok_and(|it| !it.is_dir()))
            .collect()
    }

    pub fn new(data: impl Into<PathBuf>, config: impl Into<PathBuf>) -> Self {
        let config = config.into();
        Self {
            data: data.into(),
            cache: config.join("cache"),
            config,
            paired: true,
        }
    }

    pub fn of_one_install(&self) -> bool {
        self.paired
    }

    #[cfg(test)]
    pub(crate) fn unpaired_for_test(&mut self) {
        self.paired = false;
    }

    pub fn data(&self) -> &Path {
        &self.data
    }

    pub fn config(&self) -> &Path {
        &self.config
    }

    pub fn config_file(&self) -> PathBuf {
        self.config.join("config.toml")
    }

    pub fn private(&self) -> PathBuf {
        self.config.join("private")
    }

    pub fn plugin_stores(&self) -> PathBuf {
        self.private().join("addon-store")
    }

    /// This computer's unsaved task words: never in `data`, which travels to other computers.
    pub fn drafts(&self) -> PathBuf {
        self.private().join("drafts")
    }

    pub fn cache(&self) -> &Path {
        &self.cache
    }

    pub fn selection_file(&self) -> PathBuf {
        self.cache.join("selection.json")
    }

    pub fn stirred_file(&self) -> PathBuf {
        self.cache.join("stirred")
    }

    pub fn opened_file(&self) -> PathBuf {
        self.cache.join("opened.json")
    }

    pub fn store(&self) -> PathBuf {
        self.data.join("store")
    }

    pub fn device_dir(&self, device: &DeviceId) -> PathBuf {
        self.store().join(&device.0)
    }

    pub fn attachments(&self) -> PathBuf {
        self.data.join("attachments")
    }

    pub fn docs(&self) -> PathBuf {
        self.data.join("docs")
    }

    pub fn cloud_home(&self, provider: &str, account: &str) -> PathBuf {
        let plain = |said: &str| -> String {
            said.chars()
                .map(|one| match one.is_ascii_alphanumeric() || one == '_' {
                    true => one.to_ascii_lowercase(),
                    false => '-',
                })
                .collect()
        };
        let whole = crate::attach::printed(format!("{provider}\u{0}{account}").as_bytes());
        self.config.join("cloud").join(format!(
            "{}-{}-{}",
            plain(provider).chars().take(32).collect::<String>(),
            plain(account).chars().take(64).collect::<String>(),
            &whole[..12]
        ))
    }
}

pub use tisty_platform::{STORE_PACKAGE, under_windows_apps};

/// Only the window moves the store; the assistant's door uses whichever root exists.
pub fn settle_home() -> Option<crate::moving::Settled> {
    settle_home_telling(&mut |_, _| {})
}

static SETTLED: std::sync::OnceLock<Option<crate::moving::Settled>> = std::sync::OnceLock::new();

pub fn settle_home_telling(telling: crate::moving::Telling) -> Option<crate::moving::Settled> {
    if let Some(done) = SETTLED.get() {
        return done.clone();
    }
    let done = home_roots().map(|roots| crate::moving::settle_telling(&roots, telling));
    SETTLED.get_or_init(|| done).clone()
}

/// Whether this start has a store to move, so the window can say so while it does.
pub fn home_moves() -> bool {
    SETTLED.get().is_none() && home_roots().is_some_and(|roots| crate::moving::moves(&roots))
}

fn home_roots() -> Option<crate::moving::Roots> {
    if [DATA_ENV, CONFIG_ENV, CACHE_ENV]
        .iter()
        .any(|key| env_path(key).is_some())
        || profile().is_some()
    {
        return None;
    }
    let new = Current.shared_home()?;
    let real = Current.legacy_home()?;
    let private = match new.exists() {
        true => None,
        false => Current.store_home(real.parent()?),
    };
    Some(crate::moving::Roots { new, real, private })
}

pub fn ours_alone(at: &Path) -> std::io::Result<()> {
    Current.ours_alone(at)
}

pub fn key_alone(at: &Path) -> std::io::Result<()> {
    Current.key_alone(at)
}

/// The shared Windows home is kept to this account and hidden, once; a failure is said and retried.
pub fn home_set_aside(paths: &Paths) {
    let Some(home) = Current
        .shared_home()
        .filter(|home| paths.data().starts_with(home))
    else {
        return;
    };
    if let Err(why) = Current.tucked(&home) {
        not_set_aside(home, why);
    }
}

fn not_set_aside(home: PathBuf, why: std::io::Error) {
    crate::witness::warn(
        crate::witness::channel::STORE,
        "the folder holding this machine's store could not be hidden and kept to this account",
        &[
            ("at", crate::witness::Fact::Path(home)),
            ("why", crate::witness::Fact::Why(why.to_string())),
        ],
    );
}

pub fn as_written(at: &Path) -> String {
    std::fs::canonicalize(at)
        .unwrap_or_else(|_| at.to_path_buf())
        .display()
        .to_string()
}

pub fn told_apart(at: &Path) -> Option<String> {
    Current.told_apart(at)
}

pub fn told_of(at: &Path) -> String {
    match told_apart(at) {
        Some(one) => format!("{one}\n{}", at.display()),
        None => at.display().to_string(),
    }
}

fn a_mark(one: &str) -> bool {
    matches!(one.split_once(':'), Some((volume, at))
        if !volume.is_empty()
            && !at.is_empty()
            && [volume, at]
                .iter()
                .all(|one| one.bytes().all(|b| b.is_ascii_hexdigit())))
}

fn mark_and_path(kept: &str) -> (Option<&str>, &str) {
    match kept.split_once('\n') {
        Some((one, rest)) if a_mark(one.trim()) => (Some(one.trim()), rest.trim()),
        _ => (None, kept.trim()),
    }
}

pub fn is_the_one(kept: &str, at: &Path) -> bool {
    let (mark, _) = mark_and_path(kept);
    if let (Some(mark), Some(now)) = (mark, told_apart(at)) {
        return mark == now;
    }
    written_at(kept, at)
}

// A cloud drive can hand the same folder back under another mark, and only the store it holds says it is the same one.
pub fn same_folder(kept: &str, at: &Path, holds_our_store: bool) -> bool {
    is_the_one(kept, at) || (holds_our_store && written_at(kept, at))
}

fn written_at(kept: &str, at: &Path) -> bool {
    let (_, path) = mark_and_path(kept);
    !path.is_empty() && as_written(Path::new(path)) == as_written(at)
}

pub fn from_the_store() -> bool {
    std::env::current_exe().is_ok_and(|at| Current.from_the_store(&at))
}

/// Profiles are for building Tisty: a release keeps one home, so one Google account holds one token.
pub fn profile() -> Option<String> {
    if !cfg!(debug_assertions) {
        return None;
    }
    named(&std::env::var(PROFILE_ENV).ok()?)
}

fn named(raw: &str) -> Option<String> {
    let clean: String = raw
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .take(48)
        .collect();
    (!clean.is_empty()).then_some(clean)
}

fn aside(root: PathBuf, under: Option<&str>) -> PathBuf {
    match under {
        Some(name) => root.join("sandboxes").join(name),
        None => root,
    }
}

fn env_path(key: &str) -> Option<PathBuf> {
    std::env::var_os(key)
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
}

#[cfg(test)]
#[path = "paths_test.rs"]
mod tests;
