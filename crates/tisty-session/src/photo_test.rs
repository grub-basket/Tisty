use tisty_core::event::TaskAdd;
use tisty_core::model::DateSpec;
use tisty_core::{Op, Paths};
use ulid::Ulid;

use super::*;
use crate::{Desk, Ledger};

const TODAY: jiff::civil::Date = jiff::civil::date(2026, 3, 2);

fn desk_in(room: &tempfile::TempDir) -> Ledger {
    Ledger::open(Paths::new(
        room.path().join("data"),
        room.path().join("config"),
    ))
    .unwrap()
}

fn add(desk: &mut Ledger, d: TaskAdd) -> TaskId {
    let id = Ulid::generate();
    desk.commit_all(vec![Op::TaskAdd { id, d }]).unwrap();
    id
}

fn photo_of(desk: &Ledger) -> Snapshot {
    taken(
        desk.state(),
        desk.paths(),
        desk.config(),
        Some("es".to_string()),
        None,
        TODAY,
    )
    .unwrap()
}

#[test]
fn the_photo_counts_every_open_task_and_the_ones_due_today() {
    let room = tempfile::tempdir().unwrap();
    let mut desk = desk_in(&room);
    let mut dated = TaskAdd::new("pay the rent", "a0");
    dated.date = Some(DateSpec::floating(TODAY.at(9, 0, 0, 0), "UTC"));
    add(&mut desk, dated);
    add(&mut desk, TaskAdd::new("someday maybe", "a1"));
    let mut later = TaskAdd::new("renew the passport", "a2");
    later.date = Some(DateSpec::floating(
        TODAY
            .checked_add(jiff::Span::new().days(9))
            .unwrap()
            .at(9, 0, 0, 0),
        "UTC",
    ));
    add(&mut desk, later);

    let photo = photo_of(&desk);

    assert_eq!(photo.total, 3);
    assert_eq!(photo.tasks.len(), 3);
    assert_eq!(photo.counts["tasks"], 2);
    assert_eq!(photo.counts["upcoming"], 1);
    assert_eq!(photo.counts["all"], 3);
    assert_eq!(photo.locale.as_deref(), Some("es"));
}

#[test]
fn the_photo_names_this_machine_by_its_device_id() {
    let room = tempfile::tempdir().unwrap();
    let desk = desk_in(&room);

    let photo = photo_of(&desk);

    assert_eq!(photo.machine_here, desk.config().device_id.0);
}

#[test]
fn wholes_count_their_open_and_closed_parts() {
    let room = tempfile::tempdir().unwrap();
    let mut desk = desk_in(&room);
    let whole = add(&mut desk, TaskAdd::new("move house", "a0"));
    let mut first = TaskAdd::new("book the van", "b0");
    first.part_of = Some(whole);
    let mut second = TaskAdd::new("pack the books", "b1");
    second.part_of = Some(whole);
    let done = add(&mut desk, first);
    add(&mut desk, second);
    desk.commit_all(vec![Op::TaskDone {
        id: done,
        filled: false,
    }])
    .unwrap();

    let photo = photo_of(&desk);

    let counted = &photo.wholes[&whole.to_string()];
    assert_eq!(counted.title, "move house");
    assert_eq!((counted.open, counted.closed, counted.away), (1, 1, 0));
    assert!(counted.working);
}

#[test]
fn a_task_without_parts_is_no_whole() {
    let room = tempfile::tempdir().unwrap();
    let mut desk = desk_in(&room);
    add(&mut desk, TaskAdd::new("water the plants", "a0"));

    assert!(wholes(desk.state()).is_empty());
    assert!(photo_of(&desk).wholes.is_empty());
}

// A thousand tasks, each with a long description and forty notes, as an agent's tasks grow.
fn heavy(room: &tempfile::TempDir, count: usize) -> (Ledger, tisty_core::State) {
    let mut desk = desk_in(room);
    let first = add(&mut desk, TaskAdd::new("the first of many", "a0"));
    let mut ops = vec![Op::TaskDescribe {
        id: first,
        d: tisty_core::event::Body {
            body: Some("a line of what to do. ".repeat(380)),
        },
    }];
    for at in 0..40 {
        ops.push(Op::TaskLog {
            id: first,
            d: tisty_core::event::LogAdd::new(
                Ulid::generate(),
                format!(
                    "note {at}: {}",
                    "what was found and what was decided. ".repeat(5)
                ),
            ),
        });
    }
    desk.commit_all(ops).unwrap();
    let model = desk.state().tasks[&first].clone();
    let mut state = desk.state().clone();
    for at in 1..count {
        let id = Ulid::generate();
        let mut one = model.clone();
        one.id = id;
        one.title = format!("task number {at}");
        one.order = format!("a{at:05}");
        state.tasks.insert(id, one);
    }
    (desk, state)
}

#[test]
#[ignore = "a measurement: cargo test -p tisty-session weigh -- --ignored --nocapture"]
fn weigh_a_thousand_tasks_with_notes() {
    let room = tempfile::tempdir().unwrap();
    let (desk, state) = heavy(&room, 1000);
    for most in [None, Some(200)] {
        let view: View = serde_json::from_value(serde_json::json!({ "most": most })).unwrap();
        let mut took = Vec::new();
        let mut size = 0;
        for _ in 0..7 {
            let began = std::time::Instant::now();
            let photo = taken(
                &state,
                desk.paths(),
                desk.config(),
                None,
                Some(view.clone()),
                TODAY,
            )
            .unwrap();
            let said = serde_json::to_vec(&photo).unwrap();
            size = said.len();
            if let Ok(out) = std::env::var("TISTY_WEIGH_OUT") {
                let named = format!("{out}/photo-{}.json", most.unwrap_or(0));
                std::fs::write(named, &said).unwrap();
            }
            took.push(began.elapsed().as_secs_f64() * 1000.0);
        }
        took.sort_by(f64::total_cmp);
        println!(
            "most {most:?}: {size} bytes, taken and serialized in {:.1} ms (median of 7)",
            took[3]
        );
    }
}

#[test]
fn tags_in_use_keeps_the_order_and_the_counts_of_each_tag() {
    let room = tempfile::tempdir().unwrap();
    let mut desk = desk_in(&room);
    let tagged = |title: &str, tags: &[&str]| {
        let mut d = TaskAdd::new(title, "a0");
        d.tags = tags.iter().map(|one| one.parse().unwrap()).collect();
        d
    };
    add(&mut desk, tagged("one", &["zeta", "alfa", "alfa"]));
    let hidden = add(&mut desk, tagged("two", &["alfa", "mid"]));
    add(&mut desk, tagged("three", &["alfa"]));
    desk.commit_all(vec![Op::TaskHide { id: hidden }]).unwrap();

    let found: Vec<(String, usize, usize)> = summing::tags_in_use(desk.state())
        .into_iter()
        .map(|one| (one.tag, one.tasks, one.docs))
        .collect();

    assert_eq!(
        found,
        vec![
            ("alfa".to_string(), 2, 0),
            ("mid".to_string(), 0, 0),
            ("zeta".to_string(), 1, 0),
        ]
    );
}
