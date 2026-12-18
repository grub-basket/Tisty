use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::{Duration, Instant};

use tisty_core::Paths;
use tisty_core::api::mcp::hook_runs::{self, Outcome, Run};
use tisty_core::api::syncing::agents::{self, Event, HookYes, Ledger, hook_run};
use tisty_core::witness::{self, Fact, channel};

use crate::hook::Settings;
use crate::hook::call::Call as ToolCall;
use crate::hook::command;
use crate::hook::marks::Session;
use crate::hook::said::{Client, Heard};

const BEFORE_TOOL: &str = "before-tool";
const STOP: &str = "stop";
const CURSOR: &str = "cursor";
const CLAUDE_CODE: &str = "claude-code";
const REASON_AT_MOST: usize = 2_000;
const WSL: &str = "--wsl";
/// Measured: an empty `sh` hook runs in 65–130 ms on Windows.
const SLOW_HOOK: Duration = Duration::from_secs(2);
const DONE_BEFORE_THE_AGENT: Duration = Duration::from_secs(1);

struct Asked {
    name: String,
    agent: String,
    distro: Option<String>,
}

struct Failed {
    what: String,
    detail: Option<(&'static str, Fact)>,
}

struct Answer {
    said: Option<String>,
    outcome: Option<Outcome>,
    failed: Option<Failed>,
    acted: Option<bool>,
    spoke: Option<bool>,
}

impl Answer {
    fn quiet(outcome: Outcome) -> Self {
        Self {
            said: None,
            outcome: Some(outcome),
            failed: None,
            acted: None,
            spoke: None,
        }
    }

    fn failed(outcome: Outcome, what: impl Into<String>) -> Self {
        Self::failed_with(outcome, what, None)
    }

    fn failed_with(
        outcome: Outcome,
        what: impl Into<String>,
        detail: Option<(&'static str, Fact)>,
    ) -> Self {
        Self {
            said: None,
            outcome: Some(outcome),
            failed: Some(Failed {
                what: what.into(),
                detail,
            }),
            acted: None,
            spoke: None,
        }
    }

    fn unkept() -> Self {
        Self {
            said: None,
            outcome: None,
            failed: None,
            acted: None,
            spoke: None,
        }
    }
}

struct Call {
    born: Instant,
    cache: Option<PathBuf>,
    run: Run,
    open: Option<hook_runs::Open>,
}

impl Call {
    fn took(&self) -> u64 {
        u64::try_from(self.born.elapsed().as_millis()).unwrap_or(u64::MAX)
    }

    // Every call that went through unchecked is told, never once a session: each one is a call nobody looked at.
    fn told(&self, asked: &Asked, outcome: Outcome, failed: Failed) {
        told(&asked.name, &failed.what);
        let mut facts = vec![
            ("hook_print", Fact::Id(hook_run::print_of(&asked.name))),
            ("agent", Fact::Id(asked.agent.clone())),
            ("why", Fact::Code(outcome.word())),
            (
                "ms",
                Fact::Count(
                    usize::try_from(self.run.took_ms.unwrap_or_else(|| self.took()))
                        .unwrap_or(usize::MAX),
                ),
            ),
        ];
        if let Some(tool) = &self.run.tool {
            facts.push(("tool", Fact::Id(tool.clone())));
        }
        if let Some(distro) = &asked.distro {
            facts.push(("distro", Fact::Id(distro.clone())));
        }
        facts.extend(failed.detail);
        witness::warn(
            channel::HOOK,
            "a hook of the person's did not run as written",
            &facts,
        );
    }

    fn kept(&mut self, outcome: Outcome) {
        let Some(cache) = &self.cache else {
            return;
        };
        self.run.outcome = outcome;
        self.run.took_ms = Some(self.took());
        hook_runs::end(cache, self.open.take(), &self.run);
    }

    fn swept(&self) {
        if let Some(cache) = &self.cache {
            hook_runs::swept(cache, jiff::Timestamp::now());
        }
    }
}

pub fn run(args: &[String]) -> ExitCode {
    let born = Instant::now();
    let at = jiff::Timestamp::now();
    let Some(asked) = asked(args) else {
        return ExitCode::SUCCESS;
    };
    let heard = crate::hook::heard();
    let listened = Heard::read(&heard);
    let mut call = Call {
        born,
        cache: None,
        run: Run::asked(at, &asked.name, &asked.agent, "").with_tool(listened.tool()),
        open: None,
    };
    call.run.distro.clone_from(&asked.distro);
    let answer = answered(&asked, heard, &listened, &mut call);
    // The line comes first, so an agent that cuts Tisty halfway through still leaves it.
    if let Some(outcome) = answer.outcome {
        call.kept(outcome);
    }
    if let Some(said) = &answer.said {
        let mut out = std::io::stdout().lock();
        let _ = out.write_all(said.as_bytes());
        let _ = out.flush();
    }
    if let (Some(outcome), Some(failed)) = (answer.outcome, answer.failed) {
        call.told(&asked, outcome, failed);
    }
    call.swept();
    ExitCode::SUCCESS
}

fn asked(args: &[String]) -> Option<Asked> {
    let (named, distro) = match args {
        [named @ .., wsl_flag, distro] if args.len() == 6 && wsl_flag == WSL => {
            (named, Some(distro.clone()))
        }
        named => (named, None),
    };
    match named {
        [name_flag, name, agent_flag, agent]
            if name_flag == "--name" && agent_flag == "--agent" =>
        {
            Some(Asked {
                name: name.clone(),
                agent: agent.clone(),
                distro,
            })
        }
        _ => None,
    }
}

fn ledger_of(paths: &Paths, here: &str, distro: Option<&str>) -> Option<Ledger> {
    match distro {
        None => Ledger::mine(paths.data(), here),
        Some(id) => Ledger::of_distro(paths.data(), here, id),
    }
}

// Tisty answers by its own start plus what the agent was told it may take, less a margin; the script gets what is left.
fn budget(born: Instant, timeout: u32) -> Duration {
    let declared = Duration::from_secs(u64::from(timeout));
    let done_by = born + declared + hook_run::SLACK - DONE_BEFORE_THE_AGENT;
    let left = done_by
        .saturating_duration_since(Instant::now())
        .saturating_sub(hook_run::AFTER_END);
    declared.min(left)
}

fn answered(asked: &Asked, heard: Vec<u8>, listened: &Heard, call: &mut Call) -> Answer {
    let answer = answer_of(asked, heard, listened, call);
    // A turn end that did not hand the turn back lets the next block hand it back again, whatever ended it.
    // A run left to another (Claude Code's entry inside Cursor) has no outcome and never lets go of Cursor's own.
    if call.run.event == STOP
        && answer.said.is_none()
        && answer.outcome.is_some()
        && let Some(cache) = &call.cache
    {
        let_go(cache, listened, &asked.name);
    }
    answer
}

fn let_go(cache: &std::path::Path, heard: &Heard, name: &str) {
    if let Some((session, key)) = handed_marker(cache, heard, name) {
        session.release(&key);
    }
}

fn answer_of(asked: &Asked, heard: Vec<u8>, listened: &Heard, call: &mut Call) -> Answer {
    let (name, agent) = (asked.name.as_str(), asked.agent.as_str());
    let Ok(paths) = Paths::resolve() else {
        told(
            name,
            "could not find this account's home folder, so it did not run",
        );
        return Answer::unkept();
    };
    witness::opens(&paths, witness::mark::HOOK);
    witness::catches(channel::HOOK);
    call.cache = Some(paths.cache().to_path_buf());
    if !Settings::of(&paths).door_open() {
        return Answer::quiet(Outcome::TurnedOff);
    }
    let Some(here) = tisty_core::machine::here() else {
        return Answer::failed(
            Outcome::NotStarted,
            "could not tell which computer this is, so it did not run",
        );
    };
    let Some(ledger) = ledger_of(&paths, &here, asked.distro.as_deref()) else {
        return match asked.distro {
            Some(_) => Answer::failed(
                Outcome::DistroUnread,
                "names a WSL distro Tisty cannot read, so it did not run",
            ),
            None => Answer::failed(
                Outcome::Unregistered,
                "is registered on another computer, so it did not run",
            ),
        };
    };
    let reach = ledger.reach().filter(|_| asked.distro.is_some());
    let Some((_, yes)) = ledger
        .hook_named(name)
        .filter(|_| asked.distro.is_none() || reach.is_some())
    else {
        return Answer::failed(
            Outcome::Unregistered,
            "is not registered on this computer, so it did not run",
        );
    };
    call.run.event.clone_from(&yes.event);
    call.run.timeout_s = yes.timeout;
    call.run.version = hook_runs::version_of(&yes.print);
    if !said_yes(yes, agent) {
        return Answer::failed(
            Outcome::NotAllowed,
            format!("was not allowed for {agent}, so it did not run"),
        );
    }
    let Some(client) = speaker(agent, listened, yes) else {
        return match Client::named(agent) {
            Some(_) => Answer::unkept(),
            None => Answer::failed(
                Outcome::NotAllowed,
                format!("was called by {agent}, which Tisty does not answer, so it did not run"),
            ),
        };
    };
    let client = client.hosted(listened, crate::hook::set);
    let hearer = Hearer {
        client,
        paths: &paths,
        heard: listened,
        name,
        event: &yes.event,
    };
    let Some(script) = agents::script_kept(&ledger.scripts(paths.data()), yes) else {
        return Answer {
            said: hearer.down("its script changed after they registered it"),
            ..Answer::failed(
                Outcome::Changed,
                "changed since you registered it, so it did not run: register it again in Tisty",
            )
        };
    };
    let folder = reach.map(agents::Reach::folder);
    let scratch = match reach {
        Some(reach) => reach.scratch(),
        None => paths.cache().join("hooks"),
    };
    let publishes = publishes(&yes.event, &heard);
    call.open = hook_runs::begin(paths.cache(), &call.run);
    let budget = budget(call.born, yes.timeout);
    call.run.budget_ms = Some(u64::try_from(budget.as_millis()).unwrap_or(u64::MAX));
    let asked_to_run = hook_run::Asked {
        name,
        script: &script,
        scratch: &scratch,
        heard,
        event: &yes.event,
        agent,
        timeout: budget,
        linux: reach
            .zip(folder.as_deref())
            .map(|(reach, folder)| hook_run::Linux {
                distro: &reach.name,
                folder,
            }),
    };
    let ran = match budget.is_zero() {
        true => Ok(hook_run::Ran {
            code: None,
            said: String::new(),
            timed_out: true,
            took: Duration::ZERO,
        }),
        false => hook_run::run(asked_to_run),
    };
    if let Ok(ran) = &ran {
        hearer.slow(ran, &asked.agent);
        call.run.code = ran.code;
        if !budget.is_zero() {
            call.run.script_ms = Some(u64::try_from(ran.took.as_millis()).unwrap_or(u64::MAX));
        }
        if ran.timed_out {
            call.run.published = Some(publishes);
        }
    }
    let answer = ended(ran, &hearer, yes, reach, publishes);
    call.run.acted = answer.acted;
    call.run.spoke = answer.spoke;
    answer
}

fn ended(
    ran: Result<hook_run::Ran, hook_run::NotRun>,
    hearer: &Hearer,
    yes: &HookYes,
    reach: Option<&agents::Reach>,
    publishes: bool,
) -> Answer {
    let (client, name) = (hearer.client, hearer.name);
    match ran {
        Ok(ran) if ran.timed_out => Answer {
            said: hearer.late(yes.timeout, publishes),
            ..Answer::failed_with(
                Outcome::TimedOut,
                format!("did not finish within {} s, so it was stopped", yes.timeout),
                Some((
                    "seconds",
                    Fact::Count(usize::try_from(yes.timeout).unwrap_or(usize::MAX)),
                )),
            )
        },
        Ok(ran) if ran.blocks() && yes.event == BEFORE_TOOL => Answer {
            said: Some(client.denied(&reason(
                &ran.said,
                &format!("The hook {name} stopped this call."),
            ))),
            acted: Some(true),
            spoke: Some(spoken(&ran.said).is_some()),
            ..Answer::quiet(Outcome::Ran)
        },
        Ok(ran) if yes.event == STOP && answered_as_written(&ran) => {
            let said = turn_ended(client, hearer.paths, hearer.heard, name, &ran);
            Answer {
                acted: Some(said.is_some()),
                spoke: said.is_some().then(|| spoken(&ran.said).is_some()),
                said,
                ..Answer::quiet(Outcome::Ran)
            }
        }
        Ok(ran) if answered_as_written(&ran) => Answer {
            acted: (yes.event == BEFORE_TOOL).then_some(false),
            ..Answer::quiet(Outcome::Ran)
        },
        Ok(ran) => Answer::failed_with(
            Outcome::Failed,
            "ended with an error, so it checked nothing",
            Some((
                "code",
                Fact::Why(
                    ran.code
                        .map_or_else(|| "none".to_string(), |code| code.to_string()),
                ),
            )),
        ),
        Err(hook_run::NotRun::NoInterpreter(ext)) => {
            let place = match reach {
                Some(reach) => format!("in {}", reach.name),
                None => "on this computer".to_string(),
            };
            Answer {
                said: hearer.down(&format!("nothing here runs a .{ext} script")),
                ..Answer::failed_with(
                    Outcome::NoInterpreter,
                    format!("found nothing {place} to run a .{ext} script"),
                    Some(("script", Fact::Word(ext))),
                )
            }
        }
        Err(hook_run::NotRun::Io(why)) => Answer {
            said: hearer.down("it could not start"),
            ..Answer::failed_with(
                Outcome::NotStarted,
                format!("could not start: {why}"),
                Some(("error", Fact::Why(hook_run::unnamed(&why, name)))),
            )
        },
    }
}

// Only 0 and 2 are answers; any other end, or none, checked nothing.
fn answered_as_written(ran: &hook_run::Ran) -> bool {
    matches!(ran.code, Some(0 | hook_run::BLOCKS))
}

// A yes to `copilot@work` lets Copilot run it: the entry sits only in `~/.copilot-work`, and says `--agent copilot`.
fn said_yes(yes: &HookYes, agent: &str) -> bool {
    yes.agents
        .iter()
        .any(|one| one == agent || one.split_once('@').is_some_and(|(base, _)| base == agent))
}

// Cursor runs Claude Code's hooks too: there the hook answers as Cursor, and only once.
fn speaker(agent: &str, heard: &Heard, yes: &HookYes) -> Option<Client> {
    if !said_yes(yes, agent) {
        return None;
    }
    if agent == CLAUDE_CODE && heard.in_cursor() {
        let also_cursor = yes.agents.iter().any(|one| one == CURSOR);
        return (!also_cursor).then_some(Client::Cursor);
    }
    Client::named(agent)
}

fn reason(said: &str, silent: &str) -> String {
    spoken(said).unwrap_or_else(|| silent.to_string())
}

// What the agent reads of the script's own words; none, and it reads Tisty's stand-in.
fn spoken(said: &str) -> Option<String> {
    let said: String = said.chars().take(REASON_AT_MOST).collect();
    (!said.trim().is_empty()).then_some(said)
}

fn turn_ended(
    client: Client,
    paths: &Paths,
    heard: &Heard,
    name: &str,
    ran: &hook_run::Ran,
) -> Option<String> {
    if !ran.blocks() {
        return None;
    }
    hands_back(paths, heard, name).then(|| {
        client.handed_back(&reason(
            &ran.said,
            &format!("The hook {name} handed this turn back."),
        ))
    })
}

fn handed_marker(cache: &std::path::Path, heard: &Heard, name: &str) -> Option<(Session, String)> {
    let unasked = heard.stop_active().is_none() && !heard.session().is_empty();
    unasked.then(|| {
        (
            Session::of(cache, heard.session()),
            format!("handed-{name}"),
        )
    })
}

fn hands_back(paths: &Paths, heard: &Heard, name: &str) -> bool {
    if let Some(again) = heard.stop_active() {
        return !again;
    }
    let Some((session, key)) = handed_marker(paths.cache(), heard, name) else {
        return false;
    };
    if session.claim(&key) {
        return true;
    }
    session.release(&key);
    false
}

struct Hearer<'a> {
    client: Client,
    paths: &'a Paths,
    heard: &'a Heard,
    name: &'a str,
    event: &'a str,
}

impl Hearer<'_> {
    /// Only the log hears of a hook that answered but took long: what the agent is told stays as it was.
    fn slow(&self, ran: &hook_run::Ran, agent: &str) {
        let answered = !ran.timed_out && answered_as_written(ran);
        if !answered || ran.took < SLOW_HOOK || !self.first(&format!("slow-{}", self.name)) {
            return;
        }
        witness::note(
            channel::HOOK,
            "a hook of the person's was slow",
            &[
                ("hook_print", Fact::Id(hook_run::print_of(self.name))),
                ("agent", Fact::Id(agent.to_string())),
                (
                    "event",
                    Fact::Code(Event::read(self.event).map_or("other", Event::word)),
                ),
                ("ms", Fact::Count(tisty_core::opened::coarse(ran.took))),
            ],
        );
    }

    fn late(&self, seconds: u32, publishes: bool) -> Option<String> {
        let name = self.name;
        let event = Event::read(self.event)?;
        if matches!(event, Event::Prompt | Event::Stop) {
            return None;
        }
        if event == Event::Start {
            return Some(self.client.started(&format!(
                "The hook {name} did not finish within {seconds} s and was stopped. Tell the person it is too slow or stuck."
            )));
        }
        let count = self.counted();
        let said = match (publishes, count) {
            (true, _) => format!(
                "The person's hook {name} did not answer within {seconds} s, so this call went through without its check, and it publishes to a remote. If it succeeded, leave what it sent as it is: do not undo, force or repeat it. Tell the person in your next message which command ran unchecked."
            ),
            (false, ..=1) => format!(
                "The person's hook {name} did not answer within {seconds} s, so this call went through without its check. Only the person changes that hook or its settings. Before you end the turn, tell them which call it was and that the hook is slow or stuck."
            ),
            (false, count) => format!(
                "Unchecked again: the hook {name} did not answer within {seconds} s. That makes {count} of your calls in this session."
            ),
        };
        self.said(event, &said)
    }

    fn down(&self, why: &str) -> Option<String> {
        let event = Event::read(self.event)?;
        if !self.first(&format!("down-{}", self.whose())) {
            return None;
        }
        let name = self.name;
        self.said(
            event,
            &format!(
                "The person's hook {name} is not running ({why}), so nothing it would check is being checked. Only the person can fix that, in Tisty's settings. Tell them, and leave the hook and its files as they are."
            ),
        )
    }

    fn said(&self, event: Event, said: &str) -> Option<String> {
        match event {
            Event::BeforeTool => self.client.let_through(said),
            Event::AfterTool => self.client.after_shell(said),
            Event::Start => Some(self.client.started(said)),
            Event::Prompt | Event::Stop => None,
        }
    }

    // Counted per agent, as asking is: a subagent sharing its parent's session has its own count.
    fn whose(&self) -> String {
        format!("{}@{}", self.name, self.heard.subagent())
    }

    fn first(&self, key: &str) -> bool {
        if self.heard.session().is_empty() {
            return true;
        }
        let session = Session::of(self.paths.cache(), self.heard.session());
        session.claim(key) || !session.claimed(key)
    }

    fn counted(&self) -> i128 {
        if self.heard.session().is_empty() {
            return 1;
        }
        let session = Session::of(self.paths.cache(), self.heard.session());
        let key = format!("unchecked-{}", self.whose());
        let count = session.stamped(&key).unwrap_or(0) + 1;
        session.stamp(&key, count);
        count
    }
}

fn publishes(event: &str, heard: &[u8]) -> bool {
    matches!(
        Event::read(event),
        Some(Event::BeforeTool | Event::AfterTool)
    ) && ToolCall::read(heard)
        .command()
        .is_some_and(|command| !command::published(command).is_empty())
}

fn told(name: &str, what: &str) {
    eprintln!("Tisty: the hook {name} {what}.");
}

#[cfg(test)]
#[path = "run_hook_test.rs"]
mod tests;
