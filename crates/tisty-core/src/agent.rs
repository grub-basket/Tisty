use crate::Pen;
use crate::{
    Config, Result,
    event::{DeviceId, DeviceKind, Op},
    paths::Paths,
    store::Store,
};

/// Minting is the person's act: nothing reachable over a wire calls this.
pub fn register(paths: &Paths) -> Result<DeviceId> {
    let mut config = Config::load_or_init(paths)?;
    let held = config.agent_id.clone();
    if let Some(held) = &held {
        // A first write would make an empty store refuse the history it is waiting for.
        let waiting = config.sync.is_some() && !crate::store::inhabited(paths.store());
        // The settings outlive the history: a machine that took another's log still names an agent it no longer holds.
        if waiting
            || crate::State::replay(&crate::store::read_all(paths.store())?)
                .agents
                .contains(held)
        {
            return Ok(held.clone());
        }
    }

    let who = DeviceId(crate::config::new_device_id());
    // Joining without a key would write what every other machine turns away from the 17 on.
    let Some(key) = crate::signing::mine(paths, &who) else {
        return Err(crate::Error::Io(std::io::Error::other(
            "a key for the agent could not be kept on this machine",
        )));
    };
    let shown = crate::signing::shown(&key);
    // Its join may still arrive with the history, and nothing would be left to retire it then.
    if let Some(replaced) = held {
        said_gone(paths, &config, replaced)?;
    }
    config.agent_id = Some(who.clone());
    config.save(paths)?;

    crate::vouched::confirm(paths.data(), &who, &shown);
    let mut store = Store::open(paths.store(), who.clone())?.signing_with(Some(key));
    store.write_batch(vec![
        Op::DeviceJoin {
            d: who.clone(),
            k: Some(DeviceKind::Agent),
            p: Some(shown),
        },
        Op::DeviceHost {
            d: who.clone(),
            of: config.device_id.clone(),
            p: None,
        },
    ])?;
    if let Some(key) = crate::signing::shown_kept(paths, &who) {
        speak_for(paths, &mut config, key)?;
    }
    Ok(who)
}

/// Opening Tisty is the person's act, so the door opens with it until they choose otherwise.
pub fn open_by_default(paths: &Paths) -> Result<Option<DeviceId>> {
    let mut config = Config::load_or_init(paths)?;
    if config.agent_id.is_some() || config.door_chosen.is_some() {
        return Ok(None);
    }
    // An agent that lived here and left was shut out by the person before this choice was kept.
    let shut_before = crate::store::read_all(paths.store())?
        .iter()
        .any(|one| matches!(&one.op, Op::DeviceHost { of, .. } if *of == config.device_id));
    if shut_before {
        config.door_chosen = Some(false);
        config.save(paths)?;
        return Ok(None);
    }
    register(paths).map(Some)
}

/// An agent that joined before `device.host` existed says where it lives, even with no key to vouch.
pub fn unhosted(config: &Config, state: &crate::State) -> Option<Op> {
    let who = config.agent_id.clone()?;
    if state.hosts.contains_key(&who) || !state.assistants.contains(&who) {
        return None;
    }
    Some(Op::DeviceHost {
        d: who,
        of: config.device_id.clone(),
        p: None,
    })
}

/// For an agent minted before hosts spoke for theirs: once, and never with a key made up on the spot.
pub fn vouch(config: &Config, paths: &Paths, log: &[crate::event::Event]) -> Option<String> {
    let who = config.agent_id.clone()?;
    let me = &config.device_id;
    let joined = log
        .iter()
        .any(|one| one.device == who && matches!(&one.op, Op::DeviceJoin { d, .. } if d == &who));
    let said = log.iter().any(|one| {
        &one.device == me
            && matches!(&one.op, Op::DeviceHost { d, of, p: Some(_) } if d == &who && of == me)
    });
    if !joined || said {
        return None;
    }
    crate::signing::shown_kept(paths, &who)
}

/// Written as the host, in the host's own history, which is what a machine that confirmed it trusts.
pub fn speak_for(paths: &Paths, config: &mut Config, key: String) -> Result<()> {
    let Some(who) = config.agent_id.clone() else {
        return Ok(());
    };
    let me = config.device_id.clone();
    let mut mine =
        Store::open(paths.store(), me.clone())?.signing_with(crate::signing::mine(paths, &me));
    mine.write_one(Op::DeviceHost {
        d: who.clone(),
        of: me,
        p: Some(key),
    })?;
    config.agent_vouched = Some(who);
    config.save(paths)
}

/// What the MCP client called itself, made fit to keep: one line, composed, forty characters.
pub fn client_said(raw: &str) -> Option<String> {
    let one: String = crate::text::composed(raw.trim())
        .chars()
        .filter(|c| {
            !c.is_control()
                && !matches!(
                    *c,
                    '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}'
                )
        })
        .take(40)
        .collect();
    let one = one.trim().to_string();
    (!one.is_empty()).then_some(one)
}

const CLIENTS: &[(&str, &str, &[&str])] = &[
    ("claude-code", "Claude Code", &["claude code"]),
    (
        "claude-desktop",
        "Claude Desktop",
        &["claude desktop", "claude-ai"],
    ),
    (
        "codex",
        "Codex",
        &["codex-cli", "codex cli", "codex-mcp-client"],
    ),
    ("antigravity", "Antigravity", &[]),
    (
        "gemini-cli",
        "Gemini CLI",
        &["gemini", "gemini-cli-mcp-client"],
    ),
    (
        "qwen",
        "Qwen Code",
        &["qwen-cli-mcp-client-tisty", "qwen-code-mcp-client"],
    ),
    ("opencode", "OpenCode", &[]),
    (
        "vscode",
        "Visual Studio Code",
        &["visual studio code", "visual studio code - insiders"],
    ),
    ("cursor", "Cursor", &["cursor-agent"]),
    ("windsurf", "Windsurf", &[]),
    ("zed", "Zed", &[]),
    (
        "deepseek-harness",
        "DeepSeek Harness",
        &["dsh-mcp-client", "dsh"],
    ),
    ("kimi", "Kimi Code CLI", &[]),
    ("openclaw", "OpenClaw", &["openclaw-bundle-mcp"]),
    ("vibe", "Mistral Vibe", &[]),
    ("crush", "Crush", &[]),
];

/// The id a known client is wired under, whatever it called itself: `codex-mcp-client` is
/// the same hand as the `codex` in the person's settings.
pub fn client_id(raw: &str) -> Option<&'static str> {
    let key = raw.trim().to_lowercase();
    let said = |name: &str| key == name || key.starts_with(&format!("{name}/"));
    CLIENTS
        .iter()
        .find(|(id, _, aliases)| said(id) || aliases.iter().any(|alias| said(alias)))
        .map(|(id, _, _)| *id)
}

pub fn client_named(raw: &str) -> String {
    if let Some(id) = client_id(raw)
        && let Some((_, named, _)) = CLIENTS.iter().find(|(one, _, _)| one == &id)
    {
        return (*named).to_string();
    }
    raw.trim()
        .to_lowercase()
        .split(['-', '_', ' '])
        .filter(|word| !word.is_empty())
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// What it wrote stays: retiring takes the voice, never the words.
pub fn retire(paths: &Paths) -> Result<Option<DeviceId>> {
    let mut config = Config::load_or_init(paths)?;
    let Some(who) = config.agent_id.clone() else {
        return Ok(None);
    };

    config.agent_id = None;
    config.save(paths)?;

    said_gone(paths, &config, who.clone())?;
    Ok(Some(who))
}

fn said_gone(paths: &Paths, config: &Config, who: DeviceId) -> Result<()> {
    let mut store = Store::open(paths.store(), config.device_id.clone())?
        .signing_with(crate::signing::mine(paths, &config.device_id));
    store.write_one(Op::DeviceRemove { d: who })?;
    Ok(())
}

const KNOCKED: &str = "knocked.json";
const KNOCKED_AGAIN: jiff::SignedDuration = jiff::SignedDuration::from_secs(60);

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Knock {
    pub at: jiff::Timestamp,
    pub by: Option<String>,
}

/// A hand turned away at a closed door, kept so the window can tell the person it came.
pub fn knock(paths: &Paths, by: Option<&str>) -> Result<()> {
    knocked_at(paths, by, jiff::Timestamp::now())
}

fn knocked_at(paths: &Paths, by: Option<&str>, now: jiff::Timestamp) -> Result<()> {
    let again = knocked(paths).is_some_and(|last| {
        last.by.as_deref() == by && now.duration_since(last.at) < KNOCKED_AGAIN
    });
    if again {
        return Ok(());
    }
    let private = paths.private();
    std::fs::create_dir_all(&private)?;
    let _ = crate::paths::ours_alone(&private);
    let told = serde_json::to_vec(&Knock {
        at: now,
        by: by.map(str::to_string),
    })?;
    crate::store::write_atomic(&private.join(KNOCKED), &told)
}

pub fn knocked(paths: &Paths) -> Option<Knock> {
    let told = std::fs::read(paths.private().join(KNOCKED)).ok()?;
    serde_json::from_slice(&told).ok()
}

pub fn registered(paths: &Paths) -> Result<Option<DeviceId>> {
    Ok(Config::load_or_init(paths)?.agent_id)
}

/// Where an agent may take a file from: what it attaches reaches the shared folder.
pub fn may_attach(source: &std::path::Path, paths: &Paths) -> Result<std::path::PathBuf> {
    let refused = || crate::Error::OutsideTheStore(source.display().to_string());
    let at = source.canonicalize().map_err(|_| refused())?;

    let mine = [paths.data(), paths.config(), paths.cache()];
    if mine
        .iter()
        .filter_map(|one| one.canonicalize().ok())
        .any(|one| at.starts_with(one))
    {
        return Err(refused());
    }

    if !reachable().iter().any(|root| at.starts_with(root)) {
        return Err(refused());
    }
    fit_to_keep(&at)?;
    Ok(at)
}

fn named_type(at: &std::path::Path) -> Option<String> {
    Some(at.extension()?.to_str()?.to_ascii_lowercase())
}

fn signed_as(kind: &str, head: &[u8]) -> bool {
    let starts = |mark: &[u8]| head.starts_with(mark);
    match kind {
        "png" => starts(b"\x89PNG\r\n\x1a\n"),
        "jpg" | "jpeg" => starts(&[0xFF, 0xD8, 0xFF]),
        "gif" => starts(b"GIF87a") || starts(b"GIF89a"),
        "webp" => starts(b"RIFF") && head.len() > 12 && &head[8..12] == b"WEBP",
        "avif" | "heic" | "mp4" | "m4v" | "mov" => head.len() > 12 && &head[4..8] == b"ftyp",
        "webm" | "ogv" | "ogg" => starts(&[0x1A, 0x45, 0xDF, 0xA3]) || starts(b"OggS"),
        "mp3" => starts(b"ID3") || (head.len() > 1 && head[0] == 0xFF && head[1] & 0xE0 == 0xE0),
        "m4a" => head.len() > 12 && &head[4..8] == b"ftyp",
        "wav" => starts(b"RIFF") && head.len() > 12 && &head[8..12] == b"WAVE",
        "pdf" => starts(b"%PDF-"),
        "docx" | "xlsx" | "pptx" | "odt" | "ods" | "zip" => starts(&[0x50, 0x4B]),
        "7z" => starts(&[0x37, 0x7A, 0xBC, 0xAF, 0x27, 0x1C]),
        "gz" | "tgz" => starts(&[0x1F, 0x8B]),
        // A tar says what it is 257 bytes in, where the first entry's header carries the marker.
        "tar" => head.len() > 262 && &head[257..262] == b"ustar",
        _ => true,
    }
}

pub struct Telling {
    pub line: usize,
    pub named: String,
    pub why: &'static str,
}

impl Telling {
    pub fn said(&self) -> String {
        match self.named.is_empty() {
            true => format!("line {}: {}", self.line, self.why),
            false => format!("line {}, {}: {}", self.line, self.named, self.why),
        }
    }
}

const SOUNDS_LIKE: &[&str] = &[
    "SECRET",
    "PASSWORD",
    "PASSWD",
    "PWD",
    "TOKEN",
    "APIKEY",
    "API_KEY",
    "CREDENTIAL",
    "PRIVATE",
    "AUTH",
    "SIGNATURE",
    "KEY",
    "CLAVE",
    "CONTRASEÑA",
];

pub(crate) const KNOWN_STARTS: &[&str] = &[
    "AKIA",
    "ASIA",
    "ghp_",
    "gho_",
    "ghu_",
    "ghs_",
    "ghr_",
    "github_pat_",
    "glpat-",
    "sk-",
    "sk_live_",
    "sk_test_",
    "rk_live_",
    "pk_live_",
    "xoxb-",
    "xoxp-",
    "xoxa-",
    "xoxe-",
    "xapp-",
    "AIza",
    "ya29.",
    "eyJ",
    "SG.",
    "npm_",
    "dop_v1_",
    "doo_v1_",
    "hf_",
    "shpat_",
    "shpss_",
    "sq0atp-",
    "sq0csp-",
    "lin_api_",
    "https://hooks.slack.com/services/",
    "https://discord.com/api/webhooks/",
    "figd_",
];

const SHORTEST: usize = 8;
pub(crate) const SHORTEST_ALONE: usize = 24;
pub(crate) const SHORTEST_KNOWN: usize = 20;

fn bared(said: &str) -> &str {
    let said = said.trim().trim_end_matches([',', ';']).trim();
    for mark in ['"', '\'', '`'] {
        if let Some(inner) = said
            .strip_prefix(mark)
            .and_then(|one| one.strip_suffix(mark))
        {
            return inner.trim();
        }
    }
    said
}

fn a_name(key: &str) -> Option<&str> {
    let name = key.trim().rsplit([' ', '\t']).next()?.trim();
    // Markdown's bold wraps a name as often as a quote does.
    let name = name.trim_matches('*').trim_start_matches(['"', '\'', '`']);
    let plain = !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_alphanumeric() || matches!(c, '_' | '-' | '.'));
    plain.then_some(name)
}

// Words that end in KEY and keep nothing, which a whole document says far more often than a file of settings does.
const NOT_A_KEY: &[&str] = &[
    "HOTKEY",
    "MONKEY",
    "TURKEY",
    "DONKEY",
    "JOCKEY",
    "HOCKEY",
    "WHISKEY",
    "LACKEY",
    "TURNKEY",
    "LATCHKEY",
    "PUBKEY",
    "PUBLICKEY",
];

fn sounds_like_a_credential(name: &str) -> bool {
    let loud = name.to_uppercase();
    let words = words_of(name);
    SOUNDS_LIKE.iter().any(|one| match *one {
        "KEY" => words
            .iter()
            .any(|word| word.ends_with("KEY") && !NOT_A_KEY.contains(&word.as_str())),
        one => loud.contains(one),
    })
}

// Split where camelCase turns upper and where an acronym meets a word, so SSHKey and sshKey are both a KEY.
fn words_of(name: &str) -> Vec<String> {
    let mut words = vec![String::new()];
    let letters: Vec<char> = name.chars().collect();
    for (at, &one) in letters.iter().enumerate() {
        if !one.is_alphanumeric() {
            words.push(String::new());
            continue;
        }
        let before = at.checked_sub(1).map(|at| letters[at]);
        let after = letters.get(at + 1).copied();
        let turns = before.is_some_and(char::is_lowercase) && one.is_uppercase();
        let acronym_ends = before.is_some_and(char::is_uppercase)
            && one.is_uppercase()
            && after.is_some_and(char::is_lowercase);
        if turns || acronym_ends {
            words.push(String::new());
        }
        if let Some(word) = words.last_mut() {
            word.extend(one.to_uppercase());
        }
    }
    words.retain(|word| !word.is_empty());
    words
}

pub(crate) fn stands_for_something_else(value: &str) -> bool {
    value.len() < SHORTEST
        || value.chars().any(char::is_whitespace)
        || value.starts_with(['$', '%', '<', '{', '~', '/'])
        || value.starts_with("./")
        || value.starts_with("..")
        || value.contains("${")
        || value.contains("$(")
}

pub(crate) fn mixed(value: &str) -> bool {
    let upper = value.chars().any(|c| c.is_ascii_uppercase());
    let lower = value.chars().any(|c| c.is_ascii_lowercase());
    let digit = value.chars().any(|c| c.is_ascii_digit());
    usize::from(upper) + usize::from(lower) + usize::from(digit) >= 2
}

pub fn a_link_with_a_password(value: &str) -> bool {
    let Some((_, rest)) = value.split_once("://") else {
        return false;
    };
    let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
    host.split_once('@')
        .and_then(|(who, _)| who.split_once(':'))
        .is_some_and(|(_, word)| !stands_for_something_else(word) && mixed(word))
}

fn only_a_link(value: &str) -> bool {
    value.contains("://") && !a_link_with_a_password(value)
}

pub(crate) fn carries_a_prefix(value: &str) -> bool {
    value.split_whitespace().any(|word| {
        word.len() >= SHORTEST_KNOWN && KNOWN_STARTS.iter().any(|one| word.starts_with(one))
    })
}

fn told_alone(line: &str) -> Option<(bool, &str, &'static str)> {
    let flat = bared(line.trim());
    if flat.split_whitespace().count() != 1 {
        return None;
    }
    if carries_a_prefix(flat) {
        let named = KNOWN_STARTS
            .iter()
            .find(|one| flat.starts_with(*one))
            .copied()
            .unwrap_or_default();
        return Some((true, named, "a value carrying a provider's key prefix"));
    }
    a_link_with_a_password(flat).then(|| {
        (
            true,
            flat.split("://").next().unwrap_or_default(),
            "a link with a password written into it",
        )
    })
}

// A provider's prefix gives a key away anywhere: in a sentence, a table cell or between backticks.
fn told_within(line: &str) -> Option<(bool, &str, &'static str)> {
    line.split_whitespace()
        .map(|word| word.trim_matches(['`', '"', '\'', '*', '(', ')', '[', ']', ',', ';', '|']))
        .filter(|word| word.len() >= SHORTEST_KNOWN)
        .find_map(a_key_named)
        .map(|named| (true, named, "a value carrying a provider's key prefix"))
}

pub(crate) fn a_key_named(word: &str) -> Option<&'static str> {
    let named = KNOWN_STARTS.iter().find(|one| word.starts_with(**one))?;
    // In prose a prefix also opens names like npm_config_user_agent and placeholders like sk_test_XXXX.
    let rest = &word[named.len()..];
    let first = rest.chars().next();
    let placeholder = rest.chars().all(|one| Some(one) == first);
    let identifier = rest
        .chars()
        .all(|one| one.is_ascii_lowercase() || one == '_');
    (!placeholder && !identifier).then_some(*named)
}

pub(crate) fn links_in(line: &str) -> Vec<(usize, usize)> {
    let mut found = Vec::new();
    let mut from = 0;
    while let Some(at) = line[from..].find("http").map(|one| from + one) {
        let rest = &line[at..];
        let opens = rest.starts_with("https://") || rest.starts_with("http://");
        let bounded = line[..at]
            .chars()
            .next_back()
            .is_none_or(|one| !one.is_alphanumeric());
        if !(opens && bounded) {
            from = at + "http".len();
            continue;
        }
        let ends = rest
            .find(|one: char| {
                one.is_whitespace() || matches!(one, ')' | '>' | ']' | '"' | '\'' | '`' | '<' | '|')
            })
            .unwrap_or(rest.len());
        let link = rest[..ends].trim_end_matches(['.', ',', ';', ':', '!', '?']);
        found.push((at, at + link.len()));
        from = at + ends.max(1);
    }
    found
}

/// `?code=200` and `?token=$TOKEN` hold no secret; a weak name such as `key` needs a long value.
pub(crate) fn holds_a_secret(param: &str) -> bool {
    let Some((_, value)) = param.split_once('=') else {
        return false;
    };
    if !crate::record_link::secret_named(param) {
        return false;
    }
    if carries_a_prefix(value) {
        return true;
    }
    if stands_for_something_else(value) || !mixed(value) {
        return false;
    }
    !crate::record_link::weakly_secret(param) || value.len() >= SHORTEST_ALONE
}

/// A source keeps what names its page: a weak name such as `key` goes only with a provider's key.
pub fn a_secret_of_a_source(param: &str) -> bool {
    let value = param.split_once('=').map_or("", |(_, value)| value);
    crate::record_link::secret_named(param)
        && (!crate::record_link::weakly_secret(param) || carries_a_prefix(value))
}

fn told_in_a_link(line: &str) -> Option<(bool, &str, &'static str)> {
    links_in(line).into_iter().find_map(|(from, to)| {
        let link = &line[from..to];
        if a_link_with_a_password(link) {
            return Some((
                true,
                link.split("://").next().unwrap_or_default(),
                "a link with a password written into it",
            ));
        }
        crate::record_link::secret_params(link)
            .into_iter()
            .find(|one| holds_a_secret(one))
            .map(|one| {
                (
                    true,
                    one.split('=').next().unwrap_or_default(),
                    "a link whose query carries a secret",
                )
            })
    })
}

fn told_by(line: &str) -> Option<(bool, &str, &'static str)> {
    written_as(line, '=').or_else(|| written_as(line, ':'))
}

// A shell line goes on past ` \`, and the quote that opened before its name closes after the value.
fn in_a_command(value: &str) -> &str {
    let value = value.trim();
    let value = bared(value.strip_suffix(" \\").unwrap_or(value));
    match value.strip_suffix(['"', '\'', '`']) {
        Some(inner) if !value.starts_with(['"', '\'', '`']) => inner,
        _ => value,
    }
}

// An authorization header names its scheme before the credential itself.
fn past_the_scheme<'a>(name: &str, value: &'a str) -> &'a str {
    if !name.to_ascii_uppercase().ends_with("AUTHORIZATION") {
        return value;
    }
    let word = value.split_whitespace().next().unwrap_or_default();
    match ["Bearer", "Basic", "Token"]
        .iter()
        .any(|one| word.eq_ignore_ascii_case(one))
    {
        true => value[word.len()..].trim(),
        false => value,
    }
}

fn written_as(line: &str, mark: char) -> Option<(bool, &str, &'static str)> {
    written_with(line, mark).map(|(certain, name, why, _)| (certain, name, why))
}

pub(crate) const A_CREDENTIAL: &str =
    "a name that says credential and a value that is not a placeholder";

pub(crate) fn written_with(line: &str, mark: char) -> Option<(bool, &str, &'static str, &str)> {
    let (key, value) = line.split_once(mark)?;
    let name = a_name(bared(key))?;
    let value = past_the_scheme(name, in_a_command(bared(value)));
    if carries_a_prefix(value) {
        return Some((
            true,
            name,
            "a value carrying a provider's key prefix",
            value,
        ));
    }
    if a_link_with_a_password(value) {
        return Some((true, name, "a link with a password written into it", value));
    }
    if stands_for_something_else(value) || only_a_link(value) || !mixed(value) {
        return None;
    }
    if !sounds_like_a_credential(name) {
        return None;
    }
    Some((value.len() >= SHORTEST_ALONE, name, A_CREDENTIAL, value))
}

// A key or a PKCS#12 opens its sequence with a version number; a certificate opens it with another sequence, and is public.
fn der_key(head: &[u8]) -> bool {
    head.starts_with(&[0x30, 0x82]) && head.get(4) == Some(&0x02)
}

// Only the line that opens a private key: a certificate is public, and words about keys are only words.
pub(crate) fn opens_a_private_key(line: &str) -> bool {
    line.contains("-----BEGIN") && line.contains("PRIVATE KEY")
}

pub fn a_key_itself(head: &[u8]) -> Option<Telling> {
    let told = |line: usize, why| Telling {
        line,
        named: String::new(),
        why,
    };
    if der_key(head) {
        return Some(told(1, "a DER-encoded key"));
    }
    let text = String::from_utf8_lossy(head);
    if let Some(at) = text.lines().position(opens_a_private_key) {
        return Some(told(at + 1, "a PEM private key"));
    }
    None
}

pub fn secrets_in(head: &[u8]) -> Vec<Telling> {
    if head.starts_with(&[0x30, 0x82]) {
        return a_key_itself(head).into_iter().collect();
    }
    let text = String::from_utf8_lossy(head);
    let mut seen = Vec::new();
    let mut sure = false;
    for (at, line) in text.lines().enumerate() {
        // Other lines still count after a key: a document can hold more than one.
        let told = match opens_a_private_key(line) {
            true => Some((true, "", "a PEM private key")),
            false => told_by(line)
                .or_else(|| told_alone(line))
                .or_else(|| told_within(line))
                .or_else(|| told_in_a_link(line)),
        };
        let Some((certain, name, why)) = told else {
            continue;
        };
        sure |= certain;
        seen.push(Telling {
            line: at + 1,
            named: name.to_string(),
            why,
        });
    }
    match sure || seen.len() >= 2 {
        true => seen,
        false => Vec::new(),
    }
}

pub fn secret_in(head: &[u8]) -> Option<Telling> {
    secrets_in(head).into_iter().next()
}

/// Whether the file itself, not its name, is something an assistant is allowed to copy.
pub fn fit_to_keep(at: &std::path::Path) -> Result<()> {
    let refused = || crate::Error::NotForAnAgent(at.display().to_string());
    let kind = named_type(at).unwrap_or_default();
    let head = read_head(at).map_err(|_| refused())?;
    if !signed_as(&kind, &head) {
        return Err(refused());
    }
    Ok(())
}

fn read_head(at: &std::path::Path) -> std::io::Result<Vec<u8>> {
    use std::io::Read;
    let mut head = vec![0u8; 4096];
    let read = std::fs::File::open(at)?.read(&mut head)?;
    head.truncate(read);
    Ok(head)
}

pub fn may_reach(at: &std::path::Path, paths: &Paths) -> Result<std::path::PathBuf> {
    let refused = || crate::Error::OutsideTheStore(at.display().to_string());
    let found = at.canonicalize().map_err(|_| refused())?;

    let mine = [paths.data(), paths.config(), paths.cache()];
    if mine
        .iter()
        .filter_map(|one| one.canonicalize().ok())
        .any(|one| found.starts_with(one))
    {
        return Err(refused());
    }
    if !reachable().iter().any(|root| found.starts_with(root)) {
        return Err(refused());
    }
    Ok(found)
}

pub fn reachable() -> Vec<std::path::PathBuf> {
    let mut roots = vec![std::env::temp_dir()];
    if let Some(dirs) = directories::UserDirs::new() {
        for one in [
            dirs.download_dir(),
            dirs.document_dir(),
            dirs.picture_dir(),
            dirs.desktop_dir(),
        ] {
            roots.extend(one.map(std::path::Path::to_path_buf));
        }
    }
    roots
        .iter()
        .filter_map(|one| one.canonicalize().ok())
        .collect()
}

#[cfg(test)]
#[path = "agent_test.rs"]
mod tests;

#[cfg(test)]
#[path = "agent_naming.rs"]
mod naming;
