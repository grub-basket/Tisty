use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use serde_json::{Value, json};
use tempfile::TempDir;

mod person;

const REPO: &str = "github.com/o/r";

const URL: &str = "https://github.com/o/r/pull/9";
// Parallel test processes slow git far past the person's 400 ms; what is asserted is the reading, not its speed.
const GIT_READ_MS: &str = "20000";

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

    fn cache(&self) -> PathBuf {
        self.home.path().join("cache")
    }

    // The server's own folder is the temp home: the dev checkout is never learned by accident.
    fn connect(&self) -> Connection {
        self.connect_in(self.home.path())
    }

    fn connect_in(&self, cwd: &Path) -> Connection {
        let root = self.home.path();
        let mut child = Command::new(env!("CARGO_BIN_EXE_tisty"))
            .arg("mcp")
            .env_remove("LC_ALL")
            .current_dir(cwd)
            .env("TISTY_DATA", root.join("data"))
            .env("TISTY_CONFIG", root.join("config"))
            .env("TISTY_CACHE", root.join("cache"))
            .env("TISTY_GIT_READ_MS", GIT_READ_MS)
            .env("TZ", "America/Santiago")
            .env("NO_COLOR", "1")
            .env("LANG", "en_US.UTF-8")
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

    fn log_of(&self, task: &str) -> Vec<String> {
        self.person().state().tasks[&person::task(task)]
            .log
            .iter()
            .map(|one| one.body.clone())
            .collect()
    }

    fn resolved(&self, task: &str) -> bool {
        self.person().state().tasks[&person::task(task)]
            .resolved
            .is_some()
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

    fn done(&mut self, task: &str, why: Option<&str>) -> Value {
        let mut args = json!({ "outcome": "done", "task": task, "body": "Done." });
        if let Some(why) = why {
            args["why"] = json!(why);
        }
        self.answer("task_resolve", args)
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

fn shown(said: &Value) -> &Value {
    &said["structuredContent"]
}

fn texted(said: &Value) -> &str {
    said["content"][0]["text"].as_str().unwrap()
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

// Reads say `github.com/o/r`; pushes go to a bare repo in the temp folder, so nothing leaves the machine.
struct Clone {
    _tmp: TempDir,
    work: PathBuf,
}

impl Clone {
    fn new() -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let origin = tmp.path().join("origin.git");
        let work = tmp.path().join("work");
        std::fs::create_dir_all(&origin).unwrap();
        std::fs::create_dir_all(&work).unwrap();
        git_in(&origin, &["init", "-q", "--bare", "-b", "main"]);
        git_in(&work, &["init", "-q", "-b", "main"]);
        git_in(
            &work,
            &["remote", "add", "origin", "https://github.com/o/r.git"],
        );
        git_in(
            &work,
            &["config", "remote.origin.pushurl", origin.to_str().unwrap()],
        );
        let me = Self { _tmp: tmp, work };
        me.commit("a.txt", "first");
        me.git(&["push", "-q", "-u", "origin", "main"]);
        me
    }

    fn git(&self, args: &[&str]) -> String {
        git_in(&self.work, args)
    }

    fn commit(&self, file: &str, subject: &str) {
        std::fs::write(self.work.join(file), format!("{subject}\n")).unwrap();
        self.git(&["add", "-A"]);
        self.git(&["commit", "-q", "-m", subject]);
    }

    fn feature_with_two_commits_not_pushed(&self) {
        self.git(&["switch", "-q", "-c", "feat/x"]);
        self.commit("b.txt", "add b");
        self.commit("c.txt", "add c");
    }

    fn head(&self) -> String {
        self.git(&["rev-parse", "HEAD"])
    }

    fn push_feature(&self) {
        self.git(&["push", "-q", "-u", "origin", "feat/x"]);
    }

    fn known_by(&self, served: &Served) {
        tisty_core::local_git::remember(&served.cache(), REPO, &self.work).unwrap();
        assert_eq!(
            tisty_core::local_git::found(&served.cache(), REPO).as_deref(),
            Some(self.work.as_path()),
            "the folder must read back as the repo it is"
        );
    }
}

fn finished(talk: &mut Connection) -> String {
    let said = talk.call(
        "task_create",
        json!({ "for": "agent", "title": "Export the data", "steps": ["Write it"], "list": "Work" }),
    );
    let task = shown(&said)["id"].as_str().unwrap().to_string();
    talk.call(
        "task_edit_steps",
        json!({ "action": "tick", "task": task, "step": "Write it" }),
    );
    task
}

fn files_the_pr(talk: &mut Connection, task: &str) -> Value {
    talk.call(
        "task_note",
        json!({ "action": "add", "task": task, "body": "Export the data\nCI is green",
                "record": { "kind": "pr", "stage": "open", "url": URL, "repo": REPO, "branch": "feat/x" } }),
    )
}

#[test]
fn fix_and_close_a_done_over_unpushed_commits_is_refused_then_accepted_once_pushed() {
    let served = Served::new();
    let git = Clone::new();
    git.feature_with_two_commits_not_pushed();
    git.known_by(&served);
    let mut talk = served.connect();
    let task = finished(&mut talk);
    files_the_pr(&mut talk, &task);
    let written = served.log_of(&task).len();

    let refused = talk.refused(
        "task_resolve",
        json!({ "outcome": "done", "task": task, "body": "Done." }),
    );
    assert!(refused.contains("is not said done yet"), "{refused}");
    assert!(
        !refused.contains("Push"),
        "pushing may be the person's: {refused}"
    );
    assert!(
        refused.contains("say done again now with `why`"),
        "{refused}"
    );
    assert!(
        refused.contains("branch \"feat/x\"") || refused.contains("PR \"Export the data\""),
        "{refused}"
    );
    assert!(refused.contains("2 commit(s) not pushed"), "{refused}");
    assert!(refused.contains("Nothing was said."), "{refused}");
    assert!(!served.resolved(&task));
    assert_eq!(served.log_of(&task).len(), written, "nothing was written");

    git.push_feature();
    let said = talk.done(&task, None);
    assert_ne!(said["isError"], true, "{said}");
    assert!(served.resolved(&task));
    assert_eq!(shown(&said)["git"][0]["said"], "pushed", "{said}");
    assert!(texted(&said).contains("Git labels read"), "{said}");
    assert!(texted(&said).contains("; git: pushed"), "{said}");
}

#[test]
fn close_with_why_the_first_done_is_refused_even_with_why_and_the_second_is_accepted() {
    let served = Served::new();
    let git = Clone::new();
    git.feature_with_two_commits_not_pushed();
    git.known_by(&served);
    let mut talk = served.connect();
    let task = finished(&mut talk);
    files_the_pr(&mut talk, &task);
    let why = "closed hours: published when the window opens";
    let written = served.log_of(&task).len();

    let refused = talk.done(&task, Some(why));
    assert_eq!(refused["isError"], true, "{refused}");
    assert!(
        texted(&refused).contains("2 commit(s) not pushed"),
        "{refused}"
    );
    assert!(!served.resolved(&task));
    assert_eq!(served.log_of(&task).len(), written);

    let said = talk.done(&task, Some(why));
    assert_ne!(said["isError"], true, "{said}");
    assert!(served.resolved(&task));
    assert!(
        texted(&said).contains("Your `why` is on the proof"),
        "{said}"
    );
    let proof = served.log_of(&task).last().cloned().unwrap();
    assert!(proof.starts_with("Done."), "{proof}");
    assert!(
        proof.contains("Left as git on this computer, as of its last `git fetch` shows it"),
        "{proof}"
    );
    assert!(proof.contains("2 commit(s) not pushed"), "{proof}");
    assert!(proof.contains(why), "{proof}");
    assert_eq!(shown(&said)["git"][0]["said"], "not_pushed");
}

#[test]
fn repeating_done_without_why_is_refused_every_time() {
    let served = Served::new();
    let git = Clone::new();
    git.feature_with_two_commits_not_pushed();
    git.known_by(&served);
    let mut talk = served.connect();
    let task = finished(&mut talk);
    files_the_pr(&mut talk, &task);
    let written = served.log_of(&task).len();

    for _ in 0..3 {
        let refused = talk.refused(
            "task_resolve",
            json!({ "outcome": "done", "task": task, "body": "Done." }),
        );
        assert!(refused.contains("2 commit(s) not pushed"), "{refused}");
    }
    assert!(!served.resolved(&task));
    assert_eq!(served.log_of(&task).len(), written);

    let said = talk.done(&task, Some("not part of this task"));
    assert_ne!(said["isError"], true, "{said}");
    assert!(served.resolved(&task));
}

#[test]
fn an_uncommitted_worktree_holds_the_first_done_too() {
    let served = Served::new();
    let git = Clone::new();
    git.feature_with_two_commits_not_pushed();
    git.push_feature();
    std::fs::write(git.work.join("loose.txt"), "not committed\n").unwrap();
    git.known_by(&served);
    let mut talk = served.connect();
    let task = finished(&mut talk);
    files_the_pr(&mut talk, &task);

    let refused = talk.refused(
        "task_resolve",
        json!({ "outcome": "done", "task": task, "body": "Done." }),
    );
    assert!(
        refused.contains("uncommitted changes in the worktree"),
        "{refused}"
    );
    assert!(!served.resolved(&task));
}

#[test]
fn a_pushed_branch_never_warns_and_a_why_with_nothing_open_is_not_written() {
    let served = Served::new();
    let git = Clone::new();
    git.feature_with_two_commits_not_pushed();
    git.push_feature();
    git.known_by(&served);
    let mut talk = served.connect();
    let task = finished(&mut talk);
    files_the_pr(&mut talk, &task);

    let said = talk.done(&task, Some("nothing to explain"));
    assert_ne!(said["isError"], true, "{said}");
    assert_eq!(shown(&said)["git"][0]["said"], "pushed");
    assert!(!texted(&said).contains("Your `why`"), "{said}");
    let proof = served.log_of(&task).last().cloned().unwrap();
    assert!(!proof.contains("Left as"), "{proof}");
}

#[test]
fn a_repo_with_no_known_folder_is_not_read_and_never_refuses_a_done() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = finished(&mut talk);
    let filed = files_the_pr(&mut talk, &task);
    assert!(
        texted(&filed)
            .contains("Git: not read: no folder known on this computer for github.com/o/r"),
        "{filed}"
    );
    assert_eq!(shown(&filed)["git"]["said"], "not_read", "{filed}");
    assert_eq!(shown(&filed)["git"]["why"], "no_folder", "{filed}");
    assert_eq!(shown(&filed)["git"]["repo"], REPO, "{filed}");

    let read = talk.call("workspace_read", json!({ "task": task }));
    assert!(
        texted(&read).contains(" — git: not read"),
        "{}",
        texted(&read)
    );
    assert!(
        !texted(&read).contains("Git labels read"),
        "{}",
        texted(&read)
    );

    let said = talk.done(&task, None);
    assert_ne!(said["isError"], true, "{said}");
    assert!(texted(&said).contains("Git was not read for"), "{said}");
    assert!(!texted(&said).contains("Git labels read"), "{said}");
    assert!(shown(&said).get("git").is_none(), "{said}");
    assert_eq!(shown(&said)["git_unread"][0]["why"], "no_folder", "{said}");
    assert_eq!(shown(&said)["git_unread"][0]["repo"], REPO, "{said}");
    assert!(shown(&said)["git_unread"][0]["ref"].is_string(), "{said}");
    assert!(served.resolved(&task));
}

#[test]
fn a_server_started_inside_a_clone_of_the_repo_learns_its_folder() {
    let served = Served::new();
    let git = Clone::new();
    git.feature_with_two_commits_not_pushed();
    let mut talk = served.connect_in(&git.work);
    let task = finished(&mut talk);

    let filed = files_the_pr(&mut talk, &task);

    assert_eq!(shown(&filed)["git"]["said"], "not_pushed", "{filed}");
    let kept = tisty_core::local_git::folders(&served.cache(), REPO);
    assert_eq!(kept.len(), 1, "{kept:?}");
    assert_eq!(
        kept[0].canonicalize().unwrap(),
        git.work.canonicalize().unwrap()
    );
    let refused = talk.refused(
        "task_resolve",
        json!({ "outcome": "done", "task": task, "body": "Done." }),
    );
    assert!(refused.contains("2 commit(s) not pushed"), "{refused}");
}

#[test]
fn a_server_started_inside_a_worktree_learns_the_checkout_not_the_worktree() {
    let served = Served::new();
    let git = Clone::new();
    git.feature_with_two_commits_not_pushed();
    git.push_feature();
    git.git(&["switch", "-q", "main"]);
    let aside = git.work.parent().unwrap().join("aside");
    git.git(&["worktree", "add", "-q", aside.to_str().unwrap(), "feat/x"]);
    let mut talk = served.connect_in(&aside);
    let task = finished(&mut talk);

    let filed = files_the_pr(&mut talk, &task);

    assert_eq!(shown(&filed)["git"]["said"], "pushed", "{filed}");
    let kept = tisty_core::local_git::folders(&served.cache(), REPO);
    assert_eq!(kept.len(), 1, "{kept:?}");
    assert_eq!(
        kept[0].canonicalize().unwrap(),
        git.work.canonicalize().unwrap()
    );
}

#[test]
fn a_server_started_inside_a_clone_of_another_repo_does_not_read_this_one() {
    let served = Served::new();
    let git = Clone::new();
    git.git(&[
        "remote",
        "set-url",
        "origin",
        "https://github.com/o/other.git",
    ]);
    let mut talk = served.connect_in(&git.work);
    let task = finished(&mut talk);

    let filed = files_the_pr(&mut talk, &task);

    assert!(
        texted(&filed).contains("Git: not read: no folder known"),
        "{filed}"
    );
    assert!(tisty_core::local_git::folders(&served.cache(), REPO).is_empty());
}

#[test]
fn a_pr_record_with_a_branch_but_no_repo_or_url_is_not_read_for_that() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = finished(&mut talk);

    let filed = talk.call(
        "task_note",
        json!({ "action": "add", "task": task, "body": "Export the data\nCI is green",
                "record": { "kind": "pr", "stage": "open", "branch": "feat/x" } }),
    );

    assert_eq!(shown(&filed)["git"]["said"], "not_read", "{filed}");
    assert_eq!(shown(&filed)["git"]["why"], "no_repo", "{filed}");
    assert!(shown(&filed)["git"].get("repo").is_none(), "{filed}");
    assert!(
        texted(&filed).contains("the record names no `repo`"),
        "{filed}"
    );

    let said = talk.done(&task, None);
    assert_ne!(said["isError"], true, "{said}");
    assert_eq!(shown(&said)["git_unread"][0]["why"], "no_repo", "{said}");
}

#[test]
fn filing_a_pr_record_answers_with_its_git_label_and_the_git_key() {
    let served = Served::new();
    let git = Clone::new();
    git.feature_with_two_commits_not_pushed();
    git.known_by(&served);
    let mut talk = served.connect();
    let task = finished(&mut talk);

    let filed = files_the_pr(&mut talk, &task);

    let text = texted(&filed);
    assert!(
        text.contains("Git: on this computer: 2 commit(s) not pushed (git on this computer, as of its last `git fetch`)."),
        "{text}"
    );
    assert_eq!(shown(&filed)["git"]["said"], "not_pushed");
    assert_eq!(shown(&filed)["git"]["commits"], 2);
    assert!(
        shown(&filed)["said"]
            .as_str()
            .unwrap()
            .contains("Git: on this computer"),
        "{filed}"
    );
}

#[test]
fn a_record_that_is_not_an_open_pr_gets_no_git_label() {
    let served = Served::new();
    let git = Clone::new();
    git.feature_with_two_commits_not_pushed();
    git.known_by(&served);
    let mut talk = served.connect();
    let task = finished(&mut talk);

    let issue = talk.call(
        "task_note",
        json!({ "action": "add", "task": task, "body": "Cut uploads at night",
                "record": { "kind": "issue", "stage": "open", "url": "https://github.com/o/r/issues/3" } }),
    );
    assert!(shown(&issue).get("git").is_none(), "{issue}");
    assert!(!texted(&issue).contains("Git:"), "{issue}");

    let merged = talk.call(
        "task_note",
        json!({ "action": "add", "task": task, "body": "Export the data\nLanded",
                "record": { "kind": "pr", "stage": "merged", "url": URL, "repo": REPO, "branch": "feat/x" } }),
    );
    assert!(shown(&merged).get("git").is_none(), "{merged}");
}

#[test]
fn the_task_index_and_a_record_read_carry_the_git_label() {
    let served = Served::new();
    let git = Clone::new();
    git.feature_with_two_commits_not_pushed();
    git.known_by(&served);
    let mut talk = served.connect();
    let task = finished(&mut talk);
    let filed = files_the_pr(&mut talk, &task);
    let record = shown(&filed)["record"].as_str().unwrap().to_string();

    let read = talk.call("workspace_read", json!({ "task": task }));
    let text = texted(&read);
    assert!(
        text.contains(" — git: on this computer: 2 commit(s) not pushed"),
        "{text}"
    );
    assert!(
        text.contains("(Git labels read git on this computer, as of its last `git fetch`.)"),
        "{text}"
    );

    let one = talk.call("workspace_read", json!({ "task": task, "ref": record }));
    let text = texted(&one);
    assert!(
        text.contains("git: on this computer: 2 commit(s) not pushed"),
        "{text}"
    );
    assert!(text.contains("as of its last `git fetch`"), "{text}");
}

#[test]
fn why_belongs_to_done_only() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = finished(&mut talk);

    for outcome in ["not_doing", "reopen"] {
        let refused = talk.refused(
            "task_resolve",
            json!({ "outcome": outcome, "task": task, "body": "Nope.", "why": "because" }),
        );
        assert!(
            refused.contains("`why` apply only to `outcome: \"done\"`"),
            "{refused}"
        );
    }
    assert!(!served.resolved(&task));
}

const NOWHERE: &str = "0123456789abcdef0123456789abcdef01234567";

fn pr_at(talk: &mut Connection, task: &str, commit: &str) -> Value {
    talk.call(
        "task_note",
        json!({ "action": "add", "task": task, "body": "Export the data\nCI is green",
                "record": { "kind": "pr", "stage": "open", "url": URL, "repo": REPO,
                            "branch": "feat/x", "commit": commit } }),
    )
}

fn moves_to(commit: &str, record: &str, task: &str) -> Value {
    json!({ "action": "add", "task": task, "body": "Again",
            "record": { "stage": "open", "ref": record, "commit": commit } })
}

fn pushed_feature(served: &Served) -> Clone {
    let git = Clone::new();
    git.feature_with_two_commits_not_pushed();
    git.push_feature();
    git.known_by(served);
    git
}

#[test]
fn a_commit_the_clone_lacks_is_held_once_and_filed_when_sent_again() {
    let served = Served::new();
    let git = pushed_feature(&served);
    let pushed = git.head();
    let mut talk = served.connect();
    let task = finished(&mut talk);
    let filed = pr_at(&mut talk, &task, &pushed);
    assert!(!texted(&filed).contains("only on this computer"), "{filed}");
    assert!(shown(&filed).get("commit_at").is_none(), "{filed}");
    let record = shown(&filed)["record"].as_str().unwrap().to_string();
    let written = served.log_of(&task).len();

    let refused = talk.refused("task_note", moves_to(NOWHERE, &record, &task));
    assert!(refused.contains("`0123456` is not a commit"), "{refused}");
    assert!(
        refused.contains("held this once. Nothing was written."),
        "{refused}"
    );
    assert_eq!(served.log_of(&task).len(), written, "nothing was written");
    let read = talk.call("workspace_read", json!({ "task": task, "ref": record }));
    assert!(texted(&read).contains(&pushed[..7]), "{}", texted(&read));
    assert!(!texted(&read).contains("0123456"), "{}", texted(&read));

    let said = talk.call("task_note", moves_to(NOWHERE, &record, &task));
    assert!(
        texted(&said).contains("It is filed as you sent it again."),
        "{said}"
    );
    assert_eq!(shown(&said)["commit_at"], "missing", "{said}");
    assert!(
        shown(&said)["said"]
            .as_str()
            .unwrap()
            .contains("as you sent it again"),
        "{said}"
    );
    assert_eq!(served.log_of(&task).len(), written + 1);
    let read = talk.call("workspace_read", json!({ "task": task, "ref": record }));
    assert!(texted(&read).contains("0123456"), "{}", texted(&read));
}

#[test]
fn a_commit_only_on_this_computer_is_filed_at_once_and_names_where_the_old_one_lives() {
    let served = Served::new();
    let git = pushed_feature(&served);
    let pushed = git.head();
    git.commit("d.txt", "add d");
    let local = git.head();
    let mut talk = served.connect();
    let task = finished(&mut talk);
    let filed = pr_at(&mut talk, &task, &pushed);
    let record = shown(&filed)["record"].as_str().unwrap().to_string();

    let said = talk.call("task_note", moves_to(&local, &record, &task));
    let text = texted(&said);
    assert!(
        text.contains(&format!(
            "`{}`, the commit it replaces, is on the remote.",
            &pushed[..7]
        )),
        "{text}"
    );
    assert_eq!(
        text.matches(&format!(
            "its commit `{}` is only on this computer",
            &local[..7]
        ))
        .count(),
        1,
        "said once, in the git label: {text}"
    );
    assert_eq!(shown(&said)["commit_at"], "only_here", "{said}");
    assert!(!text.contains("held this once"), "{text}");
    assert_eq!(shown(&said)["git"]["commit"], "only_here", "{said}");
}

#[test]
fn a_first_record_whose_commit_is_only_on_this_computer_says_so_without_naming_a_replaced_one() {
    let served = Served::new();
    let git = pushed_feature(&served);
    git.commit("d.txt", "add d");
    let local = git.head();
    let mut talk = served.connect();
    let task = finished(&mut talk);

    let filed = pr_at(&mut talk, &task, &local);
    let text = texted(&filed);
    assert_eq!(
        text.matches(&format!(
            "its commit `{}` is only on this computer",
            &local[..7]
        ))
        .count(),
        1,
        "said once, in the git label: {text}"
    );
    assert!(!text.contains("it replaces"), "{text}");
    assert_eq!(shown(&filed)["commit_at"], "only_here", "{filed}");
}

#[test]
fn a_pushed_commit_is_filed_with_no_extra_line() {
    let served = Served::new();
    let git = pushed_feature(&served);
    let first = git.head();
    git.commit("d.txt", "add d");
    git.push_feature();
    let second = git.head();
    let mut talk = served.connect();
    let task = finished(&mut talk);
    let filed = pr_at(&mut talk, &task, &first);
    let record = shown(&filed)["record"].as_str().unwrap().to_string();

    let said = talk.call("task_note", moves_to(&second, &record, &task));
    let text = texted(&said);
    assert!(!text.contains("only on this computer"), "{text}");
    assert!(!text.contains("held this once"), "{text}");
    assert!(!text.contains("sent it again"), "{text}");
    assert!(shown(&said).get("commit_at").is_none(), "{said}");
}

#[test]
fn without_a_known_folder_a_commit_is_filed_with_no_check_or_refusal() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = finished(&mut talk);

    let filed = pr_at(&mut talk, &task, NOWHERE);
    let record = shown(&filed)["record"].as_str().unwrap().to_string();
    assert!(shown(&filed).get("commit_at").is_none(), "{filed}");
    let other = "fedcba9876543210fedcba9876543210fedcba98";
    let moved = talk.call("task_note", moves_to(other, &record, &task));
    assert!(shown(&moved).get("commit_at").is_none(), "{moved}");
    assert!(!texted(&moved).contains("held this once"), "{moved}");
}

#[test]
fn the_index_line_of_a_record_whose_commit_is_only_local_says_so() {
    let served = Served::new();
    let git = pushed_feature(&served);
    git.commit("d.txt", "add d");
    let local = git.head();
    let mut talk = served.connect();
    let task = finished(&mut talk);
    let filed = pr_at(&mut talk, &task, &local);
    let record = shown(&filed)["record"].as_str().unwrap().to_string();

    let index = talk.call("workspace_read", json!({ "task": task }));
    assert!(
        texted(&index).contains(&format!(
            "its commit `{}` is only on this computer",
            &local[..7]
        )),
        "{}",
        texted(&index)
    );
    let one = talk.call("workspace_read", json!({ "task": task, "ref": record }));
    assert!(
        texted(&one).contains("is only on this computer"),
        "{}",
        texted(&one)
    );
}

#[test]
fn a_fresh_pr_record_without_a_commit_is_asked_for_it_and_one_with_url_and_commit_is_not() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = finished(&mut talk);

    let bare = talk.call(
        "task_note",
        json!({ "action": "add", "task": task, "body": "Export the data\nCI is green",
                "record": { "kind": "pr", "stage": "open", "url": URL } }),
    );
    let text = texted(&bare);
    assert!(
        text.contains("Send its `commit` (the full hash of the last commit on its branch)"),
        "{text}"
    );
    assert!(!text.contains("`repo` (`host/owner/name`)"), "{text}");

    let nothing = talk.call(
        "task_note",
        json!({ "action": "add", "task": task, "body": "Second one",
                "record": { "kind": "pr", "stage": "open", "title": "Second" } }),
    );
    let text = texted(&nothing);
    assert!(
        text.contains("Send its `repo` (`host/owner/name`) and `commit` (the full hash"),
        "{text}"
    );

    let full = talk.call(
        "task_note",
        json!({ "action": "add", "task": task, "body": "Third one",
                "record": { "kind": "pr", "stage": "open", "url": "https://github.com/o/r/pull/10", "commit": NOWHERE } }),
    );
    assert!(
        !texted(&full).contains("with this record's `ref` once you have them"),
        "{full}"
    );
}
