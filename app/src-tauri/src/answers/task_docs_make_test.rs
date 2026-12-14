use super::*;
use crate::answers::papers::saved;
use tisty_core::event::TaskAdd;

fn session() -> (tempfile::TempDir, Session) {
    let tmp = tempfile::tempdir().unwrap();
    let paths = tisty_core::Paths::new(tmp.path().join("data"), tmp.path().join("config"));
    std::fs::create_dir_all(paths.docs()).unwrap();
    let session = Session::at(paths).unwrap();
    (tmp, session)
}

fn task_without_page(session: &mut Session) -> TaskId {
    let id = ulid::Ulid::generate();
    session
        .commit(Op::TaskAdd {
            id,
            d: TaskAdd::new("Mudanza", "a0"),
        })
        .unwrap();
    id
}

#[test]
fn a_page_made_by_the_first_words_is_not_written_over_what_an_agent_wrote_in_it_next() {
    let (_tmp, mut session) = session();
    let task = task_without_page(&mut session);
    let session = Mutex::new(session);

    let file = making(&session, task.to_string(), Some("Mine.\n".into())).unwrap();
    let theirs = "Mine.\n\nNote from the agent.\n";
    tisty_core::docs::write(&held(&session).paths.docs(), &file, theirs).unwrap();

    let refused = saved(
        &session,
        file.clone(),
        "Mine, more.\n".into(),
        None,
        None,
        None,
    );

    assert_eq!(refused.err().unwrap().code, "documentMoved");
    assert_eq!(
        tisty_core::docs::read(&held(&session).paths.docs(), &file).unwrap(),
        theirs
    );
}

#[test]
fn a_page_made_by_the_first_words_takes_the_next_write_when_nobody_touched_it() {
    let (_tmp, mut session) = session();
    let task = task_without_page(&mut session);
    let session = Mutex::new(session);

    let file = making(&session, task.to_string(), Some("Mine.\n".into())).unwrap();

    saved(
        &session,
        file.clone(),
        "Mine, more.\n".into(),
        None,
        None,
        None,
    )
    .unwrap();
    assert_eq!(
        tisty_core::docs::read(&held(&session).paths.docs(), &file).unwrap(),
        "Mine, more.\n"
    );
}
