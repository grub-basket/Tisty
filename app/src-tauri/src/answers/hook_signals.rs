// Word rules that report and never block; known false positives: a guardian naming `curl` (or `curl | sh`) in a rule reads as network (or fetched).

use std::path::Path;

use tisty_core::api::mcp::agent;
use tisty_core::api::mcp::hook_meter::{Declared, Signal, SignalKind};
use tisty_core::api::syncing::agents::{self, Event, HookYes, Ledger};

const NETWORK: [&str; 21] = [
    "curl",
    "wget",
    "invoke-webrequest",
    "invoke-restmethod",
    "iwr",
    "irm",
    "net.webclient",
    "system.net.http",
    "start-bitstransfer",
    "urllib",
    "urlopen",
    "requests",
    "httpx",
    "aiohttp",
    "http.client",
    "socket",
    "fetch",
    "axios",
    "ssh",
    "scp",
    "rsync",
];
const NETWORK_MODULES: [&str; 6] = [
    "http",
    "https",
    "node:http",
    "node:https",
    "net",
    "node:net",
];
const NETWORK_GIT: [&str; 4] = ["git clone", "git fetch", "git pull", "git push"];
const PIPED_TO: [&str; 10] = [
    "sh",
    "bash",
    "zsh",
    "python",
    "python3",
    "node",
    "pwsh",
    "powershell",
    "iex",
    "invoke-expression",
];
const SUBSTITUTED: [&str; 2] = ["<(curl", "<(wget"];
const RUNS_TEXT: [&str; 5] = ["iex", "invoke-expression", "eval", "exec", "new function"];
const NETWORK_METHODS: [&str; 5] = [
    ".fetch(",
    ".downloadstring(",
    ".downloadfile(",
    ".openread(",
    ".getstringasync(",
];
const SAVED_TO: [&str; 4] = ["-o", "--output", "-outfile", "--output-document"];
const RUNNERS: [&str; 10] = [
    "sh ",
    "bash ",
    "zsh ",
    "source ",
    ". ",
    "python ",
    "python3 ",
    "node ",
    "pwsh ",
    "powershell ",
];
const CREDENTIALS: [&str; 18] = [
    ".ssh/",
    "id_rsa",
    "id_ed25519",
    "id_ecdsa",
    ".aws/credentials",
    ".netrc",
    ".npmrc",
    ".pypirc",
    ".git-credentials",
    ".docker/config.json",
    ".kube/config",
    ".gnupg",
    "gh/hosts.yml",
    ".azure/",
    "gcloud/",
    "microsoft/credentials",
    "login data",
    "find-generic-password",
];
const CREDENTIAL_TOOLS: [&str; 3] = ["cmdkey", "get-storedcredential", "secret-tool"];
const DOT_ENV: &str = ".env";

type Rule = fn(&str) -> bool;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Read {
    pub speaks: bool,
    pub beside: bool,
    pub signals: Vec<Signal>,
}

/// The script facts stay `None` when the copy its yes names is not on this computer.
pub fn declared(data: &Path, ledger: &Ledger, file: &str, yes: &HookYes, home: &Path) -> Declared {
    let mut declared = Declared::of(yes);
    let Some(bytes) = agents::script_kept(&agents::hooks_folder(data), yes) else {
        return declared;
    };
    let origin = ledger.brought(file).map(|one| Path::new(&one.script));
    let home = super::hooks_found::canonical(home).unwrap_or_else(|| home.to_path_buf());
    let read = read(&bytes, Event::read(&yes.event), origin, &home);
    declared.speaks = Some(read.speaks);
    declared.beside = Some(read.beside);
    declared.signals = Some(read.signals);
    declared
}

pub fn read(bytes: &[u8], event: Option<Event>, origin: Option<&Path>, home: &Path) -> Read {
    let text = String::from_utf8_lossy(bytes);
    let mut kinds = content_kinds(bytes);
    if origin.is_some_and(|at| super::hooks_found::third_party(at, home)) {
        kinds.push(SignalKind::ThirdParty);
    }
    kinds.sort();
    kinds.dedup();
    Read {
        speaks: super::hooks_found::speaks(&text, event),
        beside: super::hooks_found::beside(&text),
        signals: kinds.into_iter().map(Signal::of).collect(),
    }
}

/// What a changed script reads as that the one before it did not, or that its new lines read as alone, so a script
/// already flagged still shows a new call; where it lives is the same for both, so it is not read.
pub fn added(before: &[u8], after: &[u8]) -> Vec<Signal> {
    let had = content_kinds(before);
    let old_text = String::from_utf8_lossy(before);
    let old: std::collections::HashSet<&str> = old_text.lines().map(str::trim).collect();
    let after_text = String::from_utf8_lossy(after);
    let new_lines: String = after_text
        .lines()
        .filter(|line| !old.contains(line.trim()))
        .flat_map(|line| [line, "\n"])
        .collect();
    let mut kinds: Vec<SignalKind> = content_kinds(after)
        .into_iter()
        .filter(|kind| !had.contains(kind))
        .chain(content_kinds(new_lines.as_bytes()))
        .collect();
    kinds.sort();
    kinds.dedup();
    kinds.into_iter().map(Signal::of).collect()
}

fn content_kinds(bytes: &[u8]) -> Vec<SignalKind> {
    let mut kinds = kinds_in(&String::from_utf8_lossy(bytes));
    if agent::secret_in(bytes).is_some() {
        kinds.push(SignalKind::Secret);
    }
    kinds
}

pub fn kinds_in(text: &str) -> Vec<SignalKind> {
    let lines: Vec<String> = text
        .lines()
        .filter(|line| !commented(line))
        .map(|line| line.to_lowercase().replace('\\', "/"))
        .collect();
    let rules: [(SignalKind, Rule); 3] = [
        (SignalKind::Fetched, fetched),
        (SignalKind::Network, network),
        (SignalKind::Credentials, credentials),
    ];
    let mut kinds: Vec<SignalKind> = rules
        .into_iter()
        .filter(|(_, rule)| lines.iter().any(|line| rule(line)))
        .map(|(kind, _)| kind)
        .collect();
    if !kinds.contains(&SignalKind::Fetched) && saved_then_run(&lines) {
        kinds.push(SignalKind::Fetched);
    }
    kinds
}

fn commented(line: &str) -> bool {
    let line = line.trim_start();
    line.starts_with('#') || line.starts_with("//")
}

fn network(line: &str) -> bool {
    NETWORK.iter().any(|word| has_word(line, word))
        || NETWORK_GIT.iter().any(|said| has_word(line, said))
        || NETWORK_METHODS.iter().any(|said| line.contains(said))
        || NETWORK_MODULES.iter().any(|module| {
            line.contains(&format!("'{module}'")) || line.contains(&format!("\"{module}\""))
        })
}

fn fetched(line: &str) -> bool {
    let compact: String = line.chars().filter(|one| !one.is_whitespace()).collect();
    let piped = PIPED_TO.iter().any(|runner| {
        compact
            .match_indices(&format!("|{runner}"))
            .any(|(at, said)| {
                !compact[..at].ends_with('|') && !compact[at + said.len()..].starts_with(word_char)
            })
    });
    let substituted = SUBSTITUTED.iter().any(|said| compact.contains(said));
    network(line) && (piped || substituted || runs_fetched_text(line))
}

// `exec('curl …')` runs a command; `exec(urlopen(…).read())` and `eval "$(curl …)"` run what came back.
fn runs_fetched_text(line: &str) -> bool {
    RUNS_TEXT.iter().any(|word| {
        words_at(line, word).any(|end| {
            let rest = line[end..].trim_start();
            let handed = match rest.strip_prefix('(') {
                Some(inner) => !inner.trim_start().starts_with(['\'', '"', '`']),
                None => {
                    let compact: String = rest.chars().filter(|one| !one.is_whitespace()).collect();
                    compact.starts_with("\"$(") || compact.starts_with("$(")
                }
            };
            handed && network(rest)
        })
    })
}

fn saved_then_run(lines: &[String]) -> bool {
    lines.iter().enumerate().any(|(at, line)| {
        saved_file(line).is_some_and(|file| {
            let after_save = line
                .find(&file)
                .map_or("", |found| &line[found + file.len()..]);
            runs_file(after_save, &file)
                || lines[at + 1..].iter().any(|later| runs_file(later, &file))
        })
    })
}

fn saved_file(line: &str) -> Option<String> {
    if !network(line) {
        return None;
    }
    let words: Vec<&str> = line.split_whitespace().collect();
    words
        .windows(2)
        .find(|pair| SAVED_TO.contains(&pair[0]))
        .map(|pair| pair[1].trim_matches(['"', '\'']).to_string())
        .filter(|file| file.len() > 1 && file != "-")
}

fn runs_file(line: &str, file: &str) -> bool {
    let named = |said: &str| {
        let said = said.trim_start_matches(['"', '\'']);
        said.strip_prefix("./").unwrap_or(said).starts_with(file)
    };
    line.split(['&', ';', '|'])
        .map(str::trim_start)
        .any(|part| {
            let by_runner = RUNNERS
                .iter()
                .filter_map(|runner| part.strip_prefix(runner))
                .any(|rest| named(rest.trim_start()));
            by_runner || ((file.contains('/') || part.starts_with("./")) && named(part))
        })
}

fn credentials(line: &str) -> bool {
    CREDENTIALS.iter().any(|path| line.contains(path))
        || CREDENTIAL_TOOLS.iter().any(|word| has_word(line, word))
        || dot_env(line)
}

fn dot_env(line: &str) -> bool {
    line.match_indices(DOT_ENV).any(|(at, _)| {
        let before = line[..at].chars().next_back();
        let after = line[at + DOT_ENV.len()..].chars().next();
        matches!(
            before,
            None | Some(' ' | '/' | '"' | '\'' | '~' | '=' | '(')
        ) && !after.is_some_and(word_char)
    })
}

fn has_word(line: &str, word: &str) -> bool {
    words_at(line, word).next().is_some()
}

fn words_at<'a>(line: &'a str, word: &'a str) -> impl Iterator<Item = usize> + 'a {
    line.match_indices(word).filter_map(move |(at, _)| {
        let end = at + word.len();
        let before = line[..at].chars().next_back();
        let after = line[end..].chars().next();
        let alone = !before.is_some_and(|one| word_char(one) || matches!(one, '.' | '/' | '-'))
            && !after.is_some_and(|one| word_char(one) || one == '/');
        alone.then_some(end)
    })
}

fn word_char(one: char) -> bool {
    one.is_alphanumeric() || one == '_'
}

#[cfg(test)]
#[path = "hook_signals_test.rs"]
mod tests;
