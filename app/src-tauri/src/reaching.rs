use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tisty_carrier::{Cloud, Hitch, Reach, Secrets, Shared, Tokens, policy};
use tisty_core::Paths;
use tisty_core::config::CloudAt;
pub use tisty_core::config::{GOOGLE, ONEDRIVE, WEBDAV};
use tisty_core::witness::{self, Fact, channel};

pub const KEPT_AS: &str = "refresh";

const POLICY_ASKED: &str = "cloud-policy-asked";
const POLICY_EVERY: Duration = Duration::from_secs(60 * 60);
const PATIENCE: Duration = Duration::from_secs(10);
// Folio's terms are a whole text, so the cloud's small signed word is no measure for them.
const FOLIO_FILE_AT_MOST: u64 = 512 * 1024;

// Built once per account and handed back, so Drive's listing outlives a command.
pub struct Reaching {
    paths: Paths,
    built: Mutex<Option<Built>>,
    why_not: Mutex<Option<String>>,
    keyed: Mutex<Option<Keyed>>,
    tried: Mutex<Option<(Locked, usize)>>,
    unsealed: Mutex<Option<(String, i64)>>,
    seed_of: Mutex<SeedKnown>,
}

#[derive(Default)]
struct SeedKnown {
    read: Option<(Option<tisty_share_proto::identity::Person>, usize)>,
    dropped: u64,
}

#[derive(Debug, Clone)]
pub struct Locked {
    pub at: CloudAt,
    pub cloud: String,
    pub named: String,
}

impl PartialEq for Locked {
    fn eq(&self, other: &Self) -> bool {
        self.at.same_account(&other.at) && self.cloud == other.cloud && self.named == other.named
    }
}

impl Eq for Locked {}

#[derive(Clone)]
pub struct Keyed {
    pub locked: Locked,
    pub key: tisty_share_proto::cloud::CloudKey,
}

struct Built {
    at: CloudAt,
    sealed: Option<Locked>,
    carrier: Shared,
    tokens: Arc<Tokens>,
}

impl Reaching {
    pub fn of(paths: &Paths) -> Self {
        Self {
            paths: paths.clone(),
            built: Mutex::new(None),
            why_not: Mutex::new(None),
            keyed: Mutex::new(None),
            tried: Mutex::new(None),
            unsealed: Mutex::new(None),
            seed_of: Mutex::default(),
        }
    }

    pub fn tried(&self) -> Option<(Locked, usize)> {
        self.tried.lock().ok()?.clone()
    }

    /// Whose seed this machine keeps, as last read with so many stores taken in; asked again once that changes.
    pub fn seed_of(&self, forebears: usize) -> Option<Option<tisty_share_proto::identity::Person>> {
        self.seed_of
            .lock()
            .ok()?
            .read
            .filter(|(_, known)| *known == forebears)
            .map(|(person, _)| person)
    }

    pub fn seed_drops(&self) -> u64 {
        self.seed_of.lock().map_or(0, |held| held.dropped)
    }

    /// Kept only if nothing was dropped since the read began, so a late read never hides a phrase just typed.
    pub fn seed_is(
        &self,
        person: Option<tisty_share_proto::identity::Person>,
        forebears: usize,
        began: u64,
    ) {
        if let Ok(mut held) = self.seed_of.lock()
            && held.dropped == began
        {
            held.read = Some((person, forebears));
        }
    }

    pub fn seed_dropped(&self) {
        if let Ok(mut held) = self.seed_of.lock() {
            held.read = None;
            held.dropped += 1;
        }
    }

    pub fn unsealed(&self) -> Option<(String, i64)> {
        self.unsealed.lock().ok()?.clone()
    }

    pub fn unsealed_is(&self, said: Option<(String, i64)>) {
        if let Ok(mut held) = self.unsealed.lock() {
            *held = said;
        }
    }

    pub fn tried_for(&self, locked: Option<(Locked, usize)>) {
        if let Ok(mut held) = self.tried.lock() {
            *held = locked;
        }
    }

    pub fn sealed(&self) -> Option<Locked> {
        self.keyed().map(|one| one.locked)
    }

    pub fn keyed(&self) -> Option<Keyed> {
        self.keyed.lock().ok()?.clone()
    }

    pub fn seal_with(&self, keyed: Option<Keyed>) {
        if let Ok(mut held) = self.keyed.lock() {
            *held = keyed;
        }
    }

    pub fn home_of(&self, at: &CloudAt) -> PathBuf {
        self.paths.cloud_home(&at.provider, &at.account)
    }

    pub fn why_not(&self) -> Option<String> {
        self.why_not.lock().ok().and_then(|held| held.clone())
    }

    pub fn apart(&self, at: &CloudAt) -> Option<Shared> {
        let home = self.home_of(at);
        tisty_carrier::off::away(|| cloud_of(&home, at, None))
            .ok()
            .map(|(carrier, _)| carrier)
    }

    // Handed out rather than let go here, so the caller can do it without holding the session.
    pub fn taken(&self) -> Option<Arc<Tokens>> {
        self.built.lock().ok()?.take().map(|was| was.tokens)
    }
}

impl Reach for Reaching {
    fn cloud(&self, at: &CloudAt) -> Option<Shared> {
        let keyed = self.keyed().filter(|one| one.locked.at.same_account(at));
        let sealed = keyed.as_ref().map(|one| one.locked.clone());
        let mut built = self.built.lock().ok()?;
        if let Some(was) = built.as_ref()
            && was.at.same_account(at)
            && was.sealed == sealed
        {
            return Some(was.carrier.clone());
        }
        let home = self.home_of(at);
        let made = tisty_carrier::off::away(|| cloud_of(&home, at, keyed.as_ref()));
        if let Ok(mut why) = self.why_not.lock() {
            *why = made.as_ref().err().cloned();
        }
        let (carrier, tokens) = made.ok()?;
        *built = Some(Built {
            at: at.clone(),
            sealed,
            carrier: carrier.clone(),
            tokens,
        });
        Some(carrier)
    }
}

pub fn offered() -> bool {
    !clouds().is_empty()
}

pub fn clouds() -> Vec<&'static str> {
    [GOOGLE, ONEDRIVE, WEBDAV]
        .into_iter()
        .filter(|one| offers(one))
        .collect()
}

pub fn offers(provider: &str) -> bool {
    match provider {
        GOOGLE => tisty_google::client().is_some(),
        ONEDRIVE => tisty_onedrive::client().is_some(),
        // The person brings the server and the password, so no build lacks what it needs.
        WEBDAV => true,
        _ => false,
    }
}

use tisty_session::reach::Reached;

pub fn plain_at(home: &Path, at: &CloudAt) -> Result<Arc<dyn tisty_carrier::Remote>, String> {
    tisty_carrier::off::away(|| remote_of(home, at)).map(|(remote, _)| remote)
}

fn cloud_of(
    home: &Path,
    at: &CloudAt,
    keyed: Option<&Keyed>,
) -> Result<(Shared, Arc<Tokens>), String> {
    let (inner, tokens) = remote_of(home, at)?;
    let remote: Arc<dyn tisty_carrier::Remote> = match keyed {
        Some(keyed) => match tisty_carrier::Sealed::opened(
            inner,
            keyed.key.clone(),
            &keyed.locked.cloud,
            &keyed.locked.named,
        ) {
            Some(sealed) => Arc::new(sealed),
            None => return Err("the key does not open the cloud the log names".to_string()),
        },
        None => inner,
    };
    Ok((Arc::new(Cloud::over(remote, home)), tokens))
}

fn remote_of(home: &Path, at: &CloudAt) -> Result<Reached, String> {
    let renew = tisty_session::reach::renew_of(&at.provider)?;
    let secrets = secrets_for(at).map_err(|e| format!("{e:?}"))?;
    tisty_session::reach::remote_of(home, at, secrets, renew, KEPT_AS)
}

// Google's tokens stay where 1.30 kept them, under the account alone; every later provider is named first.
fn scope_of(at: &CloudAt) -> String {
    match at.provider.as_str() {
        GOOGLE => at.account.clone(),
        // A WebDAV account is a whole address, too long and too loose to name a file or a keychain entry.
        WEBDAV => format!(
            "{WEBDAV}-{}",
            tisty_core::attach::printed(at.account.as_bytes())
        ),
        other => format!("{other}-{}", at.account),
    }
}

pub fn secrets_for(at: &CloudAt) -> Result<Arc<dyn Secrets>, Hitch> {
    secrets_in(Shelf::Tokens, &scope_of(at))
}

pub fn seed_secrets(scope: &str) -> Result<Arc<dyn Secrets>, Hitch> {
    secrets_in(Shelf::Seed, scope)
}

/// On Windows the seed sits apart from the tokens, so leaving takes every token and no seed nobody wrote down.
#[derive(Clone, Copy)]
pub enum Shelf {
    Tokens,
    Seed,
}

#[cfg(not(test))]
fn secrets_in(shelf: Shelf, scope: &str) -> Result<Arc<dyn Secrets>, Hitch> {
    use crate::platform::{Current, Vault};

    Current.secrets(shelf, scope)
}

// Tests keep tokens in memory, so none ever reaches the keychain of whoever runs them.
#[cfg(test)]
fn secrets_in(_: Shelf, scope: &str) -> Result<Arc<dyn Secrets>, Hitch> {
    Ok(Arc::new(InMemory(scope.to_string())))
}

#[cfg(test)]
static IN_MEMORY: Mutex<std::collections::BTreeMap<String, String>> =
    Mutex::new(std::collections::BTreeMap::new());

#[cfg(test)]
struct InMemory(String);

#[cfg(test)]
impl InMemory {
    fn kept() -> std::sync::MutexGuard<'static, std::collections::BTreeMap<String, String>> {
        IN_MEMORY
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

#[cfg(test)]
static READS: Mutex<std::collections::BTreeMap<String, usize>> =
    Mutex::new(std::collections::BTreeMap::new());

#[cfg(test)]
pub(crate) fn reads_of(scope: &str) -> usize {
    READS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .get(scope)
        .copied()
        .unwrap_or(0)
}

#[cfg(test)]
static UNREADABLE: Mutex<std::collections::BTreeSet<String>> =
    Mutex::new(std::collections::BTreeSet::new());

#[cfg(test)]
pub(crate) fn unreadable(scope: &str) {
    UNREADABLE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .insert(scope.to_string());
}

#[cfg(test)]
impl Secrets for InMemory {
    fn read(&self, key: &str) -> Result<Option<String>, Hitch> {
        if UNREADABLE
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .contains(&self.0)
        {
            return Err(Hitch::Broke("the keychain is locked".into()));
        }
        *READS
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .entry(self.0.clone())
            .or_default() += 1;
        Ok(Self::kept().get(&format!("{}/{key}", self.0)).cloned())
    }
    fn write(&self, key: &str, value: &str) -> Result<(), Hitch> {
        Self::kept().insert(format!("{}/{key}", self.0), value.to_string());
        Ok(())
    }
    fn forget(&self, key: &str) -> Result<(), Hitch> {
        Self::kept().remove(&format!("{}/{key}", self.0));
        Ok(())
    }
}

// Fixed when the release is built, like Google's ids: a build without it keeps the limits it ships with.
fn policy_key() -> Option<&'static str> {
    option_env!("TISTY_CLOUD_POLICY_KEY").filter(|key| !key.is_empty())
}

const POLICY_SPARE: &str = include_str!("../spare/cloud-policy.pub").trim_ascii();

pub fn heed(home: &Path, provider: &str, sources: &[String]) {
    let Some(key) = policy_key() else {
        return;
    };
    let trust = crate::update::Trust {
        pq: crate::update::feed_pq_keys(),
        ed: vec![key, POLICY_SPARE],
    };
    if !policy::ask_now(&home.join(POLICY_ASKED), POLICY_EVERY) {
        return;
    }
    let Some(asking) = crate::update::Asker::new() else {
        return;
    };
    let mut refused = None;
    for base in sources {
        let url = format!("{base}{}", crate::update::POLICY);
        let Some(said) = asking.fetch(&url) else {
            continue;
        };
        for (suffix, keys) in trust.signatures() {
            let Some(signed) = asking.fetch(&format!("{url}{suffix}")) else {
                continue;
            };
            let signature = String::from_utf8_lossy(&signed);
            match policy::accepted(home, &said, &signature, keys, provider) {
                Ok(_) => return,
                Err(why) => refused = Some(why),
            }
        }
    }
    if let Some(why) = refused {
        witness::warn(
            channel::CLOUD,
            "the signed word on the cloud was not taken, so the last one taken still stands",
            &[("why", Fact::Why(format!("{why:?}")))],
        );
    }
}

#[cfg(test)]
pub(crate) fn brought(url: &str) -> Option<Vec<u8>> {
    read_up_to(url, policy::READ_AT_MOST as u64)
}

pub(crate) fn brought_from_folio(url: &str) -> Option<Vec<u8>> {
    read_up_to(url, FOLIO_FILE_AT_MOST).filter(|held| held.len() as u64 <= FOLIO_FILE_AT_MOST)
}

// No redirect is followed and no more is read than what is asked for can weigh, whatever the answer says it holds.
fn read_up_to(url: &str, most: u64) -> Option<Vec<u8>> {
    let answer = reqwest::blocking::Client::builder()
        .timeout(PATIENCE)
        .redirect(reqwest::redirect::Policy::none())
        .user_agent(concat!("tisty/", env!("CARGO_PKG_VERSION")))
        .build()
        .ok()?
        .get(url)
        .send()
        .ok()?;
    if !answer.status().is_success() {
        return None;
    }
    let mut held = Vec::new();
    answer.take(most + 1).read_to_end(&mut held).ok()?;
    Some(held)
}

#[cfg(test)]
#[path = "reaching_test.rs"]
mod tests;
