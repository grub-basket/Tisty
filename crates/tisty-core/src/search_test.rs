use super::*;
use crate::event::{DeviceId, DocAdd, Event, Op, TaskAdd};
use ulid::Ulid;

struct Shelf(Vec<Sighting>);

impl Pages for Shelf {
    fn sightings(
        &mut self,
        query: &str,
        most: usize,
        wanted: &dyn Fn(&str) -> bool,
    ) -> Vec<Sighting> {
        let terms = crate::text::terms(query);
        if terms.is_empty() {
            return Vec::new();
        }
        self.0
            .iter()
            .filter(|one| wanted(&one.id))
            .filter(|one| {
                let flat = crate::text::folded(&one.title);
                terms.iter().all(|term| flat.contains(term.as_str()))
            })
            .take(most)
            .cloned()
            .collect()
    }
}

fn applied(state: &mut State, op: Op) {
    state.apply(&Event::new(
        DeviceId("dev_a".into()),
        jiff::Timestamp::from_millisecond(1).unwrap(),
        op,
    ));
}

fn with_task(state: &mut State, at: u64, title: &str) -> TaskId {
    let id = Ulid::from_parts(1_700_000_000_000 + at, 1);
    applied(
        state,
        Op::TaskAdd {
            id,
            d: TaskAdd::new(title, "a0"),
        },
    );
    id
}

fn with_page(state: &mut State, task: TaskId) -> String {
    let file = crate::task_docs::file_at(task, 1);
    applied(
        state,
        Op::DocAdd {
            id: crate::task_docs::id_at(task, 1),
            d: DocAdd {
                file: file.clone(),
                order: "a0".into(),
                task_of: Some(task),
                ..DocAdd::default()
            },
        },
    );
    file
}

fn sighted(id: &str, title: &str, line: &str) -> Sighting {
    Sighting {
        id: id.into(),
        title: title.into(),
        line: line.into(),
    }
}

fn asking<'r>(
    query: &'r str,
    order: Order,
    papers_most: usize,
    task_readable: &'r dyn Fn(&Task) -> bool,
    doc_readable: &'r dyn Fn(&str) -> bool,
) -> Asked<'r> {
    Asked {
        query,
        scope: Scope::Either,
        order,
        papers_most,
        task_readable,
        doc_readable,
    }
}

fn open_asking(query: &str, order: Order, papers_most: usize) -> Asked<'_> {
    asking(query, order, papers_most, &|_| true, &|_| true)
}

fn titles<'a>(found: &Found<'a>) -> Vec<&'a str> {
    found.tasks.iter().map(|task| task.title.as_str()).collect()
}

#[test]
fn nothing_asked_finds_nothing() {
    let state = State::default();
    let room = tempfile::tempdir().unwrap();
    let mut corpus = Corpus::default();
    let found = search(
        &state,
        &mut Walked {
            root: room.path(),
            corpus: &mut corpus,
        },
        &Asked {
            query: "  ",
            scope: Scope::Either,
            order: Order::Window,
            papers_most: 40,
            task_readable: &|_| true,
            doc_readable: &|_| true,
        },
    );
    assert!(found.tasks.is_empty() && found.papers.is_empty());
}

#[test]
fn the_window_keeps_the_order_of_the_state_and_appends_tasks_found_only_in_their_page() {
    let mut state = State::default();
    with_task(&mut state, 1, "booster plan");
    with_task(&mut state, 2, "Rina booster");
    let quiet = with_task(&mut state, 3, "Zeta");
    let page = with_page(&mut state, quiet);
    let mut shelf = Shelf(vec![
        sighted(&page, "booster notes", "the booster is due"),
        sighted("loose", "booster loose", ""),
    ]);

    let found = search(
        &state,
        &mut shelf,
        &open_asking("booster", Order::Window, 40),
    );

    let (own, _) = state.searching("booster", Scope::Either, usize::MAX);
    let own: Vec<&str> = own.iter().map(|task| task.title.as_str()).collect();
    assert_eq!(own.len(), 2);
    assert_eq!(&titles(&found)[..2], own.as_slice());
    assert_eq!(titles(&found)[2], "Zeta");
    assert_eq!(found.tasks.len(), 3);
    assert_eq!(found.lined[&quiet], "the booster is due");
    let papers: Vec<&str> = found.papers.iter().map(|one| one.id.as_str()).collect();
    assert_eq!(papers, [page.as_str(), "loose"]);
    assert!(found.every_word && found.at_least.is_none() && found.under_half.is_none());
}

#[test]
fn the_agent_puts_the_exact_title_before_a_longer_one_holding_the_same_words() {
    let mut state = State::default();
    with_task(&mut state, 9, "alpha beta notes");
    with_task(&mut state, 1, "alpha beta");
    let mut shelf = Shelf(Vec::new());

    let found = search(
        &state,
        &mut shelf,
        &open_asking("alpha beta", Order::Agent, 40),
    );

    assert_eq!(titles(&found), ["alpha beta", "alpha beta notes"]);
    assert!(found.every_word);
}

#[test]
fn the_agent_puts_the_task_holding_more_words_first_and_drops_the_far_ones() {
    let mut state = State::default();
    with_task(&mut state, 9, "alpha delta");
    with_task(&mut state, 5, "alpha");
    with_task(&mut state, 1, "alpha beta gamma");
    let mut shelf = Shelf(Vec::new());

    let found = search(
        &state,
        &mut shelf,
        &open_asking("alpha beta gamma delta", Order::Agent, 40),
    );

    assert_eq!(titles(&found), ["alpha beta gamma", "alpha delta"]);
    assert!(!found.every_word);
    assert_eq!(found.at_least, Some((2, 4)));
    assert_eq!(found.under_half, None);
}

#[test]
fn the_agent_falls_back_to_each_word_when_no_task_holds_them_all() {
    let mut state = State::default();
    with_task(&mut state, 1, "alpha one");
    with_task(&mut state, 2, "beta two");
    let mut shelf = Shelf(Vec::new());

    let found = search(
        &state,
        &mut shelf,
        &open_asking("alpha beta", Order::Agent, 40),
    );

    assert_eq!(found.tasks.len(), 2);
    assert!(!found.every_word);
    assert_eq!(found.at_least, Some((1, 2)));
}

#[test]
fn a_query_nothing_matches_does_not_claim_a_fallback() {
    let mut state = State::default();
    with_task(&mut state, 1, "alpha one");
    let mut shelf = Shelf(Vec::new());

    let found = search(
        &state,
        &mut shelf,
        &open_asking("zzz yyy", Order::Agent, 40),
    );

    assert!(found.tasks.is_empty() && found.papers.is_empty());
    assert!(found.every_word && found.at_least.is_none());
}

#[test]
fn what_the_reader_cannot_read_is_never_found() {
    let mut state = State::default();
    with_task(&mut state, 1, "alpha open");
    with_task(&mut state, 2, "alpha secret");
    let mut shelf = Shelf(vec![
        sighted("hidden", "alpha hidden", ""),
        sighted("shown", "alpha shown", ""),
    ]);
    let no_secret = |task: &Task| !task.title.contains("secret");
    let no_hidden = |id: &str| id != "hidden";

    for order in [Order::Window, Order::Agent] {
        let found = search(
            &state,
            &mut shelf,
            &asking("alpha", order, 40, &no_secret, &no_hidden),
        );

        assert_eq!(titles(&found), ["alpha open"], "{order:?}");
        let ids: Vec<&str> = found.papers.iter().map(|one| one.id.as_str()).collect();
        assert_eq!(ids, ["shown"], "{order:?}");
    }
}

#[test]
fn a_refused_page_does_not_use_up_the_room_for_documents() {
    let state = State::default();
    let mut shelf = Shelf(vec![
        sighted("refused", "alpha one", ""),
        sighted("b", "alpha two", ""),
        sighted("c", "alpha three", ""),
    ]);
    let no_refused = |id: &str| id != "refused";

    for order in [Order::Window, Order::Agent] {
        let found = search(
            &state,
            &mut shelf,
            &asking("alpha", order, 1, &|_| true, &no_refused),
        );

        assert_eq!(found.papers.len(), 1, "{order:?}");
        assert_ne!(found.papers[0].id, "refused", "{order:?}");
    }
}

#[test]
fn most_documents_caps_what_comes_back_in_both_orders() {
    let state = State::default();
    let mut shelf = Shelf(vec![
        sighted("a", "alpha a", ""),
        sighted("b", "alpha b", ""),
        sighted("c", "alpha c", ""),
    ]);

    let window = search(&state, &mut shelf, &open_asking("alpha", Order::Window, 2));
    let agent = search(&state, &mut shelf, &open_asking("alpha", Order::Agent, 2));

    let window: Vec<&str> = window.papers.iter().map(|one| one.id.as_str()).collect();
    let agent: Vec<&str> = agent.papers.iter().map(|one| one.id.as_str()).collect();
    assert_eq!(window, ["a", "b"]);
    assert_eq!(agent, ["a", "b"]);
}

#[test]
fn the_agent_puts_the_document_named_by_its_title_before_one_found_only_in_its_text() {
    let state = State::default();
    let mut shelf = Shelf(vec![
        sighted("a", "alpha in text", "alpha said here"),
        sighted("b", "alpha by title", ""),
    ]);

    let found = search(&state, &mut shelf, &open_asking("alpha", Order::Agent, 40));

    let ids: Vec<&str> = found.papers.iter().map(|one| one.id.as_str()).collect();
    assert_eq!(ids, ["b", "a"]);
}
