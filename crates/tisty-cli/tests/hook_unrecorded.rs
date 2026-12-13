use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use serde_json::{Value, json};
use tempfile::TempDir;

mod person;

struct Home {
    home: TempDir,
}

impl Home {
    fn new() -> Self {
        let home = Self {
            home: tempfile::tempdir().unwrap(),
        };
        home.person().begins("algo mio");
        home.person().lets_the_agent_in();
        home
    }

    fn person(&self) -> person::Person {
        person::Person::at(self.home.path())
    }

    fn hook(&self, moment: &str, heard: &Value) -> Output {
        let root = self.home.path();
        let mut child = Command::new(env!("CARGO_BIN_EXE_tisty"))
            .args(["hook", "claude-code", moment])
            .env("TISTY_DATA", root.join("data"))
            .env("TISTY_CONFIG", root.join("config"))
            .env("TISTY_CACHE", root.join("config").join("cache"))
            .env("TZ", "America/Santiago")
            .env("LANG", "en_US.UTF-8")
            .env_remove("LC_ALL")
            .env_remove("DEVIN_PROJECT_DIR")
            .env_remove("CLAUDE_PROJECT_DIR")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(heard.to_string().as_bytes())
            .unwrap();
        child.wait_with_output().unwrap()
    }

    // What the person hears after the call: the hook's context, or nothing.
    fn after_resolving(&self, outcome: &str, response: Value, cwd: &Path) -> String {
        let task = self.person().id_of("algo mio").to_string();
        self.after_resolving_named(outcome, &task, response, cwd)
    }

    fn after_resolving_named(
        &self,
        outcome: &str,
        task: &str,
        response: Value,
        cwd: &Path,
    ) -> String {
        self.after_resolving_with(outcome, task, json!({}), response, cwd)
    }

    fn after_resolving_with(
        &self,
        outcome: &str,
        task: &str,
        extra: Value,
        response: Value,
        cwd: &Path,
    ) -> String {
        let mut input = json!({ "outcome": outcome, "task": task, "body": "Done." });
        input
            .as_object_mut()
            .unwrap()
            .extend(extra.as_object().unwrap().clone());
        let heard = json!({
            "session_id": "s-done", "cwd": cwd.to_str().unwrap(),
            "tool_name": "mcp__tisty__task_resolve",
            "tool_input": input,
            "tool_response": response,
        });
        let out = self.hook("tool", &heard);
        assert!(out.status.success(), "{out:?}");
        let said = String::from_utf8_lossy(&out.stdout).to_string();
        match said.trim() {
            "" => String::new(),
            json => {
                let told: Value = serde_json::from_str(json).unwrap();
                assert_eq!(told["hookSpecificOutput"]["hookEventName"], "PostToolUse");
                told["hookSpecificOutput"]["additionalContext"]
                    .as_str()
                    .unwrap()
                    .to_string()
            }
        }
    }

    fn said_done(&self, cwd: &Path) -> String {
        self.after_resolving("done", fine(), cwd)
    }

    fn files_pr_on(&self, task: &str) {
        self.person().does(tisty_core::Op::TaskRecord {
            id: person::task(task),
            d: tisty_core::event::RecordAdd {
                branch: Some("feat/x".into()),
                ..tisty_core::event::RecordAdd::new(
                    ulid::Ulid::generate(),
                    tisty_core::model::RecordKind::Pr,
                    "Export the data",
                    tisty_core::model::RecordStage::Open,
                )
            },
        });
    }
}

fn fine() -> Value {
    json!({ "content": [{ "type": "text", "text": "Said done." }] })
}

fn git_in(at: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .env(
            "GIT_CONFIG_GLOBAL",
            std::env::temp_dir().join("tisty-test-no-global-gitconfig"),
        )
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .args(["-c", "user.name=Ana", "-c", "user.email=ana@example.com"])
        .args([
            "-c",
            "commit.gpgsign=false",
            "-c",
            "init.defaultBranch=main",
        ])
        .args(args)
        .current_dir(at)
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}: {out:?}");
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

struct Work {
    _tmp: TempDir,
    at: PathBuf,
}

impl Work {
    fn new() -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let origin = tmp.path().join("origin.git");
        let at = tmp.path().join("work");
        std::fs::create_dir_all(&origin).unwrap();
        std::fs::create_dir_all(&at).unwrap();
        git_in(&origin, &["init", "-q", "--bare", "-b", "main"]);
        git_in(&at, &["init", "-q", "-b", "main"]);
        git_in(&at, &["remote", "add", "origin", origin.to_str().unwrap()]);
        let me = Self { _tmp: tmp, at };
        me.commit("a.txt", "first");
        git_in(&me.at, &["push", "-q", "-u", "origin", "main"]);
        me
    }

    fn commit(&self, file: &str, subject: &str) {
        std::fs::write(self.at.join(file), format!("{subject}\n")).unwrap();
        git_in(&self.at, &["add", "-A"]);
        git_in(&self.at, &["commit", "-q", "-m", subject]);
    }

    fn on_a_branch_with_two_commits(self) -> Self {
        git_in(&self.at, &["switch", "-q", "-c", "feat/x"]);
        self.commit("b.txt", "add b");
        self.commit("c.txt", "add c");
        self
    }
}

#[test]
fn a_done_on_a_branch_with_commits_the_task_does_not_record_says_so() {
    let home = Home::new();
    let work = Work::new().on_a_branch_with_two_commits();

    let said = home.said_done(&work.at);

    assert!(
        said.contains(
            "You work on the branch `feat/x`, 2 commit(s) not on main as of the last fetch"
        ),
        "{said}"
    );
    assert!(
        said.contains("\"algo mio\" records no branch or pull request"),
        "{said}"
    );
    assert!(said.contains("`task_note`"), "{said}");
    assert!(said.contains("with `record` (`kind: \"pr\"`"), "{said}");
    assert!(!said.contains("file it with"), "{said}");
}

#[test]
fn a_done_that_names_its_branch_or_pr_leaves_the_advice_to_the_server() {
    let home = Home::new();
    let work = Work::new().on_a_branch_with_two_commits();
    let task = home.person().id_of("algo mio").to_string();

    for extra in [
        json!({ "branch": "feat/x" }),
        json!({ "pr": "https://github.com/a/b/pull/1" }),
    ] {
        let said = home.after_resolving_with("done", &task, extra.clone(), fine(), &work.at);
        assert_eq!(said, "", "{extra}");
    }
    let blank =
        home.after_resolving_with("done", &task, json!({ "branch": "  " }), fine(), &work.at);
    assert!(
        blank.contains("records no branch or pull request"),
        "{blank}"
    );
}

#[test]
fn a_done_naming_the_task_by_its_title_says_so_too() {
    let home = Home::new();
    let work = Work::new().on_a_branch_with_two_commits();

    let said = home.after_resolving_named("done", "algo mio", fine(), &work.at);

    assert!(
        said.contains("\"algo mio\" records no branch or pull request"),
        "{said}"
    );
}

#[test]
fn a_title_two_tasks_share_hears_nothing() {
    let home = Home::new();
    home.person().begins("algo mio");
    let work = Work::new().on_a_branch_with_two_commits();

    assert_eq!(
        home.after_resolving_named("done", "algo mio", fine(), &work.at),
        ""
    );
}

#[test]
fn a_task_that_records_a_pull_request_hears_nothing() {
    let home = Home::new();
    let work = Work::new().on_a_branch_with_two_commits();
    home.files_pr_on(&home.person().id_of("algo mio").to_string());

    assert_eq!(home.said_done(&work.at), "");
}

#[test]
fn a_record_on_its_mother_or_on_a_part_counts_as_recorded() {
    let work = Work::new().on_a_branch_with_two_commits();

    let home = Home::new();
    let task = home.person().id_of("algo mio");
    let mother = home.person().captures("madre grande");
    home.person().does(tisty_core::Op::TaskMove {
        id: task,
        d: tisty_core::event::TaskMove {
            part_of: Some(Some(mother)),
            ..Default::default()
        },
    });
    assert!(home.said_done(&work.at).contains("records no branch"));
    home.files_pr_on(&mother.to_string());
    assert_eq!(home.said_done(&work.at), "", "the mother holds it");

    let home = Home::new();
    let whole = home.person().id_of("algo mio");
    let part = home.person().adds_part(whole, "una parte");
    assert!(home.said_done(&work.at).contains("records no branch"));
    home.files_pr_on(&part.to_string());
    assert_eq!(home.said_done(&work.at), "", "the part holds it");
}

#[test]
fn on_main_nothing_is_said() {
    let home = Home::new();
    let work = Work::new();
    work.commit("m.txt", "on main, not pushed");

    assert_eq!(home.said_done(&work.at), "");
}

#[test]
fn a_branch_with_no_commits_off_main_says_nothing() {
    let home = Home::new();
    let work = Work::new();
    git_in(&work.at, &["switch", "-q", "-c", "feat/empty"]);

    assert_eq!(home.said_done(&work.at), "");
}

#[test]
fn not_doing_says_nothing() {
    let home = Home::new();
    let work = Work::new().on_a_branch_with_two_commits();

    assert_eq!(home.after_resolving("not_doing", fine(), &work.at), "");
}

#[test]
fn a_refused_done_says_nothing() {
    let home = Home::new();
    let work = Work::new().on_a_branch_with_two_commits();
    let refused =
        json!({ "isError": true, "content": [{ "type": "text", "text": "Nothing was said." }] });

    assert_eq!(home.after_resolving("done", refused, &work.at), "");
}

#[test]
fn a_folder_that_is_not_a_git_repo_says_nothing() {
    let home = Home::new();
    let folder = tempfile::tempdir().unwrap();

    assert_eq!(home.said_done(folder.path()), "");
}

#[test]
fn a_call_without_a_folder_or_another_tool_says_nothing() {
    let home = Home::new();
    let work = Work::new().on_a_branch_with_two_commits();
    let task = home.person().id_of("algo mio").to_string();

    let no_folder = json!({ "session_id": "s-done", "tool_name": "mcp__tisty__task_resolve",
        "tool_input": { "outcome": "done", "task": task, "body": "Done." }, "tool_response": fine() });
    assert_eq!(
        String::from_utf8_lossy(&home.hook("tool", &no_folder).stdout).trim(),
        ""
    );

    let other = json!({ "session_id": "s-done", "cwd": work.at.to_str().unwrap(),
        "tool_name": "mcp__tisty__task_note",
        "tool_input": { "action": "add", "task": task, "body": "A note about it" },
        "tool_response": fine() });
    assert_eq!(
        String::from_utf8_lossy(&home.hook("tool", &other).stdout).trim(),
        ""
    );
}
