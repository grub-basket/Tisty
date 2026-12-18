mod asking;
pub(crate) mod call;
pub(crate) mod command;
mod left;
pub(crate) mod marks;
mod outside;
mod places;
mod publish;
#[cfg(tisty_flag = "relay")]
pub(crate) mod relay;
pub(crate) mod said;
mod skill;
#[cfg(tisty_flag = "relay")]
mod tree;
mod unrecorded;

use std::io::{Read, Write};
use std::process::ExitCode;

use tisty_core::Paths;
use tisty_core::api::mcp::hook_table::SHELL;
use tisty_core::api::mcp::skill_runs::{self, By, SkillRun};

use crate::mcp::{Did as Shipped, Notice, Seen};
use asking::{Asked, Writer};
use call::Call;
use marks::{Mark, Marks, Session, Verdict, verdict};
use outside::Here;
use said::{Client, Heard};
use tisty_core::api::mcp::agent;
use tisty_core::api::mcp::hook_ran;

const HEARD_AT_MOST: u64 = 32 * 1024 * 1024;
const SAME_STOP_NANOS: i128 = 10_000_000_000;
const START_WINDOW_NANOS: i128 = 30_000_000_000;
const CREATES_TASK: &str = "task_create";
const TRANSFERS: &str = "file_transfer";
const READS: &str = "workspace_read";
const SAID_LATELY_NANOS: i128 = 10 * 60 * 1_000_000_000;

// A hook never fails the assistant's turn: whatever goes wrong, it exits 0.
pub fn run(args: &[String]) -> ExitCode {
    let [client, moment] = args else {
        return ExitCode::SUCCESS;
    };
    let raw = heard();
    if !skill::worth_reading(client, moment, &raw) {
        return ExitCode::SUCCESS;
    }
    let Some(client) = Client::named(client) else {
        return ExitCode::SUCCESS;
    };
    let client = client.hosted(&Heard::read(&raw), set);
    let raw = rooted(raw, client, std::env::var(said::DEVIN_DIR).ok());
    let Ok(paths) = Paths::resolve() else {
        eprintln!("Tisty: the hook could not find this account's home folder, so it did not run.");
        return ExitCode::SUCCESS;
    };
    tisty_core::witness::opens(&paths, tisty_core::witness::mark::HOOK);
    tisty_core::witness::catches(tisty_core::witness::channel::HOOK);
    if let Some(said) = answered(&paths, client, moment, &raw, now()) {
        let mut out = std::io::stdout().lock();
        let _ = out.write_all(said.as_bytes());
        let _ = out.flush();
    }
    ExitCode::SUCCESS
}

pub(crate) fn heard() -> Vec<u8> {
    let mut raw = Vec::new();
    let _ = std::io::stdin().take(HEARD_AT_MOST).read_to_end(&mut raw);
    raw
}

fn rooted(raw: Vec<u8>, client: Client, root: Option<String>) -> Vec<u8> {
    let Some(root) = root.filter(|one| !one.trim().is_empty()) else {
        return raw;
    };
    if client != Client::Devin {
        return raw;
    }
    let Ok(serde_json::Value::Object(mut heard)) = serde_json::from_slice(&raw) else {
        return raw;
    };
    let placed = heard
        .get("cwd")
        .and_then(serde_json::Value::as_str)
        .is_some_and(|cwd| !cwd.trim().is_empty());
    if placed {
        return raw;
    }
    heard.insert("cwd".to_string(), root.into());
    serde_json::to_vec(&heard).unwrap_or(raw)
}

pub(crate) fn set(name: &str) -> bool {
    std::env::var_os(name).is_some_and(|value| !value.is_empty())
}

fn now() -> i128 {
    jiff::Timestamp::now().as_nanosecond()
}

fn answered(paths: &Paths, client: Client, moment: &str, raw: &[u8], at: i128) -> Option<String> {
    let heard = Heard::read(raw);
    // A use is counted whatever the turn hooks say, as the start is: the line holds no session.
    if let Some(by) = skill::by(moment) {
        if Settings::of(paths).skill_use != Some(false) && !borrowed(client, &heard) {
            skill::kept(paths.cache(), client.id(), raw, by, at);
        }
        return None;
    }
    if moment == "before" && !asking::may_ask(&Here::now(), &Call::read(raw), heard.tool()) {
        return None;
    }
    let settings = Settings::of(paths);
    if moment == SHELL && settings.skill_use != Some(false) && !borrowed(client, &heard) {
        read_skills(paths, client, raw, at);
    }
    // Without its session a mark would mix with other sessions', so only the start speaks.
    if heard.session().is_empty() && moment != "start" {
        return None;
    }
    let session = Session::of(paths.cache(), heard.session());
    if moment == "start" {
        marks::sweep(paths.cache(), std::time::SystemTime::now());
        hook_ran::record(paths.cache(), client.id(), at);
    }
    if settings.turn_hooks == Some(false) {
        return None;
    }
    let root = rooted_in(paths, &heard, &session);
    let home = root.as_ref().unwrap_or(&session);
    match moment {
        "start" => started(paths, &settings, client, &heard, raw, &session, at),
        "edit" => {
            #[cfg(tisty_flag = "relay")]
            if let Some(at_hand) = edited(paths, raw, &session, at) {
                relayed(
                    paths,
                    &settings,
                    client,
                    &heard,
                    &at_hand,
                    relay::Moment::Edit,
                );
            }
            #[cfg(not(tisty_flag = "relay"))]
            edited(paths, raw, &session, at);
            None
        }
        "tool" => {
            #[cfg(not(tisty_flag = "relay"))]
            used(paths, &heard, raw, &session, home, at);
            #[cfg(tisty_flag = "relay")]
            match used(paths, &heard, raw, &session, home, at) {
                Some(Did::Edited(at_hand)) => {
                    relayed(
                        paths,
                        &settings,
                        client,
                        &heard,
                        &at_hand,
                        relay::Moment::Edit,
                    );
                }
                Some(Did::Wrote { task, cwd }) => {
                    relayed(
                        paths,
                        &settings,
                        client,
                        &heard,
                        &cwd,
                        relay::Moment::Wrote(task),
                    );
                }
                None => {}
            }
            if settings.door_open()
                && let Some(tool) = heard.tisty_tool()
            {
                publish::on_record(paths.cache(), tool, raw);
            }
            unrecorded_after(paths, &settings, client, &heard, raw)
        }
        "shell" => {
            #[cfg(tisty_flag = "relay")]
            {
                let call = Call::read(raw);
                let moves = call.command().is_some_and(command::moves_git);
                relayed(
                    paths,
                    &settings,
                    client,
                    &heard,
                    call.cwd(),
                    relay::Moment::Shell(moves),
                );
            }
            let writer = writer_in(root.is_some(), client, &heard);
            shelled(
                paths, &settings, client, &heard, raw, &session, home, writer, at,
            )
        }
        "stop" => {
            #[cfg(tisty_flag = "relay")]
            relayed(
                paths,
                &settings,
                client,
                &heard,
                Call::read(raw).cwd(),
                relay::Moment::Stop,
            );
            ended(paths, &settings, client, &heard, &session, at)
        }
        // Cursor runs Claude Code's hooks too, and shows their reason to the person, not to its agent.
        "before" if settings.door_open() && !borrowed(client, &heard) => {
            let call = Call::read(raw);
            let writer = writer_in(root.is_some(), client, &heard);
            match asking::asked(home, &Here::now(), &call, heard.tool(), writer, at)? {
                Asked::Stopped(question) => Some(client.denied(question)),
                Asked::Told(note) => client.let_through(&note),
            }
        }
        _ => None,
    }
}

fn unrecorded_after(
    paths: &Paths,
    settings: &Settings,
    client: Client,
    heard: &Heard,
    raw: &[u8],
) -> Option<String> {
    if !settings.door_open() || borrowed(client, heard) {
        return None;
    }
    let said = unrecorded::after(paths, heard.tisty_tool()?, raw)?;
    client.after_shell(&said)
}

fn read_skills(paths: &Paths, client: Client, raw: &[u8], at: i128) {
    let Some(ran) = Call::read(raw).command().map(command::skills_read) else {
        return;
    };
    let Ok(at) = jiff::Timestamp::from_nanosecond(at) else {
        return;
    };
    for skill in ran {
        if let Some(run) = SkillRun::of(at, client.id(), &skill, By::Agent) {
            skill_runs::kept(paths.cache(), &run);
        }
    }
}

fn borrowed(client: Client, heard: &Heard) -> bool {
    client == Client::ClaudeCode && heard.in_cursor()
}

// A subagent writes for the session at its root, which is the one asked.
fn writer_in(rooted: bool, client: Client, heard: &Heard) -> Writer<'_> {
    match rooted {
        true => Writer::Known(heard.session()),
        false => writer(client, heard),
    }
}

fn writer(client: Client, heard: &Heard) -> Writer<'_> {
    match client {
        Client::ClaudeCode | Client::Codex | Client::Qwen => Writer::Known(heard.subagent()),
        Client::Copilot if heard.nested() => Writer::Known(heard.subagent()),
        Client::Copilot | Client::OpenCode | Client::Factory => Writer::Known(""),
        Client::GeminiCli | Client::Cursor | Client::Antigravity | Client::Devin => Writer::Unseen,
    }
}

fn rooted_in(paths: &Paths, heard: &Heard, session: &Session) -> Option<Session> {
    let named = heard.parent();
    if !named.is_empty() && named != heard.session() && session.parent().is_none() {
        let above = Session::of(paths.cache(), named).parent();
        session.link(above.as_deref().unwrap_or(named));
    }
    session
        .parent()
        .filter(|parent| parent != heard.session())
        .map(|parent| Session::of(paths.cache(), &parent))
}

fn started(
    paths: &Paths,
    #[cfg_attr(
        not(tisty_flag = "relay"),
        expect(unused_variables, reason = "only relay reads it here")
    )]
    settings: &Settings,
    client: Client,
    heard: &Heard,
    raw: &[u8],
    session: &Session,
    at: i128,
) -> Option<String> {
    if !first_start(paths, client, heard, raw, session, at) {
        return None;
    }
    let cwd = Call::read(raw).cwd().to_string();
    let ours = ours(paths, session, &cwd);
    #[cfg(tisty_flag = "relay")]
    let ours = relayed_at_start(paths, settings, client, heard, &cwd, ours);
    let opening = crate::mcp::opening(paths, client.hand(heard), &ours)?;
    Some(client.started(&opening))
}

// A twin just past the window's edge still meets the claim made just before it.
fn first_start(
    paths: &Paths,
    client: Client,
    heard: &Heard,
    raw: &[u8],
    session: &Session,
    at: i128,
) -> bool {
    let claim = |window: i128| {
        let key = format!("start-{}-{window}", heard.source());
        match heard.session().is_empty() {
            true => {
                let cwd = folder_print(Call::read(raw).cwd());
                let apart = Session::of(paths.cache(), &format!("unsessioned-{window}"));
                (apart, format!("{key}-{}-{cwd}", client.id()))
            }
            false => (session.clone(), key),
        }
    };
    let window = at / START_WINDOW_NANOS;
    let (before, key) = claim(window - 1);
    // A claim still being written has no time yet: it was made just now.
    let twin = before.claimed(&key)
        && before
            .claimed_when(&key)
            .is_none_or(|then| (0..START_WINDOW_NANOS).contains(&(at - then)));
    let (here, key) = claim(window);
    !twin && here.claim_at(&key, at)
}

#[cfg(tisty_flag = "relay")]
fn relayed_at_start(
    paths: &Paths,
    settings: &Settings,
    client: Client,
    heard: &Heard,
    cwd: &str,
    mut ours: crate::mcp::Ours,
) -> crate::mcp::Ours {
    let live = settings.door_open().then(|| tree::here(cwd)).flatten();
    ours.git = live.as_ref().map(tree::Tree::said);
    if let Some(seat) = settings.seat()
        && !heard.session().is_empty()
        && let Some(root) = relay::root(cwd)
    {
        relay::noted(
            paths,
            &seat,
            heard.session(),
            client.id(),
            &root,
            relay::Moment::Start(live.as_ref()),
        );
        ours.relayed = relay::elsewhere(paths, &seat, &root, live.as_ref());
    }
    ours
}

fn ours(paths: &Paths, session: &Session, cwd: &str) -> crate::mcp::Ours {
    let places = places::of(cwd);
    let folder = places.folder.map(|key| Session::of(paths.cache(), &key));
    let project = places.project.map(|key| Session::of(paths.cache(), &key));
    crate::mcp::Ours {
        here: [
            session.last_touched(),
            folder.as_ref().and_then(Session::last_touched),
        ]
        .into_iter()
        .flatten()
        .collect(),
        project: project
            .as_ref()
            .and_then(Session::last_touched)
            .into_iter()
            .collect(),
        edited_here: [
            session.marks().edited,
            folder.as_ref().and_then(|one| one.marks().edited),
        ]
        .into_iter()
        .flatten()
        .max()
        .and_then(|at| jiff::Timestamp::from_nanosecond(at).ok()),
        #[cfg(tisty_flag = "relay")]
        git: None,
        #[cfg(tisty_flag = "relay")]
        relayed: None,
    }
}

fn folder_print(cwd: &str) -> String {
    let mut hasher = std::hash::DefaultHasher::new();
    std::hash::Hash::hash(cwd, &mut hasher);
    format!("{:016x}", std::hash::Hasher::finish(&hasher))
}

#[cfg_attr(
    not(tisty_flag = "relay"),
    expect(
        dead_code,
        reason = "what a write or an edit touched feeds relay alone"
    )
)]
enum Did {
    Edited(String),
    Wrote { task: String, cwd: String },
}

#[cfg(tisty_flag = "relay")]
fn relayed(
    paths: &Paths,
    settings: &Settings,
    client: Client,
    heard: &Heard,
    at_hand: &str,
    moment: relay::Moment,
) {
    let Some(seat) = settings.seat() else {
        return;
    };
    if heard.session().is_empty() {
        return;
    }
    let Some(root) = relay::root(at_hand).or_else(|| relay::last_folder(paths, heard.session()))
    else {
        return;
    };
    relay::noted(paths, &seat, heard.session(), client.id(), &root, moment);
}

fn used(
    paths: &Paths,
    heard: &Heard,
    raw: &[u8],
    session: &Session,
    home: &Session,
    at: i128,
) -> Option<Did> {
    if let Some(tool) = heard.tisty_tool() {
        session.mark(Mark::Called, at);
        if tool == READS
            && !call::refused(raw)
            && let Some(task) = Call::read(raw).task()
        {
            session.read(task);
        }
        if tool == TRANSFERS && !call::refused(raw) {
            let call = Call::read(raw);
            if let Some(file) = call
                .imported()
                .and_then(|said| Here::now().at(said, call.cwd()))
            {
                left::brought_in(home, &file);
            }
        }
        if crate::mcp::writes(tool) {
            session.mark(Mark::Wrote, at);
            let call = Call::read(raw);
            let task = match call.task() {
                Some(task) => Some(task.to_string()),
                None if tool == CREATES_TASK => call::created(raw),
                None => None,
            };
            if let Some(task) = task {
                remember(paths, session, call.cwd(), &task);
                return Some(Did::Wrote {
                    task,
                    cwd: call.cwd().to_string(),
                });
            }
        }
        None
    } else if heard.edits() {
        edited(paths, raw, session, at).map(Did::Edited)
    } else {
        None
    }
}

fn remember(paths: &Paths, session: &Session, cwd: &str, task: &str) {
    session.touched(task);
    let places = places::of(cwd);
    for key in [places.folder, places.project].into_iter().flatten() {
        Session::of(paths.cache(), &key).touched(task);
    }
}

fn edited(paths: &Paths, raw: &[u8], session: &Session, at: i128) -> Option<String> {
    let call = Call::read(raw);
    let files = call.edited();
    let here = Here::now();
    if !files.is_empty()
        && !files
            .iter()
            .any(|one| here.is_project_work(one, call.cwd()))
    {
        return None;
    }
    session.mark(Mark::Edited, at);
    let at_hand = match call.cwd().trim() {
        "" => files
            .iter()
            .copied()
            .find(|one| here.is_project_work(one, ""))
            .unwrap_or_default(),
        cwd => cwd,
    };
    if let Some(folder) = places::of(at_hand).folder {
        Session::of(paths.cache(), &folder).mark(Mark::Edited, at);
    }
    #[cfg(tisty_flag = "relay")]
    let at_hand = match relay::root(at_hand) {
        Some(_) => at_hand,
        None => files
            .iter()
            .copied()
            .find(|one| here.is_project_work(one, call.cwd()) && relay::root(one).is_some())
            .unwrap_or(at_hand),
    };
    Some(at_hand.to_string())
}

#[expect(
    clippy::too_many_arguments,
    reason = "the root session and its writer are the ones the question was asked in"
)]
fn shelled(
    paths: &Paths,
    settings: &Settings,
    client: Client,
    heard: &Heard,
    raw: &[u8],
    session: &Session,
    home: &Session,
    writer: Writer,
    at: i128,
) -> Option<String> {
    let call = Call::read(raw);
    if !settings.door_open() {
        return None;
    }
    let ran = call.command()?;
    // Cursor runs Claude Code's hooks too; its own hook asked, so only its own gives back.
    if !borrowed(client, heard) {
        asking::handed_later(home, &Here::now(), ran, call.cwd(), writer);
    }
    let published = command::published(ran);
    if published.is_empty() {
        return None;
    }
    let read = publish::read(&published, call.cwd(), &call::answer(raw));
    for one in &read {
        if matches!(one.seen.did, Shipped::Pushed | Shipped::Opened)
            && let (Some(repo), Some(root)) = (&one.seen.repo, &one.root)
        {
            publish::remembered(paths.cache(), repo, root);
        }
    }
    let seen: Vec<Seen> = read.into_iter().map(|one| one.seen).collect();
    if seen.is_empty() {
        return None;
    }
    if borrowed(client, heard) || client.after_shell("").is_none() {
        for one in &seen {
            if let Ok(said) = serde_json::to_vec(one) {
                session.pend(at, &said);
            }
        }
        return None;
    }
    let said = told(paths, session, &seen, at, false)?;
    client.after_shell(&said)
}

// Cursor runs Claude Code's hooks beside its own, so one command can wait twice.
fn pending(session: &Session) -> Vec<Seen> {
    let mut all: Vec<Seen> = Vec::new();
    for said in session.take_pending() {
        if let Ok(one) = serde_json::from_slice::<Seen>(&said)
            && !all.contains(&one)
        {
            all.push(one);
        }
    }
    all
}

// A notice said once is not said again; a second one on the same branch soon after goes without the tail.
fn told(
    paths: &Paths,
    session: &Session,
    seen: &[Seen],
    at: i128,
    handed_back: bool,
) -> Option<String> {
    if seen.is_empty() {
        return None;
    }
    let notices = crate::mcp::noticed(
        paths,
        seen,
        session.last_touched().as_deref(),
        session.last_read().as_deref(),
    );
    let ended = session.marks().ended;
    let lately = |one: &Notice| {
        window(one).is_some_and(|key| {
            session.stamped(&key).is_some_and(|said| {
                ended.is_none_or(|end| said > end) && at - said < SAID_LATELY_NANOS
            })
        })
    };
    let opened_too = notices
        .iter()
        .any(|one| one.did == Shipped::Opened && !one.said.is_empty());
    let kept: Vec<&Notice> = notices
        .iter()
        .filter(|one| !one.said.is_empty())
        .filter(|one| {
            let armed_after_opening = one.did == Shipped::Armed
                && !one.recorded
                && (opened_too
                    || one
                        .key
                        .as_deref()
                        .and_then(|key| key.strip_prefix("armed "))
                        .is_some_and(|url| session.claimed(&notice_key(&format!("opened {url}")))));
            let pushed_again = one.did == Shipped::Pushed && one.key.is_none() && lately(one);
            !armed_after_opening && !pushed_again
        })
        .filter(|one| {
            one.key
                .as_deref()
                .is_none_or(|key| session.claim(&notice_key(key)))
        })
        .collect();
    let tailed = kept.iter().any(|one| !lately(one));
    for key in kept.iter().filter_map(|one| window(one)) {
        session.stamp(&key, at);
    }
    crate::mcp::told_together(&kept, tailed, handed_back)
}

fn notice_key(key: &str) -> String {
    format!("notice-{}", marks::printed(key))
}

// The window is a branch's; a push whose branch is unknown has one of its own, and nothing else does.
fn window(one: &Notice) -> Option<String> {
    match (&one.branch, one.did) {
        (Some(branch), _) => Some(format!("branch {branch}")),
        (None, Shipped::Pushed) => Some("a push of no known branch".to_string()),
        (None, _) => None,
    }
}

fn ended(
    paths: &Paths,
    settings: &Settings,
    client: Client,
    heard: &Heard,
    session: &Session,
    at: i128,
) -> Option<String> {
    // Cursor's own Stop hands back and says what waits; Claude Code's entry beside it would take both.
    if borrowed(client, heard) {
        return None;
    }
    let marks = session.marks();
    if !settings.door_open() {
        session.mark(Mark::Ended, at);
        return None;
    }
    if verdict(&marks, heard.again()) == Verdict::HandBack {
        if !session.claim(&format!("stop-{}", marks.edited.unwrap_or_default())) {
            return None;
        }
        session.mark(Mark::Handed, at);
        let said = told(paths, session, &pending(session), at, true)
            .unwrap_or_else(|| crate::mcp::TURN_LEFT_UNWRITTEN.to_string());
        return Some(client.handed_back(&said));
    }
    if matches!(client, Client::ClaudeCode | Client::Devin)
        && !heard.again()
        && handed_beside(&marks, at)
    {
        return None;
    }
    if !heard.again()
        && let Some(said) = asked_at_the_end(paths, session, &marks, at)
    {
        return Some(client.handed_back(&said));
    }
    session.mark(Mark::Ended, at);
    None
}

fn handed_beside(marks: &Marks, at: i128) -> bool {
    marks.handed.is_some_and(|handed| {
        marks.ended.is_none_or(|end| handed > end) && (0..SAME_STOP_NANOS).contains(&(at - handed))
    })
}

fn asked_at_the_end(paths: &Paths, session: &Session, marks: &Marks, at: i128) -> Option<String> {
    if let Some(said) = told(paths, session, &pending(session), at, false) {
        return Some(said);
    }
    if let Some(said) = left::behind(session, |file| agent::may_reach(file, paths).is_ok()) {
        return Some(said);
    }
    let wrote_this_turn = marks
        .wrote
        .is_some_and(|wrote| marks.ended.is_none_or(|end| wrote > end));
    if !wrote_this_turn {
        return None;
    }
    let task = session.last_touched()?;
    let said = crate::mcp::ready_to_say_done(paths, &task)?;
    session.claim(&format!("ready-{task}")).then_some(said)
}

#[derive(Debug, Default, serde::Deserialize)]
pub(crate) struct Settings {
    #[serde(default)]
    turn_hooks: Option<bool>,
    #[serde(default)]
    skill_use: Option<bool>,
    #[serde(default)]
    agent_id: Option<String>,
    #[cfg(tisty_flag = "relay")]
    #[serde(default, deserialize_with = "leniently")]
    relay: Option<tisty_core::api::tasks::relay::record::Consent>,
    #[cfg(tisty_flag = "relay")]
    #[serde(default)]
    device_id: Option<String>,
}

#[cfg(tisty_flag = "relay")]
fn leniently<'de, D>(
    said: D,
) -> Result<Option<tisty_core::api::tasks::relay::record::Consent>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = <toml::Value as serde::Deserialize>::deserialize(said)?;
    Ok(value.try_into().ok())
}

impl Settings {
    // Only a missing file is a fresh install; one that cannot be read or parsed may hold capture off.
    pub(crate) fn of(paths: &Paths) -> Self {
        let read = match std::fs::read_to_string(paths.config_file()) {
            Ok(text) => toml::from_str(&text).ok(),
            Err(why) if why.kind() == std::io::ErrorKind::NotFound => Some(Self::default()),
            Err(_) => None,
        };
        read.unwrap_or(Self {
            skill_use: Some(false),
            ..Self::default()
        })
    }

    pub(crate) fn door_open(&self) -> bool {
        let agent = self.agent_id.as_deref().unwrap_or_default();
        !agent.trim().is_empty()
    }

    #[cfg(tisty_flag = "relay")]
    fn seat(&self) -> Option<relay::Seat<'_>> {
        if !self.door_open() {
            return None;
        }
        Some(relay::Seat {
            consent: self.relay.as_ref()?,
            device: self.device_id.as_deref()?,
        })
    }
}

#[cfg(test)]
#[path = "hook_test.rs"]
mod tests;

#[cfg(test)]
#[path = "hook_twice_test.rs"]
mod twice_tests;

#[cfg(test)]
#[path = "hook_world_test.rs"]
mod world;
