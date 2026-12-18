use super::*;
use crate::fakes::Fake;

fn spent_all_day(home: &Path, fake: &Fake) {
    Spent {
        day: today(),
        units: fake.limits().units_a_day,
        ..Spent::default()
    }
    .save(home);
}

#[test]
fn each_charge_goes_to_the_consumer_that_asked_and_the_two_add_up_to_the_total() {
    let home = tempfile::tempdir().unwrap();
    let fake = Fake::drive();
    let tisty = Metered::over(&fake, home.path(), Class::History);
    let person = Metered::over(&fake, home.path(), Class::History).asked_by(Consumer::Person);

    tisty.list("").unwrap();
    person.list("").unwrap();

    let spent = Spent::load(home.path());
    let one = fake.limits().costs.list;
    assert_eq!(spent.tisty.units, one);
    assert_eq!(spent.person.units, one);
    assert_eq!(spent.units, spent.tisty.units + spent.person.units);
    assert_eq!(spent.bytes, spent.tisty.bytes + spent.person.bytes);
    assert_eq!(spent.by(Consumer::Tisty), spent.tisty);
    assert_eq!(spent.by(Consumer::Person), spent.person);
}

#[test]
fn a_meter_asked_for_by_the_person_counts_to_the_person_unless_told_otherwise() {
    let home = tempfile::tempdir().unwrap();
    let fake = Fake::drive();

    Metered::over(&fake, home.path(), Class::Asked)
        .list("")
        .unwrap();

    let spent = Spent::load(home.path());
    assert_eq!(spent.person.units, fake.limits().costs.list);
    assert_eq!(spent.tisty, Tally::default());
}

#[test]
fn a_budget_written_before_spending_was_told_apart_still_loads_and_keeps_growing() {
    let home = tempfile::tempdir().unwrap();
    let fake = Fake::drive();
    std::fs::write(
        home.path().join(FILE),
        format!(r#"{{"day":{},"units":700,"bytes":3000}}"#, today()),
    )
    .unwrap();

    let old = Spent::load(home.path());
    assert_eq!((old.units, old.bytes), (700, 3000));
    assert_eq!(old.person, Tally::default());
    assert_eq!(old.tisty, Tally::default());

    Metered::over(&fake, home.path(), Class::History)
        .list("")
        .unwrap();

    let now = Spent::load(home.path());
    assert_eq!(now.units, 700 + fake.limits().costs.list);
    assert_eq!(now.tisty.units, fake.limits().costs.list);
    assert_eq!(now.person, Tally::default());
}

#[test]
fn what_the_person_asked_for_goes_through_on_a_spent_day() {
    let home = tempfile::tempdir().unwrap();
    let fake = Fake::drive();
    spent_all_day(home.path(), &fake);

    let answer = Metered::over(&fake, home.path(), Class::Asked).list("");

    assert!(answer.is_ok(), "{answer:?}");
    assert!(Spent::load(home.path()).units > fake.limits().units_a_day);
}

#[test]
fn the_same_request_asked_by_tisty_is_stopped_by_a_spent_day() {
    let home = tempfile::tempdir().unwrap();
    let fake = Fake::drive();
    spent_all_day(home.path(), &fake);

    let answer = Metered::over(&fake, home.path(), Class::Asked)
        .asked_by(Consumer::Tisty)
        .list("");

    assert!(matches!(answer, Err(Hitch::Spent)), "{answer:?}");
    assert_eq!(Spent::load(home.path()).tisty, Tally::default());
}
