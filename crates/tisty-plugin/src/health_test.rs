use super::*;

#[test]
fn a_plugin_keeps_going_until_its_failures_in_a_row_reach_the_limit() {
    let mut health = Health::default();
    for _ in 1..FAILURES_BEFORE_STOP {
        assert_eq!(health.failed("kanban"), Failed::Again);
    }

    assert_eq!(health.failed("kanban"), Failed::Stopped);
}

#[test]
fn a_call_that_works_starts_the_count_again() {
    let mut health = Health::default();
    for _ in 1..FAILURES_BEFORE_STOP {
        health.failed("kanban");
    }
    health.worked();

    assert_eq!(health.failed("kanban"), Failed::Again);
}

#[test]
fn an_official_that_keeps_failing_brings_back_the_copy_in_the_installer() {
    let mut health = Health::default();
    for _ in 1..FAILURES_BEFORE_STOP {
        health.failed("agentes");
    }

    assert_eq!(health.failed("agentes"), Failed::BundledBack);
}

#[test]
fn an_official_whose_installer_copy_keeps_failing_is_stopped() {
    let mut health = Health::default();
    for _ in 1..FAILURES_BEFORE_STOP {
        health.failed("agentes");
    }
    assert_eq!(health.failed("agentes"), Failed::BundledBack);
    for _ in 1..FAILURES_BEFORE_STOP {
        assert_eq!(health.failed("agentes"), Failed::Again);
    }

    assert_eq!(health.failed("agentes"), Failed::Stopped);
}
