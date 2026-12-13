use super::*;

const REPO: &str = "github.com/acme/tool";

fn config_of(origin: Option<&str>) -> String {
    match origin {
        Some(url) => format!("[remote \"origin\"]\n\turl = {url}\n"),
        None => "[core]\n\tbare = false\n".to_string(),
    }
}

fn repo_at(origin: Option<&str>) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join(".git")).unwrap();
    std::fs::write(dir.path().join(".git").join("config"), config_of(origin)).unwrap();
    dir
}

fn tool() -> tempfile::TempDir {
    repo_at(Some("https://github.com/acme/tool.git"))
}

fn same(left: &[PathBuf], right: &[&Path]) -> bool {
    left.len() == right.len()
        && left
            .iter()
            .zip(right)
            .all(|(one, other)| as_written(one) == as_written(other))
}

#[test]
fn a_normalized_repo_name_is_a_repo() {
    assert!(is_repo("github.com/a/b"));
    assert!(is_repo(REPO));
}

#[test]
fn anything_not_already_normalized_is_not_a_repo() {
    assert!(!is_repo("GitHub.com/a/b"));
    assert!(!is_repo("github.com/a/B"));
    assert!(!is_repo("github.com/a/b.git"));
    assert!(!is_repo("github.com:443/a/b"));
    assert!(!is_repo("user@github.com/a/b"));
    assert!(!is_repo("https://github.com/a/b"));
    assert!(!is_repo(""));
}

#[test]
fn nothing_is_known_before_anything_is_remembered() {
    let cache = tempfile::tempdir().unwrap();
    assert!(folders(cache.path(), REPO).is_empty());
    assert_eq!(found(cache.path(), REPO), None);
}

#[test]
fn a_remembered_folder_is_listed_for_its_repo_only() {
    let cache = tempfile::tempdir().unwrap();
    let dir = tool();
    remember(cache.path(), REPO, dir.path()).unwrap();
    assert!(same(&folders(cache.path(), REPO), &[dir.path()]));
    assert!(folders(cache.path(), "github.com/acme/other").is_empty());
}

#[test]
fn a_name_that_is_not_a_repo_is_not_remembered() {
    let cache = tempfile::tempdir().unwrap();
    let dir = tool();
    remember(cache.path(), "Github.com/Acme/Tool", dir.path()).unwrap();
    assert!(!cache.path().join(FILE).exists());
}

#[test]
fn remembering_a_folder_again_moves_it_first_without_repeating_it() {
    let cache = tempfile::tempdir().unwrap();
    let (one, two) = (tool(), tool());
    remember(cache.path(), REPO, one.path()).unwrap();
    remember(cache.path(), REPO, two.path()).unwrap();
    remember(cache.path(), REPO, one.path()).unwrap();
    assert!(same(
        &folders(cache.path(), REPO),
        &[one.path(), two.path()]
    ));
}

#[test]
fn the_latest_remembered_folder_is_first_and_only_the_most_recent_are_kept() {
    let cache = tempfile::tempdir().unwrap();
    let dirs: Vec<_> = (0..FOLDERS_AT_MOST + 2).map(|_| tool()).collect();
    for dir in &dirs {
        remember(cache.path(), REPO, dir.path()).unwrap();
    }
    let kept = folders(cache.path(), REPO);
    assert_eq!(kept.len(), FOLDERS_AT_MOST);
    assert_eq!(
        as_written(&kept[0]),
        as_written(dirs.last().unwrap().path())
    );
    assert!(
        !kept
            .iter()
            .any(|one| as_written(one) == as_written(dirs[0].path()))
    );
}

#[test]
fn only_the_most_recent_repos_are_kept() {
    let cache = tempfile::tempdir().unwrap();
    let dir = tool();
    for at in 0..REPOS_AT_MOST + 5 {
        remember(cache.path(), &format!("github.com/o/r{at}"), dir.path()).unwrap();
    }
    assert!(folders(cache.path(), "github.com/o/r0").is_empty());
    assert!(folders(cache.path(), "github.com/o/r4").is_empty());
    assert!(!folders(cache.path(), "github.com/o/r5").is_empty());
    let last = format!("github.com/o/r{}", REPOS_AT_MOST + 4);
    assert!(!folders(cache.path(), &last).is_empty());
}

#[test]
fn repos_remembered_at_the_same_time_by_several_threads_are_all_kept() {
    let cache = tempfile::tempdir().unwrap();
    let dir = tool();
    let all = 6;
    let start = std::sync::Barrier::new(all);

    std::thread::scope(|scope| {
        for at in 0..all {
            let (cache, dir, start) = (cache.path(), dir.path(), &start);
            scope.spawn(move || {
                start.wait();
                remember(cache, &format!("github.com/o/r{at}"), dir).unwrap();
            });
        }
    });

    for at in 0..all {
        let repo = format!("github.com/o/r{at}");
        assert!(!folders(cache.path(), &repo).is_empty(), "{repo}");
    }
}

#[test]
fn found_gives_the_first_folder_whose_origin_still_says_so() {
    let cache = tempfile::tempdir().unwrap();
    let dir = tool();
    remember(cache.path(), REPO, dir.path()).unwrap();
    assert_eq!(found(cache.path(), REPO).as_deref(), Some(dir.path()));
}

#[test]
fn found_passes_over_a_folder_that_no_longer_exists() {
    let cache = tempfile::tempdir().unwrap();
    let kept = tool();
    let gone = tool();
    let gone_at = gone.path().to_path_buf();
    remember(cache.path(), REPO, kept.path()).unwrap();
    remember(cache.path(), REPO, &gone_at).unwrap();
    drop(gone);
    assert!(!gone_at.exists());
    assert_eq!(found(cache.path(), REPO).as_deref(), Some(kept.path()));
}

#[test]
fn found_passes_over_a_folder_whose_origin_changed() {
    let cache = tempfile::tempdir().unwrap();
    let kept = tool();
    let moved = tool();
    remember(cache.path(), REPO, kept.path()).unwrap();
    remember(cache.path(), REPO, moved.path()).unwrap();
    std::fs::write(
        moved.path().join(".git").join("config"),
        config_of(Some("https://github.com/acme/else")),
    )
    .unwrap();
    assert_eq!(found(cache.path(), REPO).as_deref(), Some(kept.path()));
    std::fs::write(kept.path().join(".git").join("config"), config_of(None)).unwrap();
    assert_eq!(found(cache.path(), REPO), None);
}

#[test]
fn found_gives_nothing_for_a_name_that_is_not_a_repo() {
    let cache = tempfile::tempdir().unwrap();
    assert_eq!(found(cache.path(), "Github.com/Acme/Tool"), None);
}

#[test]
fn choosing_from_a_subfolder_keeps_the_repo_root() {
    let cache = tempfile::tempdir().unwrap();
    let dir = tool();
    let inner = dir.path().join("src").join("deep");
    std::fs::create_dir_all(&inner).unwrap();
    let got = choose(cache.path(), REPO, &inner).unwrap();
    assert_eq!(got, Chosen::Kept(dir.path().to_path_buf()));
    assert!(same(&folders(cache.path(), REPO), &[dir.path()]));
    assert_eq!(found(cache.path(), REPO).as_deref(), Some(dir.path()));
}

#[test]
fn choosing_a_repo_with_another_origin_says_which_and_saves_nothing() {
    let cache = tempfile::tempdir().unwrap();
    let dir = repo_at(Some("https://github.com/acme/else"));
    let got = choose(cache.path(), REPO, dir.path()).unwrap();
    assert_eq!(got, Chosen::Other(Some("github.com/acme/else".to_string())));
    assert!(folders(cache.path(), REPO).is_empty());
    assert!(!cache.path().join(FILE).exists());
}

#[test]
fn choosing_a_repo_without_an_origin_says_none_and_saves_nothing() {
    let cache = tempfile::tempdir().unwrap();
    let dir = repo_at(None);
    let got = choose(cache.path(), REPO, dir.path()).unwrap();
    assert_eq!(got, Chosen::Other(None));
    assert!(folders(cache.path(), REPO).is_empty());
}

#[test]
fn choosing_a_folder_that_is_not_in_a_repo_says_so_and_saves_nothing() {
    let cache = tempfile::tempdir().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let got = choose(cache.path(), REPO, dir.path()).unwrap();
    assert_eq!(got, Chosen::NoRepo);
    assert!(folders(cache.path(), REPO).is_empty());
}

#[test]
fn choosing_for_a_name_that_is_not_a_repo_saves_nothing() {
    let cache = tempfile::tempdir().unwrap();
    let dir = tool();
    let got = choose(cache.path(), "github.com/acme/tool.git", dir.path()).unwrap();
    assert!(matches!(got, Chosen::Other(_)));
    assert!(!cache.path().join(FILE).exists());
}

#[test]
fn a_corrupt_index_reads_as_empty_and_is_rewritten_on_remember() {
    let cache = tempfile::tempdir().unwrap();
    let dir = tool();
    std::fs::write(cache.path().join(FILE), "{ not json").unwrap();
    assert!(folders(cache.path(), REPO).is_empty());
    remember(cache.path(), REPO, dir.path()).unwrap();
    assert!(same(&folders(cache.path(), REPO), &[dir.path()]));
    let said = std::fs::read(cache.path().join(FILE)).unwrap();
    assert!(serde_json::from_slice::<serde_json::Value>(&said).is_ok());
}

#[test]
fn an_index_of_another_version_reads_as_empty() {
    let cache = tempfile::tempdir().unwrap();
    std::fs::write(
        cache.path().join(FILE),
        r#"{"version":99,"repos":[{"repo":"github.com/acme/tool","folders":["/x"]}]}"#,
    )
    .unwrap();
    assert!(folders(cache.path(), REPO).is_empty());
}

const NEWER: &str = r#"{"version":2,"repos":[{"repo":"github.com/acme/tool","folders":["/x"]}]}"#;

#[test]
fn an_index_of_a_newer_version_is_left_byte_identical_by_remember() {
    let cache = tempfile::tempdir().unwrap();
    let dir = tool();
    std::fs::write(cache.path().join(FILE), NEWER).unwrap();
    remember(cache.path(), REPO, dir.path()).unwrap();
    assert_eq!(
        std::fs::read_to_string(cache.path().join(FILE)).unwrap(),
        NEWER
    );
    assert!(folders(cache.path(), REPO).is_empty());
}

#[test]
fn an_index_of_a_newer_version_is_left_byte_identical_by_choose_which_still_keeps() {
    let cache = tempfile::tempdir().unwrap();
    let dir = tool();
    std::fs::write(cache.path().join(FILE), NEWER).unwrap();
    let got = choose(cache.path(), REPO, dir.path()).unwrap();
    assert_eq!(got, Chosen::Kept(dir.path().to_path_buf()));
    assert_eq!(
        std::fs::read_to_string(cache.path().join(FILE)).unwrap(),
        NEWER
    );
}

#[test]
fn an_unknown_or_invalid_repo_has_no_denied_folder() {
    let cache = tempfile::tempdir().unwrap();
    assert_eq!(denied_in(cache.path(), REPO), None);
    assert_eq!(denied_in(cache.path(), "not a repo"), None);
}

#[test]
fn a_readable_remembered_folder_is_not_denied() {
    let cache = tempfile::tempdir().unwrap();
    let dir = tool();
    remember(cache.path(), REPO, dir.path()).unwrap();
    assert_eq!(denied_in(cache.path(), REPO), None);
}

#[test]
fn a_plain_folder_is_still_no_repo() {
    let cache = tempfile::tempdir().unwrap();
    let plain = tempfile::tempdir().unwrap();
    assert_eq!(
        choose(cache.path(), REPO, plain.path()).unwrap(),
        Chosen::NoRepo
    );
}

fn git_in(at: &Path, args: &[&str]) {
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
}

#[test]
fn a_clone_with_the_repo_s_origin_is_learned_as_itself() {
    let cache = tempfile::tempdir().unwrap();
    let dir = tool();

    let kept = learned(cache.path(), REPO, dir.path()).unwrap();

    assert_eq!(as_written(&kept), as_written(dir.path()));
    assert!(same(&folders(cache.path(), REPO), &[dir.path()]));
}

#[test]
fn a_worktree_is_learned_as_the_checkout_it_hangs_from() {
    let cache = tempfile::tempdir().unwrap();
    let tmp = tempfile::tempdir().unwrap();
    let work = tmp.path().join("work");
    std::fs::create_dir_all(&work).unwrap();
    git_in(&work, &["init", "-q", "-b", "main"]);
    git_in(
        &work,
        &[
            "remote",
            "add",
            "origin",
            "https://github.com/acme/tool.git",
        ],
    );
    git_in(&work, &["commit", "-q", "--allow-empty", "-m", "first"]);
    let tree = tmp.path().join("tree");
    git_in(
        &work,
        &["worktree", "add", "-q", "-b", "wt", tree.to_str().unwrap()],
    );

    let kept = learned(cache.path(), REPO, &tree).unwrap();

    assert!(as_written(&kept) == as_written(&work), "{kept:?}");
    let listed = folders(cache.path(), REPO);
    assert!(same(&listed, &[work.as_path()]), "{listed:?}");
}

#[test]
fn a_clone_of_another_origin_or_an_invalid_repo_learns_nothing() {
    let cache = tempfile::tempdir().unwrap();
    let dir = tool();
    assert_eq!(
        learned(cache.path(), "github.com/acme/other", dir.path()),
        None
    );
    assert_eq!(
        learned(cache.path(), "Github.com/Acme/Tool", dir.path()),
        None
    );
    let without_origin = repo_at(None);
    assert_eq!(learned(cache.path(), REPO, without_origin.path()), None);
    assert!(!cache.path().join(FILE).exists());
}
