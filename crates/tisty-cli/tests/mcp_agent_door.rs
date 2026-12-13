use std::io::Write;
use std::process::{Command, Stdio};

use serde_json::{Value, json};
use tempfile::TempDir;
use tisty_core::Op;
use tisty_core::event::Handing;
use tisty_core::model::Status;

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

    fn call(&self, name: &str, args: Value) -> Value {
        self.call_through(None, name, args)
    }

    fn call_as(&self, client: &str, name: &str, args: Value) -> Value {
        self.call_through(Some(client), name, args)
    }

    fn call_through(&self, client: Option<&str>, name: &str, args: Value) -> Value {
        let root = self.home.path();
        let mut asked = String::new();
        if let Some(client) = client {
            asked = json!({
                "jsonrpc": "2.0", "id": 0, "method": "initialize",
                "params": { "protocolVersion": "2025-06-18", "capabilities": {},
                            "clientInfo": { "name": client, "version": "1" } },
            })
            .to_string();
            asked.push('\n');
        }
        asked.push_str(
            &json!({
                "jsonrpc": "2.0", "id": 1, "method": "tools/call",
                "params": { "name": name, "arguments": args },
            })
            .to_string(),
        );
        let mut child = Command::new(env!("CARGO_BIN_EXE_tisty"))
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
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        writeln!(child.stdin.take().unwrap(), "{asked}").unwrap();
        let out = child.wait_with_output().unwrap();
        assert!(
            out.stderr.is_empty(),
            "stderr: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8_lossy(&out.stdout)
            .lines()
            .filter(|line| !line.trim().is_empty())
            .map(|line| serde_json::from_str::<Value>(line).expect(line))
            .find(|said| said["id"] == json!(1))
            .unwrap_or_else(|| panic!("no reply to id 1: {}", String::from_utf8_lossy(&out.stdout)))
    }

    fn files(&self, args: Value) -> String {
        answered(&self.call("task_create", args))["id"]
            .as_str()
            .unwrap()
            .to_string()
    }

    fn mine(&self, title: &str) -> String {
        self.files(json!({ "for": "agent", "title": title }))
    }

    fn task(&self, id: &str) -> tisty_core::model::Task {
        self.person().state().tasks[&person::task(id)].clone()
    }

    fn steps(&self, id: &str) -> Vec<String> {
        let mut steps = self.task(id).steps;
        steps.sort_by(|a, b| a.order.cmp(&b.order));
        steps.into_iter().map(|s| s.text).collect()
    }
}

fn text(said: &Value) -> String {
    said["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default()
        .to_string()
}

fn refused(said: &Value) -> String {
    assert_eq!(said["result"]["isError"], json!(true), "{said}");
    text(said)
}

fn answered(said: &Value) -> Value {
    assert_ne!(said["result"]["isError"], json!(true), "{said}");
    said["result"]["structuredContent"].clone()
}

fn hand(served: &Served, id: &str, body: Option<&str>) -> Value {
    let mut args = json!({ "task": id, "for": "person" });
    if let Some(body) = body {
        args["body"] = json!(body);
    }
    served.call("task_update", args)
}

fn ask(served: &Served, id: &str) -> Value {
    served.call(
        "task_update",
        json!({ "task": id, "for": "agent", "body": "I can do this one" }),
    )
}

fn withdraw(served: &Served, id: &str) -> Value {
    served.call("task_resolve", json!({ "task": id, "outcome": "withdraw" }))
}

#[test]
fn handing_a_task_over_makes_it_the_persons_and_journals_the_reason() {
    let served = Served::new();
    let id = served.mine("sign the lease");

    let said = hand(&served, &id, Some("only you can sign it"));

    assert_eq!(answered(&said)["for"], json!("person"), "{said}");
    let state = served.person().state();
    let task = &state.tasks[&person::task(&id)];
    assert!(!state.agents_own(task));
    let handed = task.handed.as_ref().expect("handed is set");
    let entry = handed.entry.expect("the handing names its entry");
    let logged = task.log.iter().find(|one| one.id == entry).unwrap();
    assert_eq!(logged.body, "only you can sign it");
}

#[test]
fn handing_over_is_refused_without_a_reason() {
    let served = Served::new();
    let id = served.mine("sign the lease");

    let said = hand(&served, &id, None);

    assert!(refused(&said).contains("body"), "{said}");
    let state = served.person().state();
    assert!(state.agents_own(&state.tasks[&person::task(&id)]));
}

#[test]
fn handing_over_a_task_that_is_already_the_persons_is_refused() {
    let served = Served::new();
    served.person().captures("water the plants");
    let id = served.person().id_of("water the plants").to_string();
    let theirs = served.files(json!({ "for": "person", "title": "call the bank" }));

    assert!(refused(&hand(&served, &id, Some("why"))).contains("already the person's"));
    assert!(refused(&hand(&served, &theirs, Some("why"))).contains("already the person's"));
    assert!(served.task(&theirs).handed.is_none());
}

#[test]
fn handing_over_a_task_said_done_is_refused_until_the_word_is_taken_back() {
    let served = Served::new();
    let id = served.mine("sign the lease");
    answered(&served.call(
        "task_resolve",
        json!({ "task": id, "outcome": "done", "body": "did it" }),
    ));

    let said = hand(&served, &id, Some("actually yours"));

    assert!(refused(&said).contains("withdraw"), "{said}");
    let state = served.person().state();
    let task = &state.tasks[&person::task(&id)];
    assert!(task.handed.is_none() && state.agents_own(task));
}

#[test]
fn handing_over_a_closed_task_is_refused() {
    let served = Served::new();
    let id = served.mine("sign the lease");
    served.person().drops(person::task(&id));

    let said = hand(&served, &id, Some("yours"));

    refused(&said);
    assert!(served.task(&id).handed.is_none());
}

#[test]
fn for_in_the_same_call_as_other_fields_is_refused() {
    let served = Served::new();
    let id = served.mine("sign the lease");

    let said = served.call(
        "task_update",
        json!({ "task": id, "for": "person", "body": "because", "title": "sign it now" }),
    );

    refused(&said);
    let state = served.person().state();
    let task = &state.tasks[&person::task(&id)];
    assert!(state.agents_own(task));
    assert_eq!(task.title, "sign the lease");
}

#[test]
fn asking_for_a_task_leaves_it_the_persons_and_marks_the_ask() {
    let served = Served::new();
    served.person().captures("water the plants");
    let id = served.person().id_of("water the plants").to_string();

    let said = ask(&served, &id);

    assert_eq!(answered(&said)["owner_asked"], json!(true), "{said}");
    let state = served.person().state();
    let task = &state.tasks[&person::task(&id)];
    assert!(!state.agents_own(task));
    assert!(task.owner_asked.is_some());
    assert!(task.log.iter().any(|one| one.body == "I can do this one"));
}

#[test]
fn asking_twice_is_refused() {
    let served = Served::new();
    served.person().captures("water the plants");
    let id = served.person().id_of("water the plants").to_string();
    answered(&ask(&served, &id));

    let said = ask(&served, &id);

    assert!(refused(&said).contains("waits for the person"), "{said}");
}

#[test]
fn asking_again_after_the_person_kept_it_is_refused() {
    let served = Served::new();
    served.person().captures("water the plants");
    let id = served.person().id_of("water the plants").to_string();
    answered(&ask(&served, &id));
    served.person().does(Op::TaskOwnerUnask {
        id: person::task(&id),
    });

    let said = ask(&served, &id);

    assert!(refused(&said).contains("kept it"), "{said}");
    let task = served.task(&id);
    assert!(task.kept_mine && task.owner_asked.is_none());
}

#[test]
fn once_the_person_gives_the_task_the_agent_owns_it() {
    let served = Served::new();
    served.person().captures("water the plants");
    let id = served.person().id_of("water the plants").to_string();
    answered(&ask(&served, &id));
    served.person().does(Op::TaskOwner {
        id: person::task(&id),
        d: Handing::to(false),
    });

    let state = served.person().state();
    assert!(state.agents_own(&state.tasks[&person::task(&id)]));
    assert!(refused(&ask(&served, &id)).contains("already yours"));
}

#[test]
fn withdrawing_takes_back_the_agents_own_word_on_an_open_task() {
    let served = Served::new();
    let id = served.mine("sign the lease");
    answered(&served.call(
        "task_resolve",
        json!({ "task": id, "outcome": "done", "body": "did it" }),
    ));
    assert!(served.task(&id).resolved.is_some());

    let said = withdraw(&served, &id);

    assert_eq!(answered(&said)["said_done"], json!(false), "{said}");
    let task = served.task(&id);
    assert!(task.resolved.is_none() && task.is_open());
}

#[test]
fn withdrawing_a_not_doing_word_clears_it_too() {
    let served = Served::new();
    let id = served.mine("sign the lease");
    answered(&served.call(
        "task_resolve",
        json!({ "task": id, "outcome": "not_doing", "body": "not needed" }),
    ));

    answered(&withdraw(&served, &id));

    assert!(served.task(&id).resolved.is_none());
}

#[test]
fn reopen_on_an_open_task_with_the_agents_word_acts_as_a_withdraw() {
    let served = Served::new();
    let id = served.mine("sign the lease");
    answered(&served.call(
        "task_resolve",
        json!({ "task": id, "outcome": "done", "body": "did it" }),
    ));

    let said = served.call(
        "task_resolve",
        json!({ "task": id, "outcome": "reopen", "body": "not done after all" }),
    );

    answered(&said);
    let task = served.task(&id);
    assert!(task.resolved.is_none() && task.is_open());
    assert!(task.reopen_asked.is_none());
    assert!(task.log.iter().any(|one| one.body == "not done after all"));
}

#[test]
fn withdrawing_with_no_word_is_refused_and_drops_nothing() {
    let served = Served::new();
    let fresh = served.mine("filed by mistake");
    let stepped = served.files(json!({
        "for": "agent", "title": "with a step", "steps": ["one", "two"]
    }));
    answered(&served.call(
        "task_edit_steps",
        json!({ "action": "tick", "task": stepped, "step": "one" }),
    ));
    let noted = served.mine("with a note");
    answered(&served.call(
        "task_note",
        json!({ "action": "add", "task": noted, "body": "a first thought" }),
    ));
    let routine = served.files(json!({
        "for": "agent", "title": "water the plants", "repeat": "day"
    }));
    let whole = served.mine("the whole");
    let part = served.files(json!({
        "for": "agent", "title": "a part", "part_of": whole
    }));

    for id in [&fresh, &stepped, &noted, &routine, &part] {
        let before = served.person().ops().len();

        let said = withdraw(&served, id);

        let why = refused(&said);
        assert!(why.contains("not_doing"), "{why}");
        assert!(why.contains("nothing changed"), "{why}");
        assert_eq!(served.task(id).status, Status::Open, "{why}");
        assert_eq!(served.person().ops().len(), before, "wrote on {id}");
    }
}

#[test]
fn withdrawing_is_refused_once_the_person_wrote_on_the_task() {
    let served = Served::new();
    let noted = served.mine("filed by mistake");
    served.person().notes(person::task(&noted), "I added this");
    let retitled = served.mine("filed twice");
    served.person().does(Op::TaskUpdate {
        id: person::task(&retitled),
        d: tisty_core::event::TaskPatch {
            title: Some("kept".into()),
            ..Default::default()
        },
    });

    for id in [&noted, &retitled] {
        let before = served.person().ops().len();
        let said = withdraw(&served, id);
        assert!(refused(&said).contains("not_doing"), "{said}");
        assert_eq!(served.task(id).status, Status::Open);
        assert_eq!(served.person().ops().len(), before);
    }
}

#[test]
fn withdrawing_a_word_with_a_body_keeps_the_body_as_a_note() {
    let served = Served::new();
    let id = served.mine("sign the lease");
    answered(&served.call(
        "task_resolve",
        json!({ "task": id, "outcome": "done", "body": "did it" }),
    ));

    let said = served.call(
        "task_resolve",
        json!({ "task": id, "outcome": "withdraw", "body": "the lease was a draft" }),
    );

    let told = answered(&said);
    assert_eq!(told["noted"], json!(true), "{said}");
    assert_eq!(told["said_done"], json!(false), "{said}");
    assert!(
        text(&said).contains("Your `body` is kept as a note."),
        "{said}"
    );
    let task = served.task(&id);
    assert!(task.resolved.is_none() && task.is_open());
    assert!(
        task.log
            .iter()
            .any(|one| one.body == "the lease was a draft")
    );
}

#[test]
fn withdrawing_a_word_without_a_body_writes_no_note() {
    let served = Served::new();
    let id = served.mine("sign the lease");
    answered(&served.call(
        "task_resolve",
        json!({ "task": id, "outcome": "done", "body": "did it" }),
    ));
    let logged = served.task(&id).log.len();

    let said = withdraw(&served, &id);

    assert_eq!(answered(&said)["noted"], json!(false), "{said}");
    assert!(!text(&said).contains("kept as a note"), "{said}");
    assert_eq!(served.task(&id).log.len(), logged);
}

#[test]
fn withdrawing_on_a_task_of_the_persons_is_refused() {
    let served = Served::new();
    served.person().captures("water the plants");
    let id = served.person().id_of("water the plants").to_string();

    refused(&withdraw(&served, &id));

    assert_eq!(served.task(&id).status, Status::Open);
}

#[test]
fn adding_steps_before_or_after_a_step_puts_them_there() {
    let served = Served::new();
    let id = served.files(json!({
        "for": "agent", "title": "ship it", "steps": ["one", "two", "three"]
    }));

    answered(&served.call(
        "task_edit_steps",
        json!({ "action": "add", "task": id, "steps": ["before two"], "before": "two" }),
    ));
    answered(&served.call(
        "task_edit_steps",
        json!({ "action": "add", "task": id, "steps": ["after two a", "after two b"], "after": "two" }),
    ));
    answered(&served.call(
        "task_edit_steps",
        json!({ "action": "add", "task": id, "steps": ["first"], "before": "one" }),
    ));
    answered(&served.call(
        "task_edit_steps",
        json!({ "action": "add", "task": id, "steps": ["last"], "after": "three" }),
    ));

    assert_eq!(
        served.steps(&id),
        [
            "first",
            "one",
            "before two",
            "two",
            "after two a",
            "after two b",
            "three",
            "last"
        ]
    );
}

#[test]
fn adding_steps_with_both_before_and_after_is_refused() {
    let served = Served::new();
    let id = served.files(json!({ "for": "agent", "title": "ship it", "steps": ["one", "two"] }));

    let said = served.call(
        "task_edit_steps",
        json!({ "action": "add", "task": id, "steps": ["x"], "before": "one", "after": "two" }),
    );

    refused(&said);
    assert_eq!(served.steps(&id), ["one", "two"]);
}

#[test]
fn moving_a_step_reorders_it_and_survives_replay() {
    let served = Served::new();
    let id = served.files(json!({
        "for": "agent", "title": "ship it", "steps": ["one", "two", "three"]
    }));

    answered(&served.call(
        "task_edit_steps",
        json!({ "action": "move", "task": id, "step": "three", "before": "one" }),
    ));
    assert_eq!(served.steps(&id), ["three", "one", "two"]);

    answered(&served.call(
        "task_edit_steps",
        json!({ "action": "move", "task": id, "step": "three", "after": "two" }),
    ));
    assert_eq!(served.steps(&id), ["one", "two", "three"]);
}

#[test]
fn moving_is_refused_for_a_ticked_step_both_places_and_the_same_step() {
    let served = Served::new();
    let id = served.files(json!({
        "for": "agent", "title": "ship it", "steps": ["one", "two", "three"]
    }));
    answered(&served.call(
        "task_edit_steps",
        json!({ "action": "tick", "task": id, "step": "one" }),
    ));

    let ticked = served.call(
        "task_edit_steps",
        json!({ "action": "move", "task": id, "step": "one", "after": "three" }),
    );
    let both = served.call(
        "task_edit_steps",
        json!({ "action": "move", "task": id, "step": "two", "before": "three", "after": "three" }),
    );
    let itself = served.call(
        "task_edit_steps",
        json!({ "action": "move", "task": id, "step": "two", "before": "two" }),
    );

    refused(&ticked);
    refused(&both);
    assert!(refused(&itself).contains("beside itself"), "{itself}");
    assert_eq!(served.steps(&id), ["one", "two", "three"]);
}

#[test]
fn moving_a_step_works_on_a_task_the_person_wrote() {
    let served = Served::new();
    served.person().captures("pack the car");
    let id = served.person().id_of("pack the car");
    served.person().adds_step(id, "bags");
    served.person().adds_step(id, "water");
    served.person().adds_step(id, "map");

    let said = served.call(
        "task_edit_steps",
        json!({ "action": "move", "task": id.to_string(), "step": "map", "before": "bags" }),
    );

    answered(&said);
    assert_eq!(served.steps(&id.to_string()), ["map", "bags", "water"]);
}

#[test]
fn a_repeat_with_an_end_day_is_carried_after_replay() {
    let served = Served::new();

    let id = served.files(json!({
        "for": "agent", "title": "water the plants",
        "repeat": "2 weeks", "until": "2027-03-01"
    }));

    let repeat = served.task(&id).repeat.expect("the task repeats");
    assert_eq!(repeat.each.every, 2);
    assert_eq!(repeat.each.unit, tisty_core::model::Unit::Week);
    assert_eq!(
        repeat.until.map(|d| d.to_string()),
        Some("2027-03-01".into())
    );
}

#[test]
fn a_bad_repeat_is_refused_and_nothing_is_filed() {
    let served = Served::new();
    let before = served.person().state().tasks.len();

    let unit = served.call(
        "task_create",
        json!({ "for": "agent", "title": "a", "repeat": "fortnight" }),
    );
    let alone = served.call(
        "task_create",
        json!({ "for": "agent", "title": "b", "until": "2027-03-01" }),
    );
    let parts = served.call(
        "task_create",
        json!({
            "for": "agent", "title": "c", "repeat": "day",
            "parts": [{ "title": "p", "for": "agent" }]
        }),
    );
    let whole = served.mine("whole");
    let part = served.call(
        "task_create",
        json!({
            "for": "agent", "title": "d", "repeat": "day", "part_of": whole
        }),
    );

    refused(&unit);
    assert!(refused(&alone).contains("until"));
    refused(&parts);
    refused(&part);
    assert_eq!(served.person().state().tasks.len(), before + 1);
}

#[test]
fn a_date_cleared_with_null_is_cleared_on_a_task_the_person_wrote() {
    let served = Served::new();
    served.person().captures("sign the lease");
    let id = served.person().id_of("sign the lease");
    served.person().dates(id, "2026-12-20");
    assert!(served.task(&id.to_string()).date.is_some());

    let said = served.call(
        "task_update",
        json!({ "task": id.to_string(), "date": null }),
    );

    answered(&said);
    assert!(served.task(&id.to_string()).date.is_none());
}

#[test]
fn a_deadline_moves_and_says_where_it_was() {
    let served = Served::new();
    served.person().captures("sign the lease");
    let id = served.person().id_of("sign the lease").to_string();
    answered(&served.call(
        "task_update",
        json!({ "task": id, "deadline": "2026-12-20" }),
    ));

    let said = served.call(
        "task_update",
        json!({ "task": id, "deadline": "2026-12-28" }),
    );

    let said_text = text(&said);
    assert!(
        said_text.contains("2026-12-20") && said_text.contains("2026-12-28"),
        "{said_text}"
    );
    assert_eq!(
        served.task(&id).deadline.map(|d| d.date().to_string()),
        Some("2026-12-28".into())
    );
}

fn said_done_as(served: &Served, client: &str, id: &str) {
    answered(&served.call_as(
        client,
        "task_resolve",
        json!({ "task": id, "outcome": "done", "body": "did it" }),
    ));
    assert!(served.task(id).resolved.is_some());
}

#[test]
fn a_word_given_through_another_client_is_not_taken_back_by_withdraw() {
    let served = Served::new();
    let id = served.mine("sign the lease");
    said_done_as(&served, "claude-code", &id);

    let said = served.call_as(
        "codex",
        "task_resolve",
        json!({ "task": id, "outcome": "withdraw" }),
    );

    let why = refused(&said);
    assert!(
        why.contains("was given by Claude Code, not through this connection"),
        "{why}"
    );
    assert!(served.task(&id).resolved.is_some(), "{why}");
}

#[test]
fn a_word_given_through_the_same_client_is_taken_back_by_withdraw() {
    let served = Served::new();
    let id = served.mine("sign the lease");
    said_done_as(&served, "claude-code", &id);

    // An alias of the same client counts as one.
    let said = served.call_as(
        "Claude Code",
        "task_resolve",
        json!({ "task": id, "outcome": "withdraw" }),
    );

    answered(&said);
    let task = served.task(&id);
    assert!(task.resolved.is_none() && task.is_open());
}

#[test]
fn reopen_through_another_client_does_not_take_the_word_back() {
    let served = Served::new();
    let id = served.mine("sign the lease");
    said_done_as(&served, "claude-code", &id);

    let said = served.call_as(
        "codex",
        "task_resolve",
        json!({ "task": id, "outcome": "reopen", "body": "not done after all" }),
    );

    let task = served.task(&id);
    assert!(task.resolved.is_some(), "the word stays: {said}");
}

#[test]
fn handing_over_a_word_given_through_another_client_is_refused_without_naming_withdraw() {
    let served = Served::new();
    let id = served.mine("sign the lease");
    said_done_as(&served, "claude-code", &id);

    let said = served.call_as(
        "codex",
        "task_update",
        json!({ "task": id, "for": "person", "body": "actually yours" }),
    );

    let why = refused(&said);
    assert!(
        why.contains("Claude Code, not through this connection"),
        "{why}"
    );
    assert!(
        why.contains("task_note") && !why.contains("withdraw"),
        "{why}"
    );
    let task = served.task(&id);
    assert!(task.handed.is_none() && task.resolved.is_some(), "{why}");
}

#[test]
fn handing_over_a_word_given_through_the_same_client_still_names_withdraw() {
    let served = Served::new();
    let id = served.mine("sign the lease");
    said_done_as(&served, "claude-code", &id);

    let said = served.call_as(
        "Claude Code",
        "task_update",
        json!({ "task": id, "for": "person", "body": "actually yours" }),
    );

    assert!(refused(&said).contains("withdraw"), "{said}");
    assert!(served.task(&id).handed.is_none());
}

fn said_done_on_another_machine(served: &Served, id: &str) {
    let person = served.person();
    let word = tisty_core::event::Resolve::new(ulid::Ulid::generate())
        .said_by(jiff::Timestamp::now(), person.another_computer());
    person.another_machine_does(
        Op::TaskResolve {
            id: person::task(id),
            d: word,
        },
        &served.home.path().join("aside"),
    );
    assert!(served.task(id).resolved.is_some());
}

#[test]
fn handing_over_a_word_from_another_machine_is_refused_naming_another_agent() {
    let served = Served::new();
    let id = served.mine("sign the lease");
    said_done_on_another_machine(&served, &id);

    let said = hand(&served, &id, Some("actually yours"));

    let why = refused(&said);
    assert!(why.contains("another agent"), "{why}");
    assert!(
        why.contains("task_note") && !why.contains("withdraw"),
        "{why}"
    );
    let task = served.task(&id);
    assert!(task.handed.is_none() && task.resolved.is_some(), "{why}");
}

#[test]
fn reopen_on_an_open_task_marked_by_another_client_is_refused_without_naming_withdraw() {
    let served = Served::new();
    let id = served.mine("sign the lease");
    said_done_as(&served, "claude-code", &id);

    let said = served.call_as(
        "codex",
        "task_resolve",
        json!({ "task": id, "outcome": "reopen", "body": "not done after all" }),
    );

    let why = refused(&said);
    assert!(!why.contains("withdraw"), "{why}");
    assert!(served.task(&id).resolved.is_some(), "{why}");
}

fn said_done(served: &Served, id: &str) {
    answered(&served.call(
        "task_resolve",
        json!({ "task": id, "outcome": "done", "body": "did it" }),
    ));
    assert!(served.task(id).resolved.is_some());
}

#[test]
fn a_task_said_done_still_moves_its_deadline_and_priority_and_says_where_they_were() {
    let served = Served::new();
    let id = served.mine("sign the lease");
    answered(&served.call(
        "task_update",
        json!({ "task": id, "deadline": "2026-12-20", "priority": "do" }),
    ));
    said_done(&served, &id);

    let said = served.call(
        "task_update",
        json!({ "task": id, "deadline": "2026-12-28", "priority": "decide" }),
    );

    let kept = answered(&said);
    assert!(kept.get("was").is_some(), "{said}");
    let task = served.task(&id);
    assert_eq!(
        task.deadline.map(|d| d.date().to_string()),
        Some("2026-12-28".into())
    );
    assert_eq!(format!("{:?}", task.priority).to_lowercase(), "decide");
    assert!(task.resolved.is_some());
}

#[test]
fn a_task_said_done_still_takes_a_deadline_with_a_reminder() {
    let served = Served::new();
    let id = served.mine("sign the lease");
    said_done(&served, &id);
    let remind = jiff::ZonedDateTime::now()
        .checked_add(jiff::Span::new().try_days(2).unwrap())
        .unwrap()
        .date();

    let said = served.call(
        "task_update",
        json!({ "task": id, "deadline": "2026-12-30", "add_reminders": [format!("{remind}T09:00")] }),
    );

    answered(&said);
    assert_eq!(
        served.task(&id).deadline.map(|d| d.date().to_string()),
        Some("2026-12-30".into())
    );
}

#[test]
fn a_task_said_done_still_refuses_a_title_a_step_state_and_a_note_reword_naming_withdraw() {
    let served = Served::new();
    let id = served.mine("sign the lease");
    answered(&served.call(
        "task_note",
        json!({ "action": "add", "task": id, "body": "first draft" }),
    ));
    let note = served.task(&id).log[0].id.to_string();
    said_done(&served, &id);

    for (tool, args) in [
        (
            "task_update",
            json!({ "task": id, "title": "sign the new lease" }),
        ),
        (
            "task_edit_steps",
            json!({ "action": "set_state", "task": id, "state": "Half written." }),
        ),
        (
            "task_note",
            json!({ "action": "reword", "task": id, "note": note, "body": "second draft" }),
        ),
    ] {
        let said = served.call(tool, args);
        assert!(refused(&said).contains("withdraw"), "{tool}: {said}");
    }
    assert_eq!(served.task(&id).title, "sign the lease");
}
