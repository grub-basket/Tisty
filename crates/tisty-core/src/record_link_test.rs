use super::*;

fn seen(url: &str) -> (Option<String>, Option<u64>) {
    let link = read(url).unwrap();
    (link.repo, link.number)
}

fn said(repo: &str, number: u64) -> (Option<String>, Option<u64>) {
    (Some(repo.into()), Some(number))
}

#[test]
fn a_pull_request_link_says_its_repo_and_number() {
    let link = read("https://github.com/Owner/Repo/pull/12").unwrap();
    assert_eq!(link.repo.as_deref(), Some("github.com/owner/repo"));
    assert_eq!(link.number, Some(12));
}

#[test]
fn a_github_issue_says_its_repo_and_number() {
    assert_eq!(
        seen("https://github.com/owner/repo/issues/7"),
        said("github.com/owner/repo", 7)
    );
}

#[test]
fn a_gitea_pull_request_is_read_from_pulls() {
    assert_eq!(
        seen("https://gitea.example.org/owner/repo/pulls/3"),
        said("gitea.example.org/owner/repo", 3)
    );
}

#[test]
fn a_gitlab_merge_request_and_issue_in_a_subgroup_are_read_without_the_dash() {
    assert_eq!(
        seen("https://gitlab.com/group/sub/repo/-/merge_requests/9"),
        said("gitlab.com/group/sub/repo", 9)
    );
    assert_eq!(
        seen("https://gitlab.com/group/sub/repo/-/issues/4"),
        said("gitlab.com/group/sub/repo", 4)
    );
}

#[test]
fn a_bitbucket_pull_request_is_read_from_pull_requests() {
    assert_eq!(
        seen("https://bitbucket.org/owner/repo/pull-requests/21"),
        said("bitbucket.org/owner/repo", 21)
    );
}

#[test]
fn user_info_port_query_and_fragment_are_left_out() {
    assert_eq!(
        seen("https://user:secret@GitHub.com:8443/Owner/Repo/pull/5?tab=files#diff"),
        said("github.com/owner/repo", 5)
    );
}

#[test]
fn http_links_are_read_too() {
    assert_eq!(
        seen("http://git.local/o/r/pull/1"),
        said("git.local/o/r", 1)
    );
}

#[test]
fn a_link_that_is_not_a_web_one_is_no_link() {
    assert!(read("file:///C:/Users/someone/repo").is_none());
    assert!(read(r"C:\Users\someone\repo").is_none());
    assert!(read("/home/someone/repo").is_none());
    assert!(read("git@github.com:owner/repo.git").is_none());
    assert!(read("ssh://git@github.com/owner/repo.git").is_none());
    assert!(!is_web("file:///x"));
    assert!(is_web("https://example.com"));
}

#[test]
fn a_link_with_no_marker_reads_with_no_repo() {
    let link = read("https://github.com/owner/repo").unwrap();
    assert_eq!((link.repo, link.number), (None, None));
    assert_eq!(repo_of("https://github.com/owner/repo"), None);
    assert_eq!(
        repo_of("https://github.com/owner/repo/pull/1").as_deref(),
        Some("github.com/owner/repo")
    );
}

#[test]
fn the_same_pull_request_is_the_same_record_however_it_is_written() {
    let task = TaskId::from_parts(1, 1);
    let plain = record_id(task, "https://github.com/owner/repo/pull/12");

    for other in [
        "https://github.com/owner/repo/pull/12/",
        "https://github.com/owner/repo/pull/12?tab=files",
        "https://github.com/owner/repo/pull/12#issuecomment-1",
        "https://GitHub.com/Owner/Repo/pull/12",
        "  https://github.com/owner/repo/pull/12  ",
    ] {
        assert_eq!(plain, record_id(task, other), "{other}");
    }
}

#[test]
fn an_issue_and_a_pull_request_of_the_same_number_are_two_records() {
    let task = TaskId::from_parts(1, 1);
    assert_ne!(
        record_id(task, "https://github.com/owner/repo/issues/12"),
        record_id(task, "https://github.com/owner/repo/pull/12")
    );
}

#[test]
fn the_same_link_on_two_tasks_is_two_records() {
    let url = "https://github.com/owner/repo/pull/12";
    assert_ne!(
        record_id(TaskId::from_parts(1, 1), url),
        record_id(TaskId::from_parts(1, 2), url)
    );
}

#[test]
fn a_link_with_no_number_is_a_record_by_its_whole_text() {
    let task = TaskId::from_parts(1, 1);
    assert_eq!(
        record_id(task, "https://example.com/x/"),
        record_id(task, "https://example.com/x")
    );
    assert_ne!(
        record_id(task, "https://example.com/x"),
        record_id(task, "https://example.com/y")
    );
}

#[test]
fn a_full_commit_is_forty_or_sixty_four_hex_digits() {
    assert!(is_full_commit(&"a".repeat(40)));
    assert!(is_full_commit(&"0F".repeat(32)));
    assert!(!is_full_commit("abc1234"));
    assert!(!is_full_commit(&"g".repeat(40)));
    assert!(!is_full_commit(&"a".repeat(41)));
    assert!(!is_full_commit(""));
}

#[test]
fn a_repo_is_named_by_host_owner_and_name_in_lowercase() {
    assert_eq!(
        repo_named("GitHub.com/Owner/Repo").as_deref(),
        Some("github.com/owner/repo")
    );
    assert_eq!(
        repo_named("gitlab.com/group/sub/repo").as_deref(),
        Some("gitlab.com/group/sub/repo")
    );
}

#[test]
fn a_repo_named_by_its_web_address_loses_the_scheme_the_slash_and_the_git() {
    for said in [
        "https://github.com/owner/repo",
        "http://github.com/owner/repo/",
        "https://github.com/owner/repo.git",
        "  github.com/owner/repo.git/  ",
    ] {
        assert_eq!(
            repo_named(said).as_deref(),
            Some("github.com/owner/repo"),
            "{said}"
        );
    }
}

#[test]
fn a_repo_that_is_a_local_path_or_not_whole_is_refused() {
    for said in [
        "",
        "owner/repo",
        "github.com/owner",
        "/home/someone/repo",
        r"C:\Users\someone\repo",
        "file:///C:/Users/someone/repo",
        "git@github.com:owner/repo.git",
        "github.com/../repo",
        "github.com/owner/..",
        "localhost/owner/repo",
        "github.com/ow ner/repo",
    ] {
        assert_eq!(repo_named(said), None, "{said:?}");
    }
}

#[test]
fn a_drive_letter_is_no_web_host() {
    assert!(!is_web("https://C:/Users/someone/repo"));
    assert!(is_web("https://github.com:443/owner/repo/pull/1"));
}

#[test]
fn the_same_branch_of_the_same_repo_is_one_record_on_a_task() {
    let task = TaskId::from_parts(1, 1);
    assert_eq!(
        branch_record_id(task, "github.com/o/r", "feat/x"),
        branch_record_id(task, "github.com/o/r", "feat/x")
    );
    assert_ne!(
        branch_record_id(task, "github.com/o/r", "feat/x"),
        branch_record_id(task, "github.com/o/r", "feat/y")
    );
}

#[test]
fn a_branch_and_a_pull_request_never_share_an_id() {
    let task = TaskId::from_parts(1, 1);
    assert_ne!(
        branch_record_id(task, "github.com/o/r", "pull/5"),
        record_id(task, "https://github.com/o/r/branch/pull/5")
    );
}

#[test]
fn a_repo_segment_with_a_space_is_no_repo() {
    assert!(repo_of("https://github.com/o/my%20r/pull/1").is_some());
    assert_eq!(repo_of("https://github.com/o/my r/pull/1"), None);
}

#[test]
fn a_link_with_a_user_or_a_secret_in_it_is_not_kept() {
    assert!(keepable("https://github.com/owner/repo/pull/5"));
    assert!(keepable(
        "https://gitlab.com/group/sub/repo/-/merge_requests/7"
    ));
    assert!(!keepable(
        "https://user:ghp_secret@github.com/owner/repo/pull/5"
    ));
    assert!(!keepable("https://ghp_secret@github.com/owner/repo/pull/5"));
}

#[test]
fn a_link_with_a_control_character_a_space_or_no_end_is_not_kept() {
    assert!(!keepable("https://github.com/owner/repo/pull/5/\u{1b}[31m"));
    assert!(!keepable("https://github.com/owner/repo/pull/5 and more"));
    assert!(!keepable(&format!(
        "https://github.com/{}",
        "a".repeat(LINK_AT_MOST)
    )));
    assert!(!keepable("file:///C:/Users/someone/repo"));
}

#[test]
fn a_link_said_back_without_its_user_keeps_its_scheme_and_cuts_at_the_host_s_own_at() {
    assert_eq!(
        without_someone("http://me@corp.com:p@ss@git.local/o/r/pull/1?x=@"),
        "http://git.local/o/r/pull/1?x=@"
    );
    assert_eq!(
        without_someone("https://github.com/o/r/pull/1"),
        "https://github.com/o/r/pull/1"
    );
}

fn noted(body: &str) -> Task {
    let mut task = Task::new(TaskId::from_parts(1, 1), "t", "a");
    task.description = Some(body.into());
    task
}

fn recorded(kind: crate::model::RecordKind, url: Option<&str>) -> crate::model::Record {
    crate::model::Record {
        id: ulid::Ulid::generate(),
        step: None,
        kind,
        title: "one".into(),
        url: url.map(Into::into),
        stage: crate::model::RecordStage::Open,
        why: None,
        repo: None,
        branch: Some("feat/x".into()),
        commit: None,
        at: jiff::Timestamp::from_second(0).unwrap(),
        by: crate::event::DeviceId("dev_a".into()),
        via: None,
    }
}

fn numbers(task: &Task) -> Vec<(String, u64)> {
    linked_prs(task)
        .into_iter()
        .map(|one| (one.repo, one.number))
        .collect()
}

#[test]
fn a_pull_request_linked_in_a_note_with_no_record_comes_back_with_its_repo_number_and_label() {
    let task = noted("See [the export](https://github.com/Owner/Repo/pull/12).");
    let all = linked_prs(&task);
    assert_eq!(all.len(), 1);
    assert_eq!(all[0].repo, "github.com/owner/repo");
    assert_eq!(all[0].number, 12);
    assert_eq!(all[0].url, "https://github.com/Owner/Repo/pull/12");
    assert_eq!(all[0].label.as_deref(), Some("the export"));
}

#[test]
fn the_same_pull_request_written_two_ways_is_linked_once() {
    let task = noted(
        "https://github.com/o/r/pull/3 and again https://github.com/O/R/pull/3/files?x=1#top",
    );
    assert_eq!(numbers(&task), [("github.com/o/r".to_string(), 3)]);
}

#[test]
fn an_issue_and_a_plain_link_are_not_linked_pull_requests() {
    let task = noted(
        "https://github.com/o/r/issues/4 https://example.com/page https://github.com/o/r/pull/5",
    );
    assert_eq!(numbers(&task), [("github.com/o/r".to_string(), 5)]);
}

#[test]
fn a_pull_request_with_a_record_is_not_linked() {
    let mut task = noted("https://github.com/o/r/pull/5 https://github.com/o/r/pull/6");
    let mut one = recorded(crate::model::RecordKind::Pr, None);
    one.id = record_id(task.id, "https://github.com/o/r/pull/5");
    task.records.push(one);
    assert_eq!(numbers(&task), [("github.com/o/r".to_string(), 6)]);
}

#[test]
fn a_branch_record_later_given_the_link_hides_the_linked_pull_request() {
    let mut task = noted("https://github.com/o/r/pull/5");
    let one = recorded(
        crate::model::RecordKind::Pr,
        Some("https://github.com/o/r/pull/5"),
    );
    assert_ne!(one.id, record_id(task.id, "https://github.com/o/r/pull/5"));
    task.records.push(one);
    assert!(linked_prs(&task).is_empty());
}

#[test]
fn linked_pull_requests_are_sorted_by_repo_then_number() {
    let task = noted(
        "https://github.com/z/z/pull/1 https://github.com/a/a/pull/10 https://github.com/a/a/pull/2",
    );
    assert_eq!(
        numbers(&task),
        [
            ("github.com/a/a".to_string(), 2),
            ("github.com/a/a".to_string(), 10),
            ("github.com/z/z".to_string(), 1),
        ]
    );
}

#[test]
fn a_pull_request_linked_in_the_journal_is_found_too() {
    let mut task = noted("nothing here");
    task.log.push(crate::model::LogEntry {
        step: None,
        id: ulid::Ulid::generate(),
        at: jiff::Timestamp::UNIX_EPOCH,
        tz: None,
        body: "merged https://github.com/o/r/pull/8".into(),
        by: None,
        via: None,
        replaces: None,
    });
    assert_eq!(numbers(&task), [("github.com/o/r".to_string(), 8)]);
}

#[test]
fn a_linked_pull_request_written_with_a_key_before_its_host_comes_back_without_it() {
    let task = noted("https://me:ghp_secret@github.com/o/r/pull/9");
    let all = linked_prs(&task);
    assert_eq!(all.len(), 1);
    assert_eq!(all[0].url, "https://github.com/o/r/pull/9");
}

#[test]
fn a_pull_request_a_part_recorded_is_not_linked_again_on_its_whole() {
    let whole = noted("https://github.com/o/r/pull/5 https://github.com/o/r/pull/6");
    let mut part = Task::new(TaskId::from_parts(2, 2), "part", "a");
    part.part_of = Some(whole.id);
    part.records.push(recorded(
        crate::model::RecordKind::Pr,
        Some("https://github.com/O/R/pull/5"),
    ));
    let mut state = crate::state::State::default();
    state.tasks.insert(whole.id, whole.clone());
    state.tasks.insert(part.id, part);
    let left: Vec<u64> = linked_prs_beside_parts(&state, &whole)
        .into_iter()
        .map(|one| one.number)
        .collect();
    assert_eq!(left, [6]);
}

#[test]
fn a_link_with_a_secret_parameter_names_someone() {
    for url in [
        "https://github.com/o/r/pull/5?access_token=abc",
        "https://github.com/o/r/pull/5?private_token=abc",
        "https://github.com/o/r/pull/5?X-Amz-Signature=abc",
        "https://github.com/o/r/pull/5?sig=abc",
        "https://github.com/o/r/pull/5?api_key=abc",
        "https://github.com/o/r/pull/5?apikey=abc",
        "https://github.com/o/r/pull/5?access%5Ftoken=abc",
        "https://github.com/o/r/pull/5?tab=files&token=abc",
        "https://github.com/o/r/pull/5#access_token=x",
    ] {
        assert!(names_someone(url), "{url}");
        assert!(!keepable(url), "{url}");
    }
}

#[test]
fn a_link_with_harmless_parameters_names_no_one() {
    for url in [
        "https://github.com/o/r/pull/5?tab=files",
        "https://github.com/o/r/pull/5?monkey=1",
        "https://github.com/o/r/pull/5#issuecomment-1",
    ] {
        assert!(!names_someone(url), "{url}");
        assert!(keepable(url), "{url}");
    }
}

#[test]
fn only_the_secret_parameters_are_taken_out_of_a_link() {
    assert_eq!(
        without_someone("https://github.com/o/r/pull/5?tab=files&token=x"),
        "https://github.com/o/r/pull/5?tab=files"
    );
    assert_eq!(
        without_someone("https://github.com/o/r/pull/5?access_token=x"),
        "https://github.com/o/r/pull/5"
    );
    assert_eq!(
        without_someone("https://github.com/o/r/pull/5#access_token=x"),
        "https://github.com/o/r/pull/5"
    );
    assert_eq!(
        without_someone("https://me:key@github.com/o/r/pull/5?tab=files&sig=1#frag"),
        "https://github.com/o/r/pull/5?tab=files#frag"
    );
}

#[test]
fn a_link_with_nothing_secret_comes_back_byte_for_byte() {
    for url in [
        "#5",
        "owner/repo#5",
        "https://github.com/o/r/pull/5?",
        "https://github.com/o/r/pull/5#issuecomment-1",
        "  https://x.com/o/r/pull/1  ",
    ] {
        assert_eq!(without_someone(url), url);
    }
}

#[test]
fn a_code_parameter_is_a_secret_and_a_different_word_is_not() {
    assert!(names_someone("https://github.com/o/r/pull/5?code=abc"));
    assert_eq!(
        without_someone("https://github.com/o/r/pull/5?tab=files&code=abc"),
        "https://github.com/o/r/pull/5?tab=files"
    );
    for url in [
        "https://github.com/o/r/pull/5?codes=1",
        "https://github.com/o/r/pull/5?decode=1",
    ] {
        assert!(!names_someone(url), "{url}");
        assert_eq!(without_someone(url), url);
    }
}

#[test]
fn without_params_drops_only_the_named_params_and_keeps_the_rest_as_written() {
    let drop = |one: &str| one.starts_with("utm_");
    assert_eq!(
        without_params("https://e.com/a?q=rust&utm_source=x&page=2#f=1", drop),
        "https://e.com/a?q=rust&page=2#f=1"
    );
    assert_eq!(
        without_params("https://e.com/a?utm_source=x", drop),
        "https://e.com/a"
    );
    assert_eq!(
        without_params("https://e.com/a?q=rust%20x&page=2", drop),
        "https://e.com/a?q=rust%20x&page=2"
    );
}

#[test]
fn secret_params_names_the_secret_ones_of_query_and_fragment_only() {
    assert_eq!(
        secret_params("https://e.com/a?q=1&access_token=abc#api_key=def"),
        vec!["access_token=abc", "api_key=def"]
    );
    assert!(secret_params("https://e.com/a?q=1&page=2").is_empty());
}

#[test]
fn weak_names_are_weakly_secret_and_strong_ones_are_not() {
    for weak in [
        "code=1",
        "key=x",
        "session=fall",
        "auth=y",
        "authorization=z",
    ] {
        assert!(weakly_secret(weak), "{weak}");
    }
    for strong in ["token=1", "access_token=x", "password=y"] {
        assert!(!weakly_secret(strong), "{strong}");
    }
}

#[test]
fn a_route_in_the_fragment_stays_when_its_secret_goes() {
    assert_eq!(
        without_params(
            "https://app.example.com/#/settings?tab=1&token=Abc123XyZ987",
            secret_named
        ),
        "https://app.example.com/#/settings?tab=1"
    );
    assert_eq!(
        secret_params("https://app.example.com/#/settings?token=Abc123XyZ987"),
        vec!["token=Abc123XyZ987"]
    );
}

#[test]
fn pull_number_reads_pulls_and_merge_requests_of_each_host() {
    assert_eq!(pull_number("https://github.com/o/r/pull/430"), Some(430));
    assert_eq!(
        pull_number("https://gitlab.com/o/r/-/merge_requests/12"),
        Some(12)
    );
    assert_eq!(
        pull_number("https://bitbucket.org/o/r/pull-requests/8"),
        Some(8)
    );
}

#[test]
fn pull_number_is_none_for_an_issue_or_a_non_link() {
    assert_eq!(pull_number("https://github.com/o/r/issues/7"), None);
    assert_eq!(pull_number("not a link"), None);
}

#[test]
fn pulls_named_finds_links_bare_or_in_markdown() {
    assert_eq!(
        pulls_named("see https://github.com/o/r/pull/430 now"),
        [430]
    );
    assert_eq!(
        pulls_named("see [the PR](https://github.com/o/r/pull/12)."),
        [12]
    );
    assert!(pulls_named("see https://github.com/o/r/issues/12").is_empty());
}

#[test]
fn pulls_named_finds_pr_marks_in_any_case() {
    assert_eq!(pulls_named("Mergear PR #430"), [430]);
    assert_eq!(pulls_named("merge pr#7 soon"), [7]);
    assert_eq!(pulls_named("Listo (PR #12)."), [12]);
}

#[test]
fn pulls_named_sorts_and_dedups_several() {
    assert_eq!(
        pulls_named("PR #9, pr #3, https://github.com/o/r/pull/9 and PR#3 and PR #20"),
        [3, 9, 20]
    );
}

#[test]
fn pulls_named_names_nothing_for_a_bare_number_or_a_longer_word() {
    for text in ["Revisar #123", "ver #tag", "spr #3", "prueba #4", "PR 430"] {
        assert!(pulls_named(text).is_empty(), "{text}");
    }
}

struct Pages {
    dir: tempfile::TempDir,
    state: crate::state::State,
    task: Task,
}

fn paged(description: &str) -> Pages {
    let mut task = noted(description);
    let step = crate::model::Step {
        id: ulid::Ulid::generate(),
        text: "do it".into(),
        order: "a0".into(),
        ..Default::default()
    };
    task.steps.push(step);
    let mut state = crate::state::State::default();
    state.tasks.insert(task.id, task.clone());
    Pages {
        dir: tempfile::tempdir().unwrap(),
        state,
        task,
    }
}

impl Pages {
    // Writes a page on disk and keeps it as the task's «Notas» or as a step's page.
    fn page(&mut self, file: &str, body: Option<&str>, step: bool) {
        use crate::event::{DeviceId, DocAdd, Event, Op};
        let id = ulid::Ulid::generate();
        let d = DocAdd {
            step_of: None,
            wrote: None,
            guest: false,
            sown: false,
            made: None,
            by: None,
            said: None,
            file: file.into(),
            order: "a0".into(),
            folder: None,
            page_of: None,
            task_of: None,
            edited: None,
        };
        let add = Event::new(
            DeviceId("dev_a".into()),
            jiff::Timestamp::from_second(1).unwrap(),
            Op::DocAdd { id, d },
        );
        self.state.apply(&add);
        let kept = self.state.docs.get_mut(&id).unwrap();
        match step {
            true => kept.step_of = Some(self.task.steps[0].id),
            false => kept.task_of = Some(self.task.id),
        }
        if let Some(body) = body {
            std::fs::write(self.dir.path().join(format!("{file}.md")), body).unwrap();
        }
    }

    fn numbers(&self) -> Vec<u64> {
        linked_prs_in_pages(&self.state, self.dir.path(), &self.task)
            .into_iter()
            .map(|one| one.number)
            .collect()
    }
}

#[test]
fn a_pull_request_only_in_the_task_page_is_linked() {
    let mut all = paged("nothing here");
    all.page(
        "dev_a-0001",
        Some("# Notas\n\nhttps://github.com/o/r/pull/21"),
        false,
    );
    assert_eq!(all.numbers(), [21]);
    assert!(linked_prs(&all.task).is_empty());
}

#[test]
fn a_pull_request_only_in_a_step_page_is_linked() {
    let mut all = paged("nothing here");
    all.page(
        "dev_a-0002",
        Some("see [it](https://github.com/o/r/pull/22)"),
        true,
    );
    assert_eq!(all.numbers(), [22]);
}

#[test]
fn a_pull_request_in_the_description_and_in_a_page_is_linked_once() {
    let mut all = paged("https://github.com/o/r/pull/23");
    all.page("dev_a-0001", Some("https://github.com/O/R/pull/23"), false);
    all.page("dev_a-0002", Some("https://github.com/o/r/pull/23"), true);
    assert_eq!(all.numbers(), [23]);
}

#[test]
fn a_pull_request_the_task_already_recorded_is_not_linked_again_from_a_page() {
    let mut all = paged("nothing");
    all.task.records.push(recorded(
        crate::model::RecordKind::Pr,
        Some("https://github.com/o/r/pull/24"),
    ));
    all.state.tasks.insert(all.task.id, all.task.clone());
    all.page(
        "dev_a-0001",
        Some("https://github.com/o/r/pull/24 https://github.com/o/r/pull/25"),
        false,
    );
    assert_eq!(all.numbers(), [25]);
}

#[test]
fn a_pull_request_a_part_recorded_is_not_linked_again_from_a_page() {
    let mut all = paged("nothing");
    let mut part = Task::new(TaskId::from_parts(2, 2), "part", "a");
    part.part_of = Some(all.task.id);
    part.records.push(recorded(
        crate::model::RecordKind::Pr,
        Some("https://github.com/o/r/pull/26"),
    ));
    all.state.tasks.insert(part.id, part);
    all.page(
        "dev_a-0001",
        Some("https://github.com/o/r/pull/26 https://github.com/o/r/pull/27"),
        false,
    );
    assert_eq!(all.numbers(), [27]);
}

#[test]
fn a_page_missing_from_disk_is_skipped() {
    let mut all = paged("https://github.com/o/r/pull/28");
    all.page("dev_a-0001", None, false);
    all.page("dev_a-0002", Some("https://github.com/o/r/pull/29"), true);
    assert_eq!(all.numbers(), [28, 29]);
}

#[test]
fn linked_prs_beside_parts_reads_no_pages() {
    let mut all = paged("https://github.com/o/r/pull/30");
    all.page("dev_a-0001", Some("https://github.com/o/r/pull/31"), false);
    let left: Vec<u64> = linked_prs_beside_parts(&all.state, &all.task)
        .into_iter()
        .map(|one| one.number)
        .collect();
    assert_eq!(left, [30]);
}
