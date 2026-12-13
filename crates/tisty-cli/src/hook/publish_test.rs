use super::*;
use crate::hook::command::published;
use crate::hook::world::{a_repo, git};

const URL: &str = "https://github.com/owner/repo/pull/7";

struct Place {
    tmp: tempfile::TempDir,
    repo: PathBuf,
}

fn place(branch: &str) -> Place {
    let tmp = tempfile::tempdir().unwrap();
    let repo = tmp.path().join("repo");
    a_repo(&repo, branch);
    Place { tmp, repo }
}

fn out(said: &str) -> Answer {
    Answer {
        failed: false,
        out: Some(said.to_string()),
    }
}

fn nothing() -> Answer {
    Answer::default()
}

fn read_in(at: &Path, command: &str, answer: &Answer) -> Vec<Read> {
    read(&published(command), &at.display().to_string(), answer)
}

fn one(at: &Path, command: &str, answer: &Answer) -> Seen {
    let mut all = read_in(at, command, answer);
    assert_eq!(all.len(), 1, "{command}");
    all.remove(0).seen
}

#[test]
fn a_push_with_no_branch_named_takes_the_branch_of_head_and_its_full_commit() {
    let here = place("feat/x");

    let seen = one(&here.repo, "git push", &nothing());

    assert_eq!(seen.did, Did::Pushed);
    assert_eq!(seen.branch.as_deref(), Some("feat/x"));
    assert_eq!(seen.repo.as_deref(), Some("github.com/owner/repo"));
    let commit = seen.commit.unwrap();
    assert_eq!(commit.len(), 40);
    assert_eq!(commit, git(&here.repo, &["rev-parse", "HEAD"]));
    assert!(!seen.main_line);
}

#[test]
fn a_push_of_head_to_another_branch_reads_the_commit_of_head() {
    let here = place("feat/x");
    git(&here.repo, &["branch", "other"]);
    git(
        &here.repo,
        &["commit", "-q", "--allow-empty", "-m", "second"],
    );

    let seen = one(&here.repo, "git push origin HEAD:feat/y", &nothing());

    assert_eq!(seen.branch.as_deref(), Some("feat/y"));
    assert_eq!(
        seen.commit.unwrap(),
        git(&here.repo, &["rev-parse", "HEAD"])
    );
}

#[test]
fn a_push_of_a_named_branch_reads_that_branch_s_commit() {
    let here = place("feat/x");
    let first = git(&here.repo, &["rev-parse", "HEAD"]);
    git(
        &here.repo,
        &["commit", "-q", "--allow-empty", "-m", "second"],
    );

    let seen = one(&here.repo, "git push origin feat/x", &nothing());
    git(&here.repo, &["checkout", "-q", "-b", "later"]);
    git(&here.repo, &["branch", "old", &first]);
    let old = one(&here.repo, "git push origin old", &nothing());

    assert_eq!(
        seen.commit.unwrap(),
        git(&here.repo, &["rev-parse", "feat/x"])
    );
    assert_eq!(old.commit.unwrap(), first);
}

#[test]
fn a_push_from_a_source_to_another_name_reads_the_source() {
    let here = place("feat/x");
    let tip = git(&here.repo, &["rev-parse", "HEAD"]);
    git(&here.repo, &["checkout", "-q", "-b", "scratch"]);
    git(
        &here.repo,
        &["commit", "-q", "--allow-empty", "-m", "second"],
    );

    let seen = one(
        &here.repo,
        "git push origin +feat/x:refs/heads/shipped",
        &nothing(),
    );

    assert_eq!(seen.branch.as_deref(), Some("shipped"));
    assert_eq!(seen.commit.unwrap(), tip);
}

#[test]
fn the_folder_comes_from_dash_c_or_cd_and_not_from_where_the_hook_ran() {
    let here = place("feat/x");
    let elsewhere = tempfile::tempdir().unwrap();
    let cwd = elsewhere.path();
    let repo = here.repo.display().to_string();

    let by_c = one(cwd, &format!("git -C \"{repo}\" push"), &nothing());
    let by_cd = one(cwd, &format!("cd \"{repo}\" && git push"), &nothing());
    let relative = one(here.tmp.path(), "cd repo && git push", &nothing());

    for seen in [by_c, by_cd, relative] {
        assert_eq!(seen.branch.as_deref(), Some("feat/x"));
        assert_eq!(seen.repo.as_deref(), Some("github.com/owner/repo"));
    }
}

#[test]
fn a_lost_folder_gives_no_repo_and_no_guessed_branch() {
    let here = place("feat/x");

    let seen = one(&here.repo, "cd $WORK && git push", &nothing());

    assert_eq!(seen.repo, None);
    assert_eq!(seen.branch, None);
    assert_eq!(seen.commit, None);
}

#[test]
fn a_push_to_a_remote_other_than_origin_gives_no_repo() {
    let here = place("feat/x");

    let seen = one(&here.repo, "git push fork feat/x", &nothing());
    let origin = one(&here.repo, "git push origin feat/x", &nothing());

    assert_eq!(seen.repo, None);
    assert_eq!(origin.repo.as_deref(), Some("github.com/owner/repo"));
}

#[test]
fn a_tag_pushed_by_name_is_dropped() {
    let here = place("feat/x");
    git(&here.repo, &["tag", "-a", "-m", "m", "v1"]);

    assert!(read_in(&here.repo, "git push origin v1", &nothing()).is_empty());
    assert_eq!(
        read_in(&here.repo, "git push origin feat/x", &nothing()).len(),
        1
    );
}

#[test]
fn a_push_of_every_branch_guesses_no_branch() {
    let here = place("feat/x");

    let seen = one(&here.repo, "git push --all", &nothing());

    assert_eq!(seen.branch, None);
    assert_eq!(seen.commit, None);
}

#[test]
fn the_url_of_a_pull_request_opened_is_read_from_stdout() {
    let here = place("feat/x");

    let seen = one(
        &here.repo,
        "gh pr create --fill",
        &out(&format!("Creating pull request\n{URL}\n")),
    );

    assert_eq!(seen.did, Did::Opened);
    assert_eq!(seen.url.as_deref(), Some(URL));
    assert_eq!(seen.repo.as_deref(), Some("github.com/owner/repo"));
    assert_eq!(seen.branch.as_deref(), Some("feat/x"));
    assert_eq!(seen.commit.unwrap().len(), 40);
}

#[test]
fn a_url_that_is_only_in_stderr_is_never_read() {
    let here = place("feat/x");
    let heard = Answer {
        failed: false,
        out: None,
    };

    let seen = one(&here.repo, "gh pr create --fill", &heard);
    let plain = one(&here.repo, "gh pr create --fill", &out("done\n"));

    assert_eq!(seen.url, None);
    assert_eq!(plain.url, None);
}

#[test]
fn an_address_that_is_not_a_pull_request_is_not_taken_for_one() {
    let here = place("feat/x");

    let seen = one(
        &here.repo,
        "gh pr create --fill",
        &out("https://github.com/owner/repo/issues/7\nhttps://github.com/owner/repo/pull/8"),
    );

    assert_eq!(
        seen.url.as_deref(),
        Some("https://github.com/owner/repo/pull/8")
    );
    assert_eq!(
        one(
            &here.repo,
            "gh pr create",
            &out("https://github.com/owner/repo/issues/7")
        )
        .url,
        None
    );
}

#[test]
fn a_failed_answer_gives_nothing() {
    let here = place("feat/x");
    let failed = Answer {
        failed: true,
        out: Some(URL.into()),
    };

    for command in ["git push", "gh pr create --fill", "gh pr merge 12"] {
        assert!(
            read_in(&here.repo, command, &failed).is_empty(),
            "{command}"
        );
    }
}

#[test]
fn a_merge_by_number_builds_its_url_from_origin() {
    let here = place("feat/x");

    let seen = one(&here.repo, "gh pr merge 12 --squash", &nothing());

    assert_eq!(seen.did, Did::Merged);
    assert_eq!(
        seen.url.as_deref(),
        Some("https://github.com/owner/repo/pull/12")
    );
    assert_eq!(seen.repo.as_deref(), Some("github.com/owner/repo"));
}

#[test]
fn a_merge_by_number_in_a_repo_named_with_dash_r_builds_its_url_from_it() {
    let elsewhere = tempfile::tempdir().unwrap();

    let seen = one(elsewhere.path(), "gh -R other/thing pr merge 3", &nothing());

    assert_eq!(
        seen.url.as_deref(),
        Some("https://github.com/other/thing/pull/3")
    );
    assert_eq!(seen.repo.as_deref(), Some("github.com/other/thing"));
}

#[test]
fn a_merge_by_url_takes_its_repo_from_the_url() {
    let elsewhere = tempfile::tempdir().unwrap();

    let seen = one(
        elsewhere.path(),
        &format!("gh pr merge {URL} --squash"),
        &nothing(),
    );

    assert_eq!(seen.url.as_deref(), Some(URL));
    assert_eq!(seen.repo.as_deref(), Some("github.com/owner/repo"));
}

#[test]
fn a_merge_with_nothing_named_takes_the_branch_of_head() {
    let here = place("feat/x");

    let seen = one(&here.repo, "gh pr merge --squash", &nothing());

    assert_eq!(seen.url, None);
    assert_eq!(seen.branch.as_deref(), Some("feat/x"));
}

#[test]
fn a_merge_with_nothing_named_run_after_going_back_to_main_names_no_branch() {
    let here = place("main");

    let merged = one(&here.repo, "gh pr merge -d", &nothing());
    let pushed = one(&here.repo, "git push", &nothing());

    assert_eq!(merged.branch, None);
    assert_eq!(pushed.branch.as_deref(), Some("main"));
}

#[test]
fn a_merge_of_a_number_names_no_branch_and_no_commit() {
    let here = place("feat/x");

    let seen = one(&here.repo, "gh pr merge 12", &nothing());

    assert_eq!(seen.branch, None);
    assert_eq!(seen.commit, None);
}

#[test]
fn arming_a_merge_by_number_is_armed_with_its_url() {
    let here = place("feat/x");

    let seen = one(&here.repo, "gh pr merge 12 --auto --squash", &nothing());

    assert_eq!(seen.did, Did::Armed);
    assert_eq!(
        seen.url.as_deref(),
        Some("https://github.com/owner/repo/pull/12")
    );
}

#[test]
fn a_push_of_the_default_branch_of_origin_is_the_main_line() {
    let here = place("trunk");
    git(
        &here.repo,
        &[
            "symbolic-ref",
            "refs/remotes/origin/HEAD",
            "refs/remotes/origin/trunk",
        ],
    );

    let seen = one(&here.repo, "git push origin trunk", &nothing());

    assert!(seen.main_line);
}

#[test]
fn without_origin_head_only_main_or_master_are_the_main_line() {
    for (branch, expected) in [("main", true), ("master", true), ("trunk", false)] {
        let here = place(branch);

        let seen = one(&here.repo, "git push", &nothing());

        assert_eq!(seen.main_line, expected, "{branch}");
    }
}

#[test]
fn a_branch_that_is_not_origin_s_default_is_not_the_main_line_even_when_called_main() {
    let here = place("main");
    git(
        &here.repo,
        &[
            "symbolic-ref",
            "refs/remotes/origin/HEAD",
            "refs/remotes/origin/trunk",
        ],
    );

    assert!(!one(&here.repo, "git push origin main", &nothing()).main_line);
}

#[test]
fn only_a_push_can_be_the_main_line() {
    let here = place("main");

    assert!(!one(&here.repo, "gh pr create", &nothing()).main_line);
}

#[test]
fn a_folder_that_is_no_repo_reads_what_the_command_names_and_nothing_more() {
    let bare = tempfile::tempdir().unwrap();

    let seen = one(bare.path(), "git push", &nothing());

    assert_eq!((seen.repo, seen.branch, seen.commit), (None, None, None));
}

fn same(a: &Path, b: &Path) -> bool {
    a.canonicalize().ok() == b.canonicalize().ok()
}

#[test]
fn a_repo_is_remembered_only_for_its_own_origin() {
    let here = place("feat/x");
    let cache = tempfile::tempdir().unwrap();

    remembered(cache.path(), "github.com/other/thing", &here.repo);
    assert!(tisty_core::local_git::folders(cache.path(), "github.com/other/thing").is_empty());

    remembered(cache.path(), "github.com/owner/repo", &here.repo);
    let kept = tisty_core::local_git::folders(cache.path(), "github.com/owner/repo");
    assert_eq!(kept.len(), 1);
    assert!(same(&kept[0], &here.repo));
}

#[test]
fn a_worktree_is_remembered_as_the_checkout_it_hangs_from() {
    let here = place("feat/x");
    let aside = here.tmp.path().join("aside");
    git(
        &here.repo,
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            "wt",
            &aside.display().to_string(),
        ],
    );
    let cache = tempfile::tempdir().unwrap();

    remembered(cache.path(), "github.com/owner/repo", &aside);

    let kept = tisty_core::local_git::folders(cache.path(), "github.com/owner/repo");
    assert_eq!(kept.len(), 1);
    assert!(same(&kept[0], &here.repo), "{kept:?}");
}

#[test]
fn the_url_of_a_pull_request_opened_is_the_last_one_printed() {
    let here = place("feat/x");
    let earlier = "https://github.com/owner/repo/pull/3";

    let seen = one(
        &here.repo,
        "gh pr view 3 --json url -q .url && gh pr create --fill",
        &out(&format!("{earlier}\n{URL}\n")),
    );

    assert_eq!(seen.url.as_deref(), Some(URL));
}

#[test]
fn a_push_naming_no_remote_says_no_repo_when_its_branch_pushes_to_a_fork() {
    let here = place("feat/x");
    let plain = one(&here.repo, "git push", &nothing());
    git(&here.repo, &["config", "branch.feat/x.remote", "fork"]);

    let forked = one(&here.repo, "git push", &nothing());

    assert_eq!(plain.repo.as_deref(), Some("github.com/owner/repo"));
    assert_eq!(forked.repo, None);
}

#[test]
fn a_push_naming_no_remote_follows_push_default_over_the_remote_of_its_branch() {
    let here = place("feat/x");
    git(&here.repo, &["config", "branch.feat/x.remote", "origin"]);
    git(&here.repo, &["config", "remote.pushDefault", "fork"]);

    let forked = one(&here.repo, "git push", &nothing());

    assert_eq!(forked.repo, None);
}

#[test]
fn a_push_remote_of_the_branch_wins_over_push_default() {
    let here = place("feat/x");
    git(&here.repo, &["config", "remote.pushDefault", "fork"]);
    git(
        &here.repo,
        &["config", "branch.feat/x.pushRemote", "origin"],
    );

    let seen = one(&here.repo, "git push", &nothing());

    assert_eq!(seen.repo.as_deref(), Some("github.com/owner/repo"));
}

fn note(cwd: &Path, record: serde_json::Value, refused: bool) -> Vec<u8> {
    serde_json::json!({
        "cwd": cwd.display().to_string(),
        "tool_name": "mcp__tisty__task_note",
        "tool_input": { "task": "x", "body": "y", "record": record },
        "tool_response": { "isError": refused, "content": [] },
    })
    .to_string()
    .into_bytes()
}

#[test]
fn a_record_written_from_its_clone_leaves_the_checkout() {
    let here = place("feat/x");
    let cache = tempfile::tempdir().unwrap();
    let raw = note(
        &here.repo,
        serde_json::json!({ "kind": "pr", "url": URL }),
        false,
    );

    on_record(cache.path(), "task_note", &raw);

    let kept = tisty_core::local_git::folders(cache.path(), "github.com/owner/repo");
    assert_eq!(kept.len(), 1);
    assert!(same(&kept[0], &here.repo));
}

#[test]
fn a_record_written_from_a_worktree_leaves_the_checkout_it_hangs_from() {
    let here = place("feat/x");
    let aside = here.tmp.path().join("aside");
    git(
        &here.repo,
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            "wt",
            &aside.display().to_string(),
        ],
    );
    let cache = tempfile::tempdir().unwrap();
    let raw = note(
        &aside,
        serde_json::json!({ "repo": "github.com/owner/repo" }),
        false,
    );

    on_record(cache.path(), "task_note", &raw);

    let kept = tisty_core::local_git::folders(cache.path(), "github.com/owner/repo");
    assert_eq!(kept.len(), 1);
    assert!(same(&kept[0], &here.repo), "{kept:?}");
}

#[test]
fn a_record_of_another_origin_a_refused_call_or_another_tool_leaves_nothing() {
    let here = place("feat/x");
    let cache = tempfile::tempdir().unwrap();
    let other = note(
        &here.repo,
        serde_json::json!({ "repo": "github.com/other/thing" }),
        false,
    );
    on_record(cache.path(), "task_note", &other);
    let refused = note(
        &here.repo,
        serde_json::json!({ "repo": "github.com/owner/repo" }),
        true,
    );
    on_record(cache.path(), "task_note", &refused);
    let ok = note(
        &here.repo,
        serde_json::json!({ "repo": "github.com/owner/repo" }),
        false,
    );
    on_record(cache.path(), "task_create", &ok);
    let nowhere = note(
        &here.tmp.path().join("missing"),
        serde_json::json!({ "repo": "github.com/owner/repo" }),
        false,
    );
    on_record(cache.path(), "task_note", &nowhere);
    let bare = tempfile::tempdir().unwrap();
    let outside = note(
        bare.path(),
        serde_json::json!({ "repo": "github.com/owner/repo" }),
        false,
    );
    on_record(cache.path(), "task_note", &outside);

    assert!(!cache.path().join("repos.json").exists());
}
