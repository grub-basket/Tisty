use std::cell::Cell;

use super::*;

fn open_tasks(count: usize) -> State {
    let mut state = State::default();
    for n in 0..count {
        task(&mut state, &format!("Task {n}"), None);
    }
    state
}

#[test]
fn a_stopped_plan_gives_up_with_cancelled_instead_of_a_partial_answer() {
    let state = open_tasks(5);

    let got = plan_until(
        &state,
        &everything(),
        Method::TasksList,
        &json!({}),
        &|| true,
    );

    assert!(matches!(got, Err(Refused::Cancelled)));
}

#[test]
fn a_plan_stopped_halfway_stops_reading_the_rest_of_the_items() {
    let state = open_tasks(50);
    let asked = Cell::new(0usize);

    let got = plan_until(
        &state,
        &everything(),
        Method::TasksList,
        &json!({}),
        &|| {
            asked.set(asked.get() + 1);
            asked.get() > 3
        },
    );

    assert!(matches!(got, Err(Refused::Cancelled)));
    assert!(asked.get() < 10, "walked {} items", asked.get());
}

#[test]
fn a_plan_that_is_never_stopped_answers_like_the_plain_one() {
    let state = open_tasks(4);

    let until = plan_until(
        &state,
        &everything(),
        Method::TasksList,
        &json!({}),
        &|| false,
    );
    let plain = plan(&state, &everything(), Method::TasksList, &json!({}));

    match (until, plain) {
        (Ok(Planned::Ready(a)), Ok(Planned::Ready(b))) => {
            assert_eq!(a.as_array().unwrap().len(), 4);
            assert_eq!(a, b);
        }
        _ => panic!("both plans should be ready"),
    }
}

#[test]
fn a_call_stopped_before_its_files_are_read_never_reads_them() {
    let tmp = room();
    let paths = Paths::new(tmp.path().join("data"), tmp.path().join("config"));

    let got = finish_until(Planned::Ready(json!([1])), &paths, &|| true);

    assert_eq!(got, Err(Refused::Cancelled));
}

#[test]
fn a_call_stopped_while_it_finishes_returns_cancelled_and_not_its_value() {
    let tmp = room();
    let paths = Paths::new(tmp.path().join("data"), tmp.path().join("config"));
    let asked = Cell::new(0);

    let got = finish_until(Planned::Ready(json!([1])), &paths, &|| {
        asked.set(asked.get() + 1);
        asked.get() > 1
    });

    assert_eq!(got, Err(Refused::Cancelled));
}

#[test]
fn a_call_not_stopped_returns_its_value() {
    let tmp = room();
    let paths = Paths::new(tmp.path().join("data"), tmp.path().join("config"));

    let got = finish_until(Planned::Ready(json!([1])), &paths, &|| false);

    assert_eq!(got, Ok(json!([1])));
}

#[test]
fn a_cancelled_call_keeps_its_place_until_its_work_ends() {
    let calls = Calls::default();
    let tickets: Vec<Ticket> = (0..MOST_RUNNING_EACH)
        .map(|n| calls.begin("one-plugin", &format!("c{n}")).unwrap())
        .collect();

    calls.cancel("one-plugin", "c0");

    assert!(tickets[0].stopped());
    assert_eq!(calls.begin("one-plugin", "more").err(), Some(Refused::Busy));
    assert_eq!(calls.running(), MOST_RUNNING_EACH);
    let mut tickets = tickets;
    drop(tickets.remove(0));
    assert!(calls.begin("one-plugin", "more").is_ok());
}

#[test]
fn a_refused_call_takes_no_place_and_a_token_can_be_used_again_once_it_ended() {
    let calls = Calls::default();
    let first = calls.begin("one-plugin", "same").unwrap();
    assert!(calls.begin("one-plugin", "same").is_err());
    assert_eq!(calls.running(), 1);

    drop(first);

    assert_eq!(calls.running(), 0);
    assert!(calls.begin("one-plugin", "same").is_ok());
}

#[test]
fn the_refusals_are_worded_the_way_the_window_reads_them() {
    assert_eq!(Refused::Busy.code(), "busy");
    assert_eq!(Refused::Cancelled.code(), "cancelled");
}
