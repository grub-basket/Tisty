use super::*;
use tisty_core::event::DeviceId;
use tisty_core::model::RecordStage;
use ulid::Ulid;

fn standing_of(said: Said) -> Read {
    Read::only(Standing {
        said,
        dirty_in: None,
    })
}

// A folder whose origin names the repo, so it is found; it holds no repository git could read.
fn reader(cache: &std::path::Path) -> Reader {
    let folder = cache.join("known");
    std::fs::create_dir_all(folder.join(".git")).unwrap();
    std::fs::write(
        folder.join(".git").join("config"),
        "[remote \"origin\"]\n\turl = https://github.com/o/r.git\n",
    )
    .unwrap();
    tisty_core::local_git::remember(cache, "github.com/o/r", &folder).unwrap();
    unknown_reader(cache)
}

fn unknown_reader(cache: &std::path::Path) -> Reader {
    Reader {
        cache: cache.to_path_buf(),
        deadline: Instant::now() + Duration::from_secs(20),
        left: RECORDS_READ,
        explained: BTreeSet::new(),
    }
}

fn pr(repo: Option<&str>, branch: Option<&str>, stage: RecordStage) -> Record {
    Record {
        id: Ulid::generate(),
        step: None,
        kind: RecordKind::Pr,
        title: "A pull request".into(),
        url: None,
        stage,
        why: None,
        repo: repo.map(str::to_string),
        branch: branch.map(str::to_string),
        commit: None,
        at: jiff::Timestamp::now(),
        by: DeviceId("dev_me".into()),
        via: None,
    }
}

fn read_of(looked: Option<Looked>) -> Standing {
    match looked {
        Some(Looked::Read(read)) => read.standing,
        other => panic!("expected a reading, got {other:?}"),
    }
}

fn unread_of(looked: Option<Looked>) -> Unread {
    match looked {
        Some(Looked::Unread(unread)) => unread,
        other => panic!("expected an unread, got {other:?}"),
    }
}

fn asked(repo: &str, branch: &str) -> Asked {
    Asked {
        repo: Some(repo.into()),
        branch: Some(branch.into()),
        ..Asked::default()
    }
}

#[test]
fn each_said_has_its_words_and_its_kept_form() {
    let cases = [
        (
            Said::NotPushed(2),
            "on this computer: 2 commit(s) not pushed",
            json!({ "said": "not_pushed", "commits": 2 }),
        ),
        (
            Said::Merged,
            "merged into main",
            json!({ "said": "merged" }),
        ),
        (
            Said::Gone,
            "gone from the remote: probably merged or closed",
            json!({ "said": "gone" }),
        ),
        (Said::Pushed, "pushed", json!({ "said": "pushed" })),
        (
            Said::Renamed("feat/y".into()),
            "the branch is now named feat/y",
            json!({ "said": "renamed", "branch": "feat/y" }),
        ),
        (
            Said::Unchecked,
            "not checked",
            json!({ "said": "unchecked" }),
        ),
    ];
    for (said, words, kept_as) in cases {
        let read = standing_of(said.clone());
        assert_eq!(label(&read), words, "{said:?}");
        assert_eq!(kept(&read), kept_as, "{said:?}");
    }
}

#[test]
fn a_dirty_worktree_is_added_to_the_label_and_to_what_is_kept() {
    let read = Read::only(Standing {
        said: Said::Pushed,
        dirty_in: Some(PathBuf::from("wt")),
    });
    assert_eq!(
        label(&read),
        "pushed; uncommitted changes in the worktree wt"
    );
    assert_eq!(kept(&read)["dirty_in"], "wt");
}

#[test]
fn only_unpushed_commits_or_a_dirty_worktree_are_left_here() {
    for said in [Said::Merged, Said::Gone, Said::Pushed, Said::Unchecked] {
        assert!(!left_here(&standing_of(said)));
    }
    assert!(left_here(&standing_of(Said::NotPushed(1))));
    assert!(left_here(&Read::only(Standing {
        said: Said::Pushed,
        dirty_in: Some(PathBuf::from("wt")),
    })));
}

#[test]
fn a_record_with_nothing_to_look_at_is_not_read_and_one_without_a_repo_says_so() {
    let cache = tempfile::tempdir().unwrap();
    let mut reader = reader(cache.path());
    assert_eq!(
        reader.record(&pr(None, Some("feat/x"), RecordStage::Open)),
        Some(Looked::Unread(Unread::NoRepo))
    );
    assert!(reader.read(&Asked::default()).is_none());
    assert_eq!(reader.left, RECORDS_READ, "nothing was spent on them");
}

#[test]
fn a_repo_with_nothing_to_look_at_is_not_read() {
    let cache = tempfile::tempdir().unwrap();
    let mut reader = reader(cache.path());
    let nothing = Asked {
        repo: Some("github.com/o/r".into()),
        ..Asked::default()
    };
    assert!(reader.read(&nothing).is_none());
}

#[test]
fn only_open_pull_request_records_are_read() {
    let cache = tempfile::tempdir().unwrap();
    let mut reader = reader(cache.path());
    let merged = pr(Some("github.com/o/r"), Some("feat/x"), RecordStage::Merged);
    assert!(reader.record(&merged).is_none());
    let mut issue = pr(Some("github.com/o/r"), Some("feat/x"), RecordStage::Open);
    issue.kind = RecordKind::Issue;
    assert!(reader.record(&issue).is_none());
    let open = pr(Some("github.com/o/r"), Some("feat/x"), RecordStage::Open);
    assert!(matches!(reader.record(&open), Some(Looked::Read(_))));
}

#[test]
fn a_repo_whose_folder_is_unknown_is_not_read_and_spends_nothing() {
    let cache = tempfile::tempdir().unwrap();
    let mut reader = unknown_reader(cache.path());
    let looked = reader.read(&asked("github.com/o/r", "feat/x"));
    assert_eq!(unread_of(looked), Unread::NoFolder("github.com/o/r".into()));
    assert_eq!(reader.left, RECORDS_READ);
}

#[test]
fn a_known_folder_git_cannot_read_is_unchecked() {
    let cache = tempfile::tempdir().unwrap();
    let read = read_of(reader(cache.path()).read(&asked("github.com/o/r", "feat/x")));
    assert_eq!(read.said, Said::Unchecked);
    assert_eq!(read.dirty_in, None);
}

#[test]
fn the_reader_stops_after_three_records() {
    let cache = tempfile::tempdir().unwrap();
    let mut reader = reader(cache.path());
    for _ in 0..3 {
        read_of(reader.read(&asked("github.com/o/r", "feat/x")));
    }
    let fourth = reader.read(&asked("github.com/o/r", "feat/x"));
    assert_eq!(unread_of(fourth), Unread::Allowance);
}

#[test]
fn a_reader_past_its_deadline_reads_nothing_but_unchecked() {
    let cache = tempfile::tempdir().unwrap();
    let mut reader = reader(cache.path());
    reader.deadline = Instant::now();
    std::thread::sleep(Duration::from_millis(5));
    let read = read_of(reader.read(&asked("github.com/o/r", "feat/x")));
    assert_eq!(read.said, Said::Unchecked);
}

#[test]
fn the_repo_comes_from_the_url_before_the_record_s_own() {
    let cache = tempfile::tempdir().unwrap();
    let mut reader = reader(cache.path());
    let by_url = Asked {
        url: Some("https://github.com/o/r/pull/7".into()),
        ..Asked::default()
    };
    assert_eq!(read_of(reader.read(&by_url)).said, Said::Unchecked);
}

#[test]
fn a_task_warned_once_is_known_as_warned() {
    let task = Ulid::generate();
    assert!(!warned_before(task));
    warned(task);
    assert!(warned_before(task));
    assert!(!warned_before(Ulid::generate()));
}

#[test]
fn added_puts_the_line_in_the_text_the_said_and_the_git_key() {
    let answer = json!({
        "content": [{ "type": "text", "text": "Noted." }],
        "structuredContent": { "said": "Noted." },
    });
    let answer = added(answer, " Git: pushed.", json!({ "said": "pushed" }));
    assert_eq!(answer["content"][0]["text"], "Noted. Git: pushed.");
    assert_eq!(answer["structuredContent"]["said"], "Noted. Git: pushed.");
    assert_eq!(answer["structuredContent"]["git"]["said"], "pushed");
}

#[test]
fn each_unread_has_its_words_and_its_kept_form() {
    let cases = [
        (
            Unread::NoFolder("github.com/o/r".into()),
            "no folder known on this computer for github.com/o/r",
            json!({ "said": "not_read", "why": "no_folder", "repo": "github.com/o/r" }),
        ),
        (
            Unread::NoRepo,
            "the record names no `repo`, and no `url` names one",
            json!({ "said": "not_read", "why": "no_repo" }),
        ),
        (
            Unread::Allowance,
            "3 records are read per answer",
            json!({ "said": "not_read", "why": "allowance" }),
        ),
    ];
    for (unread, words, kept_as) in cases {
        assert_eq!(unread.why(), words, "{unread:?}");
        assert_eq!(unread.kept(), kept_as, "{unread:?}");
        assert!(!unread.way().is_empty());
    }
}

#[test]
fn a_reason_is_said_once_per_answer_and_then_it_is_bare() {
    let cache = tempfile::tempdir().unwrap();
    let mut reader = unknown_reader(cache.path());
    let no_folder = Unread::NoFolder("github.com/o/r".into());
    assert_eq!(
        reader.unread_label(&no_folder),
        "not read: no folder known on this computer for github.com/o/r"
    );
    assert_eq!(reader.unread_label(&no_folder), "not read");
    assert_eq!(
        reader.unread_label(&Unread::NoRepo),
        "not read: the record names no `repo`, and no `url` names one",
        "another reason is said in full once"
    );
    assert_eq!(reader.unread_label(&Unread::NoRepo), "not read");
}

#[test]
fn an_unread_line_keeps_its_reason_and_does_not_count_as_read() {
    let cache = tempfile::tempdir().unwrap();
    let mut reader = unknown_reader(cache.path());
    let open = pr(Some("github.com/o/r"), Some("feat/x"), RecordStage::Open);
    let (mut said, mut kept) = (String::new(), json!({}));

    assert!(!reader.on_line(&open, &mut said, &mut kept));
    assert_eq!(
        said,
        " — git: not read: no folder known on this computer for github.com/o/r"
    );
    assert_eq!(
        kept["git"],
        json!({ "said": "not_read", "why": "no_folder", "repo": "github.com/o/r" })
    );

    let (mut again, mut kept_again) = (String::new(), json!({}));
    assert!(!reader.on_line(&open, &mut again, &mut kept_again));
    assert_eq!(again, " — git: not read");
    assert_eq!(kept_again["git"], json!({ "said": "not_read" }));
}

#[test]
fn a_read_line_still_counts_as_read() {
    let cache = tempfile::tempdir().unwrap();
    let mut reader = reader(cache.path());
    let open = pr(Some("github.com/o/r"), Some("feat/x"), RecordStage::Open);
    let (mut said, mut kept) = (String::new(), json!({}));
    assert!(reader.on_line(&open, &mut said, &mut kept));
    assert!(said.starts_with(" — git: "), "{said}");
    assert_eq!(kept["git"]["said"], "unchecked");
}

#[test]
fn unread_said_groups_the_names_by_reason() {
    let (no_folder, no_repo) = (Unread::NoFolder("github.com/o/r".into()), Unread::NoRepo);
    let said = unread_said(vec![
        ("PR a (1)".into(), &no_folder),
        ("PR b (2)".into(), &no_repo),
        ("PR c (3)".into(), &no_folder),
    ]);
    assert!(said.starts_with(" Git was not read for "), "{said}");
    assert!(
        said.contains("PR a (1), PR c (3) (no folder known on this computer for github.com/o/r)"),
        "{said}"
    );
    assert!(
        said.contains("PR b (2) (the record names no `repo`, and no `url` names one)"),
        "{said}"
    );
    assert!(said.contains("this is not refused for it"), "{said}");
    assert!(
        said.contains(no_folder.way()) && said.contains(no_repo.way()),
        "{said}"
    );
}

#[test]
fn unread_said_names_five_of_a_reason_and_counts_the_rest() {
    let no_folder = Unread::NoFolder("github.com/o/r".into());
    let said = unread_said((0..7).map(|n| (format!("PR {n}"), &no_folder)).collect());
    assert!(said.contains("PR 4, and 2 more (no folder known"), "{said}");
    assert!(!said.contains("PR 5"), "{said}");
}

#[test]
fn filed_says_why_an_unread_pr_was_not_read() {
    let home = tempfile::tempdir().unwrap();
    let paths = Paths::new(home.path().join("data"), home.path().join("config"));
    let answer = json!({
        "content": [{ "type": "text", "text": "Noted." }],
        "structuredContent": { "said": "Noted." },
    });
    let done = filed(
        &paths,
        Some(asked("github.com/o/r", "feat/x")),
        answer.clone(),
    );
    assert!(
        texted_of(&done).contains("Git: not read: no folder known"),
        "{done}"
    );
    assert_eq!(done["structuredContent"]["git"]["why"], "no_folder");
    assert_eq!(filed(&paths, None, answer.clone()), answer);
}

fn texted_of(answer: &Value) -> &str {
    answer["content"][0]["text"].as_str().unwrap()
}

const HASH: &str = "0123456789abcdef0123456789abcdef01234567";

fn with_commit(at: CommitAt) -> Read {
    Read {
        commit: Some((HASH.to_string(), at)),
        ..standing_of(Said::Pushed)
    }
}

#[test]
fn a_commit_the_clone_lacks_or_only_this_computer_has_is_in_the_label_and_what_is_kept() {
    let missing = with_commit(CommitAt::Missing);
    assert_eq!(
        label(&missing),
        "pushed; its commit `0123456` is not in this clone"
    );
    assert_eq!(
        kept(&missing),
        json!({ "said": "pushed", "commit": "missing" })
    );

    let local = with_commit(CommitAt::OnlyHere);
    assert_eq!(
        label(&local),
        "pushed; its commit `0123456` is only on this computer"
    );
    assert_eq!(
        kept(&local),
        json!({ "said": "pushed", "commit": "only_here" })
    );
}

#[test]
fn a_commit_on_a_remote_or_unchecked_says_nothing_more() {
    for at in [CommitAt::Remote, CommitAt::Unchecked] {
        let read = with_commit(at);
        assert_eq!(label(&read), "pushed", "{at:?}");
        assert_eq!(kept(&read), json!({ "said": "pushed" }), "{at:?}");
    }
    assert_eq!(commit_place(CommitAt::Remote), None);
}

#[test]
fn a_commit_is_shortened_to_seven_characters_and_a_short_one_stays_whole() {
    assert_eq!(short(HASH), "0123456");
    assert_eq!(short("abc"), "abc");
}

#[test]
fn a_commit_is_held_the_first_time_only_and_per_task_and_commit() {
    let (one, other) = (Ulid::generate(), Ulid::generate());
    assert!(!held_before(one, "aaaaaaa"));
    assert!(held_before(one, "aaaaaaa"));
    assert!(!held_before(one, "bbbbbbb"), "another commit is held again");
    assert!(!held_before(other, "aaaaaaa"), "another task is held again");
    assert!(held_before(other, "aaaaaaa"));
}

#[test]
fn a_reader_with_a_record_commit_asks_where_the_commit_is() {
    let cache = tempfile::tempdir().unwrap();
    let mut with = asked("github.com/o/r", "feat/x");
    with.commit = Some(HASH.into());
    match reader(cache.path()).read(&with) {
        Some(Looked::Read(read)) => {
            assert_eq!(read.commit, Some((HASH.to_string(), CommitAt::Unchecked)));
        }
        other => panic!("expected a reading, got {other:?}"),
    }
}
