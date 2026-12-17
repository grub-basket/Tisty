use super::*;
use std::process::Command;

fn git_in(at: &Path, args: &[&str]) {
    let out = Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
        .args(["-c", "commit.gpgsign=false"])
        .args(args)
        .current_dir(at)
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}: {out:?}");
}

fn repo_with_commit() -> (tempfile::TempDir, String) {
    let dir = tempfile::tempdir().unwrap();
    git_in(dir.path(), &["init", "-q", "-b", "main"]);
    git_in(
        dir.path(),
        &["commit", "-q", "--allow-empty", "-m", "first"],
    );
    let said = ran(dir.path(), &["rev-parse", "HEAD"]).unwrap();
    (dir, said.said.trim().to_string())
}

#[test]
fn a_reader_within_the_cap_is_kept_whole_and_not_cut() {
    let (kept, cut) = drained(std::io::repeat(b'x').take(SAID_AT_MOST as u64)).unwrap();
    assert_eq!(kept.len(), SAID_AT_MOST);
    assert!(!cut);
}

#[test]
fn a_reader_past_the_cap_keeps_only_the_cap_and_says_it_was_cut() {
    let (kept, cut) = drained(std::io::repeat(b'x').take(SAID_AT_MOST as u64 + 1_000)).unwrap();
    assert_eq!(kept.len(), SAID_AT_MOST);
    assert!(cut);
}

#[test]
fn a_small_reader_is_kept_as_it_came() {
    let (kept, cut) = drained(&b"hello"[..]).unwrap();
    assert_eq!(kept, b"hello");
    assert!(!cut);
}

#[test]
fn a_failing_reader_gives_nothing() {
    struct Broken;
    impl Read for Broken {
        fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
            Err(std::io::Error::other("broken"))
        }
    }
    assert!(drained(Broken).is_none());
}

#[test]
fn git_outside_a_repo_ends_with_a_non_zero_code() {
    let dir = tempfile::tempdir().unwrap();
    let got = ran(dir.path(), &["rev-parse", "--git-dir"]).unwrap();
    assert!(!got.fine());
    assert_ne!(got.code, Some(0));
    assert!(got.code.is_some());
}

#[test]
fn git_that_works_is_fine_and_says_what_it_printed() {
    let dir = tempfile::tempdir().unwrap();
    let got = ran(dir.path(), &["--version"]).unwrap();
    assert!(got.fine());
    assert!(got.said.starts_with("git version"));
    assert!(!got.cut);
}

#[test]
fn only_four_to_sixty_four_hex_digits_are_a_hash() {
    assert!(is_hash("abcd"));
    assert!(is_hash(&"A1".repeat(32)));
    assert!(!is_hash("abc"));
    assert!(!is_hash(&"a".repeat(65)));
    assert!(!is_hash("zzzz"));
    assert!(!is_hash("--all"));
    assert!(!is_hash(""));
}

#[test]
fn a_commit_that_exists_is_found() {
    let (dir, hash) = repo_with_commit();
    assert_eq!(has_commit(dir.path(), &hash), Some(true));
    assert_eq!(has_commit(dir.path(), &hash[..8]), Some(true));
}

#[test]
fn a_commit_that_does_not_exist_is_not_found() {
    let (dir, _) = repo_with_commit();
    assert_eq!(has_commit(dir.path(), "deadbeefdeadbeef"), Some(false));
}

#[test]
fn something_that_is_not_a_hash_or_a_folder_without_a_repo_is_unknown() {
    let (dir, _) = repo_with_commit();
    assert_eq!(has_commit(dir.path(), "main"), None);
    let outside = tempfile::tempdir().unwrap();
    assert_eq!(has_commit(outside.path(), "deadbeef"), None);
}

#[test]
fn a_wait_asked_is_kept_between_the_person_s_own_and_a_minute() {
    assert_eq!(asked_wait(None), WAITED_AT_MOST);
    assert_eq!(asked_wait(Some("soon")), WAITED_AT_MOST);
    assert_eq!(asked_wait(Some("1")), WAITED_AT_MOST);
    assert_eq!(asked_wait(Some(" 20000 ")), Duration::from_secs(20));
    assert_eq!(asked_wait(Some("999999999")), Duration::from_secs(60));
}

use std::path::PathBuf;
use std::time::UNIX_EPOCH;

fn fwd(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

fn isolated(args: &[&str], at: &Path, global: &Path) -> std::process::Output {
    let out = Command::new("git")
        .env("GIT_CONFIG_GLOBAL", global)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
        .args([
            "-c",
            "commit.gpgsign=false",
            "-c",
            "protocol.file.allow=always",
        ])
        .args(args)
        .current_dir(at)
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}: {out:?}");
    out
}

struct Fixture {
    repo: tempfile::TempDir,
    out: tempfile::TempDir,
    marker: PathBuf,
    global: PathBuf,
}

impl Fixture {
    fn new() -> Fixture {
        let repo = tempfile::tempdir().unwrap();
        let out = tempfile::tempdir().unwrap();
        let global = out.path().join("no-global-gitconfig");
        let marker = out.path().join("marker");
        isolated(&["init", "-q", "-b", "main"], repo.path(), &global);
        std::fs::write(repo.path().join("a.txt"), "one\n").unwrap();
        isolated(&["add", "a.txt"], repo.path(), &global);
        isolated(&["commit", "-q", "-m", "first"], repo.path(), &global);
        Fixture {
            repo,
            out,
            marker,
            global,
        }
    }

    fn at(&self) -> &Path {
        self.repo.path()
    }

    fn git(&self, args: &[&str]) {
        isolated(args, self.at(), &self.global);
    }

    fn program(&self) -> String {
        format!("echo ran >\"{}\"; cat", fwd(&self.marker))
    }

    fn assign(&self, driver: &str) {
        let info = self.at().join(".git/info");
        std::fs::create_dir_all(&info).unwrap();
        std::fs::write(info.join("attributes"), format!("* filter={driver}\n")).unwrap();
    }

    fn touch(&self, secs: u64) {
        touch_file(&self.at().join("a.txt"), secs);
    }

    fn ran_marker(&self) -> bool {
        self.marker.exists()
    }

    fn control(&self) {
        isolated(&["status", "--porcelain"], self.at(), &self.global);
        assert!(self.ran_marker(), "git itself never ran the program");
        std::fs::remove_file(&self.marker).unwrap();
    }

    fn status(&self) -> Ran {
        let got = ran_with(
            self.at(),
            &["status", "--porcelain"],
            &[
                ("GIT_CONFIG_GLOBAL", self.global.as_os_str()),
                ("GIT_CONFIG_NOSYSTEM", OsStr::new("1")),
            ],
        )
        .unwrap();
        assert!(!self.ran_marker(), "the runner started the program");
        assert!(got.fine(), "{got:?}");
        got
    }
}

fn touch_file(path: &Path, secs: u64) {
    let file = std::fs::File::options().write(true).open(path).unwrap();
    file.set_modified(UNIX_EPOCH + Duration::from_secs(secs))
        .unwrap();
}

#[test]
fn a_monitor_the_repo_names_is_never_run_by_status() {
    let fx = Fixture::new();
    fx.git(&[
        "config",
        "core.fsmonitor",
        &format!("echo ran >\"{}\"", fwd(&fx.marker)),
    ]);
    fx.control();
    fx.status();
}

#[test]
fn a_clean_filter_the_repo_names_is_never_run_by_status() {
    let fx = Fixture::new();
    fx.assign("evil");
    fx.git(&["config", "filter.evil.clean", &fx.program()]);
    fx.touch(1_000_000_000);
    fx.control();
    fx.touch(1_100_000_000);
    assert_eq!(fx.status().said, "");
}

#[test]
fn a_required_filter_the_repo_names_does_not_make_status_fail() {
    let fx = Fixture::new();
    fx.assign("evil");
    fx.git(&["config", "filter.evil.clean", &fx.program()]);
    fx.git(&["config", "filter.evil.required", "true"]);
    fx.touch(1_000_000_000);
    fx.control();
    fx.touch(1_100_000_000);
    assert_eq!(fx.status().said, "");
}

#[test]
fn a_filter_the_repo_includes_from_another_file_is_blanked_too() {
    let fx = Fixture::new();
    fx.assign("inc");
    std::fs::write(
        fx.at().join(".git/extra.cfg"),
        format!("[filter \"inc\"]\n\tclean = {}\n", fx.program()),
    )
    .unwrap();
    fx.git(&["config", "include.path", "extra.cfg"]);
    fx.touch(1_000_000_000);
    fx.control();
    fx.touch(1_100_000_000);
    assert_eq!(fx.status().said, "");
}

#[test]
fn a_filter_from_the_persons_global_config_keeps_running() {
    let mut fx = Fixture::new();
    fx.global = fx.out.path().join("global-gitconfig");
    std::fs::write(
        &fx.global,
        format!("[filter \"g\"]\n\tclean = {}\n", fx.program()),
    )
    .unwrap();
    fx.assign("g");
    fx.touch(1_000_000_000);
    fx.control();
    fx.touch(1_100_000_000);
    let got = ran_with(
        fx.at(),
        &["status", "--porcelain"],
        &[
            ("GIT_CONFIG_GLOBAL", fx.global.as_os_str()),
            ("GIT_CONFIG_NOSYSTEM", OsStr::new("1")),
        ],
    )
    .unwrap();
    assert!(got.fine(), "{got:?}");
    assert!(fx.ran_marker());
}

#[test]
fn a_submodule_never_runs_its_own_monitor_or_filter_under_status() {
    let fx = Fixture::new();
    let lib = tempfile::tempdir().unwrap();
    isolated(&["init", "-q", "-b", "main"], lib.path(), &fx.global);
    std::fs::write(lib.path().join("b.txt"), "two\n").unwrap();
    isolated(&["add", "b.txt"], lib.path(), &fx.global);
    isolated(&["commit", "-q", "-m", "lib"], lib.path(), &fx.global);
    fx.git(&["submodule", "add", "-q", &fwd(lib.path()), "sub"]);
    fx.git(&["commit", "-q", "-m", "sub"]);
    let sub = fx.at().join("sub");
    let filtered = fx.out.path().join("filtered");
    let monitor = format!("echo ran >\"{}\"", fwd(&fx.marker));
    let filter = format!("echo ran >\"{}\"; cat", fwd(&filtered));
    isolated(&["config", "core.fsmonitor", &monitor], &sub, &fx.global);
    isolated(&["config", "filter.evil.clean", &filter], &sub, &fx.global);
    let path = isolated(
        &["rev-parse", "--git-path", "info/attributes"],
        &sub,
        &fx.global,
    );
    let attributes = sub.join(String::from_utf8_lossy(&path.stdout).trim());
    std::fs::create_dir_all(attributes.parent().unwrap()).unwrap();
    std::fs::write(&attributes, "* filter=evil\n").unwrap();
    touch_file(&sub.join("b.txt"), 1_000_000_000);
    fx.control();
    let _ = std::fs::remove_file(&filtered);
    touch_file(&sub.join("b.txt"), 1_100_000_000);
    fx.status();
    assert!(!filtered.exists(), "the submodule's filter ran");
}

#[test]
fn a_filter_name_git_cannot_be_told_to_blank_means_no_reading_at_all() {
    let fx = Fixture::new();
    fx.git(&["config", "filter.a=b.clean", "cat"]);
    assert_eq!(ran(fx.at(), &["status"]), None);
}

#[test]
fn a_verb_that_only_reads_objects_still_works_with_such_a_filter_name() {
    let fx = Fixture::new();
    fx.git(&["config", "filter.a=b.clean", "cat"]);
    assert!(ran(fx.at(), &["rev-parse", "HEAD"]).unwrap().fine());
}

#[test]
fn the_verb_is_found_past_config_and_directory_options_and_flags() {
    assert_eq!(verb_at(&["status"]), Some(0));
    assert_eq!(
        verb_at(&["-c", "a=b", "--no-optional-locks", "status", "--porcelain"]),
        Some(3)
    );
    assert_eq!(verb_at(&["-C", "x", "log"]), Some(2));
    assert_eq!(verb_at(&["--version"]), None);
    assert_eq!(verb_at(&[]), None);
    assert_eq!(verb_at(&["--git-dir", "x", "status"]), Some(2));
    assert_eq!(verb_at(&["--git-dir=x", "status"]), Some(1));
}

#[test]
fn a_driver_the_repo_repeats_unchanged_from_the_persons_config_keeps_running() {
    let mut fx = Fixture::new();
    fx.global = fx.out.path().join("global-gitconfig");
    let file = fx.global.to_string_lossy().into_owned();
    fx.git(&["config", "--file", &file, "filter.g.clean", &fx.program()]);
    fx.git(&["config", "filter.g.clean", &fx.program()]);
    fx.assign("g");
    fx.touch(1_000_000_000);
    fx.control();
    fx.touch(1_100_000_000);
    let got = ran_with(
        fx.at(),
        &["status", "--porcelain"],
        &[
            ("GIT_CONFIG_GLOBAL", fx.global.as_os_str()),
            ("GIT_CONFIG_NOSYSTEM", OsStr::new("1")),
        ],
    )
    .unwrap();
    assert!(got.fine(), "{got:?}");
    assert!(fx.ran_marker());
}

#[test]
fn a_repo_that_overrides_the_persons_driver_is_blanked() {
    let mut fx = Fixture::new();
    fx.global = fx.out.path().join("global-gitconfig");
    std::fs::write(&fx.global, "[filter \"g\"]\n\tclean = cat\n").unwrap();
    fx.git(&["config", "filter.g.clean", &fx.program()]);
    fx.assign("g");
    fx.touch(1_000_000_000);
    fx.control();
    fx.touch(1_100_000_000);
    assert_eq!(fx.status().said, "");
}
