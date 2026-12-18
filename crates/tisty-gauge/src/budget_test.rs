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
        pace: None,
    }
}

fn paced() -> Budgets {
    let mut budgets = budgets();
    let ci = budgets.runners.get_mut("ci").unwrap();
    ci.insert("open".to_string(), 10.0);
    ci.insert("snapshot".to_string(), 20.0);
    ci.insert("read again".to_string(), 40.0);
    ci.insert("brings".to_string(), 100.0);
    ci.insert("agent brings".to_string(), 80.0);
    budgets.pace = Some(Pace {
        lines: vec![
            "open".into(),
            "snapshot".into(),
            "read again".into(),
            "brings".into(),
            "agent brings".into(),
        ],
        most: 1.6,
        why: None,
    });
    budgets
}

fn slower(by: f64) -> Vec<Measured> {
    vec![
        ms("tick", 10.0),
        ms("open", 10.0 * by),
        ms("snapshot", 20.0 * by),
        ms("read again", 40.0 * by),
        ms("brings", 100.0 * by),
        ms("agent brings", 80.0 * by),
    ]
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
    let lines = budgets().weigh(&[ms("tick", 12.0)], "none").lines;
    assert_eq!(verdict_of(&lines, "tick"), Verdict::Within);
    assert_eq!(lines[0].limit, Some(15.0));
}

#[test]
fn a_held_line_past_its_margin_is_over() {
    let lines = budgets().weigh(&[ms("tick", 16.0)], "none").lines;
    assert_eq!(verdict_of(&lines, "tick"), Verdict::Over);
}

#[test]
fn a_held_line_past_the_margin_but_inside_the_floor_is_within() {
    let mut budgets = budgets();
    budgets.held.get_mut("tick").unwrap().base = 1.0;
    let lines = budgets.weigh(&[ms("tick", 3.5)], "none").lines;
    assert_eq!(verdict_of(&lines, "tick"), Verdict::Within);
}

#[test]
fn a_held_line_past_the_floor_and_the_margin_is_over() {
    let mut budgets = budgets();
    budgets.held.get_mut("tick").unwrap().base = 1.0;
    let lines = budgets.weigh(&[ms("tick", 4.5)], "none").lines;
    assert_eq!(verdict_of(&lines, "tick"), Verdict::Over);
}

#[test]
fn a_held_line_well_under_its_base_is_lower() {
    let lines = budgets().weigh(&[ms("tick", 2.0)], "none").lines;
    assert_eq!(verdict_of(&lines, "tick"), Verdict::Lower);
}

#[test]
fn a_line_own_margin_beats_the_shared_one() {
    let mut budgets = budgets();
    budgets.held.get_mut("tick").unwrap().margin = Some(1.1);
    let lines = budgets.weigh(&[ms("tick", 14.0)], "none").lines;
    assert_eq!(verdict_of(&lines, "tick"), Verdict::Over);
}

#[test]
fn a_runner_base_is_used_for_that_runner() {
    let lines = budgets()
        .weigh(&[ms("tick", 10.0), ms("page", 45.0)], "ci")
        .lines;
    assert_eq!(verdict_of(&lines, "page"), Verdict::Over);
    let lines = budgets()
        .weigh(&[ms("tick", 10.0), ms("page", 21.0)], "ci")
        .lines;
    assert_eq!(verdict_of(&lines, "page"), Verdict::Within);
}

#[test]
fn a_runner_base_is_ignored_for_another_runner() {
    let lines = budgets()
        .weigh(&[ms("tick", 10.0), ms("page", 900.0)], "laptop")
        .lines;
    assert_eq!(verdict_of(&lines, "page"), Verdict::Told);
    assert_eq!(lines[1].base, None);
    assert_eq!(lines[1].limit, None);
}

#[test]
fn a_measure_with_no_base_is_told() {
    let lines = budgets()
        .weigh(&[ms("tick", 10.0), ms("other", 1.0)], "none")
        .lines;
    assert_eq!(verdict_of(&lines, "other"), Verdict::Told);
}

#[test]
fn a_held_name_not_measured_is_unmeasured() {
    let lines = budgets().weigh(&[], "none").lines;
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0].name, "tick");
    assert_eq!(lines[0].verdict, Verdict::Unmeasured);
    assert_eq!(lines[0].value, None);
}

#[test]
fn a_runner_name_not_measured_is_unmeasured_only_on_that_runner() {
    let on_ci = budgets().weigh(&[ms("tick", 10.0)], "ci").lines;
    assert_eq!(verdict_of(&on_ci, "page"), Verdict::Unmeasured);
    let elsewhere = budgets().weigh(&[ms("tick", 10.0)], "laptop").lines;
    assert!(elsewhere.iter().all(|one| one.name != "page"));
}

#[test]
fn failed_keeps_only_over_and_unmeasured() {
    let lines = budgets()
        .weigh(&[ms("tick", 99.0), ms("other", 1.0)], "ci")
        .lines;
    let names: Vec<&str> = failed(&lines).iter().map(|one| one.name.as_str()).collect();
    assert_eq!(names, vec!["tick", "page"]);
}

#[test]
fn nothing_fails_when_every_line_is_within_or_told() {
    let lines = budgets()
        .weigh(&[ms("tick", 10.0), ms("other", 1.0)], "none")
        .lines;
    assert!(failed(&lines).is_empty());
}

#[test]
fn the_summary_names_each_line_and_marks_the_over_ones() {
    let weighed = budgets().weigh(&[ms("tick", 99.0), ms("other", 1.0)], "none");
    let text = summary(&weighed, "none");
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

#[test]
fn a_slower_runner_raises_each_runner_limit_by_its_pace() {
    let mut measured = slower(1.4);
    measured.push(ms("page", 40.0));
    let weighed = paced().weigh(&measured, "ci");
    assert!((weighed.pace - 1.4).abs() < 1e-9);
    assert_eq!(verdict_of(&weighed.lines, "page"), Verdict::Within);
    let page = weighed.lines.iter().find(|one| one.name == "page").unwrap();
    assert!(page.paced);
    assert!((page.limit.unwrap() - 42.0).abs() < 1e-9);
}

#[test]
fn a_regressed_line_on_a_slower_runner_is_still_over() {
    let mut measured = slower(1.4);
    measured.push(ms("page", 43.0));
    let lines = paced().weigh(&measured, "ci").lines;
    assert_eq!(verdict_of(&lines, "page"), Verdict::Over);
}

#[test]
fn two_regressed_references_do_not_move_the_pace() {
    let measured = vec![
        ms("tick", 10.0),
        ms("open", 30.0),
        ms("snapshot", 20.0),
        ms("read again", 400.0),
        ms("brings", 100.0),
        ms("agent brings", 80.0),
    ];
    let weighed = paced().weigh(&measured, "ci");
    assert!((weighed.pace - 1.0).abs() < 1e-9);
    assert_eq!(verdict_of(&weighed.lines, "open"), Verdict::Over);
    assert_eq!(verdict_of(&weighed.lines, "read again"), Verdict::Over);
}

#[test]
fn a_reference_with_no_runner_base_is_unmeasured_on_that_runner() {
    let mut budgets = paced();
    budgets.pace.as_mut().unwrap().lines.push("renamed".into());
    let lines = budgets.weigh(&slower(1.0), "ci").lines;
    assert_eq!(verdict_of(&lines, "renamed"), Verdict::Unmeasured);
    let elsewhere = budgets.weigh(&slower(1.0), "laptop").lines;
    assert!(elsewhere.iter().all(|one| one.name != "renamed"));
}

#[test]
fn the_pace_stops_at_its_most() {
    let weighed = paced().weigh(&slower(3.0), "ci");
    assert_eq!(weighed.measured_pace, Some(3.0));
    assert!((weighed.pace - 1.6).abs() < 1e-9);
    assert_eq!(verdict_of(&weighed.lines, "open"), Verdict::Over);
}

#[test]
fn a_faster_runner_keeps_the_bases_as_they_are() {
    let mut measured = slower(0.5);
    measured.push(ms("page", 31.0));
    let weighed = paced().weigh(&measured, "ci");
    assert!((weighed.pace - 1.0).abs() < 1e-9);
    assert_eq!(verdict_of(&weighed.lines, "page"), Verdict::Over);
}

#[test]
fn with_no_reference_measured_the_pace_is_one() {
    let mut measured = vec![ms("tick", 10.0), ms("page", 31.0)];
    let weighed = paced().weigh(&measured, "ci");
    assert_eq!(weighed.measured_pace, None);
    assert!((weighed.pace - 1.0).abs() < 1e-9);
    assert_eq!(verdict_of(&weighed.lines, "page"), Verdict::Over);
    measured.extend(slower(1.4));
    let elsewhere = paced().weigh(&measured, "laptop");
    assert_eq!(elsewhere.measured_pace, None);
}

#[test]
fn held_lines_and_runner_ratios_are_not_paced() {
    let mut budgets = paced();
    budgets
        .runners
        .get_mut("ci")
        .unwrap()
        .insert("scaling".to_string(), 10.0);
    let mut measured = slower(1.5);
    measured[0] = ms("tick", 16.0);
    measured.push(Measured::once("scaling", Unit::Ratio, 15.5));
    let lines = budgets.weigh(&measured, "ci").lines;
    assert_eq!(verdict_of(&lines, "tick"), Verdict::Over);
    assert_eq!(verdict_of(&lines, "scaling"), Verdict::Over);
}

#[test]
fn the_summary_says_the_pace_and_marks_a_line_it_let_through() {
    let mut measured = slower(1.4);
    measured.push(ms("page", 40.0));
    let text = summary(&paced().weigh(&measured, "ci"), "ci");
    assert!(text.contains("1.40× their bases"));
    assert!(text.contains("ok at this runner's pace"));
    let plain = summary(&budgets().weigh(&[ms("tick", 10.0)], "none"), "none");
    assert!(plain.contains("No reference line was measured"));
}
