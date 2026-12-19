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

#[test]
fn each_plugin_keeps_its_own_count() {
    let mut ward = Ward::default();
    for _ in 1..FAILURES_BEFORE_STOP {
        assert_eq!(ward.failed("kanban"), Failed::Again);
    }
    assert_eq!(ward.failed("calendar"), Failed::Again);

    assert_eq!(ward.failed("kanban"), Failed::Stopped);
}

#[test]
fn a_call_answered_in_time_starts_that_plugin_s_count_again() {
    let mut ward = Ward::default();
    for _ in 1..FAILURES_BEFORE_STOP {
        ward.failed("kanban");
    }
    ward.worked("kanban");
    ward.worked("never-failed");

    assert_eq!(ward.failed("kanban"), Failed::Again);
}

#[test]
fn a_plugin_turned_on_again_starts_with_no_failures_and_its_installer_copy_once_more() {
    let mut ward = Ward::default();
    for _ in 1..FAILURES_BEFORE_STOP {
        ward.failed("cerebro");
    }
    assert_eq!(ward.failed("cerebro"), Failed::BundledBack);
    ward.forget("cerebro");
    for _ in 1..FAILURES_BEFORE_STOP {
        ward.failed("cerebro");
    }

    assert_eq!(ward.failed("cerebro"), Failed::BundledBack);
}

#[test]
fn a_mark_names_its_fault_until_the_plugin_is_turned_on_again() {
    let mut marks = Marks::default();
    marks.stop("kanban", Fault::Silent);

    let kept = Marks::read(&marks.written());
    assert_eq!(kept.stopped("kanban"), Some(Fault::Silent));
    assert_eq!(kept.stopped("calendar"), None);
    let mut kept = kept;
    assert!(kept.again("kanban"));
    assert!(!kept.again("kanban"));
    assert_eq!(kept.stopped("kanban"), None);
}

#[test]
fn marks_that_do_not_read_are_none() {
    assert_eq!(Marks::read(b"not json"), Marks::default());
    assert_eq!(
        Marks::read(br#"{"stopped":{"kanban":"bored"}}"#),
        Marks::default()
    );
}

#[test]
fn each_fault_is_named_as_it_is_written() {
    for fault in [
        Fault::Silent,
        Fault::Unreadable,
        Fault::Flooded,
        Fault::Navigated,
    ] {
        let said = serde_json::to_value(fault).unwrap();
        assert_eq!(Fault::named(said.as_str().unwrap()), Some(fault));
    }
    for other in ["", "denied", "busy", "timeout", "Silent"] {
        assert_eq!(Fault::named(other), None, "{other}");
    }
}
