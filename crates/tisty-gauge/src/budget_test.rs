use std::collections::BTreeMap;

use super::*;

fn budgets() -> Budgets {
    let mut floors = BTreeMap::new();
    floors.insert("ms".to_string(), 3.0);
    let mut held = BTreeMap::new();
    held.insert(
        "tick".to_string(),
        Held {
            base: 10.0,
            margin: None,
            why: None,
        },
    );
    let mut ci = BTreeMap::new();
    ci.insert("page".to_string(), 20.0);
    let mut runners = BTreeMap::new();
    runners.insert("ci".to_string(), ci);
    Budgets {
        margin: 1.5,
        floors,
        held,
        runners,
    }
}

fn ms(name: &str, value: f64) -> Measured {
    Measured::once(name, Unit::Ms, value)
}

fn verdict_of(lines: &[Line], name: &str) -> Verdict {
    lines
        .iter()
        .find(|one| one.name == name)
        .unwrap()
        .verdict
        .clone()
}

#[test]
fn a_held_line_inside_its_limit_is_within() {
    let lines = budgets().weigh(&[ms("tick", 12.0)], "none");
    assert_eq!(verdict_of(&lines, "tick"), Verdict::Within);
    assert_eq!(lines[0].limit, Some(15.0));
}

#[test]
fn a_held_line_past_its_margin_is_over() {
    let lines = budgets().weigh(&[ms("tick", 16.0)], "none");
    assert_eq!(verdict_of(&lines, "tick"), Verdict::Over);
}

#[test]
fn a_held_line_past_the_margin_but_inside_the_floor_is_within() {
    let mut budgets = budgets();
    budgets.held.get_mut("tick").unwrap().base = 1.0;
    let lines = budgets.weigh(&[ms("tick", 3.5)], "none");
    assert_eq!(verdict_of(&lines, "tick"), Verdict::Within);
}

#[test]
fn a_held_line_past_the_floor_and_the_margin_is_over() {
    let mut budgets = budgets();
    budgets.held.get_mut("tick").unwrap().base = 1.0;
    let lines = budgets.weigh(&[ms("tick", 4.5)], "none");
    assert_eq!(verdict_of(&lines, "tick"), Verdict::Over);
}

#[test]
fn a_held_line_well_under_its_base_is_lower() {
    let lines = budgets().weigh(&[ms("tick", 2.0)], "none");
    assert_eq!(verdict_of(&lines, "tick"), Verdict::Lower);
}

#[test]
fn a_line_own_margin_beats_the_shared_one() {
    let mut budgets = budgets();
    budgets.held.get_mut("tick").unwrap().margin = Some(1.1);
    let lines = budgets.weigh(&[ms("tick", 14.0)], "none");
    assert_eq!(verdict_of(&lines, "tick"), Verdict::Over);
}

#[test]
fn a_runner_base_is_used_for_that_runner() {
    let lines = budgets().weigh(&[ms("tick", 10.0), ms("page", 45.0)], "ci");
    assert_eq!(verdict_of(&lines, "page"), Verdict::Over);
    let lines = budgets().weigh(&[ms("tick", 10.0), ms("page", 21.0)], "ci");
    assert_eq!(verdict_of(&lines, "page"), Verdict::Within);
}

#[test]
fn a_runner_base_is_ignored_for_another_runner() {
    let lines = budgets().weigh(&[ms("tick", 10.0), ms("page", 900.0)], "laptop");
    assert_eq!(verdict_of(&lines, "page"), Verdict::Told);
    assert_eq!(lines[1].base, None);
    assert_eq!(lines[1].limit, None);
}

#[test]
fn a_measure_with_no_base_is_told() {
    let lines = budgets().weigh(&[ms("tick", 10.0), ms("other", 1.0)], "none");
    assert_eq!(verdict_of(&lines, "other"), Verdict::Told);
}

#[test]
fn a_held_name_not_measured_is_unmeasured() {
    let lines = budgets().weigh(&[], "none");
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0].name, "tick");
    assert_eq!(lines[0].verdict, Verdict::Unmeasured);
    assert_eq!(lines[0].value, None);
}

#[test]
fn a_runner_name_not_measured_is_unmeasured_only_on_that_runner() {
    let on_ci = budgets().weigh(&[ms("tick", 10.0)], "ci");
    assert_eq!(verdict_of(&on_ci, "page"), Verdict::Unmeasured);
    let elsewhere = budgets().weigh(&[ms("tick", 10.0)], "laptop");
    assert!(elsewhere.iter().all(|one| one.name != "page"));
}

#[test]
fn failed_keeps_only_over_and_unmeasured() {
    let lines = budgets().weigh(&[ms("tick", 99.0), ms("other", 1.0)], "ci");
    let names: Vec<&str> = failed(&lines).iter().map(|one| one.name.as_str()).collect();
    assert_eq!(names, vec!["tick", "page"]);
}

#[test]
fn nothing_fails_when_every_line_is_within_or_told() {
    let lines = budgets().weigh(&[ms("tick", 10.0), ms("other", 1.0)], "none");
    assert!(failed(&lines).is_empty());
}

#[test]
fn the_summary_names_each_line_and_marks_the_over_ones() {
    let lines = budgets().weigh(&[ms("tick", 99.0), ms("other", 1.0)], "none");
    let text = summary(&lines, "none");
    assert!(text.contains("Runner `none`"));
    assert!(text.contains("| tick |"));
    assert!(text.contains("| other |"));
    assert!(text.contains("**over**"));
    assert!(text.contains("told"));
}

#[test]
fn the_summary_marks_what_was_not_measured() {
    let text = summary(&budgets().weigh(&[], "none"), "none");
    assert!(text.contains("**not measured**"));
}

#[test]
fn a_base_keeps_timed_measures_and_ratios_not_held_alike_everywhere() {
    let many = Measured::of_times(
        "many",
        &[
            std::time::Duration::from_millis(10),
            std::time::Duration::from_millis(20),
            std::time::Duration::from_millis(30),
        ],
    );
    let measured = vec![
        many,
        Measured::once("once", Unit::Ms, 5.0),
        Measured::once("bytes", Unit::Bytes, 5.0),
        Measured::once("count", Unit::Count, 5.0),
        Measured::once("scaling", Unit::Ratio, 8.086),
        Measured::once("tick", Unit::Ratio, 3.0),
    ];
    let base = budgets().base_for(&measured);
    assert_eq!(base.len(), 2);
    assert!((base["many"] - 20.0).abs() < 1e-9);
    assert!((base["scaling"] - 8.09).abs() < 1e-9);
}
