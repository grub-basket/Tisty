use super::*;
use crate::event::Event;

fn day(said: &str) -> Date {
    said.parse().unwrap()
}

fn ev(ms: i64, device: &str, op: Op) -> Event {
    Event::new(
        DeviceId(device.into()),
        jiff::Timestamp::from_millisecond(ms).unwrap(),
        op,
    )
}

fn here() -> DeviceId {
    DeviceId("dev_here".into())
}

fn opened_into(root: &Path, state: &mut State, date: Date, words: &Words) -> Opening {
    let device = here();
    let maker = Maker {
        root,
        device: &device,
        by: None,
        writer: &crate::history::Writer::now(root, None),
    };
    let Opened::Ready(opening) = opened(&maker, state, date, words).unwrap() else {
        panic!("the diary was locked");
    };
    for (n, op) in opening.ops.iter().enumerate() {
        state.apply(&ev(1_000 + n as i64, "dev_here", op.clone()));
    }
    opening
}

#[test]
fn a_book_says_diary_on_and_its_year_and_each_page_and_day_are_said_in_the_app_s_language() {
    let book = book(2026, &SPANISH);
    assert!(tisty_markdown::front::diary(&book));
    assert_eq!(crate::docs::titled(&book), "Diario 2026");
    assert_eq!(
        crate::docs::titled(&super::book(2026, &ENGLISH)),
        "Diary 2026"
    );
    assert_eq!(page(11, &SPANISH), "# Noviembre\n");
    assert_eq!(page(11, &ENGLISH), "# November\n");
    assert_eq!(day_title(day("2026-11-15"), &SPANISH), "Domingo 15");
    assert_eq!(day_title(day("2026-11-16"), &ENGLISH), "Monday 16");
    assert_eq!(day_title(day("2026-11-18"), &SPANISH), "Miércoles 18");
    assert!(std::ptr::eq(words_for("es-CL"), *SPANISH));
    assert!(std::ptr::eq(words_for("en-US"), *ENGLISH));
    assert!(std::ptr::eq(words_for("pt-BR"), *ENGLISH));
}

#[test]
fn a_month_is_read_in_any_language_tisty_speaks_and_a_day_by_the_number_in_its_heading() {
    assert_eq!(month_named("Noviembre"), Some(11));
    assert_eq!(month_named("november"), Some(11));
    assert_eq!(month_named("Mayo 2026"), Some(5));
    assert_eq!(month_named("Notas"), None);
    assert_eq!(year_named("Diario 2026"), Some(2026));
    assert_eq!(year_named("Mi diario"), None);
    assert_eq!(day_named("Domingo 15"), Some(15));
    assert_eq!(day_named("Sunday 3"), Some(3));
    assert_eq!(day_named("15 de noviembre de 2026"), Some(15));
    assert_eq!(day_named("Ideas 2027"), None);
    assert_eq!(day_named("Lunes 32"), None);
    assert_eq!(day_named("Notas"), None);
}

#[test]
fn the_first_words_of_a_day_open_its_section_under_the_month() {
    let now = written_on(
        "# Noviembre\n",
        day("2026-11-15"),
        &SPANISH,
        "Paseo con Rina.\n",
    );
    assert_eq!(now, "# Noviembre\n\n## Domingo 15\n\nPaseo con Rina.\n");
}

#[test]
fn more_words_the_same_day_go_at_the_end_of_its_section_and_nothing_else_moves() {
    let was = "# Noviembre\n\n## Domingo 15\n\nPaseo con Rina.\n\n### Tarde\n\nLlamé a Jaime.\n\n\n## Sábado 14\n\nNada.\n";
    let now = written_on(was, day("2026-11-15"), &SPANISH, "Cena con Marisol.");
    assert_eq!(
        now,
        "# Noviembre\n\n## Domingo 15\n\nPaseo con Rina.\n\n### Tarde\n\nLlamé a Jaime.\n\nCena con Marisol.\n\n## Sábado 14\n\nNada.\n"
    );
}

#[test]
fn a_new_day_goes_on_top_above_the_older_ones() {
    let was = "# Noviembre\n\nLo que fue el mes.\n\n## Sábado 14\n\nNada.\n";
    let now = written_on(was, day("2026-11-15"), &SPANISH, "Paseo.");
    assert_eq!(
        now,
        "# Noviembre\n\nLo que fue el mes.\n\n## Domingo 15\n\nPaseo.\n\n## Sábado 14\n\nNada.\n"
    );
}

#[test]
fn a_switch_of_language_writes_in_the_same_day_and_names_a_new_one_in_the_new_language() {
    let was = "# Noviembre\n\n## Domingo 15\n\nPaseo.\n";
    let same = written_on(was, day("2026-11-15"), &ENGLISH, "Dinner.");
    assert_eq!(same, "# Noviembre\n\n## Domingo 15\n\nPaseo.\n\nDinner.\n");
    let next = written_on(was, day("2026-11-16"), &ENGLISH, "Work.");
    assert_eq!(
        next,
        "# Noviembre\n\n## Monday 16\n\nWork.\n\n## Domingo 15\n\nPaseo.\n"
    );
}

#[test]
fn a_heading_written_in_the_day_sits_under_it_and_a_windows_page_keeps_its_line_ends() {
    let now = written_on(
        "# Noviembre\r\n",
        day("2026-11-15"),
        &SPANISH,
        "# Ideas\nuna\n```\n# code\n```",
    );
    assert_eq!(
        now,
        "# Noviembre\r\n\r\n## Domingo 15\r\n\r\n### Ideas\r\nuna\r\n```\r\n# code\r\n```\r\n"
    );
}

#[test]
fn the_first_words_of_a_year_make_its_book_and_its_month_and_the_book_names_the_month() {
    let room = tempfile::tempdir().unwrap();
    let mut state = State::default();
    let opening = opened_into(room.path(), &mut state, day("2026-11-15"), &SPANISH);
    assert!(opening.page_made);
    assert_eq!(opening.ops.len(), 2, "the book and its month");
    let book = state
        .docs
        .values()
        .find(|one| one.file == opening.book)
        .unwrap();
    let page = state
        .docs
        .values()
        .find(|one| one.file == opening.page)
        .unwrap();
    assert!(book.diary);
    assert_eq!(book.title.as_deref(), Some("Diario 2026"));
    assert_eq!(page.page_of, Some(book.id));
    assert_eq!(page.title.as_deref(), Some("Noviembre"));
    let held = books(room.path(), &state);
    assert!(within(&held, page) && within(&held, book));
    assert_eq!(month_of_page(room.path(), &state, page), Some((2026, 11)));

    let whole = named(
        room.path(),
        &crate::history::Writer::now(room.path(), None),
        &opening,
    )
    .unwrap()
    .unwrap();
    assert!(
        whole.contains(&format!("tisty:doc/{}", opening.page)),
        "{whole}"
    );

    let again = opened_into(room.path(), &mut state, day("2026-11-30"), &ENGLISH);
    assert!(!again.page_made && again.ops.is_empty());
    assert_eq!((again.book, again.page), (opening.book, opening.page));
}

#[test]
fn the_last_day_of_a_year_and_the_first_of_the_next_write_in_their_own_books() {
    let room = tempfile::tempdir().unwrap();
    let mut state = State::default();
    let december = opened_into(room.path(), &mut state, day("2026-12-31"), &SPANISH);
    let january = opened_into(room.path(), &mut state, day("2027-01-01"), &SPANISH);
    assert!(january.page_made);
    assert_eq!(january.ops.len(), 2, "a new book and its month");
    assert_ne!(december.book, january.book);
    let book = state
        .docs
        .values()
        .find(|one| one.file == january.book)
        .unwrap();
    assert_eq!(book.title.as_deref(), Some("Diario 2027"));
    let found = book_of(room.path(), &state, 2026).unwrap();
    assert_eq!(found.file, december.book);
}

#[test]
fn a_book_s_newest_page_is_its_latest_month_whatever_language_each_is_named_in() {
    let room = tempfile::tempdir().unwrap();
    let mut state = State::default();
    let november = opened_into(room.path(), &mut state, day("2026-11-15"), &SPANISH);
    let december = opened_into(room.path(), &mut state, day("2026-12-01"), &ENGLISH);
    opened_into(room.path(), &mut state, day("2026-03-02"), &SPANISH);
    let id_of = |file: &str| state.docs.values().find(|one| one.file == file).unwrap().id;

    let newest = newest_page(&state, id_of(&november.book)).unwrap();

    assert_eq!(newest.file, december.page);
    assert_eq!(newest_page(&state, id_of(&november.page)), None);
}

#[test]
fn of_two_books_for_one_year_the_oldest_is_the_diary_and_one_that_stopped_saying_so_is_not() {
    let room = tempfile::tempdir().unwrap();
    let mut state = State::default();
    let first = opened_into(room.path(), &mut state, day("2026-11-15"), &SPANISH);
    let second = crate::docs::create(room.path(), &here(), &super::book(2026, &ENGLISH)).unwrap();
    state.apply(&ev(
        5_000,
        "dev_there",
        Op::DocAdd {
            id: ulid::Ulid::generate(),
            d: DocAdd {
                file: second.id.clone(),
                order: "z".into(),
                said: Some(Said::of(&super::book(2026, &ENGLISH))),
                ..DocAdd::default()
            },
        },
    ));
    assert_eq!(book_of(room.path(), &state, 2026).unwrap().file, first.book);

    let first_id = state
        .docs
        .values()
        .find(|one| one.file == first.book)
        .unwrap()
        .id;
    assert!(books(room.path(), &state).contains(&first_id));

    crate::docs::write(room.path(), &first.book, "# Diario 2026\n").unwrap();
    assert_eq!(book_of(room.path(), &state, 2026).unwrap().file, second.id);
    let held = books(room.path(), &state);
    assert!(!held.contains(&first_id), "it stopped saying it is a diary");
    let mut seen = state.clone();
    out_of_sight(room.path(), &mut seen);
    assert!(seen.docs.contains_key(&first_id));
    assert!(!seen.docs.values().any(|one| one.file == second.id));
}

#[test]
fn a_book_whose_file_is_not_there_keeps_the_diary_shut() {
    let room = tempfile::tempdir().unwrap();
    let mut state = State::default();
    let opening = opened_into(room.path(), &mut state, day("2026-11-15"), &SPANISH);
    let at = crate::docs::resolve(room.path(), &opening.book).unwrap();
    std::fs::remove_file(at).unwrap();
    let page = state
        .docs
        .values()
        .find(|one| one.file == opening.page)
        .unwrap()
        .clone();

    let mut seen = state.clone();
    out_of_sight(room.path(), &mut seen);

    assert!(holds(room.path(), &state, &page));
    assert!(seen.docs.is_empty(), "the month stays out of sight");
}

#[test]
fn only_the_person_opens_the_diary_to_agents() {
    let mut state = State::default();
    state.apply(&ev(
        1,
        "dev_agent",
        Op::DeviceJoin {
            d: DeviceId("dev_agent".into()),
            k: Some(crate::event::DeviceKind::Agent),
            p: None,
        },
    ));
    assert!(state.assistants.contains(&DeviceId("dev_agent".into())));
    state.apply(&ev(2, "dev_agent", Op::DiaryAgents { open: true }));
    assert!(!state.diary_open, "an agent cannot open it for itself");
    state.apply(&ev(3, "dev_here", Op::DiaryAgents { open: true }));
    assert!(state.diary_open);
    state.apply(&ev(4, "dev_here", Op::DiaryAgents { open: false }));
    assert!(!state.diary_open);
}

#[test]
fn the_tasks_closed_on_a_day_are_the_ones_done_that_day_and_not_hidden() {
    let mut state = State::default();
    let zone = jiff::tz::TimeZone::UTC;
    let noon = day("2026-11-15")
        .at(12, 0, 0, 0)
        .to_zoned_datetime(zone.clone())
        .unwrap();
    let ms = noon.timestamp().as_millisecond();
    let mut add = |title: &str, at: i64| {
        let id = ulid::Ulid::generate();
        state.apply(&ev(
            at,
            "dev_here",
            Op::TaskAdd {
                id,
                d: crate::event::TaskAdd::new(title, "a0"),
            },
        ));
        id
    };
    let walk = add("Pasear a Rina", ms - 10);
    let vet = add("Vacuna de Roger", ms - 9);
    let hidden = add("Algo mío", ms - 8);
    let dropped = add("Ya no", ms - 7);
    let yesterday = add("Ayer", ms - 6);
    let open = add("Abierta", ms - 5);
    state.apply(&ev(
        ms + 2,
        "dev_here",
        Op::TaskDone {
            id: vet,
            filled: false,
        },
    ));
    state.apply(&ev(
        ms + 1,
        "dev_here",
        Op::TaskDone {
            id: walk,
            filled: false,
        },
    ));
    state.apply(&ev(
        ms + 3,
        "dev_here",
        Op::TaskDone {
            id: hidden,
            filled: false,
        },
    ));
    state.apply(&ev(ms + 4, "dev_here", Op::TaskHide { id: hidden }));
    state.apply(&ev(ms + 5, "dev_here", Op::TaskDrop { id: dropped }));
    state.apply(&ev(
        ms - 86_400_000,
        "dev_here",
        Op::TaskDone {
            id: yesterday,
            filled: false,
        },
    ));
    let closed: Vec<_> = closed_on(&state, day("2026-11-15"), &zone)
        .into_iter()
        .map(|task| task.id)
        .collect();
    assert_eq!(closed, vec![walk, vet]);
    assert!(!closed.contains(&open));
}

#[test]
fn a_locked_book_still_opens_its_month_but_makes_no_new_one() {
    let room = tempfile::tempdir().unwrap();
    let mut state = State::default();
    let november = opened_into(room.path(), &mut state, day("2026-11-15"), &SPANISH);
    let id = state
        .docs
        .values()
        .find(|one| one.file == november.book)
        .unwrap()
        .id;
    state.apply(&ev(9_000, "dev_here", Op::DocLock { id }));
    let device = here();
    let maker = Maker {
        root: room.path(),
        device: &device,
        by: None,
        writer: &crate::history::Writer::now(room.path(), None),
    };

    let later = opened(&maker, &state, day("2026-11-20"), &SPANISH).unwrap();
    let december = opened(&maker, &state, day("2026-12-01"), &SPANISH).unwrap();

    assert!(
        matches!(&later, Opened::Ready(one) if one.ops.is_empty() && one.page == november.page),
        "a month that is there opens, locked or not: {later:?}"
    );
    assert!(
        matches!(&december, Opened::Locked { book } if *book == november.book),
        "{december:?}"
    );
    assert_eq!(state.docs.len(), 2);
    assert_eq!(
        crate::docs::all(room.path()).len(),
        2,
        "no page was written on disk"
    );
}

fn joined(state: &mut State, device: &str, kind: crate::event::DeviceKind) {
    state.apply(&ev(
        10,
        device,
        Op::DeviceJoin {
            d: DeviceId(device.into()),
            k: Some(kind),
            p: None,
        },
    ));
}

fn runs(state: &mut State, device: &str, release: &str) {
    state.apply(&ev(20, device, Op::DeviceRelease { r: release.into() }));
}

fn with_machines_behind() -> State {
    use crate::event::DeviceKind::{Agent, Machine};
    let mut state = State::default();
    for (device, kind) in [
        ("dev_here", Machine),
        ("dev_laptop", Machine),
        ("dev_desk", Machine),
        ("dev_old", Machine),
        ("dev_bot", Agent),
    ] {
        joined(&mut state, device, kind);
    }
    runs(&mut state, "dev_here", "1.47.1");
    runs(&mut state, "dev_laptop", "1.47.1");
    runs(&mut state, "dev_desk", SINCE);
    state
}

#[test]
fn a_diary_never_begins_while_another_machine_runs_a_tisty_that_would_hand_it_to_its_agents() {
    let room = tempfile::tempdir().unwrap();
    let state = with_machines_behind();
    let device = here();
    let maker = Maker {
        root: room.path(),
        device: &device,
        by: None,
        writer: &crate::history::Writer::now(room.path(), None),
    };

    let waiting = opened(&maker, &state, day("2026-11-16"), &SPANISH).unwrap();

    assert!(
        matches!(&waiting, Opened::Waiting { behind } if *behind == [DeviceId("dev_laptop".into()), DeviceId("dev_old".into())]),
        "only the other machines behind, the silent one among them, hold it: {waiting:?}"
    );
    assert!(!begun(&state));
    assert!(
        crate::docs::all(room.path()).is_empty(),
        "a book was written while the diary waited"
    );
}

#[test]
fn once_the_diary_has_begun_a_machine_behind_holds_no_new_month_or_year() {
    let room = tempfile::tempdir().unwrap();
    let mut state = State::default();
    let november = opened_into(room.path(), &mut state, day("2026-11-15"), &SPANISH);
    joined(&mut state, "dev_laptop", crate::event::DeviceKind::Machine);
    runs(&mut state, "dev_laptop", "1.47.1");
    let device = here();
    let maker = Maker {
        root: room.path(),
        device: &device,
        by: None,
        writer: &crate::history::Writer::now(room.path(), None),
    };

    let december = opened(&maker, &state, day("2026-12-01"), &SPANISH).unwrap();
    let next_year = opened(&maker, &state, day("2027-01-01"), &SPANISH).unwrap();

    assert!(
        matches!(&december, Opened::Ready(one) if one.book == november.book && one.page_made),
        "{december:?}"
    );
    assert!(
        matches!(&next_year, Opened::Ready(one) if one.book != november.book),
        "{next_year:?}"
    );
}

#[test]
fn a_store_has_begun_its_diary_once_a_book_was_made_even_put_away_or_no_longer_saying_so() {
    let room = tempfile::tempdir().unwrap();
    let mut state = State::default();
    assert!(!begun(&state));

    let opening = opened_into(room.path(), &mut state, day("2026-11-15"), &SPANISH);
    assert!(begun(&state));

    let book = state
        .docs
        .values()
        .find(|one| one.file == opening.book)
        .unwrap()
        .id;
    state.apply(&ev(
        5_000,
        "dev_here",
        Op::DocSaid {
            id: book,
            d: Said::of("# Diario 2026\n"),
        },
    ));
    state.apply(&ev(6_000, "dev_here", Op::DocArchive { id: book }));
    assert!(
        begun(&state),
        "a diary put away or stripped of its mark still asks every machine for this release"
    );
}

#[test]
fn new_words_go_at_the_end_of_today_past_a_heading_that_names_no_day() {
    let body = "# Noviembre\n\n## Domingo 15\n\nMañana.\n\n## Para recordar\n\nLa llave.\n\n## Sábado 14\n\nFeria.\n";
    let date: Date = "2026-11-15".parse().unwrap();

    let after = written_on(body, date, &SPANISH, "Cena.");

    assert_eq!(
        after,
        "# Noviembre\n\n## Domingo 15\n\nMañana.\n\n## Para recordar\n\nLa llave.\n\nCena.\n\n## Sábado 14\n\nFeria.\n"
    );
}

#[test]
fn the_diary_and_ideas_marks_stay_once_said_whoever_writes_a_body_without_them() {
    let mut state = State::default();
    state.apply(&ev(
        1,
        "dev_agent",
        Op::DeviceJoin {
            d: DeviceId("dev_agent".into()),
            k: Some(crate::event::DeviceKind::Agent),
            p: None,
        },
    ));
    let marked = |body: &str, id: DocId| Op::DocAdd {
        id,
        d: DocAdd {
            file: id.to_string(),
            order: "a".into(),
            said: Some(Said::of(body)),
            ..DocAdd::default()
        },
    };
    let book = ulid::Ulid::generate();
    let sheet = ulid::Ulid::generate();
    state.apply(&ev(
        2,
        "dev_here",
        marked("---\ndiary: on\n---\n\n# Diario 2026\n", book),
    ));
    state.apply(&ev(
        3,
        "dev_here",
        marked("---\nbrainstorm: on\n---\n\n# Ideas\n", sheet),
    ));
    assert!(state.docs[&book].diary && state.docs[&sheet].brainstorm);

    for (n, device) in ["dev_here", "dev_agent"].into_iter().enumerate() {
        for id in [book, sheet] {
            state.apply(&ev(
                10 + n as i64,
                device,
                Op::DocSaid {
                    id,
                    d: Said::of("# Ya no\n"),
                },
            ));
        }
        assert!(
            state.docs[&book].diary,
            "a body without the mark, written by {device}, leaves the diary a diary"
        );
        assert!(
            state.docs[&sheet].brainstorm,
            "a body without the mark, written by {device}, leaves Ideas a sheet"
        );
    }
}
