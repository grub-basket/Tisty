macro_rules! left_whole {
    () => {
        "in one `task_edit_steps` (`action: \"tick\"` or `\"set_state\"`): the steps you finished, \
         if any, and `state` with what is done, what is left and the decisions in force. If \
         another session leads that task (it gave you the step), leave instead a `task_note` with `step`, and \
         your records on it: ticks, the state and saying it done are the lead's."
    };
}

mod agents_kept;
mod asked;
mod attaching;
mod both_ways;
mod brain;
mod catalogue;
mod chores;
mod companion;
mod days;
mod diary;
mod drafting;
mod dropped;
mod each;
mod ended;
mod filed_said;
mod gists;
mod guide;
mod handed;
mod handing;
mod held_prints;
mod helping;
mod hitching;
mod ideas;
mod jsonrpc;
mod layer_refs;
mod layered_reading;
mod layered_writes;
mod leading;
mod left_open;
mod lenient;
mod lists;
mod looking;
mod masking;
mod mending;
mod mistaken;
mod moving;
mod new_lists;
mod note_files;
mod open_task;
mod opening;
mod outside;
mod owning;
mod papers;
mod placed;
mod placing;
mod pressing;
mod prompts;
mod proposing;
mod published;
mod quoting;
mod read_as;
mod recipes;
mod records;
mod referencing;
mod refoldering;
#[cfg(tisty_flag = "relay")]
mod relayed;
mod resources;
mod resuming;
mod reviewing;
mod routines;
mod saying;
mod secrets_out;
mod sectioned;
mod sourced;
mod spoken;
mod step_named;
mod step_order;
mod surface;
mod task_notes;
mod task_reading;
mod task_state;
mod task_trail;
mod tending;
mod tool_list;
mod unflagging;
mod unpathing;
mod wholes;
mod witnessed;
mod worded;

use ended::{history, named};

use papers::reading::read_doc;

use asked::{Takes, only_what_it_takes, short_and_plain, text, what_it_takes, without_nulls};

use catalogue::{instructions, tools};
use gists::{A_GIST_IN_A_LINE, gist_of, gist_told};
use hitching::hitch;
use looking::{NEWEST_SHOWN, gone, how_it_ended};
use sourced::{alike, already};

pub(crate) use catalogue::{is_tool, writes};
pub(crate) use open_task::{TURN_LEFT_UNWRITTEN, ready_to_say_done};
pub(crate) use opening::{Ours, opening};
pub(crate) use outside::{
    BRING_IT_IN, CARD_LEFT_OUTSIDE, COMMAND_LEAVES_OUTSIDE, COMMAND_LEAVES_OUTSIDE_FOR_AN_AGENT,
    FILE_LEFT_OUTSIDE, FILE_LEFT_OUTSIDE_FOR_AN_AGENT, FILES_LEFT_OUTSIDE, FILES_LEFT_THEN,
    HAND_IT_OVER, LEFT_OUTSIDE_UNASKED, WRITE_IT_IN,
};
pub(crate) use published::{Did, Notice, Seen, noticed, told_together};

use jsonrpc::{
    Tally, discovered, fault, introduced, legacy_greeting, reply, speaking_through, wrong,
};

use std::io::{BufRead, Write};
use std::process::ExitCode;

use serde_json::{Value, json};
use tisty_core::{
    Op, Paths, State, Store, Task,
    model::FOLDER_NAME_AT_MOST,
    order,
    witness::{self, Fact},
};
use ulid::Ulid;

const VERSIONS: [&str; 3] = ["2026-07-28", "2025-11-25", "2025-06-18"];
const TOOLS_STAY_FRESH: i64 = 3_600_000;
const INBOX_TAG: &str = tisty_core::model::AGENT_TAG;
const LISTED_AT_MOST: usize = 200;
pub(crate) const ONE_OWNER: &str = "A task is yours or the person's, never both: what only they \
    can do goes in their own task.";

pub fn serve(paths: Paths) -> anyhow::Result<ExitCode> {
    let mut tally = Tally::default();
    let ended = served(&paths, &mut tally);
    tally.closed();
    ended
}

fn served(paths: &Paths, tally: &mut Tally) -> anyhow::Result<ExitCode> {
    let mut stdin = std::io::stdin().lock();
    let mut born = handing::Born::now();
    let mut handed = handed::Handed::now();
    let mut greeting: Option<String> = None;
    let mut open = open_task::OpenTask::default();
    leading::seated(paths);

    // Bytes, not lines: one stray non-UTF-8 byte would end the session and every request behind.
    let mut raw = Vec::new();
    while stdin.read_until(b'\n', &mut raw)? > 0 {
        let line = String::from_utf8_lossy(&raw).into_owned();
        raw.clear();
        if line.trim().is_empty() {
            continue;
        }
        if let Some(ended) = born.hand_over(greeting.as_deref(), &line, &mut stdin) {
            return ended;
        }
        if handing::greets(&line) {
            greeting = Some(line.clone());
        }
        let notice = handed.heard(&line, handed::started_by_tisty);
        let said = answer(paths, &line, tally, &mut open)
            .map(|said| handed_answer(&mut handed, &line, said));
        if notice.is_none() && said.is_none() {
            continue;
        }
        let mut out = std::io::stdout().lock();
        for said in notice.into_iter().map(str::to_string).chain(said) {
            writeln!(out, "{said}")?;
        }
        out.flush()?;
    }
    Ok(ExitCode::SUCCESS)
}

fn handed_answer(handed: &mut handed::Handed, line: &str, said: String) -> String {
    if !handed.owes_word() {
        return said;
    }
    let method = serde_json::from_str::<Value>(line).ok().and_then(|asked| {
        asked
            .get("method")
            .and_then(Value::as_str)
            .map(str::to_string)
    });
    let Some(method) = method else {
        return said;
    };
    let Ok(mut answer) = serde_json::from_str::<Value>(&said) else {
        return said;
    };
    handed.answered(&method, &mut answer);
    answer.to_string()
}

/// What the client called itself, kept for the session — one process serves one client — so
/// every event written from here says which hand spoke. Nothing decides on it.
fn answer(
    paths: &Paths,
    line: &str,
    tally: &mut Tally,
    open: &mut open_task::OpenTask,
) -> Option<String> {
    let asked: Value = match serde_json::from_str(line) {
        Ok(asked) => asked,
        Err(why) => {
            witness::standing(
                witness::channel::DOOR,
                "the door was sent a line it could not read",
                &[
                    ("code", Fact::Count(32700)),
                    ("kind", Fact::Code(witnessed::unreadable(&why))),
                ],
            );
            return Some(fault(Value::Null, -32700, &format!("parse error: {why}")));
        }
    };
    if asked.is_array() {
        witness::standing(
            witness::channel::DOOR,
            "the door was sent a batch",
            &[("code", Fact::Count(32600))],
        );
        return Some(fault(
            Value::Null,
            -32600,
            "one message per line, not a batch",
        ));
    }
    let id = asked.get("id").cloned();
    let method = asked.get("method").and_then(Value::as_str).unwrap_or("");

    // A notification has no id and takes no answer, whatever it says.
    let id = id?;
    let params = asked.get("params").cloned().unwrap_or(json!({}));

    if matches!(method, "server/discover" | "initialize") {
        introduced(&params);
    }

    let clock = witnessed::Clock::starts();
    Some(match method {
        "server/discover" => reply(id, discovered()),
        "initialize" => reply(id, legacy_greeting(&params)),
        "ping" => reply(id, json!({})),
        "prompts/list" => reply(id, prompts::listed()),
        "prompts/get" => aside(&clock, "prompts/get", id, prompts::got(paths, &params)),
        "resources/list" => aside(
            &clock,
            "resources/list",
            id,
            resources::listed(paths, &params),
        ),
        "resources/templates/list" => reply(id, resources::templates()),
        "resources/read" => aside(
            &clock,
            "resources/read",
            id,
            resources::read(paths, &params).map(|said| masking::answer_masked(paths, said)),
        ),
        "tools/list" => reply(
            id,
            json!({
                "resultType": "complete",
                "tools": tools(),
                "ttlMs": TOOLS_STAY_FRESH,
                "cacheScope": "public",
            }),
        ),
        "tools/call" => {
            CAUSE.take();
            read_as::afresh();
            tally.calls += 1;
            let asked_as = params.get("name").and_then(Value::as_str).unwrap_or("");
            let name = catalogue::current(asked_as);
            let (stage, check, done, aimed) = match vetted(name, &params) {
                Ok((args, taken)) => {
                    let args = lenient::as_meant(paths, name, args);
                    let args = held_prints::filled(paths, name, args);
                    let aimed = open_task::aimed(&args);
                    let asked = args.clone();
                    held_prints::before(paths, name, &asked);
                    let done = called(paths, name, args, taken.as_ref());
                    if let Ok(said) = &done {
                        held_prints::seen(paths, name, &asked, said);
                    }
                    ("tool", None, done, aimed)
                }
                Err((check, refused)) => ("arguments", Some(check), Err(refused), None),
            };
            let writes = !only_reads(name, &params);
            if done.is_ok() && writes {
                tisty_core::stirring::stir(paths);
            }
            if done.is_err() {
                tally.refused += 1;
            }
            let cause = CAUSE.take();
            let done = done.map_err(|refused| quoting::refused(refused, &params));
            let (said, ended) = match done {
                Ok(said) => {
                    let said = jsonrpc::with_tail(said, name);
                    let said = match asked_as == name {
                        true => said,
                        false => jsonrpc::with_renamed(said, asked_as, name),
                    };
                    let said = read_as::onto(said);
                    let touch = open_task::touch(name, aimed, writes, &said);
                    if let open_task::Touch::Read(task) = touch {
                        leading::read(task);
                    }
                    let said = open.answered(paths, touch, said, jiff::Timestamp::now());
                    (reply(id, said), witnessed::Ended::Ok)
                }
                Err(Refused::Protocol(code, why)) => {
                    (fault(id, code, &why), witnessed::Ended::Protocol(code))
                }
                Err(Refused::Missing(why)) => (
                    reply(id, wrong(&why)),
                    witnessed::Ended::Refused("notFound"),
                ),
                Err(Refused::Tool(why)) => (
                    reply(id, wrong(&why)),
                    witnessed::Ended::Refused(check.unwrap_or("rule")),
                ),
                Err(Refused::Unable(why)) => (
                    reply(id, wrong(&why)),
                    cause.unwrap_or(witnessed::Ended::Failed("unable")),
                ),
            };
            witnessed::tool(&clock, name, stage, check, &ended, &said);
            said
        }
        _ => {
            witness::standing(
                witness::channel::DOOR,
                "the door was asked for a method it does not know",
                &[(
                    "method",
                    Fact::Word(tisty_core::bug_report::method_named(method)),
                )],
            );
            fault(id, -32601, &format!("unknown method: {method}"))
        }
    })
}

enum Refused {
    Protocol(i32, String),
    Tool(String),
    Unable(String),
    Missing(String),
}

fn aside(
    clock: &witnessed::Clock,
    method: &'static str,
    id: Value,
    said: Result<Value, (i32, String)>,
) -> String {
    CAUSE.take();
    let (said, code) = match said {
        Ok(said) => (reply(id, said), None),
        Err((code, why)) => (fault(id, code, &why), Some(code)),
    };
    witnessed::request(clock, method, code, &said);
    said
}

thread_local! {
    // Why the store turned the call away, as a code: the refusal's own text carries the person's words.
    static CAUSE: std::cell::Cell<Option<witnessed::Ended>> = const { std::cell::Cell::new(None) };
}

fn vetted(name: &str, params: &Value) -> Result<(Value, Option<Takes>), (&'static str, Refused)> {
    let taken = what_it_takes(name);
    let args = without_nulls(
        taken.as_ref(),
        params.get("arguments").cloned().unwrap_or(json!({})),
    );
    let args = lenient::keyed(name, args);
    let args =
        mistaken::as_the_tools_read(parent_as_folder(name, args).map_err(|e| ("folderTwice", e))?);
    only_what_it_takes(name, taken.as_ref(), &args).map_err(|e| ("shape", e))?;
    short_and_plain(&args).map_err(|e| ("plain", e))?;
    papers::not_a_task_s_words(name, &args).map_err(|e| ("taskWords", e))?;
    Ok((args, taken))
}

// A new folder's `parent` is the folder it goes in, read as `folder` before any check sees it.
fn parent_as_folder(name: &str, mut args: Value) -> Result<Value, Refused> {
    if name != "doc_organize" || text(&args, "action").as_deref() != Some("create_folder") {
        return Ok(args);
    }
    let Some(map) = args.as_object_mut() else {
        return Ok(args);
    };
    let Some(parent) = map.remove("parent") else {
        return Ok(args);
    };
    match map.get("folder") {
        Some(folder)
            if as_path(folder.as_str().unwrap_or_default())
                != as_path(parent.as_str().unwrap_or_default()) =>
        {
            Err(Refused::Tool(format!(
                "`parent` says {parent} and `folder` says {folder}, which are two different \
                 places. For `create_folder` they name the same thing: send one of them."
            )))
        }
        Some(_) => Ok(args),
        None => {
            map.insert("folder".into(), parent);
            Ok(args)
        }
    }
}

fn called(paths: &Paths, name: &str, args: Value, taken: Option<&Takes>) -> Result<Value, Refused> {
    hitching::whole_here(paths)?;
    let args = masking::args_unmasked(paths, name, args);
    let (args, dropped) = secrets_out::args_without_secrets(name, args);
    let said = written_or_read(paths, name, args, taken)
        .map(|said| secrets_out::told_dropped(said, &dropped));
    if !masking::reads_the_persons_words(name) {
        return said;
    }
    match said {
        Ok(said) => Ok(masking::answer_masked(paths, said)),
        Err(Refused::Tool(why)) => Err(Refused::Tool(masking::text_masked(paths, why))),
        Err(Refused::Unable(why)) => Err(Refused::Unable(masking::text_masked(paths, why))),
        Err(Refused::Missing(why)) => Err(Refused::Missing(masking::text_masked(paths, why))),
        Err(other) => Err(other),
    }
}

fn written_or_read(
    paths: &Paths,
    name: &str,
    args: Value,
    taken: Option<&Takes>,
) -> Result<Value, Refused> {
    if let Some(proposed) = agents_kept::proposed_or_left(paths, name, &args)? {
        return Ok(proposed);
    }
    diary::left_alone(paths, name, &args)?;
    match papers::task_pages::page_written(name, &args) {
        Some(file) => {
            let bears =
                name == "doc_edit" && args.get("mode").and_then(Value::as_str) == Some("append");
            papers::task_pages::on_its_page(paths, &file, bears, || {
                answered(paths, name, args, taken)
            })
        }
        None => answered(paths, name, args, taken),
    }
}

fn answered(
    paths: &Paths,
    name: &str,
    args: Value,
    taken: Option<&Takes>,
) -> Result<Value, Refused> {
    if let Some(notice) = brain::moved(name) {
        return Err(notice);
    }
    match name {
        "" => Err(Refused::Protocol(-32602, "a call needs a name".into())),
        other if catalogue::is_tool(other) => surface::dispatch(paths, other, args, taken),
        other => Err(Refused::Protocol(
            -32602,
            match pointed(other) {
                Some(way) => format!("unknown tool: {other}. {way}"),
                None => format!("unknown tool: {other}"),
            },
        )),
    }
}

// A tool missing here only rings for nothing; the window's own round still catches what it wrote.
const ONLY_READS: [&str; 4] = [
    "workspace_resume",
    "workspace_search",
    "workspace_read",
    "workspace_help",
];

fn only_reads(name: &str, params: &Value) -> bool {
    ONLY_READS.contains(&name)
        || (name == "file_transfer" && params["arguments"]["action"].as_str() == Some("export_doc"))
}

fn pointed(name: &str) -> Option<&'static str> {
    const ERASING_A_DOCUMENT: &str = "There is no deleting a document here, on purpose. Mark it \
         with `doc_annotate` (`action: \"flag\"`), saying what makes it old and how you know: the \
         person sees the mark when they open it and deletes it from the window in one click. \
         Putting it away instead is `doc_annotate` with `action: \"archive\"`.";
    const SHELVING: &str = "Putting a document away and bringing it back are both `doc_annotate` — \
         `action: \"archive\"` or `action: \"unarchive\"`. (Undoing an edit is `doc_edit` with \
         `mode: \"restore\"`.)";
    const FINISHING: &str = "Finishing is the person's, and there is no tool for it. Say what you \
         did with `task_resolve` (`outcome: \"done\"`) and the task stays open, marked, until \
         they close it. What you only learnt goes in `task_note`.";
    const DROPPING_A_TASK: &str = "Closing, dropping and erasing a task are the person's alone, \
         and no tool here does any of them. Say it should not be done with `task_resolve` \
         (`outcome: \"not_doing\"`), and they decide; what you only read goes in `task_note`.";
    const LOOKING_BACK: &str = "What is finished is not somewhere else: `workspace_search` reaches \
         it with `scope` set to `archive`, or `either` for both at once. A task the person \
         finished comes back from `workspace_search` like any other, and `workspace_read` says \
         when and how it ended.";
    const LISTING: &str = "`workspace_search` searches tasks and documents — by text, or by filter \
         fields alone — and with `folder` lists what is written there. `workspace_resume` is \
         the one to ask first when you arrive.";
    const GOING_BACK: &str = "What a document said before is read with `workspace_read`: \
         `view: \"versions\"` lists its past versions and `version` reads one. `doc_edit` with \
         `mode: \"restore\"` undoes the last write, or with `version` goes back to that one.";

    Some(match name {
        "doc_history" | "history_doc" | "versions" | "versions_doc" | "doc_versions"
        | "list_versions" | "version_history" | "read_version" | "diff_doc" | "revert_doc"
        | "rollback_doc" | "undo_doc" => GOING_BACK,
        "delete_doc" | "remove_doc" | "drop_doc" | "erase_doc" | "trash_doc"
        | "delete_document" | "doc_delete" | "rm_doc" => ERASING_A_DOCUMENT,
        "unarchive_doc" | "unarchive" | "archive" | "shelve_doc" | "restore_archive"
        | "put_away" | "bring_back" => SHELVING,
        "complete" | "complete_task" | "close_task" | "finish" | "finish_task" | "mark_done"
        | "task_done" | "resolve" | "resolve_task" | "check_off" => FINISHING,
        "delete_task" | "remove_task" | "drop_task" | "erase_task" | "task_delete" | "close"
        | "done" | "drop" | "rm" => DROPPING_A_TASK,
        "archived" | "archived_tasks" | "archived_docs" | "list_archived" | "archive_list"
        | "completed" | "completed_tasks" | "done_tasks" | "closed_tasks" | "history" => {
            LOOKING_BACK
        }
        "list_tasks" | "tasks" | "list_docs" | "documents" | "search" | "query" | "list" => LISTING,
        _ => return None,
    })
}

fn outline_of(paths: &Paths, which: &str) -> Result<Value, Refused> {
    let (state, _) = opened(paths)?;
    papers::reading::outlined(paths, &state, which, brain::base(paths).as_ref())
}

fn turned_away(paths: &Paths) -> Refused {
    CAUSE.set(Some(witnessed::Ended::Refused("noAgent")));
    let _ = tisty_core::agent::knock(paths, speaking_through().as_deref());
    Refused::Unable(
        "no agent is registered on this machine. The person turns one on in Tisty's settings, \
         under Agents."
            .into(),
    )
}

fn writing(paths: &Paths) -> tisty_core::history::Writer<'_> {
    tisty_core::history::Writer::now(paths.data(), speaking_through())
}

fn opened(paths: &Paths) -> Result<(State, Store), Refused> {
    let Some((state, agent)) = admitted(paths)? else {
        return Err(turned_away(paths));
    };
    let key = tisty_core::signing::mine(paths, &agent);
    let store = Store::open(paths.store(), agent)
        .map_err(hitch)?
        .signing_with(key)
        .speaking_through(speaking_through());
    Ok((state, store))
}

fn admitted(paths: &Paths) -> Result<Option<(State, tisty_core::DeviceId)>, Refused> {
    let config = hitching::whole_here(paths)?;
    let Some(agent) = config.agent_id else {
        return Ok(None);
    };
    seen_by(paths, agent)
}

fn seen_by(
    paths: &Paths,
    agent: tisty_core::DeviceId,
) -> Result<Option<(State, tisty_core::DeviceId)>, Refused> {
    let mut state = tisty_core::cache::project(&paths.store(), paths.cache()).map_err(hitch)?;
    tisty_core::diary::out_of_sight(&paths.docs(), &mut state);
    state.hung_out_of_sight();
    // The log says who may write, not the settings file an agent could edit itself.
    Ok(state.agents.contains(&agent).then_some((state, agent)))
}

fn wrote(store: &mut Store, id: tisty_core::model::DocId) -> bool {
    store.read_all().is_ok_and(|told| {
        told.iter()
            .any(|one| matches!(&one.op, Op::DocAdd { id: which, .. } if which == &id))
    })
}

const UNSETTLED: &str = " Where its pages sit could not be settled just now — it settles by \
                         itself the next time the document is written or opened. Do not send \
                         this again.";

fn retold(state: &State, store: &mut Store, doc: &str, body: &str) -> Result<(), Refused> {
    let mut told = state.settling(doc, body);
    if let Some(kept) = state.docs.values().find(|one| one.file == doc) {
        let said = tisty_core::event::Said::of(body).by(state.signed.alias.clone());
        if said.news_for(kept) {
            told.push(Op::DocSaid {
                id: kept.id,
                d: said,
            });
        }
    }
    if told.is_empty() {
        return Ok(());
    }
    store.append_batch(told).map(|_| ()).map_err(hitch)
}

fn moved(task: &Task) -> Refused {
    Refused::Tool(format!(
        "{:?} moved while you were writing — the person, or another agent. `workspace_read` it \
         again before saying anything.",
        task.title
    ))
}

fn when(at: jiff::Timestamp) -> String {
    at.to_zoned_datetime(jiff::tz::TimeZone::system())
        .strftime("%Y-%m-%d %H:%M")
        .to_string()
}

const UNTICKED_NAMED: usize = 5;

/// A mark beside an unticked checklist reads as work nobody did.
fn unticked(task: &Task, own: bool) -> Option<Refused> {
    let left: Vec<&str> = task
        .steps
        .iter()
        .filter(|step| step.open())
        .map(|step| step.text.trim())
        .collect();
    if left.is_empty() {
        return None;
    }
    let mut named: Vec<String> = left
        .iter()
        .take(UNTICKED_NAMED)
        .map(|one| format!("{:?}", one.chars().take(80).collect::<String>()))
        .collect();
    if left.len() > UNTICKED_NAMED {
        named.push(format!("and {} more", left.len() - UNTICKED_NAMED));
    }
    let next = match own {
        true => {
            "A step only the person can do — trying it by hand, a real device, publishing, \
             merging, deciding — is theirs: hand it over with `task_edit_steps` (`action: \"remove\"`, \
             `to_person: true`), then `task_resolve` (`outcome: \"done\"`)."
        }
        false => {
            "It is the person's task: a `task_edit_steps` (`action: \"tick\"`) of yours on a step \
             gives your word, and the steps you did not do stay theirs, so say what you did with \
             `task_note` instead."
        }
    };
    Some(Refused::Tool(format!(
        "{:?} still has {} step(s) unticked: {}. Tick the ones you did with `task_edit_steps`. \
         {next} One that will not be done: `task_edit_steps` (`action: \"discard\"`, `why`); it \
         stays in sight.{}",
        task.title,
        left.len(),
        named.join(", "),
        records_open(task)
    )))
}

/// The task a write names by its title, as a call reads it: the one task so titled, while open.
pub(crate) fn open_task_titled(state: &State, said: &str) -> Option<tisty_core::model::TaskId> {
    lenient::only_one_called(state, said, false)
}

/// A record handed on with no step left has no step open to say it: the task names it instead.
pub(crate) fn records_open(task: &Task) -> String {
    let open: Vec<String> = task
        .records
        .iter()
        .filter(|one| one.stage.open())
        .map(|one| {
            let kind = match one.kind {
                tisty_core::model::RecordKind::Pr if one.is_branch() => "branch",
                tisty_core::model::RecordKind::Pr => "pull request",
                tisty_core::model::RecordKind::Issue => "issue",
                tisty_core::model::RecordKind::Pending => "pending item",
            };
            let stage = serde_json::to_value(one.stage)
                .ok()
                .and_then(|said| said.as_str().map(str::to_string))
                .unwrap_or_default();
            format!(
                "{kind} {:?} ({stage})",
                one.title.chars().take(80).collect::<String>()
            )
        })
        .collect();
    let all = open.len();
    if all == 0 {
        return String::new();
    }
    let mut named: Vec<String> = open.into_iter().take(UNTICKED_NAMED).collect();
    if all > UNTICKED_NAMED {
        named.push(format!("and {} more", all - UNTICKED_NAMED));
    }
    format!(" Still open on it: {}.", named.join(", "))
}

fn said<'a>(one: &'a Value, key: &str) -> &'a str {
    one[key].as_str().unwrap_or_default()
}

fn scoped(args: &Value) -> Result<tisty_core::view::Scope, Refused> {
    match text(args, "scope").as_deref() {
        Some("open") => Ok(tisty_core::view::Scope::Open),
        Some("archive") => Ok(tisty_core::view::Scope::Archived),
        None | Some("either") => Ok(tisty_core::view::Scope::Either),
        Some(said) => Err(Refused::Tool(format!(
            "`scope` is open, archive or either — not {said:?}."
        ))),
    }
}

fn room_for_a_notice(body: &str) -> usize {
    let bom = body.len() - body.trim_start_matches('\u{feff}').len();
    let mut walk = bom;
    let mut started = false;
    for line in body[bom..].split_inclusive('\n') {
        let flat = line.trim();
        match (started, flat.is_empty()) {
            (false, true) => walk += line.len(),
            (false, false) if flat.starts_with('#') => return walk + line.len(),
            (false, false) => {
                started = true;
                walk += line.len();
            }
            (true, true) => return walk,
            (true, false) => walk += line.len(),
        }
    }
    body.len()
}

const WRAPPED: &str = " What came in reads as though it was wrapped to a fixed width. Tisty \
keeps one paragraph on one line, and every break inside one is kept as a break the person has to \
take out by hand. Send each paragraph on a single line.";

/// Three prose lines in a row, all about the width a formatter would pick, and none of them a
/// list, a heading, a table, a quote or code. Warned about rather than joined up: which breaks
/// were meant is not something this can know.
fn looks_wrapped(body: &str) -> bool {
    let mut run = 0usize;
    let mut fenced = false;
    for line in body.lines() {
        let bare = line.trim_start();
        if bare.starts_with("```") || bare.starts_with("~~~") {
            fenced = !fenced;
            run = 0;
            continue;
        }
        let prose = !fenced
            && !bare.is_empty()
            && !bare.starts_with(['#', '|', '>', '-', '*', '+'])
            && !line.starts_with("    ")
            && !bare.chars().next().is_some_and(|one| one.is_ascii_digit());
        run = match prose && (55..=90).contains(&line.chars().count()) {
            true => run + 1,
            false => 0,
        };
        if run >= 3 {
            return true;
        }
    }
    false
}

fn wrapped(body: &str) -> &'static str {
    match looks_wrapped(body) {
        true => WRAPPED,
        false => "",
    }
}

const AROUND: usize = 3;

/// Where two bodies first stop agreeing. An edit is named three different ways and lands in one
/// place, and this finds it without any of them having to say where.
fn first_apart(was: &str, whole: &str) -> usize {
    was.lines()
        .zip(whole.lines())
        .position(|(one, other)| one != other)
        .unwrap_or_else(|| was.lines().count().min(whole.lines().count()))
        + 1
}

const ECHO_LINE_AT_MOST: usize = 1_000;

/// What the document reads like around a change, so seeing it does not cost a whole `read`.
fn echoed(args: &Value, was: &str, whole: &str) -> Option<Value> {
    if !args.get("echo").and_then(Value::as_bool).unwrap_or(false) {
        return None;
    }
    let at = first_apart(was, whole);
    let last = whole.lines().count().max(1);
    let from = at.saturating_sub(AROUND).max(1);
    let to = (at + AROUND).min(last);
    let body: Vec<String> = tisty_core::docs::lines_between(whole, from, to)
        .lines()
        .map(|line| match line.char_indices().nth(ECHO_LINE_AT_MOST) {
            Some((at, _)) => format!("{}…", &line[..at]),
            None => line.to_string(),
        })
        .collect();
    Some(json!({
        "from": from,
        "to": to,
        "body": body.join("\n"),
    }))
}

/// Adds the echo to an answer only when one was asked for, so nothing else grows.
fn with_echo(mut kept: Value, args: &Value, was: &str, whole: &str) -> Value {
    if let Some(around) = echoed(args, was, whole) {
        kept["around"] = around;
    }
    kept
}

fn grew(was: &str, whole: &str) -> i64 {
    whole.chars().count() as i64 - was.chars().count() as i64
}

/// Said out loud on every write, so a splice that quietly doubled a document cannot read like a
/// small change to whoever asked for one.
fn by_how_much(was: &str, whole: &str) -> String {
    match grew(was, whole) {
        0 => "the same length".into(),
        by if by > 0 => format!("{by} characters longer"),
        by => format!("{} characters shorter", -by),
    }
}

/// `old` and `new` are matched byte for byte, so trimming them would be trimming the document.
fn raw<'a>(args: &'a Value, key: &str) -> Option<&'a str> {
    args.get(key).and_then(Value::as_str)
}

/// A refusal that says only "not there" sends the agent back to read the whole document.
fn nearest(body: &str, old: &str) -> Option<(usize, String)> {
    let first = old.lines().find(|one| !one.trim().is_empty())?.trim();
    if first.chars().count() < 4 {
        return None;
    }
    let mut most = None;
    for (n, line) in body.lines().enumerate() {
        let shared = line
            .trim()
            .chars()
            .zip(first.chars())
            .take_while(|(a, b)| a.eq_ignore_ascii_case(b))
            .count();
        if shared >= 4 && most.as_ref().is_none_or(|(_, _, was)| shared > *was) {
            most = Some((n + 1, line.to_string(), shared));
        }
    }
    most.map(|(line, said, _)| (line, said))
}

fn left_loose(state: &State, which: &str, was: &str, whole: &str) -> Vec<String> {
    let before = tisty_core::refs::papers(was);
    let after = tisty_core::refs::papers(whole);
    let Some(kept) = state.docs.values().find(|one| one.file == which) else {
        return Vec::new();
    };
    state
        .pages_of(kept.id)
        .into_iter()
        .map(|one| one.file.clone())
        .filter(|file| before.contains(file) && !after.contains(file))
        .collect()
}

fn named_twice(state: &State, which: &str, whole: &str) -> Vec<String> {
    let Some(kept) = state.docs.values().find(|one| one.file == which) else {
        return Vec::new();
    };
    let lines = tisty_core::refs::paper_lines(whole);
    state
        .pages_of(kept.id)
        .into_iter()
        .map(|one| one.file.clone())
        .filter(|file| lines.iter().filter(|(one, _)| one == file).count() > 1)
        .collect()
}

fn twice_words(state: &State, twice: &[String]) -> String {
    if twice.is_empty() {
        return String::new();
    }
    let (names, reads) = match twice.len() {
        1 => ("the line naming", "it is read where it is named first"),
        _ => ("the lines naming", "each is read where it is named first"),
    };
    format!(
        " Now {names} {} stands in more than one place, and {reads}, so the later one draws a \
         way in that leads nowhere new. Take it out with another `doc_edit` (`mode: \"patch\"`).",
        named_all(state, twice)
    )
}

fn loose_words(state: &State, loose: &[String]) -> String {
    if loose.is_empty() {
        return String::new();
    }
    let (took, still, put) = match loose.len() {
        1 => (
            "the line that named",
            "it is still a page",
            "its line where it belongs",
        ),
        _ => (
            "the lines that named",
            "they are still pages",
            "their lines where they belong",
        ),
    };
    format!(
        " It also took out {took} {}: nothing in this document points there now, though {still} \
         of it. If you are moving {}, write {put} with another `doc_edit` (`mode: \"patch\"`), \
         or put {} in place with `doc_organize` (`action: \"add_page\"`) and `after`. If the cut \
         was a mistake, `doc_edit` (`mode: \"restore\"`) puts the passage back as it was.",
        named_all(state, loose),
        match loose.len() {
            1 => "it",
            _ => "them",
        },
        match loose.len() {
            1 => "it",
            _ => "each",
        }
    )
}

fn trail(state: &State, at: tisty_core::model::FolderId) -> String {
    state.trail(at).join(" / ")
}

fn as_path(said: &str) -> String {
    said.split('/')
        .map(str::trim)
        .filter(|one| !one.is_empty())
        .map(tisty_core::text::folded)
        .collect::<Vec<_>>()
        .join("/")
}

fn folder_named(state: &State, said: &str) -> Result<tisty_core::model::FolderId, Refused> {
    let found = folder_found(state, said)?;
    match state.folder_away(found) {
        true => Err(Refused::Tool(format!(
            "{said:?} is in the archive, so nothing new goes into it. The person brings it back from the window when it is meant to be used again."
        ))),
        false => Ok(found),
    }
}

fn folder_found(state: &State, said: &str) -> Result<tisty_core::model::FolderId, Refused> {
    if let Ok(id) = said.parse::<Ulid>()
        && state.folders.contains_key(&id)
    {
        return Ok(id);
    }
    let wanted = tisty_core::text::folded(said);
    let mut hit: Vec<&tisty_core::model::Folder> = state
        .folders
        .values()
        .filter(|one| tisty_core::text::folded(&one.name) == wanted)
        .collect();

    if hit.len() != 1 {
        let path = as_path(said);
        let walked: Vec<&tisty_core::model::Folder> = state
            .folders
            .values()
            .filter(|one| as_path(&trail(state, one.id)) == path)
            .collect();
        if walked.len() == 1 {
            hit = walked;
        }
    }

    match hit.as_slice() {
        [one] => Ok(one.id),
        [] => Err(Refused::Tool({
            let mut all: Vec<String> = state
                .folders
                .keys()
                .filter(|id| !state.folder_away(**id))
                .map(|id| trail(state, *id))
                .collect();
            all.sort();
            all.dedup();
            match all.is_empty() {
                true => format!(
                    "no folder here is called {said:?}, and there are none at all yet. `doc_organize` \
                     (`action: \"create_folder\"`) makes one."
                ),
                false => format!(
                    "no folder here is called {said:?}. These exist, and each one answers to its \
                     own name or to the whole path: {}. `doc_organize` (`action: \"create_folder\"`) \
                     makes a new one.",
                    all.join(", ")
                ),
            }
        })),
        many => Err(Refused::Tool(format!(
            "{said:?} is the name of {} folders. Send the whole path, or the id, of the one you \
             mean instead: {}.",
            many.len(),
            many.iter()
                .map(|one| format!("{} ({})", one.id, trail(state, one.id)))
                .collect::<Vec<_>>()
                .join(", ")
        ))),
    }
}

fn line_of(lines: &[String], id: &str) -> Option<usize> {
    tisty_core::refs::paper_lines(&lines.join("\n"))
        .into_iter()
        .find(|(one, _)| one == id)
        .map(|(_, at)| at)
}

fn card_alone(line: &str, id: &str) -> bool {
    card_any(line) && tisty_core::refs::papers(line.trim()) == vec![id.to_string()]
}

fn blank(lines: &[String], at: usize) -> bool {
    lines.get(at).is_none_or(|one| one.trim().is_empty())
}

enum Held {
    After(String),
    Before(String),
    At(Spot<'static>),
}

impl Held {
    fn spot(&self) -> Spot<'_> {
        match self {
            Held::After(one) => Spot::After(one),
            Held::Before(one) => Spot::Before(one),
            Held::At(one) => *one,
        }
    }
}

#[derive(Clone, Copy)]
enum Spot<'a> {
    After(&'a str),
    Before(&'a str),
    First,
    Last,
}

impl Spot<'_> {
    fn anchor(&self) -> Option<&str> {
        match self {
            Spot::After(one) | Spot::Before(one) => Some(one),
            Spot::First | Spot::Last => None,
        }
    }

    fn said(&self) -> &'static str {
        match self {
            Spot::After(_) => "after",
            Spot::Before(_) => "before",
            Spot::First => "first",
            Spot::Last => "last",
        }
    }
}

fn cards_in(lines: &[String]) -> Vec<usize> {
    let mut at: Vec<usize> = tisty_core::refs::paper_lines(&lines.join("\n"))
        .into_iter()
        .map(|(_, at)| at)
        .collect();
    at.dedup();
    at
}

fn card_any(line: &str) -> bool {
    let said = line.trim();
    said.starts_with("![")
        && said.ends_with(')')
        && tisty_core::refs::extract(said).len() == 1
        && tisty_core::refs::papers(said).len() == 1
}

fn card_moved(body: &str, which: &str, title: &str, spot: Spot) -> Option<String> {
    let ending = match body.contains("\r\n") {
        true => "\r\n",
        false => "\n",
    };
    let mut lines: Vec<String> = body.lines().map(str::to_string).collect();
    if let Some(at) = line_of(&lines, which) {
        lines.remove(at);
        if at > 0 && at < lines.len() && blank(&lines, at) && blank(&lines, at - 1) {
            lines.remove(at);
        }
    }
    let at = match spot {
        Spot::After(anchor) => line_of(&lines, anchor)? + 1,
        Spot::Before(anchor) => line_of(&lines, anchor)?,
        Spot::First => cards_in(&lines).first().copied().unwrap_or(lines.len()),
        Spot::Last => match cards_in(&lines).last() {
            Some(one) => one + 1,
            None => {
                while lines.last().is_some_and(|one| one.trim().is_empty()) {
                    lines.pop();
                }
                lines.len()
            }
        },
    };
    lines.insert(at, tisty_core::refs::card(which, title));
    if !blank(&lines, at + 1) {
        lines.insert(at + 1, String::new());
    }
    if at > 0 && !blank(&lines, at - 1) {
        lines.insert(at, String::new());
    }
    let mut out = lines.join(ending);
    if !out.ends_with('\n') {
        out.push_str(ending);
    }
    Some(out)
}

fn carried_off(state: &State, parent: &str, which: &str, at: usize, line: &str) -> Refused {
    Refused::Tool(format!(
        "line {} of {} names {} and says other things besides, so moving that line would carry \
         them off with it: {:?}. Nothing was moved. Put the line on its own with `doc_edit` \
         (`mode: \"patch\"`) first, or move it there yourself.",
        at + 1,
        doc_named(state, parent),
        doc_named(state, which),
        line.trim()
    ))
}

fn named_doc(state: &State, id: tisty_core::model::DocId) -> Option<String> {
    state.docs.get(&id).map(|one| one.file.clone())
}

fn named_all(state: &State, files: &[String]) -> String {
    files
        .iter()
        .map(|one| doc_named(state, one))
        .collect::<Vec<_>>()
        .join(", ")
}

// The id stays in brackets, for the next call, and an untitled document is still called something.
fn doc_named(state: &State, which: &str) -> String {
    if let Some(task) = page_task(state, which) {
        return format!("the page of {:?} [{which}]", task.title);
    }
    let Some(kept) = state.docs.values().find(|one| one.file == which) else {
        return format!("[{which}]");
    };
    match kept
        .title
        .as_deref()
        .map(str::trim)
        .filter(|one| !one.is_empty())
    {
        Some(title) => format!("{title:?} [{which}]"),
        None => format!("an untitled document [{which}]"),
    }
}

fn link_for_the_person(state: &State, which: &str, title: &str) -> String {
    if let Some(task) = page_task(state, which) {
        return linked_task(&task.title, &task.id.to_string());
    }
    let kept = state.docs.values().find(|one| one.file == which);
    let shown = match title.trim() {
        "" => kept
            .and_then(|one| one.title.as_deref())
            .unwrap_or_default(),
        title => title,
    };
    let address = tisty_core::address::of_placed(
        state,
        kept.and_then(|one| one.folder),
        kept.and_then(|one| one.page_of),
        Some(shown),
        which,
    );
    tisty_core::address::linked(shown, &address)
}

fn linked_task(title: &str, id: &str) -> String {
    tisty_core::address::linked(title, &tisty_core::address::of_task(id))
}

/// The words to tell the person what was written: its title and where it sits, never its id.
fn for_the_person(state: &State, which: &str, title: &str) -> String {
    if let Some(task) = page_task(state, which) {
        return format!(
            "the page of the task {:?}, {}",
            task.title,
            looking::placed(state, task)
        );
    }
    let kept = state.docs.values().find(|one| one.file == which);
    let called = match title.trim() {
        "" => "an untitled document".to_string(),
        title => format!("the document {title:?}"),
    };
    let up = kept
        .and_then(|one| one.page_of)
        .and_then(|up| named_doc(state, up));
    match (up, kept.and_then(|one| one.folder)) {
        (Some(up), _) => format!("{called}, a page of {}", doc_titled(state, &up)),
        (None, Some(at)) => format!("{called}, in the folder {}", trail(state, at)),
        (None, None) => format!("{called}, outside any folder"),
    }
}

// A task's page opens on a section, not a title, so it goes by its task.
fn page_task<'a>(state: &'a State, which: &str) -> Option<&'a tisty_core::model::Task> {
    tisty_core::task_docs::task_of_file(which)?;
    state
        .docs
        .values()
        .find(|one| one.file == which)
        .filter(|one| state.doc_in_sight(one))?;
    tisty_core::task_docs::behind(state)
        .get(which)
        .and_then(|id| state.tasks.get(id))
}

fn title_of(state: &State, which: &str, title: String) -> String {
    page_task(state, which).map_or(title, |task| task.title.clone())
}

fn named_as(state: &State, which: &str, title: &str) -> String {
    match page_task(state, which) {
        Some(task) => format!("the page of {:?}", task.title),
        None => format!("{title:?}"),
    }
}

fn written_title(state: &State, which: &str, whole: &str) -> String {
    title_of(state, which, tisty_core::docs::titled(whole))
}

fn written_name(state: &State, which: &str, whole: &str) -> String {
    named_as(state, which, &tisty_core::docs::titled(whole))
}

fn doc_titled(state: &State, which: &str) -> String {
    state
        .docs
        .values()
        .find(|one| one.file == which)
        .and_then(|kept| kept.title.as_deref())
        .map(str::trim)
        .filter(|one| !one.is_empty())
        .map_or_else(|| "a document".to_string(), |title| format!("{title:?}"))
}

fn up_named(state: &State, id: tisty_core::model::DocId) -> Option<String> {
    let which = named_doc(state, id)?;
    Some(doc_named(state, &which))
}

fn holder(state: &State, kept: &tisty_core::model::Kept) -> String {
    if state.closed_with_its_task(kept) {
        return "the task it belongs to, which is closed".to_string();
    }
    let up = kept.page_of.and_then(|up| up_named(state, up));
    match (kept.folder.is_some_and(|at| state.folder_away(at)), up) {
        (false, Some(up)) => format!("the document that holds it, {up}"),
        _ => "the folder that holds it".to_string(),
    }
}

const A_SUMMARY_IN_A_LIST: usize = 300;

/// In a list of fifty, the summary is there to choose by, not to read.
fn shortened(said: Value) -> Value {
    let Value::Object(mut kept) = said else {
        return said;
    };
    kept.remove("notes");
    if let Some(summary) = kept.get("summary").and_then(Value::as_str)
        && summary.chars().count() > A_SUMMARY_IN_A_LIST
    {
        let cut: String = summary.chars().take(A_SUMMARY_IN_A_LIST).collect();
        kept.insert("summary".into(), json!(format!("{cut}…")));
        kept.insert("more".into(), json!(true));
    }
    Value::Object(kept)
}

/// Long enough that reading it whole is a decision, not an accident.
pub(super) const WHOLE_UP_TO: usize = 12_000;

enum Part {
    Outline,
    Held {
        body: String,
        from: usize,
        to: usize,
        next: Option<usize>,
        cut: bool,
    },
    PastEnd {
        from: usize,
        last: usize,
    },
}

fn nothing_between(from: usize, to: usize, last: usize) -> Refused {
    Refused::Tool(match from > last {
        true => format!(
            "the page ends at line {last}, so `from` {from} names nothing to change. Nothing was \
             changed. Name lines from 1 to {last}, or add at the end with `doc_edit` \
             (`mode: \"append\"`)."
        ),
        false => format!(
            "`from` is line {from} and `to` is line {to}, so there is nothing between them. The \
             page ends at line {last}."
        ),
    })
}

/// The last line that fits in a budget of characters, counting from `start`.
fn as_far_as(body: &str, start: usize, most: usize, last: usize) -> usize {
    let mut room = 0usize;
    let mut at = start;
    for line in body.lines().skip(start.saturating_sub(1)) {
        let next = room + line.chars().count() + 1;
        if next > most && at > start {
            break;
        }
        room = next;
        at += 1;
    }
    (at - 1).max(start).min(last)
}

// A paragraph is one line, so one alone may outgrow the room a part has.
fn held_part(body: &str, from: usize, fits: usize, to: usize) -> Part {
    let part = tisty_core::docs::lines_between(body, from, fits);
    let (part, cut) = match part.char_indices().nth(WHOLE_UP_TO) {
        Some((at, _)) => (format!("{}…", &part[..at]), true),
        None => (part, false),
    };
    Part::Held {
        body: part,
        from,
        to: fits,
        next: (fits < to).then_some(fits + 1),
        cut,
    }
}

fn bounded_part(body: &str, from: usize, to: usize, room: usize, last: usize) -> Part {
    let fits = as_far_as(body, from, room, last).min(to);
    let fits = match fits < to {
        true => idea_whole(body, from, fits),
        false => fits,
    };
    held_part(body, from, fits, to)
}

fn part_asked(body: &str, args: &Value) -> Result<Part, Refused> {
    let last = body.lines().count().max(1);
    let room = args
        .get("chars")
        .and_then(Value::as_u64)
        .map_or(WHOLE_UP_TO, |asked| (asked as usize).min(WHOLE_UP_TO));
    let held = |from: usize, to: usize| Part::Held {
        body: tisty_core::docs::lines_between(body, from, to),
        from,
        to,
        next: None,
        cut: false,
    };

    if let Some(section) = sectioned::asked(body, args)?
        && let Some((from, to)) = tisty_core::docs::section_lines(body, section.at)
    {
        return Ok(bounded_part(body, from, to, room, last));
    }

    let from = args
        .get("from")
        .and_then(Value::as_u64)
        .map(|one| one as usize);
    let to = args
        .get("to")
        .and_then(Value::as_u64)
        .map(|one| one as usize);
    if from.is_some() || to.is_some() {
        let from = from.unwrap_or(1).max(1);
        // Reading past the end is a question with an empty answer, not a mistake.
        if from > last {
            return Ok(Part::PastEnd { from, last });
        }
        let to = to.unwrap_or(last).min(last);
        if from > to {
            return Err(nothing_between(from, to, last));
        }
        // Naming a run wide enough to cover the document was the way round the budget every other
        // way of reading one is held to.
        return Ok(bounded_part(body, from, to, room, last));
    }

    if args.get("chars").and_then(Value::as_u64).is_some() {
        let start = args
            .get("cursor")
            .and_then(Value::as_u64)
            .map(|one| one as usize)
            .unwrap_or(1)
            .max(1);
        if start > 1 {
            let now = tisty_core::attach::printed(body.as_bytes());
            match text(args, "print") {
                Some(then) if papers::same_print(&then, &now) => {}
                Some(_) => {
                    return Err(Refused::Tool(format!(
                        "this document was written since you read the part before it, so carrying \
                         on from line {start} would join two different versions. Read it again \
                         from the top, or ask `workspace_read` (`view: \"card\"`) for its card as \
                         it is now."
                    )));
                }
                None => {
                    return Err(Refused::Tool(
                        "carrying on from a `cursor` needs the `print` the part before it came \
                         with, so that the two halves are known to be the same document."
                            .into(),
                    ));
                }
            }
        }
        if start > last {
            return Ok(Part::PastEnd { from: start, last });
        }
        return Ok(bounded_part(body, start, last, room, last));
    }

    match (body.chars().count() > WHOLE_UP_TO, ideas::is_sheet(body)) {
        (false, _) => Ok(held(1, last)),
        // A sheet's headings are only the minutes its ideas came, so its outline would say nothing.
        (true, true) => {
            let to = idea_whole(body, 1, as_far_as(body, 1, WHOLE_UP_TO, last));
            Ok(held_part(body, 1, to, last))
        }
        (true, false) => Ok(Part::Outline),
    }
}

// On a sheet a part ends between two notes, never between a note's heading and its words.
fn idea_whole(body: &str, from: usize, to: usize) -> usize {
    if !ideas::is_sheet(body) {
        return to;
    }
    let lines: Vec<&str> = body.lines().collect();
    let mut end = to;
    while end > from && lines.get(end).is_some_and(|next| !next.trim().is_empty()) {
        end -= 1;
    }
    if end > from { end } else { to }
}

#[cfg(test)]
#[path = "mcp_test.rs"]
mod tests;
