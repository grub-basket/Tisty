use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use serde_json::{Value, json};
use tempfile::TempDir;
use tisty_core::Op;
use tisty_core::event::{Flag, TaskPatch};
use tisty_core::model::{DateSpec, Priority};

mod person;

struct Served {
    home: TempDir,
}

impl Served {
    fn new() -> Self {
        let served = Self {
            home: tempfile::tempdir().unwrap(),
        };
        served.person().begins("algo mio");
        served.person().lets_the_agent_in();
        served
    }

    fn person(&self) -> person::Person {
        person::Person::at(self.home.path())
    }

    fn command(&self) -> Command {
        let root = self.home.path();
        let mut tisty = Command::new(env!("CARGO_BIN_EXE_tisty"));
        tisty
            .arg("mcp")
            .env("TISTY_DATA", root.join("data"))
            .env("TISTY_CONFIG", root.join("config"))
            .env("TISTY_CACHE", root.join("cache"))
            .env("TZ", "America/Santiago")
            .env("NO_COLOR", "1")
            .env("LANG", "en_US.UTF-8")
            .env_remove("LC_ALL")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        tisty
    }

    // One process per call: nothing is held between two of them.
    fn call(&self, name: &str, args: Value) -> Value {
        let init = json!({
            "jsonrpc": "2.0", "id": 1, "method": "initialize",
            "params": {
                "protocolVersion": "2025-06-18",
                "capabilities": {},
                "clientInfo": { "name": "test", "version": "1" }
            }
        });
        let req = json!({
            "jsonrpc": "2.0", "id": 2, "method": "tools/call",
            "params": { "name": name, "arguments": args }
        });
        self.talk(&[init, req])
            .into_iter()
            .find(|one| one["id"] == 2)
            .unwrap()["result"]
            .clone()
    }

    fn talk(&self, lines: &[Value]) -> Vec<Value> {
        let mut child = self.command().spawn().unwrap();
        {
            let mut stdin = child.stdin.take().unwrap();
            for line in lines {
                writeln!(stdin, "{line}").unwrap();
            }
        }
        let out = child.wait_with_output().unwrap();
        String::from_utf8_lossy(&out.stdout)
            .lines()
            .filter_map(|line| serde_json::from_str::<Value>(line).ok())
            .collect()
    }

    // One process for many calls, so what it read it still holds.
    fn connect(&self) -> Connection {
        self.connected(self.command())
    }

    // Behind a shell of its own, so it is a session of its own.
    fn session(&self) -> Connection {
        let mut shell = apart();
        let root = self.home.path();
        shell
            .env("TISTY_DATA", root.join("data"))
            .env("TISTY_CONFIG", root.join("config"))
            .env("TISTY_CACHE", root.join("cache"))
            .env("TZ", "America/Santiago")
            .env("NO_COLOR", "1")
            .env("LANG", "en_US.UTF-8")
            .env_remove("LC_ALL")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        self.connected(shell)
    }

    fn connected(&self, mut command: Command) -> Connection {
        let mut child = command.spawn().unwrap();
        let into = child.stdin.take().unwrap();
        let from = BufReader::new(child.stdout.take().unwrap());
        Connection {
            child,
            into: Some(into),
            from,
            next: 0,
        }
    }
}

#[cfg(windows)]
fn apart() -> Command {
    use std::os::windows::process::CommandExt;
    let mut shell = Command::new("cmd");
    shell.raw_arg(format!(
        "/d /s /c \"\"{}\" mcp\"",
        env!("CARGO_BIN_EXE_tisty")
    ));
    shell
}

#[cfg(not(windows))]
fn apart() -> Command {
    let mut shell = Command::new("/bin/sh");
    shell.args(["-c", "\"$0\" mcp; :", env!("CARGO_BIN_EXE_tisty")]);
    shell
}

struct Connection {
    child: Child,
    into: Option<ChildStdin>,
    from: BufReader<ChildStdout>,
    next: u64,
}

impl Connection {
    fn call(&mut self, name: &str, args: Value) -> Value {
        self.next += 1;
        let asked = json!({
            "jsonrpc": "2.0", "id": self.next, "method": "tools/call",
            "params": { "name": name, "arguments": args },
        });
        let into = self.into.as_mut().unwrap();
        writeln!(into, "{asked}").unwrap();
        into.flush().unwrap();
        let mut line = String::new();
        self.from.read_line(&mut line).unwrap();
        serde_json::from_str::<Value>(&line).unwrap()["result"].clone()
    }
}

// Ending at the close of its input, it writes what coverage counted; a killed process never does.
impl Drop for Connection {
    fn drop(&mut self) {
        drop(self.into.take());
        let until = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while matches!(self.child.try_wait(), Ok(None)) && std::time::Instant::now() < until {
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn refused(answer: &Value) -> bool {
    answer["isError"] == json!(true)
}

fn said(answer: &Value) -> &str {
    answer["content"][0]["text"].as_str().unwrap_or_default()
}

fn shown(answer: &Value) -> &Value {
    &answer["structuredContent"]
}

fn made(answer: &Value) -> String {
    assert!(!refused(answer), "{answer}");
    shown(answer)["id"].as_str().unwrap().to_string()
}

fn filed(served: &Served, title: &str) -> String {
    made(&served.call("task_create", json!({ "for": "agent", "title": title })))
}

fn task_of(served: &Served, id: &str) -> tisty_core::model::Task {
    served.person().state().tasks[&person::task(id)].clone()
}

fn today() -> jiff::civil::Date {
    jiff::ZonedDateTime::now()
        .in_tz("America/Santiago")
        .unwrap()
        .date()
}

fn in_days(days: i64) -> jiff::civil::Date {
    today()
        .checked_add(jiff::Span::new().try_days(days).unwrap())
        .unwrap()
}

fn rings(task: &tisty_core::model::Task) -> Vec<String> {
    task.reminders
        .iter()
        .map(|one| one.at.to_string())
        .collect()
}

fn bell(day: jiff::civil::Date, time: &str) -> DateSpec {
    let at = format!("{day}T{time}").parse().unwrap();
    DateSpec::floating(at, "America/Santiago")
}

fn patched(served: &Served, id: &str, d: TaskPatch) {
    served.person().does(Op::TaskUpdate {
        id: person::task(id),
        d,
    });
}

fn doc_named<'a>(state: &'a tisty_core::State, file: &str) -> &'a tisty_core::model::Kept {
    state.docs.values().find(|one| one.file == file).unwrap()
}

fn folder_named(state: &tisty_core::State, name: &str) -> tisty_core::model::Folder {
    state
        .folders
        .values()
        .find(|one| one.name == name)
        .unwrap_or_else(|| panic!("no folder is called {name:?}"))
        .clone()
}

fn long_body(chars: usize) -> String {
    let mut body = String::from("# Informe largo\n\n");
    let mut n = 0;
    while body.chars().count() < chars {
        n += 1;
        body.push_str(&format!(
            "Linea numero {n} con palabras que rellenan el espacio.\n\n"
        ));
    }
    body
}

fn print_of(served: &Served, doc: &str) -> String {
    served.call("workspace_read", json!({ "doc": doc }))["structuredContent"]["print"]
        .as_str()
        .unwrap()
        .to_string()
}

fn body_of(served: &Served, doc: &str) -> String {
    served.call("workspace_read", json!({ "doc": doc }))["structuredContent"]["body"]
        .as_str()
        .unwrap()
        .to_string()
}

// A priority an agent sets on a task it filed.

#[test]
fn a_priority_is_set_on_a_task_an_agent_filed_and_null_clears_it() {
    let served = Served::new();
    let id = filed(&served, "Run the audit");

    let set = served.call("task_update", json!({ "task": id, "priority": "do" }));
    assert!(!refused(&set), "{set}");
    assert_eq!(task_of(&served, &id).priority, Priority::Do);

    let cleared = served.call("task_update", json!({ "task": id, "priority": null }));
    assert!(!refused(&cleared), "{cleared}");
    assert_eq!(task_of(&served, &id).priority, Priority::Unset);
}

#[test]
fn a_priority_on_a_task_the_person_wrote_lands_when_asked() {
    let served = Served::new();
    let id = served.person().captures("Pay the rent").to_string();

    let said_to = served.call("task_update", json!({ "task": id, "priority": "do" }));

    assert!(!refused(&said_to), "{said_to}");
    assert_eq!(task_of(&served, &id).priority, Priority::Do);
}

#[test]
fn tags_are_added_and_taken_off_a_task_an_agent_filed() {
    let served = Served::new();
    let id = filed(&served, "Sort the shelves");

    let added = served.call(
        "task_update",
        json!({ "task": id, "add_tags": ["errands", "follow-up"] }),
    );
    assert!(!refused(&added), "{added}");
    let tags = |served: &Served| -> Vec<String> {
        task_of(served, &id)
            .tags
            .iter()
            .map(|one| one.as_str().to_string())
            .collect()
    };
    assert!(tags(&served).contains(&"errands".to_string()));
    assert!(tags(&served).contains(&"follow-up".to_string()));

    let taken = served.call(
        "task_update",
        json!({ "task": id, "remove_tags": ["errands"] }),
    );
    assert!(!refused(&taken), "{taken}");
    assert!(!tags(&served).contains(&"errands".to_string()));
    assert!(tags(&served).contains(&"follow-up".to_string()));
}

#[test]
fn taking_off_a_tag_the_task_does_not_have_is_refused_and_nothing_changes() {
    let served = Served::new();
    let id = filed(&served, "Sort the shelves");
    served.call(
        "task_update",
        json!({ "task": id, "add_tags": ["errands"] }),
    );
    let tags = task_of(&served, &id).tags;
    let ops = served.person().ops().len();

    let said_to = served.call(
        "task_update",
        json!({ "task": id, "remove_tags": ["errands", "taxes"] }),
    );

    assert!(refused(&said_to), "{said_to}");
    assert!(said(&said_to).contains("has no tag"), "{said_to}");
    assert_eq!(task_of(&served, &id).tags, tags);
    assert_eq!(served.person().ops().len(), ops);
}

#[test]
fn tags_on_a_task_the_person_wrote_land_when_asked() {
    let served = Served::new();
    let id = served.person().captures("Pay the rent").to_string();

    let said_to = served.call("task_update", json!({ "task": id, "add_tags": ["money"] }));

    assert!(!refused(&said_to), "{said_to}");
    assert_eq!(task_of(&served, &id).tags.len(), 1);
}

#[test]
fn a_reminder_the_person_set_is_taken_off_by_its_ring_time() {
    let served = Served::new();
    let id = served.person().captures("Call the bank").to_string();
    let day = in_days(20);
    patched(
        &served,
        &id,
        TaskPatch {
            reminders: Some(vec![bell(day, "10:00:00"), bell(day, "15:00:00")]),
            ..TaskPatch::default()
        },
    );

    let said_to = served.call(
        "task_update",
        json!({ "task": id, "remove_reminders": [format!("{day}T10:00")] }),
    );

    assert!(!refused(&said_to), "{said_to}");
    assert_eq!(rings(&task_of(&served, &id)), [format!("{day}T15:00:00")]);
}

#[test]
fn taking_off_a_time_that_does_not_ring_is_refused_and_leaves_the_rest() {
    let served = Served::new();
    let id = served.person().captures("Call the bank").to_string();
    let day = in_days(20);
    patched(
        &served,
        &id,
        TaskPatch {
            reminders: Some(vec![bell(day, "10:00:00")]),
            ..TaskPatch::default()
        },
    );
    let ops = served.person().ops().len();

    let said_to = served.call(
        "task_update",
        json!({ "task": id, "remove_reminders": [format!("{day}T11:00")] }),
    );

    assert!(refused(&said_to), "{said_to}");
    assert!(said(&said_to).contains("does not ring at"), "{said_to}");
    assert_eq!(rings(&task_of(&served, &id)), [format!("{day}T10:00:00")]);
    assert_eq!(served.person().ops().len(), ops);
}

#[test]
fn adding_and_taking_off_reminders_in_one_call_both_apply() {
    let served = Served::new();
    let id = served.person().captures("Call the bank").to_string();
    let day = in_days(20);
    patched(
        &served,
        &id,
        TaskPatch {
            reminders: Some(vec![bell(day, "10:00:00")]),
            ..TaskPatch::default()
        },
    );

    let said_to = served.call(
        "task_update",
        json!({
            "task": id,
            "add_reminders": [format!("{day}T16:00")],
            "remove_reminders": [format!("{day}T10:00")],
        }),
    );

    assert!(!refused(&said_to), "{said_to}");
    assert_eq!(rings(&task_of(&served, &id)), [format!("{day}T16:00:00")]);
}

#[test]
fn a_new_list_is_made_with_a_task_filed_into_it() {
    let served = Served::new();

    let said_to = served.call(
        "task_create",
        json!({ "for": "agent", "title": "Buy paint", "list": "Garage", "new_list": true }),
    );

    let id = made(&said_to);
    let state = served.person().state();
    let list = state
        .lists
        .values()
        .find(|one| one.name == "Garage")
        .unwrap();
    assert_eq!(task_of(&served, &id).list, Some(list.id));
}

#[test]
fn a_new_list_is_made_for_each_item_that_asks_and_for_a_task_moved_into_it() {
    let served = Served::new();

    let batch = served.call(
        "task_create",
        json!({ "tasks": [
            { "for": "agent", "title": "Prune", "list": "Garden", "new_list": true },
            { "for": "agent", "title": "Weed", "list": "Garden" }
        ] }),
    );
    assert!(!refused(&batch), "{batch}");
    let state = served.person().state();
    let garden: Vec<_> = state
        .lists
        .values()
        .filter(|one| one.name == "Garden")
        .collect();
    assert_eq!(garden.len(), 1);
    assert!(
        state
            .tasks
            .values()
            .filter(|one| one.title == "Prune" || one.title == "Weed")
            .all(|one| one.list == Some(garden[0].id))
    );

    let id = filed(&served, "Fix the gate");
    let moved = served.call(
        "task_update",
        json!({ "task": id, "list": "Studio", "new_list": true }),
    );
    assert!(!refused(&moved), "{moved}");
    let state = served.person().state();
    let studio = state
        .lists
        .values()
        .find(|one| one.name == "Studio")
        .unwrap();
    assert_eq!(task_of(&served, &id).list, Some(studio.id));
}

#[test]
fn a_list_name_too_close_to_an_existing_one_is_refused_and_no_list_is_made() {
    let served = Served::new();
    served.person().adds_list("Casa");
    let lists = served.person().state().lists.len();
    let ops = served.person().ops().len();

    let created = served.call(
        "task_create",
        json!({ "for": "agent", "title": "Mop", "list": "Casas", "new_list": true }),
    );
    let id = filed(&served, "Sweep");
    let ops_after_filing = served.person().ops().len();
    let moved = served.call(
        "task_update",
        json!({ "task": id, "list": "Casas", "new_list": true }),
    );

    assert!(refused(&created), "{created}");
    assert!(said(&created).contains("reads too close"), "{created}");
    assert!(refused(&moved), "{moved}");
    let state = served.person().state();
    assert_eq!(state.lists.len(), lists);
    assert_eq!(ops_after_filing, ops + 1);
    assert_eq!(served.person().ops().len(), ops_after_filing);
    assert!(!state.tasks.values().any(|one| one.title == "Mop"));
    assert_eq!(task_of(&served, &id).list, None);
}

#[test]
fn a_missing_list_without_new_list_is_refused_on_an_update_naming_new_list() {
    let served = Served::new();
    let lists = served.person().state().lists.len();

    let id = filed(&served, "Buy paint");

    let said_to = served.call("task_update", json!({ "task": id, "list": "Garage" }));

    assert!(refused(&said_to), "{said_to}");
    assert!(said(&said_to).contains("new_list"), "{said_to}");
    assert_eq!(served.person().state().lists.len(), lists);
}

#[test]
fn a_session_takes_the_lead_of_a_task_and_lets_it_go() {
    let served = Served::new();
    let mut talk = served.session();
    let made_one = talk.call(
        "task_create",
        json!({ "for": "agent", "title": "Move payments", "steps": ["Sign"] }),
    );
    let id = made(&made_one);
    let journal = |served: &Served| -> Vec<String> {
        task_of(served, &id)
            .log
            .iter()
            .map(|one| one.body.clone())
            .filter(|body| body.contains("the lead"))
            .collect()
    };

    let took = talk.call("task_update", json!({ "task": id, "lead": true }));
    assert!(!refused(&took), "{took}");
    assert_eq!(journal(&served), ["This session took the lead."]);

    let again = talk.call("task_update", json!({ "task": id, "lead": true }));
    assert!(!refused(&again), "{again}");
    assert!(said(&again).contains("already led it"), "{again}");
    assert_eq!(journal(&served).len(), 1);

    let left = talk.call("task_update", json!({ "task": id, "lead": false }));
    assert!(!refused(&left), "{left}");
    assert_eq!(
        journal(&served),
        [
            "This session took the lead.",
            "This session let go of the lead."
        ]
    );

    let twice = talk.call("task_update", json!({ "task": id, "lead": false }));
    assert!(!refused(&twice), "{twice}");
    assert!(said(&twice).contains("was not leading it"), "{twice}");
    assert_eq!(journal(&served).len(), 2);
}

#[test]
fn a_flag_an_agent_left_on_a_document_is_lifted() {
    let served = Served::new();
    let doc = served.person().writes_doc("# Old plan\n\nStale.\n");
    let flagged = served.call(
        "doc_annotate",
        json!({ "action": "flag", "docs": [doc], "reason": "obsolete", "body": "Superseded by the new plan." }),
    );
    assert!(!refused(&flagged), "{flagged}");
    assert!(doc_named(&served.person().state(), &doc).flagged.is_some());

    let lifted = served.call("doc_annotate", json!({ "action": "unflag", "docs": [doc] }));

    assert!(!refused(&lifted), "{lifted}");
    assert!(doc_named(&served.person().state(), &doc).flagged.is_none());
}

#[test]
fn a_flag_the_person_wrote_is_not_lifted_by_an_agent() {
    let served = Served::new();
    let doc = served.person().writes_doc("# Old plan\n\nStale.\n");
    let id = doc_named(&served.person().state(), &doc).id;
    served.person().does(Op::DocFlag {
        id,
        d: Flag {
            body: "Mine to decide.".into(),
            at: None,
            by: None,
            via: None,
            reason: None,
            instead: None,
        },
    });
    assert!(doc_named(&served.person().state(), &doc).flagged.is_some());

    let said_to = served.call("doc_annotate", json!({ "action": "unflag", "docs": [doc] }));

    assert!(refused(&said_to), "{said_to}");
    assert!(said(&said_to).contains("the person's own"), "{said_to}");
    assert!(doc_named(&served.person().state(), &doc).flagged.is_some());
}

#[test]
fn a_document_nobody_flagged_has_no_flag_to_lift() {
    let served = Served::new();
    let doc = served.person().writes_doc("# Plan\n\nLive.\n");
    let ops = served.person().ops().len();

    let said_to = served.call("doc_annotate", json!({ "action": "unflag", "docs": [doc] }));

    assert!(refused(&said_to), "{said_to}");
    assert!(said(&said_to).contains("no mark to lift"), "{said_to}");
    assert_eq!(served.person().ops().len(), ops);
}

fn folder(served: &Served, name: &str, inside: Option<&str>) {
    let mut args = json!({ "action": "create_folder", "name": name });
    if let Some(inside) = inside {
        args["folder"] = json!(inside);
    }
    let said_to = served.call("doc_organize", args);
    assert!(!refused(&said_to), "{said_to}");
}

#[test]
fn a_folder_is_renamed_and_keeps_where_it_was() {
    let served = Served::new();
    folder(&served, "Plans", None);
    folder(&served, "Drafts", Some("Plans"));

    let said_to = served.call(
        "doc_organize",
        json!({ "action": "rename_folder", "folder": "Plans", "name": "Roadmaps" }),
    );

    assert!(!refused(&said_to), "{said_to}");
    let state = served.person().state();
    let renamed = folder_named(&state, "Roadmaps");
    assert!(!state.folders.values().any(|one| one.name == "Plans"));
    assert_eq!(folder_named(&state, "Drafts").parent, Some(renamed.id));
}

#[test]
fn a_folder_is_moved_by_name_into_another_and_to_the_top_with_an_empty_name() {
    let served = Served::new();
    folder(&served, "Archive", None);
    folder(&served, "Plans", None);

    let moved = served.call(
        "doc_organize",
        json!({ "action": "move_folder", "name": "Plans", "folder": "Archive" }),
    );
    assert!(!refused(&moved), "{moved}");
    let state = served.person().state();
    assert_eq!(
        folder_named(&state, "Plans").parent,
        Some(folder_named(&state, "Archive").id)
    );

    let top = served.call(
        "doc_organize",
        json!({ "action": "move_folder", "name": "Plans", "folder": "" }),
    );
    assert!(!refused(&top), "{top}");
    assert_eq!(folder_named(&served.person().state(), "Plans").parent, None);
}

#[test]
fn a_folder_is_not_moved_into_itself_or_a_folder_within_it() {
    let served = Served::new();
    folder(&served, "Archive", None);
    folder(&served, "Sub", Some("Archive"));
    let ops = served.person().ops().len();

    let inside = served.call(
        "doc_organize",
        json!({ "action": "move_folder", "name": "Archive", "folder": "Archive / Sub" }),
    );
    let itself = served.call(
        "doc_organize",
        json!({ "action": "move_folder", "name": "Archive", "folder": "Archive" }),
    );

    assert!(refused(&inside), "{inside}");
    assert!(
        said(&inside).contains("cannot go inside itself"),
        "{inside}"
    );
    assert!(refused(&itself), "{itself}");
    assert_eq!(served.person().ops().len(), ops);
    assert_eq!(
        folder_named(&served.person().state(), "Archive").parent,
        None
    );
}

fn dated(
    served: &Served,
    title: &str,
    date: Option<jiff::civil::Date>,
    due: Option<jiff::civil::Date>,
) {
    let id = served.person().captures(title).to_string();
    patched(
        served,
        &id,
        TaskPatch {
            date: date.map(|day| Some(DateSpec::all_day(day, "America/Santiago"))),
            deadline: due.map(|day| Some(DateSpec::all_day(day, "America/Santiago"))),
            ..TaskPatch::default()
        },
    );
}

fn titles(answer: &Value) -> Vec<String> {
    assert!(!refused(answer), "{answer}");
    shown(answer)["matches"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one["title"].as_str().unwrap().to_string())
        .collect()
}

#[test]
fn a_search_by_when_it_is_due_keeps_what_is_overdue_today_or_soon_in_date_order() {
    let served = Served::new();
    dated(&served, "Pay the tax", None, Some(in_days(-10)));
    dated(&served, "Return the book", None, Some(in_days(-2)));
    dated(&served, "Call mom", Some(in_days(-3)), None);
    dated(&served, "Renew the pass", Some(today()), None);
    dated(&served, "Dentist", None, Some(in_days(2)));
    dated(&served, "Holiday", None, Some(in_days(30)));

    let overdue = served.call("workspace_search", json!({ "due": "overdue" }));
    let on_the_day = served.call("workspace_search", json!({ "due": "today" }));
    let soon = served.call("workspace_search", json!({ "due": "soon" }));

    assert_eq!(
        titles(&overdue),
        ["Pay the tax", "Call mom", "Return the book"]
    );
    assert_eq!(titles(&on_the_day), ["Renew the pass"]);
    assert_eq!(titles(&soon), ["Dentist"]);
    assert!(refused(
        &served.call("workspace_search", json!({ "due": "someday" }))
    ));
}

#[test]
fn a_task_with_its_deadline_today_is_found_by_both_due_today_and_due_soon() {
    let served = Served::new();
    dated(&served, "File the return", None, Some(today()));
    dated(&served, "Dentist", None, Some(in_days(2)));

    let on_the_day = served.call("workspace_search", json!({ "due": "today" }));
    let soon = served.call("workspace_search", json!({ "due": "soon" }));

    assert_eq!(titles(&on_the_day), ["File the return"]);
    assert!(titles(&soon).contains(&"File the return".to_string()));
    assert!(titles(&soon).contains(&"Dentist".to_string()));
}

#[test]
fn a_task_with_its_day_today_and_a_far_deadline_is_found_by_due_today() {
    let served = Served::new();
    dated(
        &served,
        "Start the report",
        Some(today()),
        Some(in_days(10)),
    );

    dated(&served, "Fix the leak", Some(today()), Some(in_days(-1)));

    let on_the_day = served.call("workspace_search", json!({ "due": "today" }));

    assert_eq!(
        titles(&on_the_day),
        ["Start the report"],
        "what is overdue stays out of today"
    );
}

#[test]
fn a_task_an_agent_said_done_is_kept_by_due_soon_marked_and_left_out_by_said_done_false() {
    let served = Served::new();
    let id = filed(&served, "Send the invoice");
    patched(
        &served,
        &id,
        TaskPatch {
            deadline: Some(Some(DateSpec::all_day(in_days(1), "America/Santiago"))),
            ..TaskPatch::default()
        },
    );
    let resolved = served.call(
        "task_resolve",
        json!({ "task": id, "outcome": "done", "body": "Sent." }),
    );
    assert!(!refused(&resolved), "{resolved}");
    dated(&served, "Pay the rent", None, Some(in_days(2)));

    let plain = served.call("workspace_search", json!({ "due": "soon" }));
    let without = served.call(
        "workspace_search",
        json!({ "due": "soon", "said_done": false }),
    );

    let mut got = titles(&plain);
    got.sort();
    assert_eq!(got, ["Pay the rent", "Send the invoice"], "{plain}");
    assert!(
        said(&plain).contains("said done and waiting for the person"),
        "{plain}"
    );
    let cut = served.call("workspace_search", json!({ "due": "soon", "limit": 1 }));
    assert_eq!(shown(&cut)["counts"]["due_soon"], 2, "{cut}");
    assert_eq!(titles(&without), ["Pay the rent"], "{without}");
    assert!(
        said(&without).contains(
            "1 more that match, which an agent said done or not doing, left out by `said_done`"
        ),
        "{without}"
    );
    assert_eq!(
        shown(&without)["counts"]["to_confirm_left_out"],
        1,
        "{without}"
    );
}

fn overdue_with(served: &Served, title: &str, outcome: Option<&str>) {
    let id = filed(served, title);
    patched(
        served,
        &id,
        TaskPatch {
            deadline: Some(Some(DateSpec::all_day(in_days(-5), "America/Santiago"))),
            ..TaskPatch::default()
        },
    );
    if let Some(outcome) = outcome {
        let resolved = served.call(
            "task_resolve",
            json!({ "task": id, "outcome": outcome, "body": "Handled." }),
        );
        assert!(!refused(&resolved), "{resolved}");
    }
}

#[test]
fn overdue_keeps_what_an_agent_said_done_or_not_doing_marked_and_counts_every_row() {
    let served = Served::new();
    overdue_with(&served, "Renew the domain", None);
    overdue_with(&served, "Send the invoice", Some("done"));
    overdue_with(&served, "Chase the vendor", Some("not_doing"));

    let found = served.call("workspace_search", json!({ "due": "overdue" }));
    let cut = served.call("workspace_search", json!({ "due": "overdue", "limit": 1 }));

    let mut got = titles(&found);
    got.sort();
    assert_eq!(
        got,
        ["Chase the vendor", "Renew the domain", "Send the invoice"],
        "{found}"
    );
    assert!(
        said(&found).contains("said done and waiting for the person"),
        "{found}"
    );
    assert!(
        said(&found).contains("said not to be done and waiting for the person"),
        "{found}"
    );
    assert_eq!(shown(&cut)["counts"]["overdue"], 3, "{cut}");
}

#[test]
fn said_done_false_leaves_the_said_done_overdue_out_and_counts_them_in_the_text() {
    let served = Served::new();
    overdue_with(&served, "Renew the domain", None);
    overdue_with(&served, "Send the invoice", Some("done"));

    let found = served.call(
        "workspace_search",
        json!({ "due": "overdue", "said_done": false }),
    );

    assert_eq!(titles(&found), ["Renew the domain"], "{found}");
    assert!(said(&found).contains("that match"), "{found}");
    assert!(said(&found).contains("left out by `said_done`"), "{found}");
    assert_eq!(shown(&found)["counts"]["to_confirm_left_out"], 1, "{found}");
}

#[test]
fn the_counts_of_a_due_search_square_with_the_rows_said_done_included() {
    let served = Served::new();
    overdue_with(&served, "Renew the domain", None);
    overdue_with(&served, "Send the invoice", Some("done"));

    let found = served.call("workspace_search", json!({ "due": "overdue" }));
    let cut = served.call("workspace_search", json!({ "due": "overdue", "limit": 1 }));

    assert_eq!(titles(&found).len(), 2, "{found}");
    assert_eq!(shown(&cut)["counts"]["overdue"], 2, "{cut}");
}

#[test]
fn a_deadline_today_reads_due_today_and_is_counted_apart_from_due_soon() {
    let served = Served::new();
    dated(&served, "File the return", None, Some(today()));

    let on_the_day = served.call("workspace_search", json!({ "due": "today" }));
    let soon = served.call("workspace_search", json!({ "due": "soon" }));
    dated(&served, "Renew the pass", None, Some(today()));
    let cut = served.call("workspace_search", json!({ "due": "today", "limit": 1 }));

    assert_eq!(titles(&on_the_day), ["File the return"]);
    assert_eq!(titles(&soon), ["File the return"]);
    assert!(said(&on_the_day).contains("due today"), "{on_the_day}");
    assert_eq!(shown(&cut)["counts"]["due_today"], 2, "{cut}");
    assert_eq!(shown(&cut)["counts"]["due_soon"], 0, "{cut}");
    assert!(said(&cut).contains("2 due today"), "{cut}");
    assert_eq!(
        shown(&on_the_day)["matches"][0]["standing"],
        "due_soon",
        "{on_the_day}"
    );
}

#[test]
fn an_overdue_search_that_finds_nothing_says_a_day_past_counts_only_with_no_deadline() {
    let served = Served::new();
    dated(
        &served,
        "Start the report",
        Some(in_days(-3)),
        Some(in_days(10)),
    );

    let found = served.call("workspace_search", json!({ "due": "overdue" }));

    assert!(titles(&found).is_empty(), "{found}");
    let hint =
        "`overdue` is a deadline already past, or a day already past on a task with no deadline";
    assert!(said(&found).contains(hint), "{found}");
    assert!(
        shown(&found)["window"]
            .as_str()
            .is_some_and(|one| one.starts_with(hint)),
        "{found}"
    );
}

#[test]
fn a_due_soon_search_that_finds_nothing_says_how_narrow_soon_is_and_how_to_widen_it() {
    let served = Served::new();
    dated(&served, "Book the flight", None, Some(in_days(6)));

    let soon = served.call("workspace_search", json!({ "due": "soon" }));

    assert!(titles(&soon).is_empty(), "{soon}");
    assert!(
        said(&soon).contains(
            "`soon` is a deadline within 3 days; for a wider window send `date_from` and `date_to`."
        ),
        "{soon}"
    );
    assert!(
        shown(&soon)["window"]
            .as_str()
            .is_some_and(|one| one.starts_with("`soon` is a deadline within 3 days")),
        "{soon}"
    );
}

#[test]
fn a_search_by_owner_keeps_what_an_agent_left_for_the_person_apart_from_its_own() {
    let served = Served::new();
    served.call(
        "task_create",
        json!({ "for": "person", "title": "Sign the release" }),
    );
    filed(&served, "Run the checks");

    let theirs = served.call("workspace_search", json!({ "for": "person" }));
    let ours = served.call("workspace_search", json!({ "for": "agent" }));

    assert_eq!(titles(&theirs), ["Sign the release"]);
    assert!(titles(&ours).contains(&"Run the checks".to_string()));
    assert!(!titles(&ours).contains(&"Sign the release".to_string()));
    assert!(refused(
        &served.call("workspace_search", json!({ "for": "robot" }))
    ));
}

#[test]
fn a_rewrite_that_drops_over_half_a_document_is_refused_and_goes_through_even_if_shorter() {
    let served = Served::new();
    let doc = served.person().writes_doc(&long_body(2200));
    let before = body_of(&served, &doc);
    let print = print_of(&served, &doc);
    let short = "# Informe largo\n\nResumen de unas pocas palabras.\n";

    let refusal = served.call(
        "doc_edit",
        json!({ "doc": doc, "mode": "rewrite", "print": print, "content": short }),
    );
    assert!(refused(&refusal), "{refusal}");
    assert!(said(&refusal).contains("even_if_shorter"), "{refusal}");
    assert_eq!(body_of(&served, &doc), before);

    let done = served.call(
        "doc_edit",
        json!({ "doc": doc, "mode": "rewrite", "print": print, "content": short,
            "even_if_shorter": true }),
    );
    assert!(!refused(&done), "{done}");
    assert_eq!(body_of(&served, &doc).trim_end(), short.trim_end());
}

const SHOPPING: &str =
    "# Compras\n\n| Producto | Precio |\n| --- | --- |\n| Arroz | 1290 |\n| Aceite | 4590 |\n";

#[test]
fn a_table_edit_with_a_print_somebody_wrote_over_is_refused_and_passes_with_the_current_one() {
    let served = Served::new();
    let doc = served.person().writes_doc(SHOPPING);
    let old = print_of(&served, &doc);
    served
        .person()
        .rewrites_doc(&doc, &SHOPPING.replace("Aceite | 4590", "Aceite | 4990"));
    let set = |print: &str| {
        served.call(
            "doc_edit_table",
            json!({ "doc": doc, "action": "set", "row": "Arroz", "column": "Precio",
                "value": "1500", "print": print }),
        )
    };

    let stale = set(&old);
    assert!(refused(&stale), "{stale}");
    assert!(
        said(&stale).contains("was written since you read it"),
        "{stale}"
    );
    assert!(!body_of(&served, &doc).contains("1500"));

    let fresh = set(&print_of(&served, &doc));
    assert!(!refused(&fresh), "{fresh}");
    let body = body_of(&served, &doc);
    assert!(body.contains("1500") && body.contains("4990"), "{body}");
}

#[test]
fn a_rewrite_without_a_print_takes_the_one_of_the_whole_read_the_session_holds() {
    let served = Served::new();
    let doc = served.person().writes_doc("# Plan\n\nOne.\n\nTwo.\n");
    let mut talk = served.connect();
    talk.call("workspace_read", json!({ "doc": doc }));

    let done = talk.call(
        "doc_edit",
        json!({ "doc": doc, "mode": "rewrite", "content": "# Plan\n\nOne.\n\nTwo!\n" }),
    );

    assert!(!refused(&done), "{done}");
    assert!(said(&done).starts_with("Read as:"), "{done}");
    assert!(shown(&done)["read_as"].is_array(), "{done}");
    assert!(body_of(&served, &doc).contains("Two!"));

    let again = talk.call(
        "doc_edit",
        json!({ "doc": doc, "mode": "rewrite", "content": "# Plan\n\nOne.\n\nTwo?\n" }),
    );
    assert!(!refused(&again), "{again}");
    assert!(body_of(&served, &doc).contains("Two?"));
}

#[test]
fn a_rewrite_without_a_print_is_refused_when_somebody_wrote_since_the_read() {
    let served = Served::new();
    let doc = served.person().writes_doc("# Plan\n\nOne.\n\nTwo.\n");
    let mut talk = served.connect();
    talk.call("workspace_read", json!({ "doc": doc }));
    served
        .person()
        .rewrites_doc(&doc, "# Plan\n\nOne.\n\nTwo, as the person left it.\n");

    let refusal = talk.call(
        "doc_edit",
        json!({ "doc": doc, "mode": "rewrite", "content": "# Plan\n\nOne.\n\nTwo!\n" }),
    );

    assert!(refused(&refusal), "{refusal}");
    assert!(said(&refusal).contains("print"), "{refusal}");
    assert!(body_of(&served, &doc).contains("as the person left it"));
}

#[test]
fn a_rewrite_without_a_print_is_refused_when_the_session_read_nothing() {
    let served = Served::new();
    let doc = served.person().writes_doc("# Plan\n\nOne.\n\nTwo.\n");

    let refusal = served.call(
        "doc_edit",
        json!({ "doc": doc, "mode": "rewrite", "content": "# Plan\n\nOne.\n\nTwo!\n" }),
    );

    assert!(refused(&refusal), "{refusal}");
    assert!(said(&refusal).contains("print"), "{refusal}");
}

#[test]
fn an_outcome_said_as_completed_or_cancelled_is_read_as_done_or_not_doing() {
    let served = Served::new();
    let done = filed(&served, "Run the audit");
    let dropped = filed(&served, "Move the server");

    let finished = served.call(
        "task_resolve",
        json!({ "task": done, "outcome": "completed", "body": "All green." }),
    );
    let cancelled = served.call(
        "task_resolve",
        json!({ "task": dropped, "outcome": "wont_do", "body": "Not needed any more." }),
    );

    for (answer, way) in [(&finished, "done"), (&cancelled, "not_doing")] {
        assert!(!refused(answer), "{answer}");
        assert!(said(answer).starts_with("Read as:"), "{answer}");
        assert!(
            shown(answer)["read_as"][0].as_str().unwrap().contains(way),
            "{answer}"
        );
    }
    let state = served.person().state();
    let word = |id: &str| state.tasks[&person::task(id)].resolved.clone().unwrap();
    assert!(!word(&done).drop);
    assert!(word(&dropped).drop);
}

#[test]
fn set_cell_is_read_as_set() {
    let served = Served::new();
    let doc = served.person().writes_doc(SHOPPING);

    let answer = served.call(
        "doc_edit_table",
        json!({ "doc": doc, "action": "set_cell", "row": "Arroz", "column": "Precio",
            "value": "1500" }),
    );

    assert!(!refused(&answer), "{answer}");
    assert!(said(&answer).starts_with("Read as:"), "{answer}");
    assert!(body_of(&served, &doc).contains("1500"));
}

#[test]
fn a_record_that_names_itself_in_body_gets_that_as_its_title_and_opens_without_a_stage() {
    let served = Served::new();
    let id = filed(&served, "Plan the week");

    let answer = served.call(
        "task_note",
        json!({ "action": "add", "task": id, "body": "Waiting on Ana for the key",
            "record": { "kind": "pending", "body": "Ask Ana for the key" } }),
    );

    assert!(!refused(&answer), "{answer}");
    assert!(said(&answer).starts_with("Read as:"), "{answer}");
    let task = task_of(&served, &id);
    assert_eq!(task.records.len(), 1);
    assert_eq!(task.records[0].title, "Ask Ana for the key");
    assert!(task.records[0].stage.open());
}

#[test]
fn a_task_called_by_its_title_works_when_one_open_task_has_it_and_is_refused_when_two_do() {
    let served = Served::new();
    let id = filed(&served, "Water the plants");

    let noted = served.call(
        "task_note",
        json!({ "action": "add", "task": "Water the plants", "body": "Done the ferns." }),
    );
    assert!(!refused(&noted), "{noted}");
    assert!(said(&noted).starts_with("Read as:"), "{noted}");
    assert!(
        task_of(&served, &id)
            .log
            .iter()
            .any(|one| one.body.contains("Done the ferns."))
    );

    let twin = filed(&served, "Water the plants");
    let ops = served.person().ops().len();
    let twice = served.call(
        "task_note",
        json!({ "action": "add", "task": "Water the plants", "body": "Which one?" }),
    );
    assert!(refused(&twice), "{twice}");
    assert_eq!(served.person().ops().len(), ops);
    assert!(
        task_of(&served, &twin)
            .log
            .iter()
            .all(|one| !one.body.contains("Which one?"))
    );
}

#[test]
fn a_search_in_project_mode_reads_the_query_as_the_parent_task() {
    let served = Served::new();
    let made_one = served.call(
        "task_create",
        json!({ "for": "agent", "title": "Ship the brain",
            "parts": [{ "title": "Rank" }, { "title": "Gates" }] }),
    );
    assert!(!refused(&made_one), "{made_one}");

    let answer = served.call(
        "workspace_search",
        json!({ "mode": "project", "query": "Ship the brain" }),
    );

    assert!(!refused(&answer), "{answer}");
    assert!(said(&answer).starts_with("Read as:"), "{answer}");
    assert_eq!(shown(&answer)["project"]["title"], "Ship the brain");
    let mut found: Vec<&str> = shown(&answer)["parts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one["title"].as_str().unwrap())
        .collect();
    found.sort();
    assert_eq!(found, ["Gates", "Rank"]);
}

#[test]
fn a_reminder_is_read_whatever_way_its_moment_is_spelled() {
    let served = Served::new();
    let day = in_days(30);
    let zulu = format!("{day}T10:30:00Z")
        .parse::<jiff::Timestamp>()
        .unwrap()
        .in_tz("America/Santiago")
        .unwrap()
        .datetime();

    for (said_as, rung) in [
        (format!("{day} 10:30"), format!("{day}T10:30:00")),
        (format!("{day}T10:30:00Z"), zulu.to_string()),
        (day.to_string(), format!("{day}T09:00:00")),
    ] {
        let id = filed(&served, &format!("Ring at {said_as}"));
        let answer = served.call(
            "task_update",
            json!({ "task": id, "add_reminders": [said_as] }),
        );
        assert!(!refused(&answer), "{said_as}: {answer}");
        assert_eq!(rings(&task_of(&served, &id)), [rung], "{said_as}");
        let noted = said(&answer).starts_with("Read as:");
        assert_eq!(
            noted,
            said_as != format!("{day} 10:30"),
            "{said_as}: {answer}"
        );
    }
}

#[test]
fn a_moment_that_has_gone_is_still_refused_in_every_spelling() {
    let served = Served::new();
    let id = filed(&served, "Too late");
    let ops = served.person().ops().len();

    for said_as in ["2020-01-05 10:30", "2020-01-05T10:30:00Z", "2020-01-05"] {
        let answer = served.call(
            "task_update",
            json!({ "task": id, "add_reminders": [said_as] }),
        );
        assert!(refused(&answer), "{said_as}: {answer}");
    }
    assert_eq!(served.person().ops().len(), ops);
}

#[test]
fn a_new_field_used_wrong_is_refused_whole_and_writes_nothing() {
    let served = Served::new();
    let id = filed(&served, "Plan the week");
    served.call(
        "task_edit_steps",
        json!({ "action": "add", "task": id, "steps": ["one", "two"] }),
    );
    let ops = served.person().ops().len();
    let state_before = served.person().state();

    let cases: Vec<(&str, Value)> = vec![
        (
            "task_update",
            json!({ "task": id, "for": "person", "title": "Changed" }),
        ),
        (
            "task_edit_steps",
            json!({ "task": id, "action": "move", "step": "two" }),
        ),
        (
            "task_edit_steps",
            json!({ "task": id, "action": "tick", "step": "one", "before": "two" }),
        ),
        (
            "task_create",
            json!({ "for": "agent", "title": "Weekly", "repeat": "every other tuesday" }),
        ),
        (
            "task_create",
            json!({ "for": "agent", "title": "Weekly", "until": "2027-12-01" }),
        ),
        (
            "task_create",
            json!({ "tasks": [{ "for": "agent", "title": "Weekly", "repeat": "fortnightly" }] }),
        ),
        (
            "task_create",
            json!({ "for": "agent", "title": "Whole",
                "parts": [{ "title": "Part", "until": "2027-12-01" }] }),
        ),
    ];
    for (tool, args) in cases {
        let answer = served.call(tool, args.clone());
        let turned_away = answer["structuredContent"]["written"] == json!(0);
        assert!(refused(&answer) || turned_away, "{tool} {args}: {answer}");
    }

    let why = served.call(
        "task_update",
        json!({ "task": id, "why": "Because", "title": "Changed" }),
    );
    assert!(refused(&why), "{why}");

    assert_eq!(served.person().ops().len(), ops);
    let state = served.person().state();
    assert_eq!(state.tasks.len(), state_before.tasks.len());
    assert_eq!(task_of(&served, &id).title, "Plan the week");
}

#[test]
fn the_instructions_open_with_today_and_the_weekday_that_goes_with_it() {
    let served = Served::new();

    let said_to = served.talk(&[json!({
        "jsonrpc": "2.0", "id": 1, "method": "initialize",
        "params": {
            "protocolVersion": "2025-06-18",
            "capabilities": {},
            "clientInfo": { "name": "test", "version": "1" }
        }
    })]);
    let taught = said_to[0]["result"]["instructions"].as_str().unwrap();

    let head = taught.lines().next().unwrap();
    let (weekday, date) = head
        .strip_prefix("Today is ")
        .and_then(|rest| rest.strip_suffix('.'))
        .and_then(|rest| rest.split_once(", "))
        .unwrap_or_else(|| panic!("the instructions open with {head:?}"));
    let day: jiff::civil::Date = date.parse().unwrap();
    let name = match day.weekday() {
        jiff::civil::Weekday::Monday => "Monday",
        jiff::civil::Weekday::Tuesday => "Tuesday",
        jiff::civil::Weekday::Wednesday => "Wednesday",
        jiff::civil::Weekday::Thursday => "Thursday",
        jiff::civil::Weekday::Friday => "Friday",
        jiff::civil::Weekday::Saturday => "Saturday",
        jiff::civil::Weekday::Sunday => "Sunday",
    };
    assert_eq!(weekday, name, "{head}");
}

fn lists_called(served: &Served, name: &str) -> usize {
    served
        .person()
        .state()
        .lists
        .values()
        .filter(|one| one.name == name)
        .count()
}

#[test]
fn a_new_list_is_refused_only_when_it_reads_as_a_slip_of_an_existing_one() {
    let served = Served::new();
    served.person().adds_list("Casa");

    let longer = served.call(
        "task_create",
        json!({ "for": "agent", "title": "Pack", "list": "Casa de playa", "new_list": true }),
    );
    assert!(!refused(&longer), "{longer}");
    assert_eq!(lists_called(&served, "Casa de playa"), 1);

    let slip = served.call(
        "task_create",
        json!({ "for": "agent", "title": "Mop", "list": "Casas", "new_list": true }),
    );
    assert!(refused(&slip), "{slip}");
    assert_eq!(lists_called(&served, "Casas"), 0);
    assert_eq!(lists_called(&served, "Casa"), 1);
}

#[test]
fn a_part_into_the_list_its_task_makes_shares_it_and_makes_it_once() {
    let served = Served::new();

    for part in [
        json!({ "title": "Boxes", "list": "Mudanza" }),
        json!({ "title": "Tape", "list": "Mudanza", "new_list": true }),
    ] {
        let title = part["title"].as_str().unwrap().to_string();
        let whole = format!("Move for {title}");
        let said_to = served.call(
            "task_create",
            json!({ "for": "agent", "title": whole, "list": "Mudanza",
                "new_list": true, "parts": [part] }),
        );
        assert!(!refused(&said_to), "{said_to}");
        assert_eq!(lists_called(&served, "Mudanza"), 1);
        let state = served.person().state();
        let list = state
            .lists
            .values()
            .find(|one| one.name == "Mudanza")
            .unwrap()
            .id;
        let sitting: Vec<_> = state
            .tasks
            .values()
            .filter(|one| one.title == title || one.title == whole)
            .collect();
        assert_eq!(sitting.len(), 2);
        for task in sitting {
            assert_eq!(task.list, Some(list), "{}", task.title);
        }
    }
}

#[test]
fn a_part_asking_for_a_new_list_other_than_its_tasks_is_refused_and_nothing_is_written() {
    let served = Served::new();
    let ops = served.person().ops().len();

    let said_to = served.call(
        "task_create",
        json!({ "for": "agent", "title": "Move", "list": "Mudanza", "new_list": true,
            "parts": [{ "title": "Garden", "list": "Jardin", "new_list": true }] }),
    );

    assert!(refused(&said_to), "{said_to}");
    assert_eq!(served.person().ops().len(), ops);
    assert_eq!(lists_called(&served, "Mudanza"), 0);
    assert_eq!(lists_called(&served, "Jardin"), 0);
}

#[test]
fn a_record_sent_again_by_its_url_without_a_stage_is_not_reopened_but_a_new_one_opens() {
    let served = Served::new();
    let id = filed(&served, "Plan the week");
    let url = "https://github.com/Owner/Repo/pull/12";
    let note = |record: Value| {
        served.call(
            "task_note",
            json!({ "action": "add", "task": id, "body": "A word.", "record": record }),
        )
    };
    let filing = note(json!({ "kind": "pr", "stage": "open", "url": url, "title": "Export" }));
    assert!(!refused(&filing), "{filing}");
    let merged = note(json!({ "kind": "pr", "stage": "merged", "url": url }));
    assert!(!refused(&merged), "{merged}");
    assert!(!task_of(&served, &id).records[0].stage.open());

    let again = note(json!({ "kind": "pr", "url": url }));

    assert!(refused(&again), "{again}");
    assert!(said(&again).contains("needs `stage`"), "{again}");
    let task = task_of(&served, &id);
    assert_eq!(task.records.len(), 1);
    assert!(!task.records[0].stage.open());

    let fresh = note(json!({ "kind": "pending", "title": "Ask Ana for the key" }));
    assert!(!refused(&fresh), "{fresh}");
    assert!(said(&fresh).contains("\"open\""), "{fresh}");
    let task = task_of(&served, &id);
    assert_eq!(task.records.len(), 2);
    assert!(task.records[1].stage.open());
}

fn ringing_task(served: &Served, title: &str, times: &[&str]) -> (String, jiff::civil::Date) {
    let id = served.person().captures(title).to_string();
    let day = in_days(20);
    patched(
        served,
        &id,
        TaskPatch {
            reminders: Some(times.iter().map(|time| bell(day, time)).collect()),
            ..TaskPatch::default()
        },
    );
    (id, day)
}

#[test]
fn a_priority_change_says_what_it_replaced() {
    let served = Served::new();
    let id = filed(&served, "Run the audit");

    let first = served.call("task_update", json!({ "task": id, "priority": "do" }));
    assert!(
        said(&first).contains("its priority none \u{2192} do"),
        "{first}"
    );
    assert_eq!(shown(&first)["was"], json!({ "priority": "none" }));

    let second = served.call("task_update", json!({ "task": id, "priority": "decide" }));
    assert!(
        said(&second).contains("its priority do \u{2192} decide"),
        "{second}"
    );
    assert_eq!(shown(&second)["was"], json!({ "priority": "do" }));

    let cleared = served.call("task_update", json!({ "task": id, "priority": null }));
    assert!(
        said(&cleared).contains("its priority decide \u{2192} none"),
        "{cleared}"
    );
    assert_eq!(shown(&cleared)["was"], json!({ "priority": "decide" }));
}

#[test]
fn tag_changes_say_the_tags_they_replaced() {
    let served = Served::new();
    let id = served.person().captures("Sort the shelves").to_string();

    let first = served.call("task_update", json!({ "task": id, "add_tags": ["ab"] }));
    assert!(
        said(&first).contains("its tags none \u{2192} ab"),
        "{first}"
    );
    assert_eq!(shown(&first)["was"], json!({ "tags": [] }));

    let second = served.call("task_update", json!({ "task": id, "add_tags": ["cd"] }));
    assert!(
        said(&second).contains("its tags ab \u{2192} ab, cd"),
        "{second}"
    );
    assert_eq!(shown(&second)["was"], json!({ "tags": ["ab"] }));

    let taken = served.call("task_update", json!({ "task": id, "remove_tags": ["ab"] }));
    assert!(
        said(&taken).contains("its tags ab, cd \u{2192} cd"),
        "{taken}"
    );
    assert_eq!(shown(&taken)["was"], json!({ "tags": ["ab", "cd"] }));
}

#[test]
fn taking_off_reminders_says_the_ring_times_it_replaced() {
    let served = Served::new();
    let (id, day) = ringing_task(&served, "Call the bank", &["09:00:00"]);

    let said_to = served.call(
        "task_update",
        json!({ "task": id, "remove_reminders": [format!("{day}T09:00")] }),
    );

    assert!(!refused(&said_to), "{said_to}");
    assert!(
        said(&said_to).contains(&format!("its reminders {day}T09:00:00 \u{2192} none")),
        "{said_to}"
    );
    assert_eq!(
        shown(&said_to)["was"],
        json!({ "reminders": [format!("{day}T09:00:00")] })
    );
}

#[test]
fn a_date_and_a_priority_together_join_their_was() {
    let served = Served::new();
    let id = filed(&served, "Run the audit");
    let day = in_days(30).to_string();

    let said_to = served.call(
        "task_update",
        json!({ "task": id, "date": day, "priority": "do" }),
    );

    assert!(!refused(&said_to), "{said_to}");
    let was = &shown(&said_to)["was"];
    assert_eq!(was["priority"], json!("none"), "{said_to}");
    assert!(was.get("date").is_some(), "{said_to}");
    assert!(was.get("deadline").is_some(), "{said_to}");
}

#[test]
fn adding_reminders_alone_says_the_ring_times_before() {
    let served = Served::new();
    let (id, day) = ringing_task(&served, "Call the bank", &["10:00:00"]);

    let said_to = served.call(
        "task_update",
        json!({ "task": id, "add_reminders": [format!("{day}T16:00")] }),
    );

    assert!(!refused(&said_to), "{said_to}");
    assert!(
        said(&said_to).contains(&format!(
            "Its reminders {day}T10:00:00 \u{2192} {day}T10:00:00, {day}T16:00:00."
        )),
        "{said_to}"
    );
    assert_eq!(
        shown(&said_to)["was"],
        json!({ "reminders": [format!("{day}T10:00:00")] })
    );
}

#[test]
fn adding_and_taking_off_reminders_says_the_list_before_the_call() {
    let served = Served::new();
    let (id, day) = ringing_task(&served, "Call the bank", &["10:00:00"]);

    let said_to = served.call(
        "task_update",
        json!({
            "task": id,
            "add_reminders": [format!("{day}T16:00")],
            "remove_reminders": [format!("{day}T10:00")],
        }),
    );

    assert!(!refused(&said_to), "{said_to}");
    assert_eq!(
        shown(&said_to)["was"],
        json!({ "reminders": [format!("{day}T10:00:00")] })
    );
    assert_eq!(rings(&task_of(&served, &id)), [format!("{day}T16:00:00")]);
}

#[test]
fn a_lead_change_alone_has_no_was() {
    let served = Served::new();
    let id = filed(&served, "Run the audit");

    let said_to = served.call("task_update", json!({ "task": id, "lead": true }));

    assert!(!refused(&said_to), "{said_to}");
    assert!(shown(&said_to).get("was").is_none(), "{said_to}");
}

fn without_notes(answer: &Value) -> Value {
    let mut kept = shown(answer).clone();
    let map = kept.as_object_mut().unwrap();
    map.remove("read_as");
    // A task's print carries the time it was read.
    map.remove("print");
    kept
}

fn read_as_lists(answer: &Value, note: &str) {
    assert!(!refused(answer), "{answer}");
    assert!(said(answer).starts_with("Read as:"), "{answer}");
    let notes = shown(answer)["read_as"].as_array().unwrap();
    assert!(
        notes.iter().any(|one| one.as_str() == Some(note)),
        "{note} not in {answer}"
    );
}

#[test]
fn a_search_scope_of_all_is_read_as_either() {
    let served = Served::new();
    filed(&served, "Run the audit");
    served
        .person()
        .writes_doc("# Audit notes\n\nThe audit plan.\n");

    let right = served.call(
        "workspace_search",
        json!({ "query": "audit", "scope": "either" }),
    );
    let loose = served.call(
        "workspace_search",
        json!({ "query": "audit", "scope": "all" }),
    );

    assert!(!refused(&right), "{right}");
    read_as_lists(&loose, "`scope: \"all\"` as \"either\"");
    assert_eq!(without_notes(&loose), without_notes(&right));
}

#[test]
fn a_search_offset_is_read_as_after_and_is_refused_beside_one() {
    let served = Served::new();
    for title in ["Audit one", "Audit two", "Audit three"] {
        filed(&served, title);
    }

    let right = served.call(
        "workspace_search",
        json!({ "query": "audit", "limit": 1, "after": 1 }),
    );
    let loose = served.call(
        "workspace_search",
        json!({ "query": "audit", "limit": 1, "offset": 1 }),
    );
    let first = served.call("workspace_search", json!({ "query": "audit", "limit": 1 }));

    assert!(!refused(&right), "{right}");
    read_as_lists(&loose, "`offset` as `after`");
    assert_eq!(without_notes(&loose), without_notes(&right));
    assert_ne!(without_notes(&loose), without_notes(&first));

    let both = served.call(
        "workspace_search",
        json!({ "query": "audit", "limit": 1, "after": 1, "offset": 1 }),
    );
    assert!(refused(&both), "{both}");
    assert!(said(&both).contains("`offset` is not something"), "{both}");
}

#[test]
fn a_documents_outline_view_is_read_as_its_card() {
    let served = Served::new();
    let doc = served.person().writes_doc(SHOPPING);

    let right = served.call("workspace_read", json!({ "doc": doc, "view": "card" }));
    let loose = served.call("workspace_read", json!({ "doc": doc, "view": "outline" }));

    assert!(!refused(&right), "{right}");
    read_as_lists(&loose, "`view: \"outline\"` as \"card\"");
    assert_eq!(without_notes(&loose), without_notes(&right));
}

#[test]
fn only_without_a_view_on_a_task_reads_its_trail() {
    let served = Served::new();
    let id = filed(&served, "Run the audit");
    served.call(
        "task_note",
        json!({ "action": "add", "task": id, "body": "Started the audit." }),
    );

    let right = served.call(
        "workspace_read",
        json!({ "task": id, "view": "trail", "only": "corrections" }),
    );
    let loose = served.call(
        "workspace_read",
        json!({ "task": id, "only": "corrections" }),
    );

    assert!(!refused(&right), "{right}");
    read_as_lists(&loose, "`only` with `view: \"trail\"`");
    assert_eq!(without_notes(&loose), without_notes(&right));
}

#[test]
fn an_id_is_read_as_the_task_or_the_doc_it_is_shaped_like() {
    let served = Served::new();
    let task = filed(&served, "Run the audit");
    let doc = served.person().writes_doc(SHOPPING);

    let by_task = served.call("workspace_read", json!({ "task": task }));
    let by_id = served.call("workspace_read", json!({ "id": task }));
    read_as_lists(&by_id, "`id` as `task`");
    assert_eq!(without_notes(&by_id), without_notes(&by_task));

    let by_doc = served.call("workspace_read", json!({ "doc": doc }));
    let by_id = served.call("workspace_read", json!({ "id": doc }));
    read_as_lists(&by_id, "`id` as `doc`");
    assert_eq!(without_notes(&by_id), without_notes(&by_doc));

    let title = served.call("workspace_read", json!({ "id": "Run the audit" }));
    assert!(refused(&title), "{title}");
    assert!(
        said(&title).contains("Send the id as `task` or as `doc`."),
        "{title}"
    );

    let both = served.call("workspace_read", json!({ "id": task, "task": task }));
    assert!(refused(&both), "{both}");
    assert!(
        said(&both).contains("Send the id as `task` or as `doc`."),
        "{both}"
    );
}

#[test]
fn a_trail_asked_of_a_doc_and_a_schema_view_say_where_the_answer_lives() {
    let served = Served::new();
    let doc = served.person().writes_doc(SHOPPING);

    let trail = served.call("workspace_read", json!({ "doc": doc, "view": "trail" }));
    assert!(refused(&trail), "{trail}");
    assert!(
        said(&trail).contains("A document's history is `view: \"versions\"`"),
        "{trail}"
    );

    let schema = served.call("workspace_read", json!({ "doc": doc, "view": "schema" }));
    assert!(refused(&schema), "{schema}");
    assert!(
        said(&schema).contains("A document's outline is `view: \"card\"`"),
        "{schema}"
    );
}

#[test]
fn resume_with_a_task_points_to_the_one_task_read() {
    let served = Served::new();
    let id = filed(&served, "Run the audit");

    let answer = served.call("workspace_resume", json!({ "task": id }));

    assert!(refused(&answer), "{answer}");
    assert!(
        said(&answer).contains("one task is `workspace_read`"),
        "{answer}"
    );
}
