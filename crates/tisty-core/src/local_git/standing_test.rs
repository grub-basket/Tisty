use super::*;
use std::time::Duration;

// Pushes go to a bare repo in a temp folder: the person's own git hooks and config stay out of it.
fn git_in(at: &Path, args: &[&str]) -> String {
    let out = std::process::Command::new("git")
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

struct Fixture {
    tmp: tempfile::TempDir,
    work: PathBuf,
    origin: PathBuf,
}

impl Fixture {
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
            &["remote", "add", "origin", origin.to_str().unwrap()],
        );
        let me = Self { tmp, work, origin };
        me.commit("a.txt", "one\n", "first");
        me.git(&["push", "-q", "-u", "origin", "main"]);
        me.git(&["remote", "set-head", "origin", "main"]);
        me
    }

    fn git(&self, args: &[&str]) -> String {
        git_in(&self.work, args)
    }

    fn commit(&self, file: &str, text: &str, subject: &str) -> String {
        std::fs::write(self.work.join(file), text).unwrap();
        self.git(&["add", "-A"]);
        self.git(&["commit", "-q", "-m", subject]);
        self.git(&["rev-parse", "HEAD"])
    }

    fn feature(&self) -> String {
        self.git(&["switch", "-q", "-c", "feat/x"]);
        self.commit("b.txt", "b\n", "add b");
        self.commit("c.txt", "c\n", "add c")
    }

    fn pushed_feature(&self) -> String {
        let tip = self.feature();
        self.git(&["push", "-q", "-u", "origin", "feat/x"]);
        tip
    }

    fn standing(
        &self,
        branch: Option<&str>,
        commit: Option<&str>,
        number: Option<u64>,
    ) -> Standing {
        standing(&self.work, branch, commit, number, soon())
    }

    fn said(&self, branch: &str) -> Said {
        self.standing(Some(branch), None, None).said
    }
}

fn soon() -> Instant {
    Instant::now() + Duration::from_secs(20)
}

fn same(left: &Path, right: &Path) -> bool {
    left.canonicalize().unwrap() == right.canonicalize().unwrap()
}

#[test]
fn a_pushed_branch_is_pushed() {
    let fx = Fixture::new();
    fx.pushed_feature();
    let read = fx.standing(Some("feat/x"), None, None);
    assert_eq!(read.said, Said::Pushed);
    assert_eq!(read.dirty_in, None);
}

#[test]
fn commits_made_after_the_push_are_counted_as_not_pushed() {
    let fx = Fixture::new();
    fx.pushed_feature();
    fx.commit("d.txt", "d\n", "add d");
    fx.commit("e.txt", "e\n", "add e");
    assert_eq!(fx.said("feat/x"), Said::NotPushed(2));
}

#[test]
fn a_branch_never_pushed_counts_its_commits_off_the_base() {
    let fx = Fixture::new();
    fx.feature();
    assert_eq!(fx.said("feat/x"), Said::NotPushed(2));
}

#[test]
fn a_branch_merged_into_main_is_merged() {
    let fx = Fixture::new();
    fx.pushed_feature();
    fx.git(&["switch", "-q", "main"]);
    fx.git(&["merge", "-q", "--no-ff", "-m", "merge feat/x", "feat/x"]);
    fx.git(&["push", "-q", "origin", "main"]);
    assert_eq!(fx.said("feat/x"), Said::Merged);
}

#[test]
fn a_squash_merge_is_known_by_its_number_and_only_by_it() {
    let fx = Fixture::new();
    fx.pushed_feature();
    fx.git(&["switch", "-q", "main"]);
    fx.git(&["merge", "-q", "--squash", "feat/x"]);
    fx.git(&["commit", "-q", "-m", "add b and c (#7)"]);
    fx.git(&["push", "-q", "origin", "main"]);

    assert_eq!(
        fx.standing(Some("feat/x"), None, Some(7)).said,
        Said::Merged
    );
    assert_eq!(fx.standing(Some("feat/x"), None, None).said, Said::Pushed);
    assert_eq!(
        fx.standing(Some("feat/x"), None, Some(8)).said,
        Said::Pushed
    );
}

#[test]
fn a_branch_deleted_on_the_remote_is_gone_once_fetched_with_prune() {
    let fx = Fixture::new();
    fx.pushed_feature();
    git_in(&fx.origin, &["branch", "-q", "-D", "feat/x"]);
    assert_eq!(fx.said("feat/x"), Said::Pushed, "not known before fetching");
    fx.git(&["fetch", "-q", "--prune", "origin"]);
    assert_eq!(fx.said("feat/x"), Said::Gone);
}

#[test]
fn a_renamed_branch_is_found_by_its_commit() {
    let fx = Fixture::new();
    let tip = fx.feature();
    fx.git(&["branch", "-m", "feat/x", "feat/y"]);
    assert_eq!(
        fx.standing(Some("feat/x"), Some(&tip), None).said,
        Said::Renamed("feat/y".into())
    );
}

#[test]
fn a_missing_branch_whose_commit_is_in_main_is_merged() {
    let fx = Fixture::new();
    let tip = fx.feature();
    fx.git(&["switch", "-q", "main"]);
    fx.git(&["merge", "-q", "--ff-only", "feat/x"]);
    fx.git(&["push", "-q", "origin", "main"]);
    fx.git(&["branch", "-q", "-D", "feat/x"]);
    assert_eq!(
        fx.standing(Some("feat/x"), Some(&tip), None).said,
        Said::Merged
    );
}

#[test]
fn a_branch_with_no_commits_of_its_own_is_not_called_merged() {
    let fx = Fixture::new();
    fx.git(&["branch", "empty"]);
    assert_eq!(fx.said("empty"), Said::Unchecked);
}

#[test]
fn a_name_and_a_commit_nobody_knows_stay_unchecked() {
    let fx = Fixture::new();
    fx.feature();
    let unknown = "0123456789abcdef0123456789abcdef01234567";
    assert_eq!(
        fx.standing(Some("nope/x"), Some(unknown), None).said,
        Said::Unchecked
    );
    assert_eq!(
        fx.standing(Some("nope/x"), None, None).said,
        Said::Unchecked
    );
    assert_eq!(fx.standing(None, None, None).said, Said::Unchecked);
}

#[test]
fn a_branch_checked_out_in_a_worktree_with_uncommitted_files_says_where() {
    let fx = Fixture::new();
    fx.pushed_feature();
    fx.git(&["switch", "-q", "main"]);
    let tree = fx.tmp.path().join("tree");
    fx.git(&["worktree", "add", "-q", tree.to_str().unwrap(), "feat/x"]);

    let clean = fx.standing(Some("feat/x"), None, None);
    assert_eq!(clean.dirty_in, None);

    std::fs::write(tree.join("loose.txt"), "not committed\n").unwrap();
    let read = fx.standing(Some("feat/x"), None, None);
    assert_eq!(read.said, Said::Pushed);
    assert!(same(read.dirty_in.as_deref().unwrap(), &tree), "{read:?}");
}

#[test]
fn a_branch_checked_out_in_the_main_checkout_is_dirty_there() {
    let fx = Fixture::new();
    fx.pushed_feature();
    std::fs::write(fx.work.join("loose.txt"), "not committed\n").unwrap();
    let read = fx.standing(Some("feat/x"), None, None);
    assert!(
        same(read.dirty_in.as_deref().unwrap(), &fx.work),
        "{read:?}"
    );
}

#[test]
fn a_worktree_maps_to_its_main_checkout_and_reads_the_same() {
    let fx = Fixture::new();
    fx.pushed_feature();
    fx.git(&["switch", "-q", "main"]);
    let tree = fx.tmp.path().join("tree");
    fx.git(&["worktree", "add", "-q", tree.to_str().unwrap(), "feat/x"]);

    assert!(same(&checkout_of(&tree), &fx.work));
    assert!(same(&checkout_of(&fx.work), &fx.work));
    let from_tree = standing(&tree, Some("feat/x"), None, None, soon());
    assert_eq!(from_tree.said, Said::Pushed);
}

#[test]
fn a_folder_that_is_not_a_repo_is_its_own_checkout_and_unchecked() {
    let tmp = tempfile::tempdir().unwrap();
    assert_eq!(checkout_of(tmp.path()), tmp.path());
    let read = standing(tmp.path(), Some("feat/x"), None, None, soon());
    assert_eq!(read.said, Said::Unchecked);
}

#[test]
fn a_deadline_already_passed_leaves_it_unchecked() {
    let fx = Fixture::new();
    fx.pushed_feature();
    let passed = Instant::now();
    std::thread::sleep(Duration::from_millis(20));
    let read = standing(&fx.work, Some("feat/x"), None, None, passed);
    assert_eq!(read.said, Said::Unchecked);
    assert_eq!(read.dirty_in, None);
}

#[test]
fn a_hash_the_clone_does_not_have_is_missing() {
    let fx = Fixture::new();
    let nowhere = "0123456789abcdef0123456789abcdef01234567";
    assert_eq!(commit_at(&fx.work, nowhere, soon()), CommitAt::Missing);
}

#[test]
fn a_commit_on_no_remote_branch_is_only_here() {
    let fx = Fixture::new();
    let tip = fx.feature();
    assert_eq!(commit_at(&fx.work, &tip, soon()), CommitAt::OnlyHere);
}

#[test]
fn a_commit_on_a_remote_branch_is_remote_and_stays_so_after_the_branch_moves_on() {
    let fx = Fixture::new();
    let tip = fx.pushed_feature();
    assert_eq!(commit_at(&fx.work, &tip, soon()), CommitAt::Remote);
    let next = fx.commit("d.txt", "d\n", "add d");
    assert_eq!(commit_at(&fx.work, &next, soon()), CommitAt::OnlyHere);
    assert_eq!(commit_at(&fx.work, &tip, soon()), CommitAt::Remote);
}

#[test]
fn a_commit_given_in_short_form_is_found_too() {
    let fx = Fixture::new();
    let tip = fx.pushed_feature();
    assert_eq!(commit_at(&fx.work, &tip[..8], soon()), CommitAt::Remote);
}

#[test]
fn what_is_no_hash_or_cannot_be_read_is_unchecked() {
    let fx = Fixture::new();
    assert_eq!(commit_at(&fx.work, "feat/x", soon()), CommitAt::Unchecked);
    assert_eq!(commit_at(&fx.work, "", soon()), CommitAt::Unchecked);
    assert_eq!(commit_at(&fx.work, "--all", soon()), CommitAt::Unchecked);
    let tmp = tempfile::tempdir().unwrap();
    let hash = "0123456789abcdef0123456789abcdef01234567";
    assert_eq!(commit_at(tmp.path(), hash, soon()), CommitAt::Unchecked);
    let passed = Instant::now();
    std::thread::sleep(Duration::from_millis(20));
    assert_eq!(commit_at(&fx.work, hash, passed), CommitAt::Unchecked);
}
