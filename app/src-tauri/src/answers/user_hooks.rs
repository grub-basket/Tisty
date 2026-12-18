use std::sync::Mutex;
use std::time::Duration;

use serde_json::json;
use tisty_core::api::syncing::agents::{
    self, Card, Event, HookYes, Ledger, Reach, Seen, Tools, Trigger, hook_run,
};

use std::path::Path;

use tisty_core::api::mcp::hook_meter::{self, Declared};
use tisty_core::api::mcp::hook_runs::{self, Call, Calls};
use tisty_core::witness::{self, Fact, channel};

use crate::wiring::places::Place;
use crate::wiring::user_hooks::{self, AgentHook, Hook};
use crate::{Answer, Refusal, Session, held, wiring};
use tisty_core::api::documents::docs;
use tisty_core::api::documents::places;
use tisty_core::api::mcp::hook_ran;

const TRY_AS: &str = "tisty-try";

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HookLook {
    pub file: String,
    pub name: String,
    pub script: String,
    pub event: String,
    pub tools: String,
    pub timeout: u32,
    pub agents: Vec<String>,
    pub print: String,
    pub state: &'static str,
    pub door: bool,
    pub kept: bool,
    pub here: Vec<AgentHook>,
    pub distros: Vec<DistroHook>,
    /// The script type nothing on this computer runs, found by path alone: the agent may see another PATH.
    pub missing: Option<String>,
    pub came: Option<Came>,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Came {
    pub via: Option<String>,
    pub at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DistroHook {
    pub name: String,
    pub state: &'static str,
    /// The copy its yes names is still in the distro's folder, so the version registered there runs.
    pub kept: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Tried {
    pub code: Option<i32>,
    pub said: String,
    pub timed_out: bool,
    pub took_ms: u64,
    pub missing: Option<String>,
}

struct Opened {
    card: Card,
    trigger: Trigger,
    body: String,
    print: String,
    seen: Seen,
    ledger: Ledger,
}

fn opened(session: &Session, file: &str) -> Answer<Opened> {
    let body = super::agents_sync::bodies(session)
        .into_iter()
        .find(|(one, _)| one == file)
        .map(|(_, body)| body)
        .ok_or_else(|| Refusal::of("noSuchDoc"))?;
    let card = Card::of(&body).ok_or_else(|| Refusal::of("agentHookUnread"))?;
    let trigger = card
        .trigger
        .clone()
        .ok_or_else(|| Refusal::of("agentHookUnread"))?;
    let machine = super::agents_sync::here();
    let ledger = Ledger::open(session.paths.data(), &machine);
    let seen = super::agents_sync::gated(session, &ledger)
        .seen(file)
        .unwrap_or(Seen::Away);
    Ok(Opened {
        print: docs::print_of_text(&body),
        card,
        trigger,
        body,
        seen,
        ledger,
    })
}

fn hook_of<'a>(card: &'a Card, trigger: &Trigger, wsl: Option<&'a str>) -> Hook<'a> {
    Hook {
        name: &card.name,
        event: trigger.event,
        tools: trigger.tools,
        timeout: trigger.timeout,
        wsl,
    }
}

fn ledger_at(session: &Session, distro: Option<&str>) -> Answer<(Ledger, Option<String>)> {
    let machine = super::agents_sync::here();
    let data = session.paths.data();
    let Some(name) = distro else {
        return Ok((Ledger::open(data, &machine), None));
    };
    let unread = || Refusal::about("wslUnread", name);
    let id = wiring::distro_id(name)
        .and_then(|id| Ledger::distro_key(&id))
        .ok_or_else(unread)?;
    let ledger = Ledger::of_distro(data, &machine, &id).ok_or_else(unread)?;
    Ok((ledger, Some(id)))
}

fn reach_of(name: &str) -> Answer<Reach> {
    let home = wiring::distro_home(name).ok_or_else(|| Refusal::about("wslHome", name))?;
    Ok(Reach {
        name: name.to_string(),
        home: home.linux,
    })
}

// A place handed in is the one to read and write; none asks for this computer's own.
fn place_of(at: Option<&Place>, distro: Option<&str>) -> Result<Place, wiring::Stuck> {
    match at {
        Some(place) => Ok(place.clone()),
        None => wiring::hooks_place(distro),
    }
}

fn here_rows(at: Option<&Place>, hook: &Hook, asked: &[String]) -> Vec<AgentHook> {
    place_of(at, None)
        .map(|place| user_hooks::verify(&place, hook, asked))
        .unwrap_or_default()
}

fn distro_state(yes: Option<&HookYes>, print: &str) -> &'static str {
    match yes {
        Some(yes) if yes.print == print => "registered",
        Some(_) => "changed",
        None => "waiting",
    }
}

fn distros_of(session: &Session, file: &str, print: &str) -> Vec<DistroHook> {
    wiring::distros()
        .into_iter()
        .filter_map(|name| {
            let (ledger, _) = ledger_at(session, Some(&name)).ok()?;
            let yes = ledger.hook_yes(file);
            let state = distro_state(yes, print);
            let kept = yes.is_some_and(|yes| {
                agents::script_kept(&ledger.scripts(session.paths.data()), yes).is_some()
            });
            Some(DistroHook { name, state, kept })
        })
        .collect()
}

fn state_of(seen: Seen, yes: Option<&HookYes>) -> &'static str {
    match seen {
        Seen::HookRegistered => "registered",
        Seen::HookWaiting if yes.is_some() => "changed",
        Seen::HookWaiting => "waiting",
        Seen::NotAgreed => "notAgreed",
        Seen::PlacedByAgent => "placedByAgent",
        Seen::OtherComputer | Seen::Apart => "elsewhere",
        _ => "away",
    }
}

fn looked(session: &Session, file: &str) -> Answer<HookLook> {
    looked_at(session, file, None)
}

fn looked_at(session: &Session, file: &str, at: Option<&Place>) -> Answer<HookLook> {
    let open = opened(session, file)?;
    let script = agents::rendered(&open.body)
        .ok()
        .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
        .unwrap_or_default();
    let yes = open.ledger.hook_yes(file);
    let (hook, asked) = running(yes, None).unwrap_or_else(|| {
        (
            hook_of(&open.card, &open.trigger, None),
            open.trigger.agents.as_slice(),
        )
    });
    let offered = matches!(open.seen, Seen::HookWaiting | Seen::HookRegistered);
    Ok(HookLook {
        file: file.to_string(),
        name: open.card.name.clone(),
        script,
        event: open.trigger.event.word().to_string(),
        tools: open.trigger.tools.word().to_string(),
        timeout: open.trigger.timeout,
        agents: open.trigger.agents.clone(),
        print: open.print.clone(),
        state: state_of(open.seen, yes),
        door: session.config.agent_id.is_some(),
        kept: yes.is_some_and(|yes| {
            agents::script_kept(&open.ledger.scripts(session.paths.data()), yes).is_some()
        }),
        here: here_rows(at, &hook, asked),
        distros: match offered {
            true => distros_of(session, file, &open.print),
            false => Vec::new(),
        },
        missing: missing_for(&open.card.name),
        came: came_of(session, file, &open.print),
    })
}

fn came_of(session: &Session, file: &str, print: &str) -> Option<Came> {
    let kept = session.state.docs.values().find(|one| one.file == file)?;
    let came = session
        .state
        .came
        .get(&kept.id)
        .filter(|one| one.print == print)?;
    Some(Came {
        via: came.via.clone(),
        at: came.at.to_string(),
    })
}

fn missing_for(name: &str) -> Option<String> {
    match hook_run::interpreter(agents::extension(name)?) {
        Err(hook_run::NotRun::NoInterpreter(ext)) => Some(ext.to_string()),
        _ => None,
    }
}

fn seed(
    name: &str,
    trigger: &Trigger,
    here_only: Option<&tisty_core::event::DeviceId>,
) -> Answer<String> {
    if !agents::hook_name(name) {
        return Err(Refusal::of("agentHookNameBad"));
    }
    agents::hook_doc(name, here_only, trigger, starter(name)).map_err(super::agents_sync::refused)
}

// A script that only lets the call through, so the page never opens on an empty code block.
fn starter(name: &str) -> &'static str {
    match agents::extension(name) {
        Some("sh") => {
            "#!/bin/sh
exit 0
"
        }
        Some("py") => {
            "import sys

sys.exit(0)
"
        }
        Some("js") => {
            "process.exit(0);
"
        }
        _ => {
            "exit 0
"
        }
    }
}

fn named_free(session: &Session, name: &str) -> bool {
    !super::agents_sync::bodies(session).iter().any(|(_, body)| {
        Card::of(body).is_some_and(|card| card.kind == agents::Kind::Hook && card.name == name)
    })
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewHook {
    pub name: String,
    pub event: String,
    pub tools: String,
    pub timeout: u32,
    pub agents: Vec<String>,
    pub everyone: bool,
}

fn made(session: &mut Session, asked: &NewHook) -> Answer<docs::Doc> {
    let trigger = Trigger {
        event: Event::read(&asked.event).ok_or_else(|| Refusal::of("agentHookUnread"))?,
        tools: Tools::read(&asked.tools).ok_or_else(|| Refusal::of("agentHookUnread"))?,
        timeout: asked.timeout,
        agents: asked.agents.clone(),
    };
    if !named_free(session, &asked.name) {
        return Err(Refusal::of("agentHookNameTaken"));
    }
    let me = session.config.device_id.clone();
    let body = seed(&asked.name, &trigger, (!asked.everyone).then_some(&me))?;
    let at = match asked.everyone {
        true => super::agent_docs::global_made(session)?,
        false => mine_made(session, &me)?,
    };
    super::papers::made_with(session, Some(at), None, &body)
}

// A hook for this computer alone lives in this computer's own folder, the one its `on-` line names.
pub(super) fn mine_made(
    session: &mut Session,
    me: &tisty_core::event::DeviceId,
) -> Answer<tisty_core::model::FolderId> {
    let root =
        super::agents_sync::root_of(&session.state).ok_or_else(|| Refusal::of("noSuchFolder"))?;
    let (at, made) = agents::computer_folder(&session.state, root, me);
    if let Some(op) = made {
        session
            .commit_all(vec![op])
            .map_err(|e| crate::or_behind(&e, Refusal::about("cannotWrite", e.to_string())))?;
    }
    crate::folder_open(&session.state, at, true)?;
    super::placing::may_make(session, Some(at), None, places::Making::Doc)?;
    Ok(at)
}

fn registered(
    session: &Session,
    file: &str,
    print: &str,
    distro: Option<&str>,
) -> Answer<HookLook> {
    yes_kept(session, file, print, distro, true, None)
}

// Tests register with agents no catalogue knows, so they never reach a file of the person's.
#[cfg(test)]
fn kept_yes(session: &Session, file: &str, print: &str, distro: Option<&str>) -> Answer<HookLook> {
    yes_kept(session, file, print, distro, false, None)
}

pub(super) fn yes_kept(
    session: &Session,
    file: &str,
    print: &str,
    distro: Option<&str>,
    needs_taker: bool,
    at: Option<&Place>,
) -> Answer<HookLook> {
    let open = opened(session, file)?;
    let fits = matches!(open.seen, Seen::HookWaiting | Seen::HookRegistered);
    if !fits || open.print != print {
        return Err(Refusal::of("agentHookChangedSince"));
    }
    let place = place_of(at, distro).map_err(super::wired::stuck)?;
    // No agent here can take it: say so, rather than keep a yes that reaches no file.
    let rows = user_hooks::verify(
        &place,
        &hook_of(&open.card, &open.trigger, None),
        &open.trigger.agents,
    );
    if needs_taker && !user_hooks::taken(&rows) {
        return Err(Refusal::of("agentHookNoAgent"));
    }
    let (mut ledger, wsl) = ledger_at(session, distro)?;
    if !ledger.named() {
        return Err(Refusal::of("agentHookNoMachine"));
    }
    let (yes, bytes) = match distro {
        Some(_) => agents::yes_for_linux(&open.body),
        None => agents::yes_of(&open.body),
    }
    .map_err(super::agents_sync::refused)?;
    if ledger
        .hook_named(&yes.name)
        .is_some_and(|(other, _)| other != file)
    {
        return Err(Refusal::of("agentHookNameTaken"));
    }
    let reach = distro.map(reach_of).transpose()?;
    let was = ledger.hook_yes(file).cloned();
    let data = session.paths.data();
    let scripts = ledger.scripts(data);
    // Written beside the copy that runs now: until the ledger names it, the agents still run the last yes.
    agents::keep_script(&scripts, &yes, &bytes).map_err(super::agents_sync::refused)?;
    let hook = hook_of(&open.card, &open.trigger, wsl.as_deref());
    let rows =
        user_hooks::register(&place, &hook, &open.trigger.agents).map_err(super::wired::stuck)?;
    if distro.is_none() {
        // Where the copy just written did not land, the one of the last yes is about to leave.
        let stays = super::hooks_original::sitting(&rows);
        settled_before_leaving(&place, &mut ledger, data, file, &stays)?;
    }
    let mut renamed_from = None;
    if let Some(was) = was {
        let renamed = was.name != yes.name;
        let left: Vec<String> = was
            .agents
            .iter()
            .filter(|one| renamed || !yes.agents.contains(one))
            .cloned()
            .collect();
        user_hooks::unregister(&place, &was.name, &left).map_err(super::wired::stuck)?;
        renamed_from = renamed.then_some(was.name);
    }
    if let Some(reach) = reach {
        ledger.reached_by(reach);
    }
    let kept_yes = yes.clone();
    ledger.register_hook(file, yes);
    ledger.keep(data).map_err(super::agents_sync::refused)?;
    // Only once the ledger holds the new yes do the older copies go.
    if let Some(name) = renamed_from {
        agents::drop_scripts(&scripts, &name);
    }
    agents::drop_stale_scripts(&scripts, &kept_yes);
    looked_at(session, file, at)
}

// What went back into its file is kept at once, so it is never still remembered as out; stuck, the step ends before Tisty's copy leaves.
fn settled_before_leaving(
    place: &Place,
    ledger: &mut Ledger,
    data: &std::path::Path,
    file: &str,
    stays: &[String],
) -> Answer<()> {
    let out = super::hooks_original::settled(Some(place), ledger, file, stays);
    if out.changed {
        ledger.keep(data).map_err(super::agents_sync::refused)?;
    }
    match out.stuck {
        Some(why) => Err(super::wired::stuck(why)),
        None => Ok(()),
    }
}

/// `back` is the person's answer about the entries Tisty took out of the agents for this hook.
pub(super) fn unregistered(
    session: &Session,
    file: &str,
    distro: Option<&str>,
    back: bool,
    at: Option<&Place>,
) -> Answer<HookLook> {
    let data = session.paths.data();
    let (mut ledger, _) = ledger_at(session, distro)?;
    if let Some(yes) = ledger.hook_yes(file).cloned() {
        let place = place_of(at, distro).map_err(super::wired::stuck)?;
        if distro.is_none() && back {
            settled_before_leaving(&place, &mut ledger, data, file, &[])?;
        }
        user_hooks::unregister(&place, &yes.name, &yes.agents).map_err(super::wired::stuck)?;
        agents::drop_scripts(&ledger.scripts(data), &yes.name);
        if distro.is_none() {
            // Only a no leaves anything to forget here, and only once Tisty's copy is out.
            super::hooks_original::forgotten(&mut ledger, file);
        }
        ledger.drop_hook(file);
        ledger.keep(data).map_err(super::agents_sync::refused)?;
    }
    looked_at(session, file, at)
}

fn looked_in(session: &Session, file: &str, distro: &str) -> Answer<Vec<AgentHook>> {
    let open = opened(session, file)?;
    let (ledger, wsl) = ledger_at(session, Some(distro))?;
    let place = wiring::hooks_place(Some(distro)).map_err(super::wired::stuck)?;
    let (hook, asked) = running(ledger.hook_yes(file), wsl.as_deref()).unwrap_or_else(|| {
        (
            hook_of(&open.card, &open.trigger, wsl.as_deref()),
            open.trigger.agents.as_slice(),
        )
    });
    Ok(user_hooks::verify(&place, &hook, asked))
}

// What the agents' files hold is what the last yes wrote there, whatever the words say since.
pub(super) fn running<'a>(
    yes: Option<&'a HookYes>,
    wsl: Option<&'a str>,
) -> Option<(Hook<'a>, &'a [String])> {
    let yes = yes?;
    let hook = Hook {
        name: &yes.name,
        event: Event::read(&yes.event)?,
        tools: Tools::read(&yes.tools)?,
        timeout: yes.timeout,
        wsl,
    };
    Some((hook, yes.agents.as_slice()))
}

struct Trial {
    name: String,
    script: Vec<u8>,
    scratch: std::path::PathBuf,
    heard: Vec<u8>,
    event: &'static str,
    agent: String,
    timeout: Duration,
    reach: Option<Reach>,
}

// A dry run executes for real, so it takes this computer's yes, or the print of the script just shown.
fn trial(session: &Session, file: &str, print: &str, distro: Option<&str>) -> Answer<Trial> {
    let open = opened(session, file)?;
    if !matches!(open.seen, Seen::HookWaiting | Seen::HookRegistered) {
        return Err(Refusal::of("agentHookChangedSince"));
    }
    let (ledger, _) = ledger_at(session, distro)?;
    let scripts = ledger.scripts(session.paths.data());
    let kept = ledger
        .hook_yes(file)
        .filter(|yes| yes.print == open.print)
        .and_then(|yes| agents::script_kept(&scripts, yes));
    let script = match kept {
        Some(bytes) => bytes,
        None if print == open.print => {
            agents::rendered(&open.body).map_err(super::agents_sync::refused)?
        }
        None => return Err(Refusal::of("agentHookChangedSince")),
    };
    Ok(Trial {
        name: open.card.name.clone(),
        script,
        scratch: session.paths.cache().join("hooks"),
        heard: sample(open.trigger.event, open.trigger.tools),
        event: open.trigger.event.word(),
        agent: open.trigger.agents.first().cloned().unwrap_or_default(),
        timeout: Duration::from_secs(u64::from(open.trigger.timeout)),
        reach: distro.map(reach_of).transpose()?,
    })
}

fn tried(trial: Trial) -> Answer<Tried> {
    let folder = trial.reach.as_ref().map(Reach::folder);
    let scratch = match &trial.reach {
        Some(reach) => reach.scratch(),
        None => trial.scratch.clone(),
    };
    let ran = hook_run::run(hook_run::Asked {
        name: &trial.name,
        script: &trial.script,
        scratch: &scratch,
        heard: trial.heard,
        event: trial.event,
        agent: &trial.agent,
        timeout: trial.timeout,
        linux: trial
            .reach
            .as_ref()
            .zip(folder.as_deref())
            .map(|(reach, folder)| hook_run::Linux {
                distro: &reach.name,
                folder,
            }),
    });
    Ok(match ran {
        Ok(ran) => Tried {
            code: ran.code,
            said: ran.said,
            timed_out: ran.timed_out,
            took_ms: u64::try_from(ran.took.as_millis()).unwrap_or(u64::MAX),
            missing: None,
        },
        Err(hook_run::NotRun::NoInterpreter(ext)) => Tried {
            code: None,
            said: String::new(),
            timed_out: false,
            took_ms: 0,
            missing: Some(ext.to_string()),
        },
        Err(hook_run::NotRun::Io(why)) => return Err(Refusal::about("cannotWrite", why)),
    })
}

fn sample(event: Event, tools: Tools) -> Vec<u8> {
    let tool = match tools {
        Tools::Any | Tools::Shell => "Bash",
        Tools::Write => "Write",
        Tools::Mcp => "mcp__tisty__read",
    };
    let said = match event {
        Event::Start => {
            json!({ "session_id": TRY_AS, "hook_event_name": "SessionStart", "source": "startup" })
        }
        Event::Prompt => {
            json!({ "session_id": TRY_AS, "hook_event_name": "UserPromptSubmit", "prompt": "hello" })
        }
        Event::BeforeTool => json!({
            "session_id": TRY_AS, "hook_event_name": "PreToolUse", "tool_name": tool,
            "tool_input": { "command": "echo hello", "file_path": "notes.md" }
        }),
        Event::AfterTool => json!({
            "session_id": TRY_AS, "hook_event_name": "PostToolUse", "tool_name": tool,
            "tool_input": { "command": "echo hello", "file_path": "notes.md" },
            "tool_response": { "output": "hello" }
        }),
        Event::Stop => {
            json!({ "session_id": TRY_AS, "hook_event_name": "Stop", "stop_hook_active": false })
        }
    };
    said.to_string().into_bytes()
}

/// A hook goes from the agents only on proof its document is gone; changed words wait for a new yes while the last one runs.
pub(crate) fn retired(session: &Session, gate: &agents::Gate, ledger: &mut Ledger) -> bool {
    retired_at(session, gate, ledger, wiring::hooks_place(None).ok())
}

pub(super) fn retired_at(
    session: &Session,
    gate: &agents::Gate,
    ledger: &mut Ledger,
    place: Option<Place>,
) -> bool {
    let scripts = ledger.scripts(session.paths.data());
    let mut changed = false;
    for (file, yes) in hooks_of(ledger) {
        if gone_from(session, gate, &file) {
            // The agents' own entries go back first; one that cannot keeps Tisty's copy for a later round.
            let back = super::hooks_original::settled(place.as_ref(), ledger, &file, &[]);
            changed |= back.changed;
            if back.stuck.is_some() {
                continue;
            }
            let out = match &place {
                Some(place) => user_hooks::unregister(place, &yes.name, &yes.agents),
                None => Err(wiring::Stuck::NoSuch),
            };
            if let Err(why) = &out {
                left_behind(&yes, None, why);
            }
            if out.is_ok() {
                agents::drop_scripts(&scripts, &yes.name);
                ledger.drop_hook(&file);
                changed = true;
            }
        }
    }
    // What a gone document left: where it came from, and any entry that could not go back before.
    let gone: Vec<String> = ledger
        .all_brought()
        .map(|(file, _)| file.to_string())
        .filter(|file| ledger.hook_yes(file).is_none() && gone_from(session, gate, file))
        .collect();
    for file in gone {
        let back = super::hooks_original::settled(place.as_ref(), ledger, &file, &[]);
        changed |= back.changed;
        if !super::hooks_original::any_out(ledger, &file) {
            ledger.forget_brought(&file);
            changed = true;
        }
    }
    changed
}

/// Hooks the person approved before Antigravity renamed its tools follow the new names, on the same yes.
pub(crate) fn renamed(ledger: &Ledger) {
    if let Ok(place) = wiring::hooks_place(None) {
        renamed_at(ledger, &place);
    }
}

pub(super) fn renamed_at(ledger: &Ledger, place: &Place) {
    for (_, yes) in hooks_of(ledger) {
        let (Some(event), Some(tools)) = (Event::read(&yes.event), Tools::read(&yes.tools)) else {
            continue;
        };
        let hook = user_hooks::Hook {
            name: &yes.name,
            event,
            tools,
            timeout: yes.timeout,
            wsl: None,
        };
        if let Err(why) = user_hooks::renamed(place, &hook, &yes.agents) {
            witness::warn(
                channel::HOOK,
                "a hook of the person's could not take an agent's new tool names",
                &[
                    ("hook_print", Fact::Id(hook_run::print_of(&yes.name))),
                    (
                        "error",
                        Fact::Why(hook_run::unnamed(&format!("{why:?}"), &yes.name)),
                    ),
                ],
            );
        }
    }
}

fn left_behind(yes: &HookYes, distro: Option<&str>, why: &wiring::Stuck) {
    let mut facts = vec![
        ("hook_print", Fact::Id(hook_run::print_of(&yes.name))),
        (
            "error",
            Fact::Why(hook_run::unnamed(&format!("{why:?}"), &yes.name)),
        ),
    ];
    if let Some(distro) = distro {
        facts.push(("distro", Fact::Id(distro.to_string())));
    }
    witness::warn(
        channel::HOOK,
        "a hook of the person's could not be taken out of its agents",
        &facts,
    );
}

fn hooks_of(ledger: &Ledger) -> Vec<(String, HookYes)> {
    ledger
        .hooks()
        .map(|(file, yes)| (file.to_string(), yes.clone()))
        .collect()
}

fn gone_from(session: &Session, gate: &agents::Gate, file: &str) -> bool {
    let kept = session.state.docs.values().find(|one| one.file == file);
    let gone = kept.is_none_or(|one| one.archived || !agents::holds(&session.state, one));
    gone || matches!(gate.seen(file), Some(Seen::OtherComputer | Seen::Apart))
}

pub(crate) fn retired_in_distros(session: &Session, gate: &agents::Gate) {
    let data = session.paths.data();
    for name in wiring::distros() {
        let Ok((mut ledger, _)) = ledger_at(session, Some(&name)) else {
            continue;
        };
        let all = hooks_of(&ledger);
        if all.is_empty() {
            continue;
        }
        let scripts = ledger.scripts(data);
        let mut changed = false;
        for (file, yes) in all {
            if gone_from(session, gate, &file) {
                let out = wiring::hooks_place(Some(&name))
                    .and_then(|place| user_hooks::unregister(&place, &yes.name, &yes.agents));
                if let Err(why) = &out {
                    left_behind(&yes, Some(&name), why);
                }
                // As on this computer: while its agents still call it, the yes and its copy stay.
                if out.is_ok() {
                    agents::drop_scripts(&scripts, &yes.name);
                    ledger.drop_hook(&file);
                    changed = true;
                }
            }
        }
        if changed {
            let _ = ledger.keep(data);
        }
    }
}

#[tauri::command(async)]
pub fn agent_hook_new(
    session: tauri::State<'_, Mutex<Session>>,
    asked: NewHook,
) -> Answer<docs::Doc> {
    made(&mut held(&session), &asked)
}

#[tauri::command(async)]
pub fn agent_hook_look(
    session: tauri::State<'_, Mutex<Session>>,
    file: String,
) -> Answer<HookLook> {
    looked(&held(&session), &file)
}

#[tauri::command(async)]
pub fn agent_hook_register(
    session: tauri::State<'_, Mutex<Session>>,
    file: String,
    print: String,
    distro: Option<String>,
) -> Answer<HookLook> {
    registered(&held(&session), &file, &print, distro.as_deref())
}

#[tauri::command(async)]
pub fn agent_hook_unregister(
    session: tauri::State<'_, Mutex<Session>>,
    file: String,
    distro: Option<String>,
    back: Option<bool>,
) -> Answer<HookLook> {
    // Asked nothing, the entries Tisty took out go back: none is ever left out with nothing running.
    unregistered(
        &held(&session),
        &file,
        distro.as_deref(),
        back.unwrap_or(true),
        None,
    )
}

#[tauri::command(async)]
pub fn agent_hook_look_wsl(
    session: tauri::State<'_, Mutex<Session>>,
    file: String,
    distro: String,
) -> Answer<Vec<AgentHook>> {
    looked_in(&held(&session), &file, &distro)
}

#[tauri::command(async)]
pub fn agent_hook_try(
    session: tauri::State<'_, Mutex<Session>>,
    file: String,
    print: String,
    distro: Option<String>,
) -> Answer<Tried> {
    let trial = trial(&held(&session), &file, &print, distro.as_deref())?;
    tried(trial)
}

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HookMeter {
    pub file: Option<String>,
    #[serde(flatten)]
    pub meter: hook_meter::Meter,
}

// Two computers may each have a hook of the same name: the one registered here goes first.
fn hook_files(session: &Session) -> Vec<(String, String)> {
    let ledger = Ledger::open(session.paths.data(), &super::agents_sync::here());
    let mut files: Vec<(String, String)> = super::agents_sync::bodies(session)
        .into_iter()
        .filter_map(|(file, body)| {
            let card = Card::of(&body)?;
            card.trigger.is_some().then_some((card.name, file))
        })
        .collect();
    files.sort_by_key(|(_, file)| ledger.hook_yes(file).is_none());
    files
}

// The runs are read with the session let go: a hook on every tool leaves thousands of lines in a month.
#[tauri::command(async)]
pub fn agent_hook_meters(session: tauri::State<'_, Mutex<Session>>) -> Vec<HookMeter> {
    let (cache, data, files) = {
        let session = held(&session);
        (
            session.paths.cache().to_path_buf(),
            session.paths.data().to_path_buf(),
            hook_files(&session),
        )
    };
    let ledger = Ledger::open(&data, &super::agents_sync::here());
    let distros = distro_ledgers(&data);
    let home = crate::wiring::agents::Homes::here().map(|homes| homes.home().to_path_buf());
    let at = Measured {
        cache: &cache,
        data: &data,
        ledger: &ledger,
        distros: &distros,
        home: home.as_deref(),
    };
    meters_of(
        &at,
        &files,
        jiff::Timestamp::now(),
        &jiff::tz::TimeZone::system(),
    )
}

pub(super) struct Measured<'a> {
    pub cache: &'a Path,
    pub data: &'a Path,
    pub ledger: &'a Ledger,
    pub distros: &'a [Ledger],
    pub home: Option<&'a Path>,
}

fn distro_ledgers(data: &Path) -> Vec<Ledger> {
    let machine = super::agents_sync::here();
    wiring::distros()
        .iter()
        .filter_map(|name| wiring::distro_id(name).and_then(|id| Ledger::distro_key(&id)))
        .filter_map(|id| Ledger::of_distro(data, &machine, &id))
        .collect()
}

pub(super) fn meters_of(
    at: &Measured,
    files: &[(String, String)],
    now: jiff::Timestamp,
    zone: &jiff::tz::TimeZone,
) -> Vec<HookMeter> {
    let Ok(since) = now.checked_sub(jiff::SignedDuration::from_hours(24 * hook_meter::DAYS)) else {
        return Vec::new();
    };
    // One read of the month serves both the meters and the agents that never called a hook.
    let calls = hook_runs::read_calls(at.cache, since);
    let declared = |hook: &str| declared_of(at, &calls, hook, now);
    hook_meter::measured_with(&calls, now, zone, &declared)
        .into_iter()
        .map(|mut meter| {
            for seat in &mut meter.seats {
                if let Some(name) = seat.name.as_deref().and_then(wiring::distro_named) {
                    seat.name = Some(name);
                }
            }
            HookMeter {
                file: files
                    .iter()
                    .find(|(name, _)| *name == meter.hook)
                    .map(|(_, file)| file.clone()),
                meter,
            }
        })
        .collect()
}

// A distro's yes scores its hook too, with its script and its agents' sessions left unread.
fn declared_of(at: &Measured, calls: &Calls, hook: &str, now: jiff::Timestamp) -> Option<Declared> {
    let Some((file, yes)) = at.ledger.hook_named(hook) else {
        return at
            .distros
            .iter()
            .find_map(|ledger| ledger.hook_named(hook))
            .map(|(_, yes)| Declared::of(yes));
    };
    let mut declared = match at.home {
        Some(home) => super::hook_signals::declared(at.data, at.ledger, file, yes, home),
        None => Declared::of(yes),
    };
    let own: Vec<Call> = calls
        .iter()
        .filter(|run| run.hook() == hook && run.distro().is_none())
        .collect();
    declared.silent = silent(at.cache, yes, declared.version.as_deref(), &own, now);
    Some(declared)
}

const SILENT_DAYS: i64 = 7;

/// The agents of its yes that opened a session lately, since this version first ran, and never called it.
pub(super) fn silent(
    cache: &Path,
    yes: &HookYes,
    version: Option<&str>,
    runs: &[Call],
    now: jiff::Timestamp,
) -> Vec<String> {
    let versioned = runs.iter().any(|run| run.version().is_some());
    let Some(since) = runs
        .iter()
        .filter(|run| !versioned || run.version() == version)
        .map(|run| run.at())
        .min()
    else {
        return Vec::new();
    };
    let Ok(lately) = now.checked_sub(jiff::SignedDuration::from_hours(24 * SILENT_DAYS)) else {
        return Vec::new();
    };
    yes.agents
        .iter()
        .filter(|agent| {
            hook_ran::last(cache, agent).is_some_and(|last| last >= lately && last >= since)
        })
        .filter(|agent| {
            !runs
                .iter()
                .any(|run| run.agent() == agent.as_str() && run.at() >= since)
        })
        .cloned()
        .collect()
}

#[cfg(test)]
#[path = "user_hooks_test.rs"]
mod tests;
