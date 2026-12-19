use super::*;

fn crash(launches: &mut Launches, loading: &str) {
    launches.begin(true);
    launches.loading(loading);
}

#[test]
fn a_clean_start_then_opened_keeps_loading_plugins() {
    let mut launches = Launches::default();
    assert_eq!(launches.begin(true), Start::WithPlugins);
    launches.opened();
    assert_eq!(launches.begin(true), Start::WithPlugins);
}

#[test]
fn one_crash_still_starts_with_plugins() {
    let mut launches = Launches::default();
    crash(&mut launches, "a");
    assert_eq!(launches.begin(true), Start::WithPlugins);
    assert!(launches.safe().is_none());
}

#[test]
fn two_crashes_in_a_row_go_safe_naming_the_last_plugin_loading() {
    let mut launches = Launches::default();
    crash(&mut launches, "a");
    crash(&mut launches, "b");
    let expected = Safe {
        suspect: Some("b".to_owned()),
    };
    assert_eq!(launches.begin(true), Start::Safe(expected.clone()));
    assert_eq!(launches.safe(), Some(&expected));
}

#[test]
fn crashes_without_plugins_never_count() {
    let mut launches = Launches::default();
    for _ in 0..5 {
        launches.begin(false);
        launches.loading("a");
    }
    assert_eq!(launches.begin(true), Start::WithPlugins);
}

#[test]
fn a_successful_open_between_crashes_resets_the_count() {
    let mut launches = Launches::default();
    crash(&mut launches, "a");
    launches.begin(true);
    launches.opened();
    crash(&mut launches, "b");
    assert_eq!(launches.begin(true), Start::WithPlugins);
}

#[test]
fn once_safe_it_stays_safe_until_resumed() {
    let mut launches = Launches::default();
    crash(&mut launches, "a");
    crash(&mut launches, "b");
    assert!(matches!(launches.begin(true), Start::Safe(_)));
    launches.opened();
    assert!(matches!(launches.begin(true), Start::Safe(_)));
    assert!(matches!(launches.begin(true), Start::Safe(_)));
    launches.opened();
    assert!(launches.safe().is_some());

    launches.resume();

    assert!(launches.safe().is_none());
    assert_eq!(launches.begin(true), Start::WithPlugins);
}

#[test]
fn in_safe_mode_loading_records_nothing() {
    let mut launches = Launches::default();
    crash(&mut launches, "a");
    crash(&mut launches, "b");
    launches.begin(true);
    launches.loading("c");
    launches.begin(true);
    assert_eq!(
        launches.safe(),
        Some(&Safe {
            suspect: Some("b".to_owned())
        })
    );
}

#[test]
fn unreadable_bytes_give_the_default() {
    assert_eq!(Launches::read(b"garbage"), Launches::default());
    assert_eq!(Launches::read(b""), Launches::default());
}

#[test]
fn what_is_written_reads_back() {
    let mut launches = Launches::default();
    crash(&mut launches, "a");
    crash(&mut launches, "b");
    launches.begin(true);
    assert_eq!(Launches::read(&launches.written()), launches);
}

#[test]
fn many_crashes_saturate_instead_of_overflowing() {
    let mut launches = Launches::default();
    for _ in 0..600 {
        crash(&mut launches, "a");
    }
    assert!(matches!(launches.begin(true), Start::Safe(_)));
}

#[test]
fn a_crash_after_every_plugin_loaded_names_no_suspect() {
    let mut launches = Launches::default();
    for _ in 0..2 {
        launches.begin(true);
        launches.loading("kanban");
        launches.loaded();
    }

    assert_eq!(launches.begin(true), Start::Safe(Safe { suspect: None }));
}

#[test]
fn an_official_that_brings_tisty_down_comes_back_from_the_installer_without_safe_mode() {
    let mut launches = Launches::default();
    launches.begin(true);
    launches.loading("agentes");

    assert_eq!(launches.begin(true), Start::WithPlugins);
    assert_eq!(launches.take_restore().as_deref(), Some("agentes"));
    assert_eq!(launches.take_restore(), None);
    assert!(launches.without().is_empty());
}

#[test]
fn an_official_whose_installer_copy_also_falls_is_left_out_instead_of_looping() {
    let mut launches = Launches::default();
    for _ in 0..3 {
        launches.begin(true);
        launches.loading("agentes");
    }

    assert_eq!(launches.begin(true), Start::WithPlugins);
    assert_eq!(launches.without(), ["agentes"]);
    assert_eq!(launches.safe(), None);

    launches.opened();
    assert_eq!(launches.without(), ["agentes"]);
    launches.resume();
    assert!(launches.without().is_empty());
}

#[test]
fn a_good_start_lets_an_official_be_restored_again_later() {
    let mut launches = Launches::default();
    launches.begin(true);
    launches.loading("agentes");
    launches.begin(true);
    launches.opened();
    launches.loading("agentes");
    launches.begin(true);
    launches.loading("agentes");

    launches.begin(true);

    assert!(launches.without().is_empty());
    assert_eq!(launches.take_restore().as_deref(), Some("agentes"));
}

#[test]
fn an_official_crash_is_seen_even_in_safe_mode() {
    let mut launches = Launches::default();
    crash(&mut launches, "kanban");
    crash(&mut launches, "kanban");
    launches.begin(true);
    launches.loading("cerebro");

    assert!(matches!(launches.begin(true), Start::Safe(_)));
    assert_eq!(launches.take_restore().as_deref(), Some("cerebro"));
}

#[test]
fn two_crashed_starts_with_a_community_plugin_loading_fail_that_plugin() {
    let mut launches = Launches::default();
    crash(&mut launches, "kanban-board");
    crash(&mut launches, "kanban-board");
    launches.begin(true);

    assert!(launches.failed("kanban-board"));
    assert!(!launches.failed("other-board"));
}

#[test]
fn only_the_plugin_the_crash_was_laid_on_is_failed() {
    let mut launches = Launches::default();
    crash(&mut launches, "kanban-board");
    crash(&mut launches, "other-board");
    launches.begin(true);

    assert!(launches.failed("other-board"));
    assert!(!launches.failed("kanban-board"));
}

#[test]
fn an_official_that_crashed_twice_ends_without_and_is_failed() {
    let mut launches = Launches::default();
    for _ in 0..3 {
        crash(&mut launches, "agentes");
    }
    launches.begin(true);

    assert_eq!(launches.without(), ["agentes"]);
    assert!(launches.failed("agentes"));
}

#[test]
fn an_official_that_crashed_once_is_not_failed() {
    let mut launches = Launches::default();
    crash(&mut launches, "agentes");
    launches.begin(true);

    assert!(!launches.failed("agentes"));
}

#[test]
fn crashes_with_no_plugin_loading_fail_none() {
    let mut launches = Launches::default();
    for _ in 0..3 {
        launches.begin(true);
        launches.loading("kanban-board");
        launches.loaded();
    }
    launches.begin(true);

    assert!(launches.safe().is_some());
    assert!(!launches.failed("kanban-board"));
}

#[test]
fn nothing_is_failed_before_any_crash_or_after_resuming() {
    let mut launches = Launches::default();
    assert!(!launches.failed("kanban-board"));

    crash(&mut launches, "kanban-board");
    crash(&mut launches, "kanban-board");
    launches.begin(true);
    launches.resume();

    assert!(!launches.failed("kanban-board"));
}
