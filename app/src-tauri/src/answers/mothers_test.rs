use super::*;
use tisty_core::event::{DocAdd, Op, Said, TaskAdd, Tongue};
use tisty_core::model::DocId;
use ulid::Ulid;

fn session() -> (tempfile::TempDir, Session) {
    let tmp = tempfile::tempdir().unwrap();
    let paths = tisty_core::Paths::new(tmp.path().join("data"), tmp.path().join("config"));
    std::fs::create_dir_all(paths.docs()).unwrap();
    let session = Session::at(paths).unwrap();
    (tmp, session)
}

fn task(session: &mut Session, title: &str, part_of: Option<TaskId>) -> TaskId {
    let id = Ulid::generate();
    let mut d = TaskAdd::new(title, "a0");
    d.part_of = part_of;
    session.commit(Op::TaskAdd { id, d }).unwrap();
    id
}

fn doc(session: &mut Session, file: &str, mother: Option<TaskId>, page_of: Option<DocId>) -> DocId {
    let id = Ulid::generate();
    let text = match mother {
        Some(mother) => format!("---\nwith_task: {mother}\n---\n# {file}\n\nWords.\n"),
        None => format!("# {file}\n\nWords.\n"),
    };
    session
        .commit(Op::DocAdd {
            id,
            d: DocAdd {
                step_of: None,
                file: file.into(),
                order: "a0".into(),
                made: None,
                wrote: None,
                by: None,
                guest: false,
                sown: false,
                said: Some(Said::of(&text)),
                folder: None,
                page_of,
                task_of: None,
                edited: None,
            },
        })
        .unwrap();
    id
}

fn close(session: &mut Session, id: TaskId) {
    session.commit(Op::TaskDone { id, filled: false }).unwrap();
}

fn titles(all: &[Mother]) -> Vec<&str> {
    all.iter().map(|one| one.title.as_str()).collect()
}

#[test]
fn only_open_tasks_of_their_own_are_offered_by_title() {
    let (_tmp, mut session) = session();
    let beta = task(&mut session, "beta", None);
    task(&mut session, "Alpha", None);
    let closed = task(&mut session, "closed", None);
    let dropped = task(&mut session, "dropped", None);
    task(&mut session, "part", Some(beta));
    close(&mut session, closed);
    session.commit(Op::TaskDrop { id: dropped }).unwrap();
    let free = doc(&mut session, "d-0001", None, None);

    let all = offered(&session.state, &session.state.docs[&free]);
    assert_eq!(titles(&all), ["Alpha", "beta"]);
    assert!(all.iter().all(|one| one.holds.is_none()));
}

#[test]
fn a_page_or_a_task_s_words_are_offered_no_mother() {
    let (_tmp, mut session) = session();
    task(&mut session, "Plan", None);
    let book = doc(&mut session, "d-0001", None, None);
    let page = doc(&mut session, "d-0002", None, Some(book));

    assert!(offered(&session.state, &session.state.docs[&page]).is_empty());
    assert_eq!(offered(&session.state, &session.state.docs[&book]).len(), 1);
}

#[test]
fn a_task_says_which_other_document_already_goes_with_it() {
    let (_tmp, mut session) = session();
    let plan = task(&mut session, "Plan", None);
    task(&mut session, "Cook", None);
    let held = doc(&mut session, "d-0001", Some(plan), None);
    let asking = doc(&mut session, "d-0002", None, None);
    let held_title = session.state.docs[&held].title.clone().unwrap();

    let all = offered(&session.state, &session.state.docs[&asking]);
    let by = |title: &str| all.iter().find(|one| one.title == title).unwrap();
    assert_eq!(by("Plan").holds.as_deref(), Some(held_title.as_str()));
    assert_eq!(by("Cook").holds, None);
}

#[test]
fn the_document_itself_never_counts_as_the_one_holding_its_task() {
    let (_tmp, mut session) = session();
    let plan = task(&mut session, "Plan", None);
    let own = doc(&mut session, "d-0001", Some(plan), None);

    let all = offered(&session.state, &session.state.docs[&own]);
    assert_eq!(all[0].holds, None);
}

#[test]
fn a_translation_of_the_same_anchor_never_counts_as_holding_the_task() {
    let (_tmp, mut session) = session();
    let plan = task(&mut session, "Plan", None);
    let english = doc(&mut session, "d-0001", Some(plan), None);
    let spanish = doc(&mut session, "d-0002", None, None);
    session
        .commit(Op::DocTongue {
            id: spanish,
            d: Tongue { of: Some(english) },
        })
        .unwrap();

    for asking in [english, spanish] {
        let all = offered(&session.state, &session.state.docs[&asking]);
        assert_eq!(all[0].holds, None, "its own anchor is not another document");
    }
}

#[test]
fn a_document_without_a_title_is_named_by_its_file_when_it_holds_a_task() {
    let (_tmp, mut session) = session();
    let plan = task(&mut session, "Plan", None);
    let held = doc(&mut session, "d-0001", Some(plan), None);
    std::sync::Arc::make_mut(&mut session.state)
        .docs
        .get_mut(&held)
        .unwrap()
        .title = None;
    let asking = doc(&mut session, "d-0002", None, None);

    let all = offered(&session.state, &session.state.docs[&asking]);
    assert_eq!(all[0].holds.as_deref(), Some("d-0001"));
}

#[test]
fn the_files_going_with_a_task_come_oldest_first_and_once_per_language() {
    let (_tmp, mut session) = session();
    let plan = task(&mut session, "Plan", None);
    let other = task(&mut session, "Cook", None);
    let first = doc(&mut session, "d-0001", Some(plan), None);
    let spanish = doc(&mut session, "d-0002", None, None);
    session
        .commit(Op::DocTongue {
            id: spanish,
            d: Tongue { of: Some(first) },
        })
        .unwrap();
    doc(&mut session, "d-0003", Some(plan), None);
    doc(&mut session, "d-0004", Some(other), None);

    let mut files = going_with(&session.state, plan);
    files.sort();
    assert_eq!(files, ["d-0001", "d-0003"]);
    assert!(going_with(&session.state, Ulid::generate()).is_empty());
}

fn refused(answer: Answer<()>) -> &'static str {
    answer.unwrap_err().code
}

#[test]
fn a_document_gone_with_its_task_and_a_page_of_it_are_refused_as_gone_with_the_task() {
    let (_tmp, mut session) = session();
    let plan = task(&mut session, "Plan", None);
    let book = doc(&mut session, "d-0001", Some(plan), None);
    let page = doc(&mut session, "d-0002", None, Some(book));
    let free = doc(&mut session, "d-0003", None, None);

    assert!(crate::doc_out(&session.state, book).is_ok());
    assert!(session.droppable(book).is_ok());

    close(&mut session, plan);
    for id in [book, page] {
        assert_eq!(refused(crate::doc_out(&session.state, id)), "goneWithTask");
        assert_eq!(refused(session.droppable(id)), "goneWithTask");
    }
    assert!(crate::doc_out(&session.state, free).is_ok());
    assert!(session.droppable(free).is_ok());
    assert!(answers_gone(&session, page));
    assert!(!answers_gone(&session, free));

    session.commit(Op::TaskReopen { id: plan }).unwrap();
    assert!(crate::doc_out(&session.state, book).is_ok());
    assert!(session.droppable(page).is_ok());
}

fn answers_gone(session: &Session, id: DocId) -> bool {
    crate::answers::mothers::gone_with_task(&session.state, &session.state.docs[&id])
}

// A document that is on the disk too, because taking its line out reads and writes the file.
fn written(session: &mut Session, mother: Option<TaskId>) -> (DocId, String) {
    let body = match mother {
        Some(mother) => format!("---\nwith_task: {mother}\n---\n# Plan notes\n\nWords.\n"),
        None => "# Plan notes\n\nWords.\n".to_string(),
    };
    let made =
        tisty_core::docs::create(&session.paths.docs(), &session.config.device_id, &body).unwrap();
    let id = Ulid::generate();
    session
        .commit(Op::DocAdd {
            id,
            d: DocAdd {
                step_of: None,
                file: made.id.clone(),
                order: made.id.clone(),
                made: None,
                wrote: None,
                by: None,
                guest: false,
                sown: false,
                said: Some(Said::of(&body)),
                folder: None,
                page_of: None,
                task_of: None,
                edited: None,
            },
        })
        .unwrap();
    (id, made.id)
}

fn on_disk(session: &Session, file: &str) -> String {
    tisty_core::docs::read(&session.paths.docs(), file).unwrap()
}

/// What `complete` does around the ask, without the window.
fn completed(session: &mut Session, id: TaskId, staying: Option<Vec<String>>) -> Answer<()> {
    kept_back(session, id, staying)?;
    let ops = session.state.completing(id, jiff::ZonedDateTime::now());
    session.commit_all(ops)?;
    Ok(())
}

#[test]
fn closing_a_task_with_a_document_asks_and_without_one_does_not() {
    let (_tmp, mut session) = session();
    let plan = task(&mut session, "Plan", None);
    let bare = task(&mut session, "Bare", None);
    let (_, file) = written(&mut session, Some(plan));

    assert_eq!(
        leaving(&session.state, &[plan, bare], false),
        [Leaving {
            task: plan.to_string(),
            file,
            title: "Plan notes".into()
        }]
    );
    assert!(leaving(&session.state, &[bare], false).is_empty());
    assert_eq!(
        leaving(&session.state, &[plan], true).len(),
        1,
        "a discard asks too"
    );
}

#[test]
fn a_task_that_comes_back_or_a_document_already_gone_ask_nothing() {
    let (_tmp, mut session) = session();
    let plan = task(&mut session, "Plan", None);
    let (_, file) = written(&mut session, Some(plan));
    let mut routine = TaskAdd::new("Water", "a1");
    routine.date = Some(tisty_core::model::DateSpec::all_day(
        jiff::civil::date(2026, 12, 1),
        "UTC".to_string(),
    ));
    routine.repeat = Some(tisty_core::model::Repeat::due(tisty_core::model::Cadence {
        every: 1,
        unit: tisty_core::model::Unit::Day,
    }));
    let water = Ulid::generate();
    session
        .commit(Op::TaskAdd {
            id: water,
            d: routine,
        })
        .unwrap();
    let (_, tied) = written(&mut session, Some(water));

    assert!(
        leaving(&session.state, &[water], false).is_empty(),
        "a routine opens another round: {tied}"
    );

    // What already went with its task is not asked about again.
    close(&mut session, plan);
    assert!(leaving(&session.state, &[plan], false).is_empty());
    let _ = file;
}

#[test]
fn yes_closes_with_the_document_gone_and_no_leaves_it_in_the_library() {
    let (_tmp, mut session) = session();
    let plan = task(&mut session, "Plan", None);
    let (kept, file) = written(&mut session, Some(plan));
    let (stays, stays_file) = written(&mut session, Some(plan));

    completed(&mut session, plan, Some(vec![stays_file.clone()])).unwrap();

    assert!(answers_gone(&session, kept));
    assert!(on_disk(&session, &file).contains("with_task"));
    assert!(!answers_gone(&session, stays));
    assert!(!on_disk(&session, &stays_file).contains("with_task"));
    assert!(session.state.docs[&stays].with_task.is_none());
    assert!(going_with(&session.state, plan).contains(&file));
    assert!(!going_with(&session.state, plan).contains(&stays_file));
}

#[test]
fn an_answer_with_no_staying_list_touches_nothing() {
    let (_tmp, mut session) = session();
    let plan = task(&mut session, "Plan", None);
    let (kept, file) = written(&mut session, Some(plan));

    completed(&mut session, plan, None).unwrap();
    assert!(answers_gone(&session, kept));
    assert!(on_disk(&session, &file).contains("with_task"));
}

#[test]
fn a_file_that_is_not_with_the_task_is_refused_and_closes_nothing() {
    let (_tmp, mut session) = session();
    let plan = task(&mut session, "Plan", None);
    written(&mut session, Some(plan));
    let (_, alien) = written(&mut session, None);

    let refusal = completed(&mut session, plan, Some(vec![alien])).unwrap_err();
    assert_eq!(refusal.code, "notWithTask");
    assert!(session.state.tasks[&plan].is_open());
}

#[test]
fn undoing_the_close_brings_the_document_back_but_not_a_line_the_person_took_out() {
    let (_tmp, mut session) = session();
    let plan = task(&mut session, "Plan", None);
    let (kept, file) = written(&mut session, Some(plan));
    let (stays, stays_file) = written(&mut session, Some(plan));

    completed(&mut session, plan, Some(vec![stays_file.clone()])).unwrap();
    assert!(answers_gone(&session, kept));

    let ops = session.state.reopening(plan);
    session.commit_all(ops).unwrap();
    assert!(session.state.tasks[&plan].is_open());
    assert!(!answers_gone(&session, kept));
    assert!(on_disk(&session, &file).contains("with_task"));
    assert!(
        !on_disk(&session, &stays_file).contains("with_task"),
        "the no stays"
    );
    assert!(session.state.docs[&stays].with_task.is_none());
}

#[test]
fn a_batch_asks_once_for_every_task_and_keeps_each_answer_apart() {
    let (_tmp, mut session) = session();
    let one = task(&mut session, "One", None);
    let two = task(&mut session, "Two", None);
    let (_, first) = written(&mut session, Some(one));
    let (_, second) = written(&mut session, Some(two));

    let all = leaving(&session.state, &[one, two], false);
    assert_eq!(all.len(), 2);
    assert_eq!(all[0].task, one.to_string());
    assert_eq!(all[1].task, two.to_string());

    completed(&mut session, one, Some(vec![first.clone()])).unwrap();
    completed(&mut session, two, Some(vec![])).unwrap();
    assert!(!on_disk(&session, &first).contains("with_task"));
    assert!(on_disk(&session, &second).contains("with_task"));
}

#[test]
fn a_discard_with_no_keeps_the_document_in_the_library() {
    let (_tmp, mut session) = session();
    let plan = task(&mut session, "Plan", None);
    let (kept, file) = written(&mut session, Some(plan));

    kept_back(&mut session, plan, Some(vec![file.clone()])).unwrap();
    session.commit(Op::TaskDrop { id: plan }).unwrap();
    assert!(!answers_gone(&session, kept));
    assert!(!on_disk(&session, &file).contains("with_task"));
}

#[test]
fn back_to_the_library_takes_the_line_out_of_a_document_in_the_archive() {
    let (_tmp, mut session) = session();
    let plan = task(&mut session, "Plan", None);
    let (kept, file) = written(&mut session, Some(plan));
    close(&mut session, plan);
    assert!(answers_gone(&session, kept));

    line_taken_out(&mut session, file.clone()).unwrap();
    assert!(!answers_gone(&session, kept));
    assert!(!on_disk(&session, &file).contains("with_task"));
}

#[test]
fn back_to_the_library_writes_a_locked_document_and_keeps_its_lock() {
    let (_tmp, mut session) = session();
    let plan = task(&mut session, "Plan", None);
    let (kept, file) = written(&mut session, Some(plan));
    session.commit(Op::DocLock { id: kept }).unwrap();
    close(&mut session, plan);
    assert!(
        session.state.written_shut(kept),
        "the lock would stop an ordinary write"
    );

    line_taken_out(&mut session, file.clone()).unwrap();
    assert!(!on_disk(&session, &file).contains("with_task"));
    assert!(session.state.written_shut(kept), "the lock stays");
    assert!(!answers_gone(&session, kept));
}

#[test]
fn a_page_resolves_to_the_document_that_holds_the_line() {
    let (_tmp, mut session) = session();
    let plan = task(&mut session, "Plan", None);
    let (book, _) = written(&mut session, Some(plan));
    let page = doc(&mut session, "p-0001", None, Some(book));
    close(&mut session, plan);

    let held = holding_line(&session.state, &session.state.docs[&page]);
    assert_eq!(held.id, book);
}

#[test]
fn agreeing_to_a_waiting_line_sends_the_document_away_at_once() {
    let (_tmp, mut session) = session();
    let plan = task(&mut session, "Plan", None);
    let (_, file) = written(&mut session, None);
    close(&mut session, plan);
    let body = format!("---\nwith_task: {plan}\n---\n# Plan notes\n\nWords.\n");
    crate::answers::papers::written_by_hand(&mut session, file.clone(), body, Some(true), None)
        .unwrap();
    let id = kept_of(&session, &file).unwrap().id;
    assert!(session.state.waits_for_its_mother(&session.state.docs[&id]));

    let d = Said {
        title: "Plan notes".into(),
        bytes: session.state.docs[&id].bytes,
        tags: Some(session.state.docs[&id].tags.clone()),
        by: None,
        ..Said::default()
    }
    .with_task_agreed();
    session.commit(Op::DocSaid { id, d }).unwrap();
    assert!(answers_gone(&session, id));
}

#[test]
fn the_line_an_agent_wrote_after_the_closing_waits_until_the_person_confirms_it() {
    use tisty_core::event::{DeviceId, DeviceKind, Event};
    let (_tmp, mut session) = session();
    let at = |ms: i64| jiff::Timestamp::from_millisecond(1_800_000_000_000 + ms).unwrap();
    let agent = DeviceId("dev_agent".into());
    std::sync::Arc::make_mut(&mut session.state).apply(&Event::new(
        agent.clone(),
        at(0),
        Op::DeviceJoin {
            d: agent.clone(),
            k: Some(DeviceKind::Agent),
            p: None,
        },
    ));
    let plan = task(&mut session, "Plan", None);
    close(&mut session, plan);
    let id = Ulid::generate();
    let text = format!("---\nwith_task: {plan}\n---\n# Plan notes\n\nWords.\n");
    std::sync::Arc::make_mut(&mut session.state).apply(&Event::new(
        agent,
        jiff::Timestamp::now() + std::time::Duration::from_secs(60),
        Op::DocAdd {
            id,
            d: DocAdd {
                step_of: None,
                file: "dev_agent-0001".into(),
                order: "a0".into(),
                made: None,
                wrote: None,
                by: None,
                guest: false,
                sown: false,
                said: Some(Said::of(&text)),
                folder: None,
                page_of: None,
                task_of: None,
                edited: None,
            },
        },
    ));

    assert!(session.state.waits_for_its_mother(&session.state.docs[&id]));
    assert!(!answers_gone(&session, id));

    let kept = &session.state.docs[&id];
    let d = Said {
        title: kept.title.clone().unwrap_or_default(),
        bytes: kept.bytes,
        tags: Some(kept.tags.clone()),
        by: None,
        ..Said::default()
    }
    .with_task_agreed();
    session.commit(Op::DocSaid { id, d }).unwrap();
    assert!(
        answers_gone(&session, id),
        "the person's word sends it away"
    );
    assert!(!session.state.waits_for_its_mother(&session.state.docs[&id]));
}
