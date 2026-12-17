use std::time::Duration;

use super::*;

#[test]
fn the_middle_of_an_odd_list_is_its_centre() {
    assert_eq!(middle(&[1.0, 2.0, 9.0]), 2.0);
}

#[test]
fn the_middle_of_an_even_list_is_the_mean_of_its_two_centres() {
    assert_eq!(middle(&[1.0, 2.0, 4.0, 9.0]), 3.0);
}

#[test]
fn the_middle_of_nothing_is_not_a_number() {
    assert!(middle(&[]).is_nan());
}

#[test]
fn the_p95_of_nothing_is_not_a_number() {
    assert!(p95(&[]).is_nan());
}

#[test]
fn the_p95_of_one_value_is_that_value() {
    assert_eq!(p95(&[7.0]), 7.0);
}

#[test]
fn the_p95_of_a_hundred_values_is_the_ninety_fifth() {
    let sorted: Vec<f64> = (1..=100).map(f64::from).collect();
    assert_eq!(p95(&sorted), 95.0);
}

#[test]
fn the_p95_of_twenty_one_values_rounds_up_to_the_twentieth() {
    let sorted: Vec<f64> = (1..=21).map(f64::from).collect();
    assert_eq!(p95(&sorted), 20.0);
}

#[test]
fn times_become_a_sorted_millisecond_measure() {
    let times = [
        Duration::from_millis(30),
        Duration::from_millis(10),
        Duration::from_millis(20),
    ];
    let one = Measured::of_times("tick", &times);
    assert_eq!(one.name, "tick");
    assert_eq!(one.unit, Unit::Ms);
    assert_eq!(one.rounds, 3);
    assert!((one.value - 20.0).abs() < 1e-9);
    assert!((one.p95.unwrap() - 30.0).abs() < 1e-9);
}

#[test]
fn a_single_shot_measure_has_one_round_and_no_p95() {
    let one = Measured::once("bytes", Unit::Bytes, 12.0);
    assert_eq!(one.rounds, 1);
    assert_eq!(one.p95, None);
    assert_eq!(one.value, 12.0);
}

#[test]
fn a_ratio_divides_the_first_value_by_the_second() {
    let over = Measured::once("a", Unit::Ms, 30.0);
    let under = Measured::once("b", Unit::Ms, 10.0);
    let one = ratio("a over b", &over, &under);
    assert_eq!(one.unit, Unit::Ratio);
    assert_eq!(one.name, "a over b");
    assert!((one.value - 3.0).abs() < 1e-9);
}

#[test]
fn a_ratio_of_timed_rounds_divides_the_fastest_rounds() {
    let over = Measured::of_times(
        "a",
        &[
            Duration::from_millis(90),
            Duration::from_millis(30),
            Duration::from_millis(60),
        ],
    );
    let under = Measured::of_times(
        "b",
        &[
            Duration::from_millis(10),
            Duration::from_millis(40),
            Duration::from_millis(50),
        ],
    );
    assert!((ratio("r", &over, &under).value - 3.0).abs() < 1e-6);
}

#[test]
fn a_ratio_over_nothing_does_not_divide_by_zero() {
    let over = Measured::once("a", Unit::Ms, 1.0);
    let under = Measured::once("b", Unit::Ms, 0.0);
    assert!(ratio("r", &over, &under).value.is_finite());
}

#[test]
fn timed_returns_the_work_result() {
    let (took, out) = timed(|| 5);
    assert_eq!(out, 5);
    assert!(took < Duration::from_secs(5));
}
