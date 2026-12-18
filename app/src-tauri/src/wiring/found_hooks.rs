use std::path::{Path, PathBuf};

use serde_json::{Map, Value};
use tisty_core::api::syncing::agents::{EXTENSIONS, Event, TIMEOUT_AT_MOST, Tools};

use super::Stuck;
use super::files;
use super::hook_clients::Wired;
use super::hooks::Kind;
use super::json;
use super::places::Place;
use super::user_hook_table::placed;
use tisty_core::api::documents::attach;

const COMMANDS: [&str; 5] = ["command", "exec", "bash", "powershell", "commandWindows"];
const OWN_ROOT: &str = "tisty";
// Claude Code's own wait when an entry names none.
pub const UNTIMED: u32 = 60;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub event: String,
    pub matcher: Option<String>,
    pub command: String,
    pub timeout: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Unfit {
    Moment,
    Inline,
    Variable,
    Arguments,
    Extension,
}

// Copilot reads every `*.json` beside the file Tisty writes for itself.
pub fn files(kind: Kind, place: &Place) -> Vec<PathBuf> {
    let Some(at) = kind.file(place) else {
        return Vec::new();
    };
    if kind != Kind::Copilot {
        return vec![at];
    }
    let Some(folder) = at.parent() else {
        return Vec::new();
    };
    let Ok(read) = std::fs::read_dir(folder) else {
        return Vec::new();
    };
    let mut all: Vec<PathBuf> = read
        .filter_map(Result::ok)
        .map(|one| one.path())
        .filter(|one| one.extension().is_some_and(|ext| ext == "json"))
        .collect();
    all.sort();
    all
}

pub fn entries(kind: Kind, text: &str) -> Vec<Entry> {
    let Some(doc) = json::value(text) else {
        return Vec::new();
    };
    holders(kind, &doc)
        .into_iter()
        .flat_map(|holder| {
            holder
                .iter()
                .flat_map(move |(event, list)| in_event(kind, event, list))
        })
        .filter(|one| !own(&one.command))
        .collect()
}

fn holders(kind: Kind, doc: &Value) -> Vec<&Map<String, Value>> {
    let Some(top) = doc.as_object() else {
        return Vec::new();
    };
    match kind {
        // Antigravity names each hook at the top, Tisty's own as `tisty` and `tisty-<name>`.
        Kind::Antigravity => top
            .iter()
            .filter(|(key, _)| !key.starts_with(OWN_ROOT))
            .filter_map(|(_, one)| one.as_object())
            .collect(),
        _ => match kind.root() {
            Some(root) => top
                .get(root)
                .and_then(Value::as_object)
                .into_iter()
                .collect(),
            None => vec![top],
        },
    }
}

fn in_event(kind: Kind, event: &str, list: &Value) -> Vec<Entry> {
    let Some(list) = list.as_array() else {
        return Vec::new();
    };
    let mut all = Vec::new();
    for group in list {
        let matcher = group
            .get("matcher")
            .and_then(Value::as_str)
            .map(str::to_string);
        match group.get("hooks").and_then(Value::as_array) {
            Some(inner) => all.extend(
                inner
                    .iter()
                    .filter_map(|one| entry(kind, event, matcher.clone(), one)),
            ),
            None => all.extend(entry(kind, event, matcher, group)),
        }
    }
    all
}

fn entry(kind: Kind, event: &str, matcher: Option<String>, run: &Value) -> Option<Entry> {
    let program = COMMANDS
        .iter()
        .find_map(|field| run.get(*field).and_then(Value::as_str))?;
    let args: Vec<String> = run
        .get("args")
        .and_then(Value::as_array)
        .map(|all| all.iter().filter_map(Value::as_str).map(quoted).collect())
        .unwrap_or_default();
    let command = std::iter::once(program.trim().to_string())
        .chain(args)
        .collect::<Vec<_>>()
        .join(" ");
    Some(Entry {
        event: event.to_string(),
        matcher,
        command,
        timeout: timeout_of(kind, run),
    })
}

fn quoted(arg: &str) -> String {
    match arg.contains(char::is_whitespace) {
        true => format!("\"{arg}\""),
        false => arg.to_string(),
    }
}

// Gemini CLI and Qwen Code count milliseconds; Copilot calls it `timeoutSec`.
fn timeout_of(kind: Kind, run: &Value) -> Option<u32> {
    let (field, per_second) = match kind {
        Kind::Gemini | Kind::Qwen => ("timeout", 1_000),
        Kind::Copilot => ("timeoutSec", 1),
        _ => ("timeout", 1),
    };
    let said = run.get(field)?.as_u64()?;
    let seconds = said
        .div_ceil(per_second)
        .clamp(1, u64::from(TIMEOUT_AT_MOST));
    u32::try_from(seconds).ok()
}

fn own(command: &str) -> bool {
    let low = command.to_lowercase();
    low.contains(OWN_ROOT) && (low.contains("run-hook") || low.contains(" hook "))
}

pub fn trigger_of(kind: Kind, entry: &Entry) -> Option<(Event, Tools)> {
    let asked = matcher_of(entry.matcher.as_deref());
    Event::ALL.into_iter().find_map(|event| {
        Tools::ALL
            .into_iter()
            .filter(|tools| event.on_tools() || *tools == Tools::Any)
            .find(|tools| {
                placed(kind, event, *tools).is_some_and(|at| {
                    at.event == entry.event && same_tools(kind, asked, matcher_of(at.matcher))
                })
            })
            .map(|tools| (event, tools))
    })
}

fn matcher_of(said: Option<&str>) -> Option<&str> {
    said.map(str::trim)
        .filter(|one| !matches!(*one, "" | "*" | ".*"))
}

// Spelled another way, a matcher that names the same tools still runs at the same calls.
fn same_tools(kind: Kind, asked: Option<&str>, ours: Option<&str>) -> bool {
    match (asked, ours) {
        (None, None) => true,
        (Some(asked), Some(ours)) => {
            asked == ours || names(kind, asked).is_some_and(|said| names(kind, ours) == Some(said))
        }
        _ => false,
    }
}

// Only a plain list of tool names is read as one: `^A$`, `^(A|B)$`, and `A` or `A|B` where the
// agent takes bare names as exact, as Claude Code does; elsewhere a bare name is an open pattern.
fn names(kind: Kind, said: &str) -> Option<std::collections::BTreeSet<&str>> {
    let anchored = (said.starts_with('^'), said.ends_with('$'));
    let bare = match anchored {
        (true, true) => &said[1..said.len() - 1],
        (false, false) if kind == Kind::Claude => said,
        _ => return None,
    };
    let (bare, grouped) = match bare.strip_prefix('(').and_then(|it| it.strip_suffix(')')) {
        Some(inner) => (inner, true),
        None => (bare, false),
    };
    // `^A|B$` reads as «starts with A or ends with B», never as the two names.
    if anchored.0 && !grouped && bare.contains('|') {
        return None;
    }
    let all: std::collections::BTreeSet<&str> = bare.split('|').collect();
    all.iter()
        .all(|one| !one.is_empty() && one.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'))
        .then_some(all)
}

/// Why a hook at a moment Tisty writes is still not brought: its matcher, and the ones that would be.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Misfit {
    pub said: String,
    /// Tisty's own matcher that covers every tool it names and more: bringing it would widen it.
    pub wider: Option<&'static str>,
    /// Every matcher Tisty writes at that moment; leaving it empty is always one more.
    pub fits: Vec<&'static str>,
}

// Cursor keeps each kind of tool at a moment of its own, so a matcher there is told as its moment.
pub fn misfit_of(kind: Kind, entry: &Entry) -> Option<Misfit> {
    if kind == Kind::Cursor {
        return None;
    }
    let said = matcher_of(entry.matcher.as_deref())?;
    let mut known = false;
    let mut fits = Vec::new();
    for event in Event::ALL {
        for tools in Tools::ALL {
            if !(event.on_tools() || tools == Tools::Any) {
                continue;
            }
            let Some(at) = placed(kind, event, tools).filter(|at| at.event == entry.event) else {
                continue;
            };
            known = true;
            if let Some(ours) = matcher_of(at.matcher).filter(|one| !fits.contains(one)) {
                fits.push(ours);
            }
        }
    }
    if !known {
        return None;
    }
    let asked = names(kind, said);
    let wider = fits.iter().copied().find(|ours| {
        asked
            .as_ref()
            .zip(names(kind, ours))
            .is_some_and(|(asked, ours)| asked.is_subset(&ours) && asked.len() < ours.len())
    });
    Some(Misfit {
        said: said.to_string(),
        wider,
        fits,
    })
}

pub fn script_of(command: &str, place: &Place) -> Result<PathBuf, Unfit> {
    let words = words(command).ok_or(Unfit::Inline)?;
    let mut rest: &[String] = &words;
    if rest.first().map(String::as_str) == Some("&") {
        rest = &rest[1..];
    }
    let (first, after) = rest.split_first().ok_or(Unfit::Inline)?;
    let (runner, path, extra) = match extension(first) {
        Some(_) => (None, first, after),
        None => {
            let runner = interpreter(first).ok_or(Unfit::Inline)?;
            let after = flags_skipped(runner, after)?;
            let (path, extra) = after.split_first().ok_or(Unfit::Inline)?;
            (Some(runner), path, extra)
        }
    };
    if !extra.is_empty() {
        return Err(Unfit::Arguments);
    }
    let ext = extension(path).ok_or(Unfit::Extension)?;
    if runner.is_some_and(|runner| !runs(runner, ext)) {
        return Err(Unfit::Extension);
    }
    expanded(path, place)
}

fn words(command: &str) -> Option<Vec<String>> {
    if command.contains(['|', ';', '>', '<', '`', '\n']) || command.contains("&&") {
        return None;
    }
    let mut all = Vec::new();
    let mut now = String::new();
    let mut quote: Option<char> = None;
    let mut started = false;
    for c in command.chars() {
        match quote {
            Some(open) if c == open => quote = None,
            Some(_) => now.push(c),
            None if c == '"' || c == '\'' => {
                quote = Some(c);
                started = true;
            }
            None if c.is_whitespace() => {
                if started {
                    all.push(std::mem::take(&mut now));
                    started = false;
                }
            }
            None => {
                now.push(c);
                started = true;
            }
        }
    }
    if quote.is_some() {
        return None;
    }
    if started {
        all.push(now);
    }
    Some(all)
}

fn leaf(said: &str) -> &str {
    said.rsplit(['/', '\\']).next().unwrap_or(said)
}

fn extension(said: &str) -> Option<&'static str> {
    let (stem, ext) = leaf(said).rsplit_once('.')?;
    let ext = ext.to_ascii_lowercase();
    (!stem.is_empty())
        .then(|| EXTENSIONS.into_iter().find(|one| *one == ext))
        .flatten()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Runner {
    Shell,
    Python,
    Node,
    PowerShell,
}

fn interpreter(said: &str) -> Option<Runner> {
    let name = leaf(said).to_ascii_lowercase();
    let name = name.strip_suffix(".exe").unwrap_or(&name);
    Some(match name {
        "bash" | "sh" | "zsh" => Runner::Shell,
        "python" | "python3" | "py" => Runner::Python,
        "node" => Runner::Node,
        "pwsh" | "powershell" => Runner::PowerShell,
        _ => return None,
    })
}

fn runs(runner: Runner, ext: &str) -> bool {
    matches!(
        (runner, ext),
        (Runner::Shell, "sh")
            | (Runner::Python, "py")
            | (Runner::Node, "js")
            | (Runner::PowerShell, "ps1")
    )
}

// Only flags that change how PowerShell starts, never what the script is given.
fn flags_skipped(runner: Runner, words: &[String]) -> Result<&[String], Unfit> {
    if runner != Runner::PowerShell {
        return Ok(words);
    }
    let mut rest = words;
    while let Some((flag, after)) = rest.split_first() {
        let low = flag.to_ascii_lowercase();
        rest = match low.as_str() {
            "-noprofile" | "-nologo" | "-noninteractive" => after,
            "-executionpolicy" => after.get(1..).ok_or(Unfit::Inline)?,
            "-file" => return Ok(after),
            _ if low.starts_with('-') => return Err(Unfit::Arguments),
            _ => return Ok(rest),
        };
    }
    Ok(rest)
}

const HOMED: [&str; 7] = [
    "~/",
    "~\\",
    "$HOME/",
    "${HOME}/",
    "%USERPROFILE%\\",
    "%USERPROFILE%/",
    "$env:USERPROFILE\\",
];

// Claude Code runs hooks through Git Bash on Windows, where `/c/Users` is `C:\Users`.
fn drive_of(path: &str) -> Option<PathBuf> {
    let (drive, after) = path.strip_prefix('/')?.split_once('/')?;
    let letter = drive
        .chars()
        .next()
        .filter(|c| drive.len() == 1 && c.is_ascii_alphabetic())?;
    Some(PathBuf::from(format!(
        "{}:\\{}",
        letter.to_ascii_uppercase(),
        after.replace('/', "\\")
    )))
}

fn expanded(path: &str, place: &Place) -> Result<PathBuf, Unfit> {
    let home: &Path = &place.home;
    if let Some(rest) = HOMED.iter().find_map(|lead| path.strip_prefix(lead)) {
        if rest.contains(['$', '%']) {
            return Err(Unfit::Variable);
        }
        return Ok(home.join(rest));
    }
    if path.contains(['$', '%', '~']) {
        return Err(Unfit::Variable);
    }
    if super::hooks::windows(place)
        && let Some(at) = drive_of(path)
    {
        return Ok(at);
    }
    let at = PathBuf::from(path);
    match at.is_absolute() {
        true => Ok(at),
        false => Err(Unfit::Variable),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Located {
    list: usize,
    span: (usize, usize),
    pub raw: String,
}

pub fn located(kind: Kind, text: &str, wanted: &Entry) -> Vec<Located> {
    let raw = text.as_bytes();
    let mut all = Vec::new();
    for holder in span_holders(kind, text) {
        let Some(list) = json::member(raw, holder, &wanted.event).map(|it| it.value.0) else {
            continue;
        };
        for group in json::elements(raw, list).unwrap_or_default() {
            let piece = &text[group.0..group.1];
            let matcher = json::value(piece).and_then(|one| {
                one.get("matcher")
                    .and_then(Value::as_str)
                    .map(str::to_string)
            });
            let inner = json::member(raw, group.0, "hooks")
                .map(|it| it.value.0)
                .filter(|at| raw.get(*at) == Some(&b'['));
            let (within, runs) = match inner {
                Some(inner) => (inner, json::elements(raw, inner).unwrap_or_default()),
                None => (list, vec![group]),
            };
            // The only run of a group goes with its group, so no empty group is left behind.
            let alone = inner.is_some() && runs.len() == 1;
            all.extend(
                runs.into_iter()
                    .filter(|one| fits(kind, wanted, matcher.clone(), &text[one.0..one.1]))
                    .map(|span| match alone {
                        true => (list, group),
                        false => (within, span),
                    })
                    .map(|(list, span)| Located {
                        list,
                        span,
                        raw: text[span.0..span.1].to_string(),
                    }),
            );
        }
    }
    all
}

fn span_holders(kind: Kind, text: &str) -> Vec<usize> {
    let raw = text.as_bytes();
    let Some(root) = json::opens(raw) else {
        return Vec::new();
    };
    let named = |key: &str| json::member(raw, root, key).map(|it| it.value.0);
    let all: Vec<usize> = match kind {
        Kind::Antigravity => json::value(text)
            .and_then(|doc| doc.as_object().cloned())
            .map(|top| {
                top.keys()
                    .filter(|key| !key.starts_with(OWN_ROOT))
                    .filter_map(|key| named(key))
                    .collect()
            })
            .unwrap_or_default(),
        _ => match kind.root() {
            Some(key) => named(key).into_iter().collect(),
            None => vec![root],
        },
    };
    all.into_iter()
        .filter(|at| raw.get(*at) == Some(&b'{'))
        .collect()
}

fn fits(kind: Kind, wanted: &Entry, matcher: Option<String>, piece: &str) -> bool {
    json::value(piece)
        .and_then(|run| entry(kind, &wanted.event, matcher, &run))
        .as_ref()
        == Some(wanted)
}

/// The text without that one entry, and only when nothing but it, its comma and its blanks went.
pub fn without(text: &str, one: &Located) -> Option<String> {
    let now = json::cut(text, one.list, one.span)?;
    (json::valid(&now) && only_cut(text, &now, &one.raw)).then_some(now)
}

fn only_cut(was: &str, now: &str, raw: &str) -> bool {
    let (was_b, now_b) = (was.as_bytes(), now.as_bytes());
    if now_b.len() >= was_b.len() {
        return false;
    }
    let gone_len = was_b.len() - now_b.len();
    let head = was_b.iter().zip(now_b).take_while(|(a, b)| a == b).count();
    let tail = was_b
        .iter()
        .rev()
        .zip(now_b.iter().rev())
        .take_while(|(a, b)| a == b)
        .count();
    // Neighbours that read alike let the cut sit anywhere from `now.len() - tail` to `head`.
    (now_b.len().saturating_sub(tail)..=head.min(now_b.len())).any(|at| {
        let Some(gone) = was.get(at..at + gone_len) else {
            return false;
        };
        gone.matches(raw).count() == 1
            && gone
                .replacen(raw, "", 1)
                .chars()
                .all(|c| c.is_whitespace() || c == ',')
    })
}

/// The entry put back where its moment lists them, as it was; nothing when it is already there.
pub fn with_back(kind: Kind, text: &str, wanted: &Entry, raw: &str) -> Option<String> {
    if !located(kind, text, wanted).is_empty() {
        return Some(text.to_string());
    }
    let bytes = text.as_bytes();
    let holder = span_holders(kind, text).first().copied();
    let grouped = json::value(raw).is_some_and(|one| one.get("hooks").is_some());
    let piece = match (kind, &wanted.matcher) {
        _ if grouped => raw.to_string(),
        (Kind::Cursor | Kind::Copilot, _) => raw.to_string(),
        (_, Some(matcher)) => format!(
            "{{ \"matcher\": {}, \"hooks\": [{raw}] }}",
            serde_json::to_string(matcher).ok()?
        ),
        (_, None) => format!("{{ \"hooks\": [{raw}] }}"),
    };
    // Taking Tisty's own entry out may have dropped the moment's list, or its root, since.
    let list = format!("[\n{piece}\n]");
    let now = match holder.and_then(|at| json::member(bytes, at, &wanted.event)) {
        Some(it) if bytes.get(it.value.0) == Some(&b'[') => json::push(text, it.value.0, &piece)?,
        Some(_) => return None,
        None if matches!(kind, Kind::Antigravity) => return None,
        None => match kind.root() {
            Some(root) => json::set(text, root, &wanted.event, &list)?,
            None => json::set_top(text, &wanted.event, &list)?,
        },
    };
    let back = json::valid(&now) && located(kind, &now, wanted).len() == 1;
    back.then_some(now)
}

fn linked(at: &Path) -> bool {
    std::fs::symlink_metadata(at).is_ok_and(|meta| meta.file_type().is_symlink())
}

pub fn take_out(
    kind: Kind,
    place: &Place,
    at: &Path,
    wanted: &Entry,
    print: &str,
) -> Result<String, Stuck> {
    let puzzling = || Stuck::HooksPuzzling(at.display().to_string());
    if linked(at) {
        return Err(Stuck::Linked(at.display().to_string()));
    }
    let was = files::text(at)?;
    let [one] = located(kind, &was, wanted)
        .try_into()
        .map_err(|_| puzzling())?;
    if attach::printed(one.raw.as_bytes()) != print {
        return Err(puzzling());
    }
    let now = without(&was, &one).ok_or_else(puzzling)?;
    files::Writes::default().change(at, &was, &now, place.moved_aside(at))?;
    Ok(one.raw)
}

pub fn put_back(
    kind: Kind,
    place: &Place,
    at: &Path,
    wanted: &Entry,
    raw: &str,
) -> Result<(), Stuck> {
    if linked(at) {
        return Err(Stuck::Linked(at.display().to_string()));
    }
    let was = files::text(at)?;
    let now = with_back(kind, &was, wanted, raw)
        .ok_or_else(|| Stuck::HooksPuzzling(at.display().to_string()))?;
    files::Writes::default().change(at, &was, &now, place.moved_aside(at))
}

/// What an entry says, whatever its indent: Tisty's own writes around it may lay the same entry out anew.
pub fn print_said(raw: &str) -> String {
    let said = json::value(raw).map(|one| one.to_string());
    attach::printed(said.as_deref().unwrap_or(raw).as_bytes())
}

pub fn is_linked(at: &Path) -> bool {
    linked(at)
}

#[cfg(test)]
#[path = "found_hooks_test.rs"]
mod tests;
