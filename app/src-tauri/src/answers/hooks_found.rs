use std::path::{Path, PathBuf};
use std::sync::Mutex;

use tisty_core::api::mcp::hook_table::ALL;
use tisty_core::api::syncing::agents::{self, Card, Event, Tools, Trigger};

use crate::wiring::found_hooks::{self, Entry, UNTIMED, Unfit};
use crate::wiring::hooks::Kind;
use crate::wiring::places::Place;
use crate::{Answer, Refusal, Session, held, wiring};
use tisty_core::api::documents::attach;
use tisty_core::api::documents::docs;
use tisty_core::api::mcp::agent;

const SCRIPT_AT_MOST: u64 = 1024 * 1024;
const KEY_CHARS: usize = 16;
const THIRD_PARTY: [&str; 4] = ["plugins", "node_modules", "extensions", "marketplaces"];
// What a native hook prints to decide or to add context; Tisty reads only its exit code.
const SPEAKS: [&str; 7] = [
    "decision",
    "permission",
    "hookspecificoutput",
    "systemmessage",
    "additionalcontext",
    "\"continue\"",
    "'continue'",
];
// A hook at the start or on a prompt speaks to the agent by printing at all.
const PRINTS: [&str; 6] = [
    "echo ",
    "write-output",
    "write-host",
    "print(",
    "console.log",
    "printf ",
];
const BESIDE: [&str; 7] = [
    "$0",
    "BASH_SOURCE",
    "dirname",
    "PSScriptRoot",
    "__file__",
    "__dirname",
    "import.meta.url",
];

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FoundHook {
    pub key: String,
    pub name: String,
    pub command: String,
    pub path: Option<String>,
    pub agents: Vec<String>,
    pub files: Vec<String>,
    pub event: Option<String>,
    pub tools: Option<String>,
    pub timeout: u32,
    pub unfit: Option<&'static str>,
    /// The matcher read, when it is what keeps the hook out.
    pub matcher: Option<String>,
    /// What it could be changed to so it is brought; empty when only no matcher fits.
    pub fits: Vec<String>,
    pub third_party: bool,
    pub speaks: bool,
    pub beside: bool,
    #[serde(skip)]
    pub(super) from: Vec<(Kind, PathBuf, Entry)>,
}

struct Script {
    path: PathBuf,
    name: String,
    text: String,
}

fn unfit_word(why: Unfit) -> &'static str {
    match why {
        Unfit::Moment => "moment",
        Unfit::Inline => "inline",
        Unfit::Variable => "variable",
        Unfit::Arguments => "arguments",
        Unfit::Extension => "extension",
    }
}

fn unfit_key(why: &str) -> &'static str {
    match why {
        "moment" | "matcher" | "narrower" => "agentHookFoundMoment",
        "inline" => "agentHookFoundInline",
        "variable" => "agentHookFoundVariable",
        "arguments" => "agentHookFoundArguments",
        "extension" => "agentHookFoundExtension",
        "missing" => "agentHookFoundMissing",
        "outside" => "agentHookFoundOutside",
        "tooBig" => "agentHookFoundTooBig",
        "notText" => "agentHookFoundNotText",
        "secret" => "agentHookFoundSecret",
        "nameBad" => "agentHookFoundNameBad",
        "nameTaken" => "agentHookFoundNameTaken",
        _ => "agentHookFoundGone",
    }
}

fn hook_names(session: &Session) -> Vec<String> {
    super::agents_sync::bodies(session)
        .iter()
        .filter_map(|(_, body)| Card::of(body))
        .filter(|card| card.kind == agents::Kind::Hook)
        .map(|card| card.name)
        .collect()
}

pub(super) fn canonical(at: &Path) -> Option<PathBuf> {
    dunce_free(std::fs::canonicalize(at).ok()?)
}

fn dunce_free(at: PathBuf) -> Option<PathBuf> {
    let said = at.to_string_lossy();
    Some(match said.strip_prefix(r"\\?\") {
        Some(rest) if !rest.starts_with("UNC\\") => PathBuf::from(rest),
        _ => at,
    })
}

fn script(path: &Path, home: &Path, taken: &[String]) -> Result<Script, &'static str> {
    let at = canonical(path).ok_or("missing")?;
    if !at.starts_with(home) || !at.is_file() {
        return Err("outside");
    }
    if std::fs::metadata(&at).map_err(|_| "missing")?.len() > SCRIPT_AT_MOST {
        return Err("tooBig");
    }
    let bytes = std::fs::read(&at).map_err(|_| "missing")?;
    if agent::secret_in(&bytes).is_some() {
        return Err("secret");
    }
    let text = String::from_utf8(bytes).map_err(|_| "notText")?;
    let name = at
        .file_name()
        .map(|leaf| leaf.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    if !agents::hook_name(&name) {
        return Err("nameBad");
    }
    if taken.contains(&name) {
        return Err("nameTaken");
    }
    Ok(Script {
        path: at,
        name,
        text,
    })
}

pub(super) fn third_party(at: &Path, home: &Path) -> bool {
    let inside = at.strip_prefix(home).unwrap_or(at);
    let named = inside.components().any(|one| {
        let low = one.as_os_str().to_string_lossy().to_lowercase();
        THIRD_PARTY.contains(&low.as_str())
    });
    let cloned = at
        .ancestors()
        .skip(1)
        .take_while(|one| *one != home && one.starts_with(home))
        .any(|one| one.join(".git").exists());
    named || cloned
}

pub(super) fn speaks(text: &str, event: Option<Event>) -> bool {
    let low = text.to_lowercase();
    let prints = matches!(event, Some(Event::Start | Event::Prompt))
        && PRINTS.iter().any(|said| low.contains(said));
    prints || SPEAKS.iter().any(|said| low.contains(said))
}

pub(super) fn beside(text: &str) -> bool {
    BESIDE.iter().any(|one| text.contains(one))
        || text.lines().any(|line| {
            line.trim_start().starts_with("source ") || line.trim_start().starts_with(". ")
        })
}

fn key_of(said: &str) -> String {
    let print = attach::printed(said.as_bytes());
    print.get(..KEY_CHARS).unwrap_or(&print).to_string()
}

fn looked(kind: Kind, entry: &Entry, place: &Place, home: &Path, taken: &[String]) -> FoundHook {
    let trigger = found_hooks::trigger_of(kind, entry);
    let path = found_hooks::script_of(&entry.command, place);
    let mut one = FoundHook {
        key: String::new(),
        name: String::new(),
        command: entry.command.clone(),
        path: path.as_ref().ok().map(|at| {
            canonical(at)
                .unwrap_or_else(|| at.clone())
                .display()
                .to_string()
        }),
        agents: Vec::new(),
        files: Vec::new(),
        event: trigger.map(|(event, _)| event.word().to_string()),
        tools: trigger.map(|(_, tools)| tools.word().to_string()),
        timeout: entry.timeout.unwrap_or(UNTIMED),
        unfit: None,
        matcher: None,
        fits: Vec::new(),
        third_party: false,
        speaks: false,
        beside: false,
        from: Vec::new(),
    };
    let misfit = trigger
        .is_none()
        .then(|| found_hooks::misfit_of(kind, entry))
        .flatten();
    if let Some(misfit) = &misfit {
        one.matcher = Some(misfit.said.clone());
        one.fits = match misfit.wider {
            Some(wider) => vec![wider.to_string()],
            None => misfit.fits.iter().map(|it| (*it).to_string()).collect(),
        };
    }
    let checked = match (&path, trigger, &misfit) {
        (Err(why), _, _) => Err(unfit_word(*why)),
        (_, None, Some(misfit)) if misfit.wider.is_some() => Err("narrower"),
        (_, None, Some(_)) => Err("matcher"),
        (_, None, None) => Err(unfit_word(Unfit::Moment)),
        (Ok(at), Some(_), _) => script(at, home, taken),
    };
    match checked {
        Ok(found) => {
            one.third_party = third_party(&found.path, home);
            one.speaks = speaks(&found.text, trigger.map(|(event, _)| event));
            one.beside = beside(&found.text);
            one.path = Some(found.path.display().to_string());
            one.name = found.name;
        }
        Err(why) => one.unfit = Some(why),
    }
    let same = match &one.unfit {
        None => format!(
            "{}|{:?}|{:?}",
            one.path.as_deref().unwrap_or_default(),
            one.event,
            one.tools
        ),
        Some(_) => format!("{}|{}|{}", kind.client(), entry.event, entry.command),
    };
    one.key = key_of(&same);
    one
}

fn found(place: &Place, taken: &[String]) -> Vec<FoundHook> {
    let Some(home) = canonical(&place.home) else {
        return Vec::new();
    };
    let mut all: Vec<FoundHook> = Vec::new();
    for kind in ALL {
        for file in found_hooks::files(kind, place) {
            let Ok(text) = std::fs::read_to_string(&file) else {
                continue;
            };
            for entry in found_hooks::entries(kind, &text) {
                let one = looked(kind, &entry, place, &home, taken);
                let shown = file.display().to_string();
                let at = match all.iter().position(|seen| seen.key == one.key) {
                    Some(at) => at,
                    None => {
                        all.push(one);
                        all.len() - 1
                    }
                };
                let held = &mut all[at];
                let agent = kind.client().to_string();
                if !held.agents.contains(&agent) {
                    held.agents.push(agent);
                }
                if !held.files.contains(&shown) {
                    held.files.push(shown);
                }
                held.timeout = held.timeout.max(entry.timeout.unwrap_or(UNTIMED));
                held.from.push((kind, file.clone(), entry));
            }
        }
    }
    all
}

fn brought(session: &mut Session, place: &Place, key: &str) -> Answer<docs::Doc> {
    let one = found(place, &hook_names(session))
        .into_iter()
        .find(|one| one.key == key)
        .ok_or_else(|| Refusal::of("agentHookFoundGone"))?;
    if let Some(why) = one.unfit {
        return Err(Refusal::of(unfit_key(why)));
    }
    let home = canonical(&place.home).ok_or_else(|| Refusal::of("agentHookFoundGone"))?;
    let path = PathBuf::from(one.path.clone().unwrap_or_default());
    let found =
        script(&path, &home, &hook_names(session)).map_err(|why| Refusal::of(unfit_key(why)))?;
    let unread = || Refusal::of("agentHookUnread");
    let trigger = Trigger {
        event: one
            .event
            .as_deref()
            .and_then(Event::read)
            .ok_or_else(unread)?,
        tools: one
            .tools
            .as_deref()
            .and_then(Tools::read)
            .ok_or_else(unread)?,
        timeout: one.timeout.min(agents::TIMEOUT_AT_MOST),
        agents: one.agents.clone(),
    };
    let me = session.config.device_id.clone();
    let body = agents::hook_doc(&found.name, Some(&me), &trigger, &found.text)
        .map_err(super::agents_sync::refused)?;
    let at = super::user_hooks::mine_made(session, &me)?;
    let made = super::papers::made_with(session, Some(at), None, &body)?;
    remembered(session, &made.id, &found, &one);
    Ok(made)
}

// Where it came from, so that once registered Tisty can offer to take the agent's own entry out.
fn remembered(session: &Session, file: &str, found: &Script, one: &FoundHook) {
    let from = one
        .from
        .iter()
        .map(|(kind, at, entry)| {
            let text = std::fs::read_to_string(at).unwrap_or_default();
            let print = match found_hooks::located(*kind, &text, entry).as_slice() {
                [only] => found_hooks::print_said(&only.raw),
                _ => String::new(),
            };
            agents::BroughtFrom {
                agent: kind.client().to_string(),
                at: at.display().to_string(),
                event: entry.event.clone(),
                matcher: entry.matcher.clone(),
                command: entry.command.clone(),
                timeout: entry.timeout,
                print,
                taken: None,
            }
        })
        .collect();
    let data = session.paths.data();
    let mut ledger = agents::Ledger::open(data, &super::agents_sync::here());
    ledger.bring_from(
        file,
        agents::Brought {
            script: found.path.display().to_string(),
            script_print: attach::printed(found.text.as_bytes()),
            from,
        },
    );
    let _ = ledger.keep(data);
}

#[tauri::command(async)]
pub fn agent_hooks_found(session: tauri::State<'_, Mutex<Session>>) -> Vec<FoundHook> {
    let taken = hook_names(&held(&session));
    wiring::hooks_place(None)
        .map(|place| found(&place, &taken))
        .unwrap_or_default()
}

#[tauri::command(async)]
pub fn agent_hook_bring(
    session: tauri::State<'_, Mutex<Session>>,
    key: String,
) -> Answer<docs::Doc> {
    let place = wiring::hooks_place(None).map_err(super::wired::stuck)?;
    brought(&mut held(&session), &place, &key)
}

#[cfg(test)]
#[path = "hooks_found_test.rs"]
mod tests;
