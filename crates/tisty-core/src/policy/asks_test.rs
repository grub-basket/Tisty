use serde_json::json;

use super::*;
use crate::Op;
use crate::event::DeviceKind;

const AFTER: i64 = 1_801_440_000_000 + 60_000;

fn ev(ms: i64, device: &str, op: Op) -> Event {
    Event::new(
        DeviceId(device.into()),
        jiff::Timestamp::from_millisecond(ms).unwrap(),
        op,
    )
}

fn step(id: Ulid, d: Step) -> Op {
    Op::DocAsk(Asking { id, d })
}

fn agent() -> DeviceId {
    DeviceId("dev_agent".into())
}

fn with_an_agent() -> State {
    let mut state = State::default();
    state.apply(&ev(
        1,
        "dev_agent",
        Op::DeviceJoin {
            d: agent(),
            k: Some(DeviceKind::Agent),
            p: None,
        },
    ));
    state
}

fn yes(reach: Reach) -> Step {
    Step::Answer(Answer { yes: true, reach })
}

#[test]
fn only_an_assistant_asks_only_the_person_answers_and_only_the_asker_spends() {
    let mut state = with_an_agent();
    let doc = Ulid::generate();
    let (by_person, by_agent) = (Ulid::generate(), Ulid::generate());
    state.apply(&ev(AFTER, "dev_here", step(by_person, Step::Ask { doc })));
    state.apply(&ev(AFTER, "dev_agent", step(by_agent, Step::Ask { doc })));
    assert!(!state.asks.asked.contains_key(&by_person));
    assert!(state.asks.asked.contains_key(&by_agent));

    state.apply(&ev(
        AFTER + 1,
        "dev_agent",
        step(by_agent, yes(Reach::Always)),
    ));
    assert_eq!(
        let_in(&state, &agent(), doc),
        None,
        "an agent cannot say yes for itself"
    );
    state.apply(&ev(AFTER + 2, "dev_here", step(by_agent, yes(Reach::Once))));
    assert_eq!(let_in(&state, &agent(), doc), Some((by_agent, Reach::Once)));
    state.apply(&ev(AFTER + 3, "dev_here", step(by_agent, Step::Spend)));
    assert!(
        let_in(&state, &agent(), doc).is_some(),
        "only the asker spends it"
    );
    state.apply(&ev(AFTER + 4, "dev_agent", step(by_agent, Step::Spend)));
    assert_eq!(
        let_in(&state, &agent(), doc),
        None,
        "a yes for once is spent"
    );
}

#[test]
fn one_ask_per_document_a_few_open_at_once_and_a_no_is_never_asked_again() {
    let mut state = with_an_agent();
    let docs: Vec<Ulid> = (0..5).map(|_| Ulid::generate()).collect();
    let first = Ulid::generate();
    state.apply(&ev(
        AFTER,
        "dev_agent",
        step(first, Step::Ask { doc: docs[0] }),
    ));
    state.apply(&ev(
        AFTER,
        "dev_agent",
        step(Ulid::generate(), Step::Ask { doc: docs[0] }),
    ));
    assert_eq!(state.asks.asked.len(), 1);
    for doc in &docs[1..] {
        state.apply(&ev(
            AFTER,
            "dev_agent",
            step(Ulid::generate(), Step::Ask { doc: *doc }),
        ));
    }
    assert_eq!(state.asks.asked.len(), ASKS_AT_MOST);
    assert!(!may_ask(&state, &agent(), docs[4]));

    state.apply(&ev(
        AFTER + 1,
        "dev_here",
        step(
            first,
            Step::Answer(Answer {
                yes: false,
                reach: Reach::Always,
            }),
        ),
    ));
    assert!(!may_ask(&state, &agent(), docs[0]), "a no stands");
    assert!(may_ask(&state, &agent(), docs[4]), "one less waits");
    state.apply(&ev(AFTER + 2, "dev_here", step(first, yes(Reach::Always))));
    assert!(
        let_in(&state, &agent(), docs[0]).is_some(),
        "the person's last word stands"
    );
    let no = Step::Answer(Answer {
        yes: false,
        reach: Reach::Always,
    });
    state.apply(&ev(AFTER + 3, "dev_here", step(first, no)));
    assert_eq!(
        let_in(&state, &agent(), docs[0]),
        None,
        "a yes is taken back"
    );
}

#[test]
fn a_spent_yes_for_once_may_be_asked_again() {
    let mut state = with_an_agent();
    let doc = Ulid::generate();
    let id = Ulid::generate();
    for (at, device, d) in [
        (0, "dev_agent", Step::Ask { doc }),
        (1, "dev_here", yes(Reach::Once)),
        (2, "dev_agent", Step::Spend),
    ] {
        state.apply(&ev(AFTER + at, device, step(id, d)));
    }
    assert!(may_ask(&state, &agent(), doc));
}

#[test]
fn an_answer_or_a_spend_dated_before_its_ask_lands_the_same_in_either_order() {
    let doc = Ulid::generate();
    let id = Ulid::generate();
    let ask = |at| ev(AFTER + at, "dev_agent", step(id, Step::Ask { doc }));
    let answer = |at| ev(AFTER + at, "dev_here", step(id, yes(Reach::Once)));
    let spend = |at| ev(AFTER + at, "dev_agent", step(id, Step::Spend));
    let landed = |events: Vec<Event>| {
        let mut state = with_an_agent();
        for one in &events {
            state.apply(one);
        }
        state
            .asks
            .asked
            .get(&id)
            .cloned()
            .map(|one| (one.answer, one.spent))
    };
    let answered = Some((
        Some(Answer {
            yes: true,
            reach: Reach::Once,
        }),
        false,
    ));
    assert_eq!(landed(vec![ask(1), answer(2)]), answered);
    assert_eq!(landed(vec![answer(0), ask(1)]), answered);
    let spent = Some((
        Some(Answer {
            yes: true,
            reach: Reach::Once,
        }),
        true,
    ));
    assert_eq!(landed(vec![ask(1), answer(2), spend(3)]), spent);
    assert_eq!(landed(vec![answer(0), spend(1), ask(2)]), spent);
    assert_eq!(landed(vec![ask(1), spend(2), answer(3)]), spent);
}

#[test]
fn a_yes_covers_the_book_and_its_pages() {
    let mut state = with_an_agent();
    let book = Ulid::generate();
    let month = Ulid::generate();
    for (id, page_of) in [(book, None), (month, Some(book))] {
        state.apply(&ev(
            2,
            "dev_here",
            Op::DocAdd {
                id,
                d: crate::event::DocAdd {
                    file: id.to_string(),
                    order: "a".into(),
                    page_of,
                    ..Default::default()
                },
            },
        ));
    }
    assert_eq!(asked_for(&state, month), book);
    let id = Ulid::generate();
    state.apply(&ev(AFTER, "dev_agent", step(id, Step::Ask { doc: book })));
    state.apply(&ev(AFTER + 1, "dev_here", step(id, yes(Reach::Always))));
    assert!(let_in(&state, &agent(), month).is_some());
    assert!(let_in(&state, &agent(), book).is_some());
    assert!(let_in(&state, &DeviceId("dev_other".into()), book).is_none());
}

#[test]
fn a_step_of_any_shape_is_read_and_one_before_the_cut_decides_nothing() {
    for d in [
        json!({ "step": "dance" }),
        json!([1]),
        json!({ "step": "ask", "doc": "nope" }),
    ] {
        let line = json!({
            "v": 20, "ts": "2027-02-01T00:01:00Z", "by": "dev_agent",
            "op": "doc.ask", "id": Ulid::generate().to_string(), "d": d,
        });
        let read: Event = serde_json::from_value(line).unwrap();
        assert!(matches!(
            read.op,
            Op::DocAsk(Asking {
                d: Step::Unknown,
                ..
            })
        ));
    }
    let op = step(
        Ulid::generate(),
        Step::Ask {
            doc: Ulid::generate(),
        },
    );
    assert!(op.is_optional());
    assert!(crate::event::KNOWN_OPS.contains(&"doc.ask"));
    assert_eq!(op.layer(), None);
    let mut state = with_an_agent();
    state.apply(&ev(1_000, "dev_agent", op));
    assert!(state.asks.asked.is_empty());
}
