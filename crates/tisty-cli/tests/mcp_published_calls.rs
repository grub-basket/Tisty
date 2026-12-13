use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use serde_json::{Value, json};
use tempfile::TempDir;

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

    fn connect(&self) -> Connection {
        let root = self.home.path();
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
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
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

struct Connection {
    child: Child,
    into: Option<ChildStdin>,
    from: BufReader<ChildStdout>,
    next: u64,
}

impl Connection {
    fn answer(&mut self, name: &str, args: Value) -> Value {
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

    fn call(&mut self, name: &str, args: Value) -> Value {
        let said = self.answer(name, args);
        assert_ne!(said["isError"], true, "{name}: {said}");
        said
    }

    fn refused(&mut self, name: &str, args: Value) -> String {
        let said = self.answer(name, args);
        assert_eq!(said["isError"], true, "{name} should be refused: {said}");
        said["content"][0]["text"].as_str().unwrap().to_string()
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

const SHA: &str = "0123456789abcdef0123456789abcdef01234567";
const OTHER: &str = "fedcba9876543210fedcba9876543210fedcba98";
const URL: &str = "https://github.com/owner/repo/pull/7";
const REPO: &str = "github.com/owner/repo";

fn shown(said: &Value) -> &Value {
    &said["structuredContent"]
}

fn proposed(talk: &mut Connection, title: &str) -> String {
    let said = talk.call(
        "task_create",
        json!({ "for": "agent", "title": title, "list": "Personal", "steps": ["one", "two"] }),
    );
    shown(&said)["id"].as_str().unwrap().to_string()
}

fn note(task: &str, body: &str, record: Value) -> Value {
    json!({ "action": "add", "task": task, "body": body, "record": record })
}

fn state(served: &Served) -> tisty_core::State {
    served.person().state()
}

fn records_of(served: &Served, task: &str) -> Vec<tisty_core::model::Record> {
    state(served).tasks[&person::task(task)].records.clone()
}

fn stage_of(served: &Served, task: &str) -> tisty_core::model::RecordStage {
    records_of(served, task)[0].stage
}

use tisty_core::model::RecordStage;

#[test]
fn an_opened_pull_request_is_recorded_as_the_sentence_teaches() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");

    talk.call(
        "task_note",
        json!({
            "action": "add", "task": task, "body": "Export the data", "step": "one",
            "record": { "kind": "pr", "stage": "open", "url": URL, "branch": "feat/x", "commit": SHA },
        }),
    );

    let records = records_of(&served, &task);
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].url.as_deref(), Some(URL));
    assert!(records[0].step.is_some());
}

#[test]
fn filing_a_pull_request_names_how_it_moves_on_and_filing_an_issue_does_not() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");

    let said = |answer: &Value| answer["content"][0]["text"].as_str().unwrap().to_string();
    let pr = said(&talk.call(
        "task_note",
        note(
            &task,
            "Export the data",
            json!({ "kind": "pr", "stage": "open", "url": URL, "title": "Export the data" }),
        ),
    ));
    assert!(pr.contains("Filed the"), "{pr}");
    for stage in ["`failed`", "`fixed`", "`merged`"] {
        assert!(pr.contains(stage), "{stage}: {pr}");
    }

    let issue = said(&talk.call(
        "task_note",
        note(
            &task,
            "Why it fails",
            json!({ "kind": "issue", "stage": "open", "url": "https://github.com/owner/repo/issues/3",
                    "title": "It fails" }),
        ),
    ));
    assert!(issue.contains("Filed the"), "{issue}");
    for stage in ["`failed`", "`fixed`", "`merged`"] {
        assert!(!issue.contains(stage), "{stage}: {issue}");
    }
}

#[test]
fn a_pushed_branch_is_recorded_without_a_url_and_takes_it_when_the_pull_request_opens() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");

    talk.call(
        "task_note",
        note(
            &task,
            "Export the data",
            json!({ "kind": "pr", "stage": "open", "repo": REPO, "branch": "feat/x", "commit": SHA }),
        ),
    );
    let records = records_of(&served, &task);
    assert_eq!(records[0].url, None);
    assert_eq!(records[0].branch.as_deref(), Some("feat/x"));

    talk.call(
        "task_note",
        note(
            &task,
            "Opened",
            json!({ "kind": "pr", "stage": "open", "url": URL, "branch": "feat/x", "commit": SHA }),
        ),
    );
    let records = records_of(&served, &task);
    assert_eq!(records.len(), 1, "{records:?}");
    assert_eq!(records[0].url.as_deref(), Some(URL));
}

#[test]
fn a_new_commit_is_recorded_by_url_and_by_repo_and_branch_and_a_failed_one_as_fixed() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    talk.call(
        "task_note",
        note(
            &task,
            "Export the data",
            json!({ "kind": "pr", "stage": "open", "url": URL, "branch": "feat/x", "commit": SHA }),
        ),
    );

    talk.call(
        "task_note",
        note(
            &task,
            "More",
            json!({ "url": URL, "stage": "open", "commit": OTHER }),
        ),
    );
    assert_eq!(records_of(&served, &task)[0].commit.as_deref(), Some(OTHER));

    talk.call(
        "task_note",
        note(
            &task,
            "CI red\nlint failed",
            json!({ "url": URL, "stage": "failed" }),
        ),
    );
    assert_eq!(stage_of(&served, &task), RecordStage::Failed);
    talk.call(
        "task_note",
        note(
            &task,
            "Fixed lint",
            json!({ "url": URL, "stage": "fixed", "commit": SHA }),
        ),
    );
    assert_eq!(stage_of(&served, &task), RecordStage::Fixed);
    assert_eq!(records_of(&served, &task).len(), 1);

    let by_branch = proposed(&mut talk, "Other week");
    talk.call(
        "task_note",
        note(
            &by_branch,
            "Export the data",
            json!({ "kind": "pr", "stage": "open", "repo": REPO, "branch": "feat/y", "commit": SHA }),
        ),
    );
    talk.call(
        "task_note",
        note(
            &by_branch,
            "More",
            json!({ "repo": REPO, "branch": "feat/y", "stage": "open", "commit": OTHER }),
        ),
    );
    let records = records_of(&served, &by_branch);
    assert_eq!(records.len(), 1, "{records:?}");
    assert_eq!(records[0].commit.as_deref(), Some(OTHER));
}

#[test]
fn a_merge_is_recorded_by_url_by_ref_with_url_and_as_a_new_merged_record() {
    let served = Served::new();
    let mut talk = served.connect();
    let by_url = proposed(&mut talk, "By url");
    talk.call(
        "task_note",
        note(
            &by_url,
            "Export",
            json!({ "kind": "pr", "stage": "open", "url": URL }),
        ),
    );
    talk.call(
        "task_note",
        note(&by_url, "Landed", json!({ "url": URL, "stage": "merged" })),
    );
    assert_eq!(stage_of(&served, &by_url), RecordStage::Merged);

    let by_ref = proposed(&mut talk, "By ref");
    let said = talk.call(
        "task_note",
        note(
            &by_ref,
            "Export",
            json!({ "kind": "pr", "stage": "open", "repo": REPO, "branch": "feat/x", "commit": SHA }),
        ),
    );
    let record = shown(&said)["record"].as_str().unwrap().to_string();
    talk.call(
        "task_note",
        note(
            &by_ref,
            "Landed",
            json!({ "ref": record, "stage": "merged", "url": URL }),
        ),
    );
    assert_eq!(stage_of(&served, &by_ref), RecordStage::Merged);
    assert_eq!(records_of(&served, &by_ref)[0].url.as_deref(), Some(URL));

    let fresh = proposed(&mut talk, "Fresh");
    talk.call(
        "task_note",
        note(
            &fresh,
            "Landed",
            json!({ "kind": "pr", "url": URL, "stage": "merged" }),
        ),
    );
    assert_eq!(stage_of(&served, &fresh), RecordStage::Merged);
}

#[test]
fn arming_a_merge_is_recorded_as_open_by_url() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");

    talk.call(
        "task_note",
        note(
            &task,
            "Export",
            json!({ "kind": "pr", "stage": "open", "url": URL }),
        ),
    );

    assert_eq!(stage_of(&served, &task), RecordStage::Open);
}

#[test]
fn a_task_said_done_still_takes_its_pull_request_merged() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    talk.call(
        "task_note",
        note(
            &task,
            "Export",
            json!({ "kind": "pr", "stage": "open", "url": URL }),
        ),
    );
    talk.call(
        "task_edit_steps",
        json!({ "action": "tick", "task": task, "steps": ["one", "two"] }),
    );
    talk.call(
        "task_resolve",
        json!({ "outcome": "done", "task": task, "body": "built and proven", "branch": "feat/x" }),
    );

    talk.call(
        "task_note",
        note(&task, "Landed", json!({ "url": URL, "stage": "merged" })),
    );

    assert_eq!(stage_of(&served, &task), RecordStage::Merged);
}

fn closed_with(served: &Served, record: Value) -> (String, String) {
    let mut talk = served.connect();
    let id = served.person().id_of("algo mio");
    let task = id.to_string();
    let said = talk.call("task_note", note(&task, "Export", record));
    let record = shown(&said)["record"].as_str().unwrap().to_string();
    served.person().closes(id);
    (task, record)
}

#[test]
fn a_closed_task_takes_its_pull_request_merged_by_url_or_by_ref_and_discarded() {
    for (stage, by_url) in [
        ("merged", true),
        ("merged", false),
        ("discarded", true),
        ("discarded", false),
    ] {
        let served = Served::new();
        let (task, record) = closed_with(
            &served,
            json!({ "kind": "pr", "stage": "open", "url": URL }),
        );
        let mut talk = served.connect();
        let named = match by_url {
            true => json!({ "url": URL, "stage": stage }),
            false => json!({ "ref": record, "stage": stage }),
        };

        talk.call("task_note", note(&task, "Seen", named));

        let want = match stage {
            "merged" => RecordStage::Merged,
            _ => RecordStage::Discarded,
        };
        assert_eq!(stage_of(&served, &task), want, "{stage} {by_url}");
        assert!(!state(&served).tasks[&person::task(&task)].is_open());
    }
}

#[test]
fn a_closed_task_takes_a_pull_request_without_a_url_merged_by_ref() {
    let served = Served::new();
    let (task, record) = closed_with(
        &served,
        json!({ "kind": "pr", "stage": "open", "repo": REPO, "branch": "feat/x", "commit": SHA }),
    );
    let mut talk = served.connect();

    talk.call(
        "task_note",
        note(&task, "Landed", json!({ "ref": record, "stage": "merged" })),
    );

    assert_eq!(stage_of(&served, &task), RecordStage::Merged);
}

#[test]
fn a_closed_task_takes_an_issue_or_a_pending_item_only_to_discarded() {
    for (kind, record) in [
        (
            "issue",
            json!({ "kind": "issue", "stage": "open", "url": "https://github.com/owner/repo/issues/3" }),
        ),
        ("pending", json!({ "kind": "pending", "stage": "open" })),
    ] {
        let served = Served::new();
        let (task, held) = closed_with(&served, record);
        let mut talk = served.connect();

        talk.refused(
            "task_note",
            note(&task, "Landed", json!({ "ref": held, "stage": "merged" })),
        );
        talk.call(
            "task_note",
            note(&task, "Moot", json!({ "ref": held, "stage": "discarded" })),
        );

        assert_eq!(stage_of(&served, &task), RecordStage::Discarded, "{kind}");
    }
}

#[test]
fn the_catch_up_names_a_closed_task_with_an_open_record_and_the_call_it_teaches() {
    let served = Served::new();
    let (task, record) = closed_with(
        &served,
        json!({ "kind": "pr", "stage": "open", "url": URL }),
    );
    let mut talk = served.connect();

    let said = talk.call("workspace_resume", json!({}));

    let text = said["content"][0]["text"].as_str().unwrap();
    assert!(text.contains("Closed with records still open:"), "{text}");
    assert!(text.contains(URL), "{text}");
    assert!(text.contains("«merged» or «discarded»"), "{text}");
    let sheet = &shown(&said)["closed_with_open_records"];
    assert_eq!(sheet[0]["id"], json!(task));
    assert_eq!(sheet[0]["records"][0]["ref"], json!(record));
    assert_eq!(sheet[0]["records"][0]["url"], json!(URL));
    talk.call(
        "task_note",
        note(&task, "Landed", json!({ "ref": record, "stage": "merged" })),
    );
    let after = talk.call("workspace_resume", json!({}));
    assert!(
        shown(&after).get("closed_with_open_records").is_none(),
        "{after}"
    );
}

#[test]
fn the_catch_up_is_silent_about_a_hidden_closed_task_and_about_a_merged_record() {
    let served = Served::new();
    let (task, record) = closed_with(
        &served,
        json!({ "kind": "pr", "stage": "open", "url": URL }),
    );
    let mut talk = served.connect();
    talk.call(
        "task_note",
        note(&task, "Landed", json!({ "ref": record, "stage": "merged" })),
    );

    let said = talk.call("workspace_resume", json!({}));

    assert!(shown(&said).get("closed_with_open_records").is_none());
    assert!(
        !said["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("Closed with records")
    );
}

fn texted(said: &Value) -> &str {
    said["content"][0]["text"].as_str().unwrap()
}

fn tick(talk: &mut Connection, task: &str, step: &str) -> Value {
    talk.call(
        "task_edit_steps",
        json!({ "action": "tick", "task": task, "step": step }),
    )
}

fn discard(talk: &mut Connection, task: &str, step: &str, why: &str) {
    talk.call(
        "task_edit_steps",
        json!({ "action": "discard", "task": task, "step": step, "why": why }),
    );
}

fn said_done(talk: &mut Connection, task: &str) -> Value {
    talk.call(
        "task_resolve",
        json!({ "outcome": "done", "task": task, "body": "Done." }),
    )
}

#[test]
fn a_branch_record_is_named_by_its_branch_in_the_done_answer() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    talk.call(
        "task_note",
        note(
            &task,
            "Pushed",
            json!({ "kind": "pr", "stage": "open", "repo": REPO, "branch": "fix/x", "title": "Fix it" }),
        ),
    );
    tick(&mut talk, &task, "one");
    tick(&mut talk, &task, "two");

    let said = said_done(&mut talk, &task);

    let text = texted(&said);
    assert!(
        text.starts_with("Said done, not published: branch `fix/x`, \"Fix it\" with no PR (pr-"),
        "{text}"
    );
}

#[test]
fn a_pr_record_with_neither_url_nor_branch_is_named_as_such_and_one_with_a_url_stays_a_pr() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    talk.call(
        "task_note",
        note(
            &task,
            "Noted",
            json!({ "kind": "pr", "stage": "open", "title": "Loose one" }),
        ),
    );
    talk.call(
        "task_note",
        note(
            &task,
            "Opened",
            json!({ "kind": "pr", "stage": "open", "url": URL, "title": "Linked one" }),
        ),
    );
    tick(&mut talk, &task, "one");
    tick(&mut talk, &task, "two");

    let said = said_done(&mut talk, &task);

    let text = texted(&said);
    assert!(
        text.contains("PR record \"Loose one\" with no link or branch (pr-"),
        "{text}"
    );
    assert!(text.contains("PR \"Linked one\" (open, pr-"), "{text}");
}

#[test]
fn a_failed_record_is_named_by_its_branch_or_as_a_pr_in_the_refusal() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    talk.call(
        "task_note",
        note(
            &task,
            "Pushed",
            json!({ "kind": "pr", "stage": "failed", "repo": REPO, "branch": "fix/x", "title": "Fix it" }),
        ),
    );
    talk.call(
        "task_note",
        note(
            &task,
            "Opened",
            json!({ "kind": "pr", "stage": "failed", "url": URL, "title": "Linked one" }),
        ),
    );
    tick(&mut talk, &task, "one");
    tick(&mut talk, &task, "two");

    let refused = talk.refused(
        "task_resolve",
        json!({ "outcome": "done", "task": task, "body": "Done." }),
    );

    assert!(
        refused.contains("the failed branch `fix/x`, \"Fix it\" (pr-"),
        "{refused}"
    );
    assert!(
        refused.contains("the failed PR \"Linked one\" (pr-"),
        "{refused}"
    );
}

#[test]
fn done_with_one_discarded_step_names_it_and_lists_it_in_the_structure() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    tick(&mut talk, &task, "one");
    discard(&mut talk, &task, "two", "Nothing needs it now");

    let said = said_done(&mut talk, &task);

    let text = texted(&said);
    assert!(
        text.contains(" 1 step(s) were discarded, not done: \"two\" (s-"),
        "{text}"
    );
    assert!(text.contains(", why: \"Nothing needs it now\")."), "{text}");
    let listed = shown(&said)["discarded"].as_array().unwrap();
    assert_eq!(listed.len(), 1, "{said}");
    assert_eq!(listed[0]["text"], "two");
    assert_eq!(listed[0]["why"], "Nothing needs it now");
    assert!(
        listed[0]["ref"].as_str().unwrap().starts_with("s-"),
        "{said}"
    );
}

#[test]
fn done_with_six_discarded_steps_names_five_and_counts_the_rest() {
    let served = Served::new();
    let mut talk = served.connect();
    let said = talk.call(
        "task_create",
        json!({ "for": "agent", "title": "Many", "list": "Personal",
                "steps": ["a1", "b2", "c3", "d4", "e5", "f6", "keep"] }),
    );
    let task = shown(&said)["id"].as_str().unwrap().to_string();
    tick(&mut talk, &task, "keep");
    for step in ["a1", "b2", "c3", "d4", "e5", "f6"] {
        discard(&mut talk, &task, step, "Moot");
    }

    let said = said_done(&mut talk, &task);

    let text = texted(&said);
    assert!(
        text.contains(" 6 step(s) were discarded, not done: "),
        "{text}"
    );
    assert!(text.contains("\"e5\" (s-"), "{text}");
    assert!(!text.contains("\"f6\""), "{text}");
    assert!(text.contains(", and 1 more."), "{text}");
    assert_eq!(
        shown(&said)["discarded"].as_array().unwrap().len(),
        6,
        "{said}"
    );
}

#[test]
fn not_doing_and_a_done_with_nothing_discarded_carry_no_discarded_line() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    discard(&mut talk, &task, "two", "Nothing needs it now");

    let said = talk.call(
        "task_resolve",
        json!({ "outcome": "not_doing", "task": task, "body": "Dropped." }),
    );
    assert!(!texted(&said).contains("were discarded"), "{said}");
    assert!(shown(&said).get("discarded").is_none(), "{said}");

    let other = proposed(&mut talk, "Plan the month");
    tick(&mut talk, &other, "one");
    tick(&mut talk, &other, "two");
    let said = said_done(&mut talk, &other);
    assert!(!texted(&said).contains("were discarded"), "{said}");
    assert!(shown(&said).get("discarded").is_none(), "{said}");
}

fn branch_filed(talk: &mut Connection, task: &str) -> String {
    let said = talk.call(
        "task_note",
        note(
            task,
            "Pushed",
            json!({ "kind": "pr", "stage": "open", "repo": REPO, "branch": "feat/x", "title": "Old" }),
        ),
    );
    shown(&said)["record"].as_str().unwrap().to_string()
}

#[test]
fn a_record_met_by_its_branch_alone_says_so_and_keeps_its_title() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    let record = branch_filed(&mut talk, &task);

    let said = talk.call(
        "task_note",
        note(
            &task,
            "Moved",
            json!({ "kind": "pr", "stage": "fixed", "repo": REPO, "branch": "feat/x", "title": "New" }),
        ),
    );

    let text = texted(&said);
    assert!(
        text.starts_with(&format!(
            "Same branch `feat/x` as {record}, so this moved that record rather than filing another."
        )),
        "{text}"
    );
    assert!(
        text.contains(
            "Its title stays \"Old\", not \"New\": send its `ref` with `title` to rename it."
        ),
        "{text}"
    );
    assert_eq!(shown(&said)["met_by"], "branch", "{said}");
    let records = records_of(&served, &task);
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].title, "Old");
    assert_eq!(records[0].stage, RecordStage::Fixed);
}

#[test]
fn a_record_met_by_its_branch_with_no_new_title_has_no_title_line() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    branch_filed(&mut talk, &task);

    let said = talk.call(
        "task_note",
        note(
            &task,
            "Moved",
            json!({ "kind": "pr", "stage": "fixed", "repo": REPO, "branch": "feat/x" }),
        ),
    );

    let text = texted(&said);
    assert!(text.starts_with("Same branch `feat/x` as "), "{text}");
    assert!(!text.contains("Its title stays"), "{text}");
    assert_eq!(shown(&said)["met_by"], "branch", "{said}");
}

#[test]
fn a_record_with_its_ref_and_a_title_is_renamed_and_not_said_met_by_branch() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    let record = branch_filed(&mut talk, &task);

    let said = talk.call(
        "task_note",
        note(
            &task,
            "Renamed",
            json!({ "ref": record, "stage": "fixed", "title": "New" }),
        ),
    );

    assert!(!texted(&said).contains("Same branch"), "{said}");
    assert!(shown(&said).get("met_by").is_none(), "{said}");
    assert_eq!(records_of(&served, &task)[0].title, "New");
}

fn on_a_step(talk: &mut Connection, task: &str, url: &str) -> String {
    let said = talk.call(
        "task_note",
        json!({ "action": "add", "task": task, "body": "Opened", "step": "one",
                "record": { "kind": "pr", "stage": "open", "url": url, "title": "Export" } }),
    );
    shown(&said)["record"].as_str().unwrap().to_string()
}

#[test]
fn merging_or_discarding_the_last_open_record_of_an_open_step_suggests_what_the_step_may_want() {
    for (stage, tail) in [
        (
            "merged",
            "is still open: tick it with `task_edit_steps` if the merge was all it asked.",
        ),
        (
            "discarded",
            "is still open: discard or reword it if nothing replaces this pull request.",
        ),
    ] {
        let served = Served::new();
        let mut talk = served.connect();
        let task = proposed(&mut talk, "Plan the week");
        let record = on_a_step(&mut talk, &task, URL);

        let said = talk.call(
            "task_note",
            note(&task, "Moved", json!({ "ref": record, "stage": stage })),
        );

        let text = texted(&said);
        assert!(text.contains(" Its step \"one\" (s-"), "{stage}: {text}");
        assert!(text.contains(tail), "{stage}: {text}");
    }
}

#[test]
fn merging_says_nothing_of_the_step_once_it_is_ticked_or_while_another_record_is_open_on_it() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    let record = on_a_step(&mut talk, &task, URL);
    tick(&mut talk, &task, "one");
    let said = talk.call(
        "task_note",
        note(&task, "Landed", json!({ "ref": record, "stage": "merged" })),
    );
    assert!(!texted(&said).contains("Its step"), "{said}");

    let other = proposed(&mut talk, "Plan the month");
    let first = on_a_step(&mut talk, &other, URL);
    on_a_step(&mut talk, &other, "https://github.com/owner/repo/pull/8");
    let said = talk.call(
        "task_note",
        note(&other, "Landed", json!({ "ref": first, "stage": "merged" })),
    );
    assert!(!texted(&said).contains("Its step"), "{said}");
}

#[test]
fn a_done_naming_a_branch_no_record_holds_says_where_to_file_it_and_otherwise_stays_silent() {
    let line = "Branch `feat/y` is not among its records: `task_note` with `record` (`kind: \"pr\"`, `stage: \"open\"`, `branch`, `repo`) puts it there.";
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    tick(&mut talk, &task, "one");
    tick(&mut talk, &task, "two");
    let said = talk.call(
        "task_resolve",
        json!({ "outcome": "done", "task": task, "body": "Done.", "branch": "feat/y" }),
    );
    assert!(texted(&said).contains(line), "{said}");

    let held = proposed(&mut talk, "Plan the month");
    talk.call(
        "task_note",
        note(
            &held,
            "Pushed",
            json!({ "kind": "pr", "stage": "open", "repo": REPO, "branch": "feat/y" }),
        ),
    );
    tick(&mut talk, &held, "one");
    tick(&mut talk, &held, "two");
    let said = talk.call(
        "task_resolve",
        json!({ "outcome": "done", "task": held, "body": "Done.", "branch": "feat/y" }),
    );
    assert!(
        !texted(&said).contains("is not among its records"),
        "{said}"
    );

    let linked = proposed(&mut talk, "Plan the year");
    tick(&mut talk, &linked, "one");
    tick(&mut talk, &linked, "two");
    let said = talk.call(
        "task_resolve",
        json!({ "outcome": "done", "task": linked, "body": "Done.", "branch": "feat/y", "pr": URL }),
    );
    assert!(
        !texted(&said).contains("Branch `feat/y` is not among"),
        "{said}"
    );
}
