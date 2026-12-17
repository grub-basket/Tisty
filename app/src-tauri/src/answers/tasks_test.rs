use super::*;
use tisty_core::event::ListAdd;

const NAMED: &str = "Captura 2026-11-29 a las 10.00";

fn opened(room: &std::path::Path) -> Session {
    let paths = tisty_core::Paths::new(room.join("data"), room.join("config"));
    Session::at(paths).unwrap()
}

fn carried(said: serde_json::Value) -> Option<Carried> {
    Some(serde_json::from_value(said).unwrap())
}

fn viewed(said: serde_json::Value) -> Option<View> {
    Some(serde_json::from_value(said).unwrap())
}

fn filing(
    session: &mut Session,
    text: &str,
    view: Option<View>,
    carried: Option<Carried>,
) -> Answer<Task> {
    filed(session, text, "es", view, None, None, carried)
}

fn listed(session: &mut Session, name: &str) -> ulid::Ulid {
    let id = ulid::Ulid::generate();
    let d = ListAdd {
        name: name.into(),
        order: "a0".into(),
        color: None,
    };
    session.commit_all(vec![Op::ListAdd { id, d }]).unwrap();
    id
}

#[test]
fn a_verbatim_title_that_looks_like_a_date_stays_whole_and_takes_the_days_date() {
    let room = tempfile::tempdir().unwrap();
    let mut session = opened(room.path());

    let task = filing(
        &mut session,
        NAMED,
        viewed(serde_json::json!({ "window": "today" })),
        carried(serde_json::json!({ "verbatim": true })),
    )
    .unwrap();

    assert_eq!(task.title, NAMED);
    assert_eq!(task.date.unwrap().at.date(), today());
}

#[test]
fn a_verbatim_title_keeps_the_list_of_the_view() {
    let room = tempfile::tempdir().unwrap();
    let mut session = opened(room.path());
    let list = listed(&mut session, "Casa");

    let task = filing(
        &mut session,
        NAMED,
        viewed(serde_json::json!({ "list": list.to_string() })),
        carried(serde_json::json!({ "verbatim": true })),
    )
    .unwrap();

    assert_eq!(task.title, NAMED);
    assert_eq!(task.list, Some(list));
}

#[test]
fn without_verbatim_the_same_text_is_read_and_loses_its_date_words() {
    let room = tempfile::tempdir().unwrap();
    let mut session = opened(room.path());

    let task = filing(&mut session, NAMED, None, None).unwrap();

    assert_ne!(task.title, NAMED);
    assert!(task.date.is_some());
}

#[test]
fn a_description_lands_trimmed_and_survives_a_reopen() {
    let room = tempfile::tempdir().unwrap();
    let mut session = opened(room.path());

    let task = filing(
        &mut session,
        "informe",
        None,
        carried(serde_json::json!({ "described": "  ![a.png](a.png)\n\n[b.pdf](b.pdf)\n " })),
    )
    .unwrap();

    let body = "![a.png](a.png)\n\n[b.pdf](b.pdf)";
    assert_eq!(task.description.as_deref(), Some(body));
    drop(session);
    let again = opened(room.path());
    let stored = again.state.tasks.get(&task.id).unwrap();
    assert_eq!(stored.description.as_deref(), Some(body));
}

#[test]
fn a_description_over_the_limit_is_refused_and_no_task_is_made() {
    let room = tempfile::tempdir().unwrap();
    let mut session = opened(room.path());
    let huge = "x".repeat(tisty_core::state::WORDS_AT_MOST + 1);

    let refused = filing(
        &mut session,
        "informe",
        None,
        carried(serde_json::json!({ "described": huge })),
    )
    .unwrap_err();

    assert_eq!(refused.code, "textTooLong");
    assert!(session.state.tasks.is_empty());
}

#[test]
fn a_blank_description_adds_none() {
    let room = tempfile::tempdir().unwrap();
    let mut session = opened(room.path());

    let task = filing(
        &mut session,
        "informe",
        None,
        carried(serde_json::json!({ "described": "  \n " })),
    )
    .unwrap();

    assert_eq!(task.description, None);
}

fn paged(session: &mut Session, title: &str) -> tisty_core::TaskId {
    filing(
        session,
        title,
        None,
        carried(serde_json::json!({ "described": "la pagina" })),
    )
    .unwrap()
    .id
}

fn documented(session: &mut Session, body: &str) -> (ulid::Ulid, String) {
    let device = session.store.device().clone();
    let made = tisty_core::docs::create(&session.paths.docs(), &device, body).unwrap();
    let id = ulid::Ulid::generate();
    let d = tisty_core::event::DocAdd {
        file: made.id.clone(),
        order: "a".to_string(),
        ..Default::default()
    };
    session.commit(Op::DocAdd { id, d }).unwrap();
    (id, made.id)
}

fn left_of(session: &Session, id: tisty_core::TaskId) -> Vec<serde_json::Value> {
    serde_json::from_value(serde_json::to_value(left_by(session, id).unwrap()).unwrap()).unwrap()
}

fn notes_of(session: &Session, id: tisty_core::TaskId) -> usize {
    session.state.tasks[&id].log.len()
}

#[test]
fn a_web_link_is_kept_as_a_journal_note_and_comes_back_as_a_link() {
    let room = tempfile::tempdir().unwrap();
    let mut session = opened(room.path());
    let id = paged(&mut session, "informe");

    referred(&mut session, id, "https://gl.example/mr/7", Some("MR 7")).unwrap();

    let left = left_of(&session, id);
    assert_eq!(left.len(), 1);
    assert_eq!(left[0]["kind"], "link");
    assert_eq!(left[0]["target"], "https://gl.example/mr/7");
    assert_eq!(left[0]["label"], "MR 7");
    assert_eq!(notes_of(&session, id), 1);
}

#[test]
fn a_link_without_a_title_is_written_bare() {
    let room = tempfile::tempdir().unwrap();
    let mut session = opened(room.path());
    let id = paged(&mut session, "informe");

    referred(&mut session, id, "  https://gl.example/mr/7  ", Some("  ")).unwrap();

    let left = left_of(&session, id);
    assert_eq!(left[0]["kind"], "link");
    assert_eq!(left[0]["target"], "https://gl.example/mr/7");
    assert!(left[0].get("label").is_none());
}

#[test]
fn a_link_with_parentheses_reads_back_whole() {
    let room = tempfile::tempdir().unwrap();
    let mut session = opened(room.path());
    let id = paged(&mut session, "informe");
    let wiki = "https://en.wikipedia.org/wiki/Rust_(programming_language)";

    referred(&mut session, id, wiki, Some("Rust [lang]")).unwrap();
    referred(&mut session, id, "https://gl.example/a_(b)", None).unwrap();

    let left = left_of(&session, id);
    assert_eq!(left.len(), 2);
    assert_eq!(left[0]["target"], wiki);
    assert_eq!(left[1]["target"], "https://gl.example/a_(b)");
}

#[test]
fn the_same_link_twice_writes_one_note() {
    let room = tempfile::tempdir().unwrap();
    let mut session = opened(room.path());
    let id = paged(&mut session, "informe");

    referred(&mut session, id, "https://gl.example/mr/7", None).unwrap();
    referred(&mut session, id, "https://gl.example/mr/7", Some("otra")).unwrap();

    assert_eq!(notes_of(&session, id), 1);
    assert_eq!(left_of(&session, id).len(), 1);
}

#[test]
fn a_document_named_by_id_is_written_by_file_and_not_repeated_when_named_by_file() {
    let room = tempfile::tempdir().unwrap();
    let mut session = opened(room.path());
    let id = paged(&mut session, "informe");
    let (doc, file) = documented(&mut session, "# Notas de firma\n\ncuerpo");

    referred(&mut session, id, &format!("tisty:doc/{doc}"), None).unwrap();
    referred(&mut session, id, &format!("tisty:doc/{file}"), None).unwrap();
    referred(&mut session, id, &format!("tisty:doc/{doc}"), None).unwrap();

    let left = left_of(&session, id);
    assert_eq!(notes_of(&session, id), 1);
    assert_eq!(left.len(), 1);
    assert_eq!(left[0]["kind"], "doc");
    assert_eq!(left[0]["target"], format!("tisty:doc/{file}"));
    assert_eq!(left[0]["label"], "Notas de firma");
    assert!(left[0].get("gone").is_none());
}

#[test]
fn a_task_reference_reads_with_the_current_title_of_the_other_task() {
    let room = tempfile::tempdir().unwrap();
    let mut session = opened(room.path());
    let id = paged(&mut session, "informe");
    let other = paged(&mut session, "revisar contrato");

    referred(&mut session, id, &format!("tisty:task/{other}"), None).unwrap();
    referred(
        &mut session,
        id,
        &format!("tisty:task/{other}"),
        Some("otra"),
    )
    .unwrap();

    let left = left_of(&session, id);
    assert_eq!(notes_of(&session, id), 1);
    assert_eq!(left.len(), 1);
    assert_eq!(left[0]["kind"], "task");
    assert_eq!(left[0]["target"], format!("tisty:task/{other}"));
    assert_eq!(left[0]["label"], "revisar contrato");
    assert!(left[0].get("gone").is_none());
}

#[test]
fn a_reference_leaves_the_page_of_the_task_untouched() {
    let room = tempfile::tempdir().unwrap();
    let mut session = opened(room.path());
    let id = paged(&mut session, "informe");
    let other = paged(&mut session, "revisar contrato");

    referred(&mut session, id, "https://gl.example/mr/7", None).unwrap();
    referred(&mut session, id, &format!("tisty:task/{other}"), None).unwrap();

    assert_eq!(
        session.state.tasks[&id].description.as_deref(),
        Some("la pagina")
    );
}

#[test]
fn a_task_cannot_point_at_itself() {
    let room = tempfile::tempdir().unwrap();
    let mut session = opened(room.path());
    let id = paged(&mut session, "informe");

    let refused = referred(&mut session, id, &format!("tisty:task/{id}"), None).unwrap_err();

    assert_eq!(refused.code, "referItself");
    assert_eq!(notes_of(&session, id), 0);
}

#[test]
fn a_task_that_does_not_exist_is_refused() {
    let room = tempfile::tempdir().unwrap();
    let mut session = opened(room.path());
    let id = paged(&mut session, "informe");
    let nowhere = ulid::Ulid::generate();

    let unknown = referred(&mut session, id, &format!("tisty:task/{nowhere}"), None).unwrap_err();
    let garbled = referred(&mut session, id, "tisty:task/nope", None).unwrap_err();
    let lost = referred(&mut session, nowhere, "https://gl.example", None).unwrap_err();

    assert_eq!(unknown.code, "notATaskId");
    assert_eq!(garbled.code, "notATaskId");
    assert_eq!(lost.code, "notATaskId");
    assert_eq!(notes_of(&session, id), 0);
}

#[test]
fn a_document_that_does_not_exist_is_refused() {
    let room = tempfile::tempdir().unwrap();
    let mut session = opened(room.path());
    let id = paged(&mut session, "informe");

    let refused = referred(&mut session, id, "tisty:doc/missing.md", None).unwrap_err();

    assert_eq!(refused.code, "noSuchDoc");
    assert_eq!(notes_of(&session, id), 0);
}

#[test]
fn only_web_addresses_are_taken_as_links() {
    let room = tempfile::tempdir().unwrap();
    let mut session = opened(room.path());
    let id = paged(&mut session, "informe");

    for bad in [
        "ftp://files.example/a",
        "not a url",
        "file:///etc/passwd",
        "https://",
    ] {
        let refused = referred(&mut session, id, bad, None).unwrap_err();
        assert_eq!(refused.code, "referNotALink", "{bad}");
    }
    assert_eq!(notes_of(&session, id), 0);
}

#[test]
fn a_closed_task_takes_no_more_references() {
    let room = tempfile::tempdir().unwrap();
    let mut session = opened(room.path());
    let id = paged(&mut session, "informe");
    session.commit(Op::TaskDone { id, filled: false }).unwrap();

    let refused = referred(&mut session, id, "https://gl.example", None).unwrap_err();

    assert_eq!(refused.code, "taskClosed");
}

fn titled(session: &mut Session, title: &str) {
    session
        .commit(Op::TaskAdd {
            id: ulid::Ulid::generate(),
            d: tisty_core::event::TaskAdd::new(title, "a0"),
        })
        .unwrap();
}

#[test]
fn a_state_taken_before_a_commit_does_not_see_it_and_the_session_does() {
    let room = tempfile::tempdir().unwrap();
    let mut session = opened(room.path());
    titled(&mut session, "before");
    let taken = session.state.clone();
    let before = taken.tasks.len();

    titled(&mut session, "after");

    assert_eq!(taken.tasks.len(), before);
    assert_eq!(session.state.tasks.len(), before + 1);
    assert!(!taken.tasks.values().any(|one| one.title == "after"));
    assert!(session.state.tasks.values().any(|one| one.title == "after"));
}

#[test]
fn a_state_taken_before_a_batch_does_not_see_it_either() {
    let room = tempfile::tempdir().unwrap();
    let mut session = opened(room.path());
    let taken = session.state.clone();

    session
        .commit_all(
            ["one", "two"]
                .into_iter()
                .map(|title| Op::TaskAdd {
                    id: ulid::Ulid::generate(),
                    d: tisty_core::event::TaskAdd::new(title, "a0"),
                })
                .collect(),
        )
        .unwrap();

    assert_eq!(taken.tasks.len(), 0);
    assert_eq!(session.state.tasks.len(), 2);
}

#[test]
fn a_photograph_after_a_commit_shows_the_new_task() {
    let room = tempfile::tempdir().unwrap();
    let mut session = opened(room.path());
    titled(&mut session, "before");
    let session = Mutex::new(session);
    let mut clock = crate::clocking::Clock::start("snapshot");
    let (first, _) = photographed(&session, &mut clock, None).unwrap();
    assert!(first.tasks.iter().any(|one| one.title == "before"));
    assert!(!first.tasks.iter().any(|one| one.title == "after"));

    titled(&mut held(&session), "after");
    let (second, _) = photographed(&session, &mut clock, None).unwrap();

    assert!(second.tasks.iter().any(|one| one.title == "after"));
    assert!(first.tasks.iter().all(|one| one.title != "after"));
}
