use jiff::Timestamp;
use ulid::Ulid;

use super::{Since, blocked, first_line, heading_in, held_up, named, paged, said, since, stated};
use crate::Paths;
use crate::event::{DeviceId, DocAdd, Event, Op, PageChange, Paged};
use crate::model::{LogEntry, Status, Task};
use crate::state::State;

const PAGE: &str = "---\ntask: x\n---\n\n## Descripción\n\nMover pagos.\n\n## Pasos\n\n- [ ] Firmar\n\n## Notas\n<!-- Lo que vayas averiguando mientras la haces. -->\n\n## Al cerrarla\n";

#[test]
fn a_first_state_goes_between_the_steps_and_the_notes() {
    let page = stated(PAGE, "**hoy** · Claude\nFalta subir.", "es");
    assert!(
        page.contains("- [ ] Firmar\n\n## Estado\n\n**hoy** · Claude\nFalta subir.\n\n## Notas\n"),
        "{page}"
    );
    assert_eq!(said(&page), Some("**hoy** · Claude\nFalta subir."));
}

#[test]
fn a_new_state_replaces_the_last_whole_and_leaves_the_rest_as_it_was() {
    let once = stated(PAGE, "Uno.\nDos.", "es");
    let twice = stated(&once, "Tres.", "es");
    assert_eq!(
        twice,
        PAGE.replace("## Notas", "## Estado\n\nTres.\n\n## Notas")
    );
}

#[test]
fn without_notes_it_goes_before_the_assistants_or_at_the_end() {
    let page = stated("## Steps\n\n## Assistant notes\n\nOld.\n", "Now.", "en");
    assert_eq!(
        page,
        "## Steps\n\n## State\n\nNow.\n\n## Assistant notes\n\nOld.\n"
    );
    assert_eq!(
        stated("## Steps\n", "Now.", "en"),
        "## Steps\n\n## State\n\nNow.\n"
    );
}

#[test]
fn a_box_or_a_heading_in_a_state_never_becomes_a_step_or_a_section() {
    let page = stated(PAGE, "## Hecho\n- [x] Firmar\n```\nabierto", "es");
    let state = said(&page).unwrap();
    assert!(
        state.starts_with("### Hecho\n- \\[x] Firmar\n```\nabierto\n```"),
        "{state}"
    );
    assert!(page.contains("## Notas"), "{page}");
}

#[test]
fn a_first_state_speaks_the_page_s_language_before_the_settings() {
    assert!(stated(PAGE, "Uno.", "en").contains("## Estado\n"));
    let english = "## Steps\n\n## Notes\n";
    assert!(stated(english, "One.", "es").contains("## State\n"));
    assert!(stated("## Mine\n", "Uno.", "es").contains("## Estado\n"));
}

#[test]
fn a_page_is_read_in_the_language_most_of_its_headings_speak() {
    let english = "## Description\n\n## Steps\n\n## Notes\n";
    assert!(stated(english, "One.", "es").contains("## State\n"));
    let french = "## Description\n\n## Étapes\n\n## Notes\n";
    assert!(stated(french, "Un.", "es").contains("## État\n"));
}

#[test]
fn a_page_in_windows_lines_keeps_them() {
    let page = stated("## Steps\r\n\r\n## Notes\r\n", "One.\r\nTwo.", "en");
    assert_eq!(
        page,
        "## Steps\r\n\r\n## State\r\n\r\nOne.\r\nTwo.\r\n\r\n## Notes\r\n"
    );
}

#[test]
fn both_languages_name_the_section() {
    assert!(named("Estado") && named("State"));
    assert!(!named("Estados") && !named("Notas"));
    assert_eq!(heading_in(&stated(PAGE, "Uno.", "es")), Some("Estado"));
    assert_eq!(heading_in("## Estados\n\nUno.\n"), None);
    assert_eq!(heading_in("## State\n\nOne.\n"), Some("State"));
}

fn at(second: i64) -> Timestamp {
    Timestamp::from_second(second).unwrap()
}

fn device(name: &str) -> DeviceId {
    DeviceId(name.into())
}

fn trail(section: &str, change: PageChange) -> Paged {
    Paged {
        section: section.into(),
        change,
    }
}

#[test]
fn the_trail_says_when_the_state_was_written_and_when_it_was_taken_off() {
    let mut task = Task::new(Ulid::generate(), "x", "a0");
    paged(
        &mut task,
        &trail("Notas", PageChange::Written),
        at(5),
        &device("a0"),
    );
    assert_eq!(task.stated_at, None);
    paged(
        &mut task,
        &trail("Estado", PageChange::Added),
        at(10),
        &device("a0"),
    );
    assert_eq!(task.stated_at, Some(at(10)));
    paged(
        &mut task,
        &trail("Estado", PageChange::Written),
        at(20),
        &device("a0"),
    );
    assert_eq!(task.stated_at, Some(at(20)));
    let away = PageChange::Renamed {
        from: "Estado".into(),
    };
    paged(&mut task, &trail("Resumen", away), at(30), &device("a0"));
    assert_eq!(task.stated_at, None);
    let back = PageChange::Renamed {
        from: "Resumen".into(),
    };
    paged(&mut task, &trail("State", back), at(40), &device("a0"));
    assert_eq!(task.stated_at, Some(at(40)));
    paged(
        &mut task,
        &trail("State", PageChange::Removed),
        at(50),
        &device("a0"),
    );
    assert_eq!(task.stated_at, None);
}

#[test]
fn the_trail_says_which_device_wrote_the_state_and_forgets_it_when_taken_off() {
    let mut task = Task::new(Ulid::generate(), "x", "a0");
    paged(
        &mut task,
        &trail("Estado", PageChange::Added),
        at(10),
        &device("a1"),
    );
    assert_eq!(task.stated_by, Some(device("a1")));
    paged(
        &mut task,
        &trail("Estado", PageChange::Written),
        at(20),
        &device("a2"),
    );
    assert_eq!(task.stated_at, Some(at(20)));
    assert_eq!(task.stated_by, Some(device("a2")));
    paged(
        &mut task,
        &trail("Notas", PageChange::Written),
        at(25),
        &device("a3"),
    );
    assert_eq!(task.stated_by, Some(device("a2")));
    paged(
        &mut task,
        &trail("Estado", PageChange::Removed),
        at(30),
        &device("a2"),
    );
    assert_eq!(task.stated_at, None);
    assert_eq!(task.stated_by, None);
}

fn note(second: i64) -> LogEntry {
    LogEntry {
        step: None,
        id: Ulid::generate(),
        at: at(second),
        tz: None,
        body: "decidido".into(),
        by: None,
        via: None,
        replaces: None,
    }
}

#[test]
fn a_state_grows_old_with_the_steps_that_move_and_the_notes_that_come_after_it() {
    let mut task = Task::new(Ulid::generate(), "x", "a0");
    assert_eq!(since(&State::default(), &task), None);
    task.stated_at = Some(at(10));
    task.steps_moved_at = Some(at(10));
    task.log = vec![note(5)];
    assert_eq!(since(&State::default(), &task), Some(Since::default()));
    assert!(!since(&State::default(), &task).unwrap().old());

    task.steps_moved_at = Some(at(11));
    task.log.push(note(12));
    let later = since(&State::default(), &task).unwrap();
    assert_eq!(
        later,
        Since {
            steps: true,
            notes: 1,
            parts: 0
        }
    );
    assert!(later.old());
}

fn note_by(second: i64, by: &str) -> LogEntry {
    LogEntry {
        by: Some(device(by)),
        ..note(second)
    }
}

fn stated_task(by: &str) -> Task {
    let mut task = Task::new(Ulid::generate(), "x", "a0");
    task.stated_at = Some(at(1000));
    task.stated_by = Some(device(by));
    task
}

#[test]
fn a_note_by_the_same_device_five_minutes_after_the_state_does_not_make_it_old() {
    let mut task = stated_task("a1");
    task.log = vec![note_by(1000 + 5 * 60, "a1")];
    assert_eq!(since(&State::default(), &task), Some(Since::default()));
}

#[test]
fn a_note_by_the_same_device_eleven_minutes_after_the_state_makes_it_old() {
    let mut task = stated_task("a1");
    task.log = vec![note_by(1000 + 11 * 60, "a1")];
    let later = since(&State::default(), &task).unwrap();
    assert_eq!(later.notes, 1);
    assert!(later.old());
}

#[test]
fn a_note_by_another_device_a_minute_after_the_state_makes_it_old() {
    let mut task = stated_task("a1");
    task.log = vec![note_by(1000 + 60, "a2")];
    let later = since(&State::default(), &task).unwrap();
    assert_eq!(later.notes, 1);
    assert!(later.old());
}

#[test]
fn a_note_without_a_device_after_the_state_makes_it_old() {
    let mut task = stated_task("a1");
    task.log = vec![note(1000 + 60)];
    assert_eq!(since(&State::default(), &task).unwrap().notes, 1);
}

fn mother_with_part(moved: i64, hidden: bool) -> (State, Task) {
    let mut mother = Task::new(Ulid::from_parts(1_000_000, 1), "x", "a0");
    mother.stated_at = Some(at(1000));
    let mut part = Task::new(Ulid::from_parts(1_000_000, 2), "part", "a1");
    part.part_of = Some(mother.id);
    part.steps_moved_at = Some(at(moved));
    part.hidden = hidden;
    let mut state = State::default();
    state.tasks.insert(part.id, part);
    state.tasks.insert(mother.id, mother.clone());
    (state, mother)
}

#[test]
fn a_mother_s_state_is_old_once_a_part_moved_after_it() {
    let (state, mother) = mother_with_part(1000 + 11 * 60, false);
    let later = since(&state, &mother).unwrap();
    assert_eq!(
        later,
        Since {
            steps: false,
            notes: 0,
            parts: 1
        }
    );
    assert!(later.old());
}

#[test]
fn a_part_moved_alongside_the_state_does_not_age_it() {
    let (state, mother) = mother_with_part(1000 + 10 * 60, false);
    assert_eq!(since(&state, &mother), Some(Since::default()));
    assert!(!since(&state, &mother).unwrap().old());
}

#[test]
fn a_hidden_part_does_not_count_toward_the_age_of_the_state() {
    let (state, mother) = mother_with_part(1000 + 11 * 60, true);
    assert_eq!(since(&state, &mother).unwrap().parts, 0);
}

#[test]
fn a_line_that_starts_with_blocked_in_either_language_is_blocked() {
    for line in [
        "Blocked: waiting for the key.",
        "Bloqueado: falta la clave.",
        "Bloqueada: falta la clave.",
        "**Bloqueado:** sin acceso",
        "__Blocked:__ on review",
        "> BLOQUEADA: sin acceso",
        "- blocked: on review",
        "> - **Blocked:** on review",
        "  BLOQUEADO: sin acceso",
    ] {
        assert!(blocked(line), "{line}");
    }
}

#[test]
fn a_line_that_only_mentions_blocking_is_not_blocked() {
    for line in [
        "No bloqueado: sigue.",
        "Not blocked: it moves.",
        "Sigue bloqueado: falta la clave.",
        "Was blocked: now free.",
        "Blocked by the key.",
        "Bloqueado sin dos puntos",
        "Unblocked: moving.",
        "",
    ] {
        assert!(!blocked(line), "{line}");
    }
}

fn kept(body: &str, shut: bool) -> (tempfile::TempDir, Paths, State, Task) {
    let room = tempfile::tempdir().unwrap();
    let paths = Paths::new(room.path().join("data"), room.path().join("config"));
    let mut task = Task::new(Ulid::generate(), "Move payments", "a0");
    task.stated_at = Some(at(10));
    if shut {
        task.status = Status::Done;
    }
    let file = crate::task_docs::file_at(task.id, 1);
    crate::docs::write(&paths.docs(), &file, body).unwrap();
    let mut state = State::default();
    state.apply(&Event::new(
        device("dev_person"),
        at(0),
        Op::DocAdd {
            id: crate::task_docs::id_at(task.id, 1),
            d: DocAdd {
                file,
                order: "a0".into(),
                task_of: Some(task.id),
                ..DocAdd::default()
            },
        },
    ));
    (room, paths, state, task)
}

fn page_saying(state: &str) -> String {
    stated(PAGE, state, "es")
}

#[test]
fn the_first_line_of_a_state_skips_the_signature() {
    let (_room, paths, state, task) = kept(
        &page_saying(
            "**2026-12-01 20:29** · Seed

Bloqueado: falta la clave.
Otra.",
        ),
        false,
    );
    assert_eq!(
        first_line(&paths, &state, &task).as_deref(),
        Some("Bloqueado: falta la clave.")
    );
}

#[test]
fn a_blocked_line_after_a_signature_holds_the_task_up() {
    let (_room, paths, state, task) = kept(
        &page_saying(
            "**2026-12-01 20:29** · Seed
Bloqueado: falta la clave.",
        ),
        false,
    );
    assert!(held_up(&paths, &state, &task));
}

#[test]
fn a_plain_state_does_not_hold_the_task_up() {
    let (_room, paths, state, task) = kept(
        &page_saying(
            "**2026-12-01 20:29** · Seed
Falta subir. Bloqueado: no.",
        ),
        false,
    );
    assert!(!held_up(&paths, &state, &task));
}

#[test]
fn a_closed_task_is_never_held_up() {
    let (_room, paths, state, task) = kept(&page_saying("Blocked: waiting."), true);
    assert!(!held_up(&paths, &state, &task));
}

#[test]
fn a_task_never_stated_or_without_a_page_is_not_held_up() {
    let (_room, paths, state, mut task) = kept(&page_saying("Blocked: waiting."), false);
    task.stated_at = None;
    assert!(!held_up(&paths, &state, &task));
    assert_eq!(first_line(&paths, &state, &task), None);
    let other = Task::new(Ulid::generate(), "Other", "a1");
    assert!(!held_up(&paths, &state, &other));
}

fn page_of(paths: &Paths, task: &Task) -> std::path::PathBuf {
    crate::docs::resolve(&paths.docs(), &crate::task_docs::file_at(task.id, 1)).unwrap()
}

#[test]
fn a_page_whose_state_changed_on_disk_is_read_again() {
    let (_room, paths, state, task) = kept(&page_saying("Avanza: uno."), false);
    assert_eq!(
        first_line(&paths, &state, &task).as_deref(),
        Some("Avanza: uno.")
    );

    let file = crate::task_docs::file_at(task.id, 1);
    crate::docs::write(
        &paths.docs(),
        &file,
        &page_saying("Bloqueada: esperando la llave del banco."),
    )
    .unwrap();

    assert_eq!(
        first_line(&paths, &state, &task).as_deref(),
        Some("Bloqueada: esperando la llave del banco.")
    );
    assert!(held_up(&paths, &state, &task));
}

#[test]
fn a_page_read_twice_without_moving_answers_the_same() {
    let (_room, paths, state, task) = kept(&page_saying("Avanza: uno."), false);

    let first = first_line(&paths, &state, &task);
    let second = first_line(&paths, &state, &task);

    assert_eq!(first, second);
    assert_eq!(first.as_deref(), Some("Avanza: uno."));
}

#[test]
fn a_state_told_again_reads_the_page_again_even_if_the_page_is_the_same() {
    let (_room, paths, state, mut task) = kept(&page_saying("Avanza: uno."), false);
    assert_eq!(
        first_line(&paths, &state, &task).as_deref(),
        Some("Avanza: uno.")
    );

    std::fs::remove_file(page_of(&paths, &task)).unwrap();
    assert_eq!(
        first_line(&paths, &state, &task),
        None,
        "a page that went away says nothing"
    );

    let file = crate::task_docs::file_at(task.id, 1);
    crate::docs::write(&paths.docs(), &file, &page_saying("Avanza: uno.")).unwrap();
    task.stated_at = Some(at(99));
    assert_eq!(
        first_line(&paths, &state, &task).as_deref(),
        Some("Avanza: uno.")
    );
}

#[test]
fn a_changed_stated_at_is_not_answered_from_what_was_read_before() {
    let (_room, paths, state, mut task) = kept(&page_saying("Avanza: uno."), false);
    assert_eq!(
        first_line(&paths, &state, &task).as_deref(),
        Some("Avanza: uno.")
    );
    let at_first = page_of(&paths, &task);
    let before = std::fs::metadata(&at_first).unwrap();

    task.stated_at = Some(at(500));
    std::fs::write(
        &at_first,
        page_saying("Avanza: uno.").replace("Avanza: uno.", "Avanza: dos."),
    )
    .unwrap();
    let after = std::fs::metadata(&at_first).unwrap();
    assert_eq!(
        before.len(),
        after.len(),
        "same length, so only the stamp tells"
    );

    assert_eq!(
        first_line(&paths, &state, &task).as_deref(),
        Some("Avanza: dos.")
    );
}

#[test]
fn a_missing_page_gives_no_line() {
    let (_room, paths, state, task) = kept(&page_saying("Avanza: uno."), false);
    std::fs::remove_file(page_of(&paths, &task)).unwrap();

    assert_eq!(first_line(&paths, &state, &task), None);
}

#[test]
fn a_state_opening_with_its_own_heading_leaves_one_state_heading() {
    let page = stated(PAGE, "### Estado\n**Hecho:** x", "es");
    assert!(!page.contains("#### Estado"), "{page}");
    assert!(!page.contains("### Estado"), "{page}");
    assert_eq!(page.matches("Estado").count(), 1, "{page}");
    assert_eq!(said(&page), Some("**Hecho:** x"));
    let english = stated("## Steps\n\n## Notes\n", "## State\nDone.", "en");
    assert_eq!(said(&english), Some("Done."));
    assert_eq!(english.matches("State").count(), 1, "{english}");
}

#[test]
fn a_state_opening_with_another_heading_keeps_it() {
    let page = stated(PAGE, "### Bloqueos\n- uno", "es");
    assert_eq!(said(&page), Some("#### Bloqueos\n- uno"));
}

#[test]
fn a_state_that_is_only_its_own_heading_is_kept_as_sent() {
    let page = stated(PAGE, "### Estado", "es");
    assert!(page.contains("#### Estado"), "{page}");
}

#[test]
fn a_state_with_its_own_heading_in_windows_lines_still_drops_it() {
    let page = stated(
        "## Steps\r\n\r\n## Notes\r\n",
        "### State\r\nOne.\r\nTwo.",
        "en",
    );
    assert_eq!(
        page,
        "## Steps\r\n\r\n## State\r\n\r\nOne.\r\nTwo.\r\n\r\n## Notes\r\n"
    );
}

#[test]
fn the_first_line_of_a_state_skips_a_heading() {
    let (_room, paths, state, task) = kept(
        &page_saying("### Bloqueos\n\nFalta la clave.\nOtra."),
        false,
    );
    assert_eq!(
        first_line(&paths, &state, &task).as_deref(),
        Some("Falta la clave.")
    );
}
