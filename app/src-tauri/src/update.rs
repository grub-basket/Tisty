use std::io::Read;

use tisty_core::witness::{self, Fact, channel};

use crate::platform::{Current, Updates};

// Every base serves the same signed files; the domains hand the request on to GitHub.
pub const OURS: [&str; 3] = [
    "https://www.tisty.app/update/",
    "https://rgment.dev/update/tisty/",
    RAW,
];
pub const RAW: &str = "https://raw.githubusercontent.com/rgdevment/Tisty/manifest/";
const MANIFEST: &str = "release-manifest.json";
pub const LATEST: &str = "latest.json";
pub const CANDIDATE: &str = "candidate.json";
pub const POLICY: &str = "cloud.json";
const ANNOUNCED_AT_MOST: usize = 4;
const BASE_AT_MOST: usize = 256;
/// Market and language are fixed, so the request says nothing of the person making it.
const CATALOG: &str =
    "https://displaycatalog.mp.microsoft.com/v7.0/products/9PGVWXD8X93N?market=US&languages=en-US";
/// The name the Store gives the architecture this copy was built for.
const STORE_ARCH: &str = if cfg!(target_arch = "aarch64") {
    "arm64"
} else {
    "x64"
};
const PATIENCE: std::time::Duration = std::time::Duration::from_secs(5);
const REACHING: std::time::Duration = std::time::Duration::from_secs(3);
// A lost domain may hang rather than refuse, and a look walks several of them.
const A_LOOK_AT_MOST: std::time::Duration = std::time::Duration::from_secs(20);
const APART: jiff::SignedDuration = jiff::SignedDuration::from_hours(24);

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Route {
    Store,
    Brew,
    Download,
}

impl Route {
    pub const fn code(self) -> &'static str {
        match self {
            Route::Store => "store",
            Route::Brew => "brew",
            Route::Download => "download",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Kept {
    pub route: Route,
}

impl Kept {
    const fn plain(route: Route) -> Self {
        Self { route }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Ready {
    pub version: String,
    pub route: Route,
    pub installs: bool,
    pub coming: Option<Coming>,
}

/// Why a Store copy can only wait, which decides what it can honestly be told.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Coming {
    Queued,
    Paused,
    NotYet,
}

/// How a look came about: on its own when left out, asked for, or pressed for by a person.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Look {
    Now,
    Pressed,
}

pub fn on_its_way(version: Option<&str>, coming: Coming) -> Ready {
    Ready {
        version: version.unwrap_or_default().to_string(),
        route: Route::Store,
        installs: false,
        coming: Some(coming),
    }
}

/// The number the manifest publishes, read by a copy the Store keeps. It says a newer one exists,
/// which is a different question from whether the Store will hand it over today.
pub fn published(now: &str, manifest: &str, wants: Option<bool>) -> Option<String> {
    let here: semver::Version = now.parse().ok()?;
    let read: Manifest = serde_json::from_str(manifest).ok()?;
    let best: semver::Version = read.latest.parse().ok()?;
    if !tracking(now, wants) && !best.pre.is_empty() {
        return None;
    }
    (best > here).then(|| best.to_string())
}

pub const fn self_installs(route: Route) -> bool {
    matches!(route, Route::Brew | Route::Download)
}

/// The plugin fetches whatever address the feed names, and follows any redirect it is handed.
const HANDED_TO: [&str; 2] = [
    "release-assets.githubusercontent.com",
    "objects.githubusercontent.com",
];
const HOPS: usize = 3;

fn plain_https(at: &url::Url) -> bool {
    at.scheme() == "https"
        && at.port().is_none()
        && at.username().is_empty()
        && at.password().is_none()
}

// Owner and repository are left free so a rename strands nobody; the signed version holds the rest.
pub fn ours(url: &str, version: &str) -> bool {
    let tag = format!("v{version}");
    let Ok(at) = url.parse::<url::Url>() else {
        return false;
    };
    if !plain_https(&at)
        || at.host_str() != Some("github.com")
        || at.query().is_some()
        || at.fragment().is_some()
    {
        return false;
    }
    let Some(parts) = at.path_segments() else {
        return false;
    };
    matches!(
        parts.collect::<Vec<_>>().as_slice(),
        [owner, repo, "releases", "download", said, file]
            if !owner.is_empty()
                && !repo.is_empty()
                && *said == tag
                && !file.is_empty()
    )
}

pub fn hop(at: &url::Url) -> bool {
    plain_https(at) && at.host_str().is_some_and(|host| HANDED_TO.contains(&host))
}

fn redirects() -> reqwest::redirect::Policy {
    reqwest::redirect::Policy::custom(|attempt| {
        if attempt.previous().len() > HOPS {
            attempt.error("the download was handed on too many times")
        } else if hop(attempt.url()) {
            attempt.follow()
        } else {
            attempt.error("the download was handed on to a host releases are not served from")
        }
    })
}

/// The feed's host answers without a redirect, so fencing every request costs it nothing.
pub fn fenced(
    building: tauri_plugin_updater::UpdaterBuilder,
) -> tauri_plugin_updater::UpdaterBuilder {
    building.configure_client(|client| client.redirect(redirects()))
}

/// Where to look for the version being offered, in the order to try. A candidate is looked for
/// among the candidates, and then among the stable releases — because the release that retires a
/// candidate takes its channel away with it, and a copy still holding that offer would otherwise
/// meet a refusal from the network rather than an answer. The stable channel does not have the
/// version it was promised either, so what it is told is that the offer is gone.
pub fn feeds_for(version: &str) -> Vec<&'static str> {
    match version.parse::<semver::Version>() {
        Ok(said) if !said.pre.is_empty() => vec![CANDIDATE, LATEST],
        _ => vec![LATEST],
    }
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct Manifest {
    latest: String,
    #[serde(default)]
    latest_prerelease: Option<String>,
    #[serde(default)]
    published: Option<jiff::Timestamp>,
    #[serde(default)]
    feeds: Option<Vec<String>>,
}

/// Which track a copy is on. Nobody having said is not the same as somebody having said no: a
/// candidate that was installed by hand goes on being offered candidates until its owner says
/// otherwise, and saying otherwise is what walks it back to the stable track.
pub fn tracking(now: &str, wants: Option<bool>) -> bool {
    wants.unwrap_or_else(|| {
        now.parse::<semver::Version>()
            .is_ok_and(|here| !here.pre.is_empty())
    })
}

pub fn newer(now: &str, manifest: &str, kept: Kept, wants: Option<bool>) -> Option<Ready> {
    if kept.route == Route::Store {
        return None;
    }
    let here: semver::Version = now.parse().ok()?;
    let read: Manifest = serde_json::from_str(manifest).ok()?;

    let mut best: semver::Version = read.latest.parse().ok()?;
    // A stable copy stays on the stable track whatever the manifest says, so a hostile one cannot
    // walk it onto a less-tested build. Asking for the candidates is the one way across, and it is
    // asked for here, not out there.
    let tracking = tracking(now, wants);
    if !tracking && !best.pre.is_empty() {
        return None;
    }
    if tracking
        && let Some(said) = read.latest_prerelease.as_deref()
        && let Ok(candidate) = said.parse::<semver::Version>()
        && candidate > best
    {
        best = candidate;
    }

    (best > here).then(|| offered(best.to_string(), kept))
}

fn offered(version: String, kept: Kept) -> Ready {
    Ready {
        version,
        route: kept.route,
        installs: self_installs(kept.route) && !from_a_mount(),
        coming: None,
    }
}

/// The one offer a Store copy can take from here; any number on it comes from elsewhere.
pub fn from_the_shop(version: Option<&str>) -> Ready {
    Ready {
        version: version.unwrap_or_default().to_string(),
        route: Route::Store,
        installs: true,
        coming: None,
    }
}

/// What the last look found, so closing the window does not take the offer away with it. The copy
/// may have moved between a download and a cask since, so where it stands is read again — and so
/// may the track it is on, which is why the rule is applied here too rather than trusted to
/// whatever was true when the answer was written down.
pub fn remembered(now: &str, said: Option<&str>, kept: Kept, wants: Option<bool>) -> Option<Ready> {
    if kept.route == Route::Store {
        return None;
    }
    let here: semver::Version = now.parse().ok()?;
    let kept_version: semver::Version = said?.parse().ok()?;

    if !tracking(now, wants) && !kept_version.pre.is_empty() {
        return None;
    }

    (kept_version > here).then(|| offered(kept_version.to_string(), kept))
}

pub fn alone_failed(now: &str, tried: Option<&str>, found: Option<&str>) -> Option<String> {
    tried
        .filter(|one| found == Some(*one) && later(now, one))
        .map(str::to_owned)
}

pub fn still_offered(kept: &str, now: &str, found: Option<&str>) -> bool {
    let (Ok(kept_version), Ok(here)) = (
        kept.parse::<semver::Version>(),
        now.parse::<semver::Version>(),
    ) else {
        return false;
    };
    found == Some(kept) && kept_version > here
}

/// A clock put back leaves the last look in the future, and a copy that only counts forward from
/// it would wait out the difference before ever looking again.
pub fn due(last: Option<jiff::Timestamp>, now: jiff::Timestamp) -> bool {
    last.is_none_or(|at| at > now || now.duration_since(at) >= APART)
}

pub fn route() -> Kept {
    chosen(std::env::current_exe().ok().as_deref(), |at| at.is_dir())
}

pub fn from_a_mount() -> bool {
    Current.mounted(std::env::current_exe().ok().as_deref())
}

/// The plugin names the platform after the architecture the binary was built for, and a copy
/// running under Rosetta would ask for Intel on a machine that is not. Only an Apple Silicon Mac
/// can be translating, so a translated copy asks for the native build and comes out of the update
/// as it.
pub fn platform(translated: bool) -> Option<&'static str> {
    translated.then_some("darwin-aarch64")
}

const PREFIXES: [&str; 2] = ["/opt/homebrew", "/usr/local"];
const CASKS: [&str; 2] = ["tisty", "tisty-beta"];

fn chosen(running: Option<&std::path::Path>, there: impl Fn(&std::path::Path) -> bool) -> Kept {
    if running.is_some_and(tisty_core::paths::under_windows_apps) {
        return Kept::plain(Route::Store);
    }

    let brewed = CASKS.iter().any(|package| {
        PREFIXES
            .iter()
            .any(|root| there(std::path::Path::new(&format!("{root}/Caskroom/{package}"))))
    });
    Kept::plain(if brewed { Route::Brew } else { Route::Download })
}

const FEED_SPARE: &str = include_str!("../spare/feed.pub").trim_ascii();
const UPDATER_SPARE: &str = include_str!("../spare/updater.pub").trim_ascii();

pub fn feed_key() -> Option<&'static str> {
    option_env!("TISTY_FEED_KEY").filter(|key| !key.is_empty())
}

pub fn feed_keys() -> Option<[&'static str; 2]> {
    feed_key().map(|key| [key, FEED_SPARE])
}

pub fn feed_pq_keys() -> Vec<&'static str> {
    [
        option_env!("TISTY_FEED_PQ_KEY"),
        option_env!("TISTY_FEED_PQ_KEY_SPARE"),
    ]
    .into_iter()
    .flatten()
    .filter(|key| !key.is_empty())
    .collect()
}

/// The keys a feed file may answer to: SLH-DSA in `.minisig2` first, then Ed25519 in `.sig`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Trust<'a> {
    pub pq: Vec<&'a str>,
    pub ed: Vec<&'a str>,
}

impl Trust<'static> {
    pub fn of_this_build() -> Option<Self> {
        let trust = Trust {
            pq: feed_pq_keys(),
            ed: feed_keys().map(Vec::from).unwrap_or_default(),
        };
        (!trust.pq.is_empty() || !trust.ed.is_empty()).then_some(trust)
    }
}

impl Trust<'_> {
    pub fn signatures(&self) -> impl Iterator<Item = (&'static str, &[&str])> {
        [(PQ_SIGNATURE, &self.pq), (ED_SIGNATURE, &self.ed)]
            .into_iter()
            .filter(|(_, keys)| !keys.is_empty())
            .map(|(suffix, keys)| (suffix, keys.as_slice()))
    }
}

pub const PQ_SIGNATURE: &str = ".minisig2";
pub const ED_SIGNATURE: &str = ".sig";

pub fn trusted(said: &[u8], signature: &[u8], keys: &[&str], name: &str) -> bool {
    std::str::from_utf8(signature)
        .is_ok_and(|signature| tisty_carrier::policy::signed_as(said, signature, keys, name))
}

fn key_id(file: &str) -> Option<[u8; 8]> {
    use base64::Engine;
    let line = file.lines().nth(1)?;
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(line.trim())
        .ok()?;
    bytes.get(2..10)?.try_into().ok()
}

fn key_id_of(encoded: &str) -> Option<[u8; 8]> {
    use base64::Engine;
    let file = base64::engine::general_purpose::STANDARD
        .decode(encoded.trim())
        .ok()?;
    key_id(std::str::from_utf8(&file).ok()?)
}

pub fn updater_key(signature: &str) -> Option<&'static str> {
    updater_key_among(signature, UPDATER_SPARE)
}

fn updater_key_among<'a>(signature: &str, spare: &'a str) -> Option<&'a str> {
    let signer = key_id_of(signature)?;
    (key_id_of(spare) == Some(signer)).then_some(spare)
}

fn named(url: &str) -> &str {
    let file = url.rsplit('/').next().unwrap_or(url);
    file.split('?').next().unwrap_or(file)
}

pub enum Heard {
    Nothing,
    Unsigned,
    Said(Accepted),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Accepted {
    pub said: String,
    pub published: Option<jiff::Timestamp>,
    pub feeds: Option<Vec<String>>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Standing {
    pub own: Option<String>,
    pub announced: Vec<String>,
    pub newest: Option<jiff::Timestamp>,
}

impl Standing {
    pub fn sources(&self) -> Vec<String> {
        let chain = self
            .own
            .iter()
            .map(String::as_str)
            .chain(OURS)
            .chain(self.announced.iter().map(String::as_str));
        let mut all: Vec<String> = Vec::new();
        for one in chain.filter_map(base) {
            if !all.contains(&one) {
                all.push(one);
            }
        }
        all
    }

    // Raw first: with the chain's order, a lost domain replaying an old policy would hold back the remote switch.
    pub fn policy_sources(&self) -> Vec<String> {
        let mut all = vec![RAW.to_string()];
        all.extend(self.sources().into_iter().filter(|one| one != RAW));
        all
    }
}

pub fn base(said: &str) -> Option<String> {
    let said = said.trim();
    if said.is_empty() || said.len() > BASE_AT_MOST {
        return None;
    }
    let at: url::Url = said.parse().ok()?;
    if !plain_https(&at)
        || at.query().is_some()
        || at.fragment().is_some()
        || at.host_str().is_none_or(str::is_empty)
    {
        return None;
    }
    let mut text = at.to_string();
    if !text.ends_with('/') {
        text.push('/');
    }
    Some(text)
}

pub fn announced(feeds: &[String]) -> Vec<String> {
    let mut all: Vec<String> = Vec::new();
    for one in feeds.iter().filter_map(|one| base(one)) {
        if !all.contains(&one) && all.len() < ANNOUNCED_AT_MOST {
            all.push(one);
        }
    }
    all
}

/// Once a dated manifest was believed, one without a date is read as older.
pub fn believed(said: &[u8], newest: Option<jiff::Timestamp>) -> Option<Accepted> {
    let text = std::str::from_utf8(said).ok()?;
    let read: Manifest = serde_json::from_str(text).ok()?;
    match (newest, read.published) {
        (Some(floor), Some(at)) if at < floor => return None,
        (Some(_), None) => return None,
        _ => {}
    }
    Some(Accepted {
        said: text.to_owned(),
        published: read.published,
        feeds: read.feeds.as_deref().map(announced),
    })
}

#[derive(Debug, Clone, PartialEq)]
pub enum Channel {
    Found(serde_json::Value),
    Elsewhere,
    Unbelieved,
    Unreached,
}

pub fn offers(said: &[u8], version: &str) -> bool {
    serde_json::from_slice::<serde_json::Value>(said)
        .is_ok_and(|one| one.get("version").and_then(serde_json::Value::as_str) == Some(version))
}

/// How much of an answer to read, and what the log calls the one that does not come.
struct Asking {
    at_most: usize,
    unreached: &'static str,
    refused: &'static str,
}

const FEED_FILE: Asking = Asking {
    at_most: tisty_carrier::policy::READ_AT_MOST,
    unreached: "the release feed could not be reached",
    refused: "the release feed answered with a refusal",
};
/// Its answer carries the whole listing, about 42 KB today, far past what a feed file may weigh.
const STORE_LISTING: Asking = Asking {
    at_most: 256 * 1024,
    unreached: "the Store's catalog could not be reached",
    refused: "the Store's catalog answered with a refusal",
};

fn asked(
    request: reqwest::blocking::RequestBuilder,
    url: &str,
    asking: &Asking,
) -> Option<Vec<u8>> {
    let answer = match request.send() {
        Ok(answer) => answer,
        Err(e) => {
            witness::standing(
                channel::UPDATE,
                asking.unreached,
                &[
                    ("file", Fact::Id(named(url).to_string())),
                    ("from", Fact::Id(host(url))),
                    (
                        "why",
                        Fact::Why(tisty_carrier::said::told(&e.without_url())),
                    ),
                ],
            );
            return None;
        }
    };
    if !answer.status().is_success() {
        witness::warn(
            channel::UPDATE,
            asking.refused,
            &[
                ("file", Fact::Id(named(url).to_string())),
                ("from", Fact::Id(host(url))),
                ("code", Fact::Count(answer.status().as_u16() as usize)),
            ],
        );
        return None;
    }
    let mut held = Vec::new();
    answer
        .take(asking.at_most as u64 + 1)
        .read_to_end(&mut held)
        .ok()?;
    Some(held)
}

// The person's own source stays out of the log, which can travel in a bug report.
fn host(url: &str) -> String {
    let of = |one: &str| one.parse::<url::Url>().ok()?.host_str().map(str::to_owned);
    match of(url) {
        Some(host)
            if OURS
                .iter()
                .chain([&CATALOG])
                .any(|one| of(one).as_ref() == Some(&host)) =>
        {
            host
        }
        _ => "elsewhere".to_owned(),
    }
}

fn client() -> Option<reqwest::blocking::Client> {
    reqwest::blocking::Client::builder()
        .timeout(PATIENCE)
        .user_agent(concat!("tisty/", env!("CARGO_PKG_VERSION")))
        .build()
        .ok()
}

fn handed_on() -> reqwest::redirect::Policy {
    reqwest::redirect::Policy::custom(|attempt| {
        if attempt.previous().len() > HOPS {
            attempt.error("the feed was handed on too many times")
        } else if plain_https(attempt.url()) {
            attempt.follow()
        } else {
            attempt.error("the feed was handed on to an address that is not plain https")
        }
    })
}

pub struct Asker {
    client: reqwest::blocking::Client,
    until: std::time::Instant,
}

impl Asker {
    pub fn new() -> Option<Self> {
        let client = reqwest::blocking::Client::builder()
            .timeout(PATIENCE)
            .connect_timeout(REACHING)
            .redirect(handed_on())
            .user_agent(concat!("tisty/", env!("CARGO_PKG_VERSION")))
            .build()
            .ok()?;
        Some(Self {
            client,
            until: std::time::Instant::now() + A_LOOK_AT_MOST,
        })
    }

    fn get(&self, url: &str) -> Option<Vec<u8>> {
        let left = self
            .until
            .saturating_duration_since(std::time::Instant::now());
        if left.is_zero() {
            return None;
        }
        asked(
            self.client.get(url).timeout(left.min(PATIENCE)),
            url,
            &FEED_FILE,
        )
    }

    pub fn fetch(&self, url: &str) -> Option<Vec<u8>> {
        self.get(url)
    }
}

type Get<'a> = &'a dyn Fn(&str) -> Option<Vec<u8>>;

#[derive(Debug, PartialEq, Eq)]
enum Signed {
    Nothing,
    Unsigned,
    Other,
    Said(Vec<u8>),
}

// The file and its signature are cached apart, so a pair that does not do is asked again past the cache.
fn read_signed(get: Get, url: &str, trust: &Trust, wanted: impl Fn(&[u8]) -> bool) -> Signed {
    let fresh = format!("?at={}", jiff::Timestamp::now().as_second());
    let mut found = Signed::Nothing;
    for past in ["", fresh.as_str()] {
        let Some(said) = get(&format!("{url}{past}")) else {
            return found;
        };
        let mut offered = false;
        let vouched = trust.signatures().any(|(suffix, keys)| {
            get(&format!("{url}{suffix}{past}")).is_some_and(|signature| {
                offered = true;
                trusted(&said, &signature, keys, named(url))
            })
        });
        if !vouched {
            if !offered {
                return found;
            }
            found = Signed::Unsigned;
        } else if wanted(&said) {
            return Signed::Said(said);
        } else {
            found = Signed::Other;
        }
    }
    found
}

fn read_unsigned(get: Get, url: &str, wanted: impl Fn(&[u8]) -> bool) -> Signed {
    match get(url) {
        None => Signed::Nothing,
        Some(said) if wanted(&said) => Signed::Said(said),
        Some(_) => Signed::Other,
    }
}

fn unkeyed() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        witness::note(
            channel::UPDATE,
            "this build has no feed key, so the release feed is read unsigned",
            &[],
        );
    });
}

/// A look that never answered is Nothing; Unsigned is only a feed that answered and could not be believed.
pub fn fetch(standing: &Standing, every: bool) -> Heard {
    let Some(asking) = Asker::new() else {
        return Heard::Nothing;
    };
    let get = |url: &str| asking.get(url);
    let sources = standing.sources();
    let Some(trust) = Trust::of_this_build() else {
        unkeyed();
        return sources
            .iter()
            .filter_map(|base| get(&format!("{base}{MANIFEST}")))
            .find_map(|said| believed(&said, None))
            .map_or(Heard::Nothing, |one| {
                Heard::Said(Accepted {
                    published: None,
                    feeds: None,
                    ..one
                })
            });
    };
    walk_manifest(&get, &sources, &trust, standing.newest, every)
}

pub(crate) fn walk_manifest(
    get: Get,
    sources: &[String],
    trust: &Trust,
    newest: Option<jiff::Timestamp>,
    every: bool,
) -> Heard {
    let mut answered = false;
    let mut best: Option<Accepted> = None;
    for base in sources {
        let url = format!("{base}{MANIFEST}");
        match read_signed(get, &url, trust, |said| believed(said, newest).is_some()) {
            Signed::Said(said) => {
                let Some(one) = believed(&said, newest) else {
                    continue;
                };
                if !every {
                    return Heard::Said(one);
                }
                if best
                    .as_ref()
                    .is_none_or(|was| one.published > was.published)
                {
                    best = Some(one);
                }
            }
            Signed::Nothing => {}
            Signed::Unsigned => {
                answered = true;
                set_aside(&url, "signature");
            }
            Signed::Other => {
                answered = true;
                set_aside(&url, "older");
            }
        }
    }
    match best {
        Some(one) => Heard::Said(one),
        None if answered => Heard::Unsigned,
        None => Heard::Nothing,
    }
}

// Each file down the whole chain before the next file, so the sources never mix with the tracks.
pub fn channel(want: &str, standing: &Standing) -> Channel {
    let Some(asking) = Asker::new() else {
        return Channel::Unreached;
    };
    let trust = Trust::of_this_build();
    if trust.is_none() {
        unkeyed();
    }
    walk_channel(
        &|url| asking.get(url),
        &standing.sources(),
        trust.as_ref(),
        want,
    )
}

pub(crate) fn walk_channel(
    get: Get,
    sources: &[String],
    trust: Option<&Trust>,
    want: &str,
) -> Channel {
    let (mut elsewhere, mut unbelieved) = (false, false);
    for file in feeds_for(want) {
        for base in sources {
            let url = format!("{base}{file}");
            let heard = match trust {
                Some(trust) => read_signed(get, &url, trust, |said| offers(said, want)),
                None => read_unsigned(get, &url, |said| offers(said, want)),
            };
            match heard {
                Signed::Said(said) => match serde_json::from_slice(&said) {
                    Ok(raw) => return Channel::Found(raw),
                    Err(_) => unbelieved = true,
                },
                Signed::Other => elsewhere = true,
                Signed::Unsigned => {
                    unbelieved = true;
                    set_aside(&url, "signature");
                }
                Signed::Nothing => {}
            }
        }
    }
    if elsewhere {
        Channel::Elsewhere
    } else if unbelieved {
        Channel::Unbelieved
    } else {
        Channel::Unreached
    }
}

/// A newer version for a Store copy, which the Store may still not have handed it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ahead {
    Unheard,
    Nothing,
    Is(String),
}

/// A full name reads `name_version_arch_resource_publisher`, and the family is its two ends.
fn ours_in_the_catalog(full: &str, arch: &str) -> Option<semver::Version> {
    let mut parts = full.split('_');
    let (name, version, built_for, publisher) = (
        parts.next()?,
        parts.next()?,
        parts.next()?,
        parts.next_back()?,
    );
    if format!("{name}_{publisher}") != tisty_core::paths::STORE_PACKAGE
        || ![arch, "neutral"].contains(&built_for)
    {
        return None;
    }
    let mut numbers = version.split('.');
    format!(
        "{}.{}.{}",
        numbers.next()?,
        numbers.next()?,
        numbers.next()?
    )
    .parse()
    .ok()
}

/// Microsoft does not document this answer, so one with no package of ours in it says nothing.
pub fn listed(now: &str, arch: &str, said: &str) -> Ahead {
    let Ok(here) = now.parse::<semver::Version>() else {
        return Ahead::Unheard;
    };
    let Ok(read) = serde_json::from_str::<serde_json::Value>(said) else {
        return Ahead::Unheard;
    };
    // It can name older packages beside the newest.
    let best = read
        .pointer("/Product/DisplaySkuAvailabilities")
        .and_then(serde_json::Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|one| one.pointer("/Sku/Properties/Packages")?.as_array())
        .flatten()
        .filter_map(|package| package.get("PackageFullName")?.as_str())
        .filter_map(|full| ours_in_the_catalog(full, arch))
        .max();
    match best {
        None => Ahead::Unheard,
        Some(best) if best > here => Ahead::Is(best.to_string()),
        Some(_) => Ahead::Nothing,
    }
}

pub fn catalog(now: &str) -> Ahead {
    let Some(said) =
        client().and_then(|client| asked(client.get(CATALOG), CATALOG, &STORE_LISTING))
    else {
        return Ahead::Unheard;
    };
    let answer = listed(now, STORE_ARCH, &String::from_utf8_lossy(&said));
    match &answer {
        Ahead::Unheard => witness::warn(
            channel::UPDATE,
            "the Store's catalog answered with nothing this copy can read",
            &[("bytes", Fact::Bytes(said.len() as u64))],
        ),
        Ahead::Nothing => witness::standing(
            channel::UPDATE,
            "the Store's catalog lists nothing newer than this copy",
            &[],
        ),
        Ahead::Is(version) => witness::standing(
            channel::UPDATE,
            "the Store's catalog lists a newer version",
            &[("version", Fact::Id(version.clone()))],
        ),
    }
    answer
}

/// The feed also names what the Store is still certifying, so it only stands in for the catalog.
pub fn ahead(
    now: &str,
    wants: Option<bool>,
    catalog: Ahead,
    feed: impl FnOnce() -> Heard,
) -> Ahead {
    if catalog != Ahead::Unheard {
        return catalog;
    }
    match feed() {
        Heard::Said(one) => published(now, &one.said, wants).map_or(Ahead::Nothing, Ahead::Is),
        _ => Ahead::Unheard,
    }
}

fn set_aside(url: &str, why: &'static str) {
    witness::warn(
        channel::UPDATE,
        "a file from the release feed was set aside",
        &[
            ("file", Fact::Id(named(url).to_string())),
            ("from", Fact::Id(host(url))),
            ("why", Fact::Code(why)),
        ],
    );
}

pub fn later(now: &str, version: &str) -> bool {
    match (semver::Version::parse(now), semver::Version::parse(version)) {
        (Ok(now), Ok(version)) => version > now,
        _ => false,
    }
}

#[cfg(test)]
#[path = "update_test.rs"]
mod tests;
