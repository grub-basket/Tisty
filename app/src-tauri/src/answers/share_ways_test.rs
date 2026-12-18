use super::*;

use tisty_core::api::sharing::share_ways::{Offered, Way};

fn plugin(id: &str) -> Way {
    Way::Plugin(id.to_owned())
}

fn offering(id: &str) -> Ways {
    Ways::with([Offered {
        id: id.to_owned(),
        hosts: vec!["a.example.com".to_owned()],
    }])
}

fn chosen_in(home: &Path, way: Way) {
    let mut chosen = Chosen::default();
    chosen.choose(way);
    chosen.write(home).unwrap();
}

fn code_of(answer: Answer<()>) -> &'static str {
    answer.unwrap_err().code
}

#[test]
fn folio_is_the_only_way_offered_in_the_window_for_now() {
    assert_eq!(ways_here(), Ways::folio_only());
}

#[test]
fn sharing_goes_through_folio_when_nothing_was_ever_chosen() {
    let home = tempfile::tempdir().unwrap();
    assert!(through_folio(&Ways::folio_only(), home.path(), "a.md", false).is_ok());
}

#[test]
fn sharing_goes_through_folio_when_the_choice_file_is_unreadable() {
    let home = tempfile::tempdir().unwrap();
    std::fs::write(home.path().join("share-ways.json"), b"{ not json").unwrap();
    assert!(through_folio(&offering("sender-plugin"), home.path(), "a.md", false).is_ok());
}

#[test]
fn sharing_goes_through_folio_when_it_was_chosen() {
    let home = tempfile::tempdir().unwrap();
    chosen_in(home.path(), Way::Folio);
    assert!(through_folio(&offering("sender-plugin"), home.path(), "a.md", false).is_ok());
}

#[test]
fn a_chosen_plugin_that_is_offered_is_refused_here_as_elsewhere() {
    let home = tempfile::tempdir().unwrap();
    chosen_in(home.path(), plugin("sender-plugin"));
    let answer = through_folio(&offering("sender-plugin"), home.path(), "a.md", false);
    assert_eq!(code_of(answer), ELSEWHERE);
}

#[test]
fn a_chosen_plugin_that_is_not_offered_is_refused_as_unavailable_and_never_falls_back_to_folio() {
    let home = tempfile::tempdir().unwrap();
    chosen_in(home.path(), plugin("sender-plugin"));
    let answer = through_folio(&Ways::folio_only(), home.path(), "a.md", false);
    assert_eq!(code_of(answer), UNAVAILABLE);
}

#[test]
fn a_chosen_plugin_with_no_hosts_is_refused_as_unavailable() {
    let home = tempfile::tempdir().unwrap();
    chosen_in(home.path(), plugin("sender-plugin"));
    let ways = Ways::with([Offered {
        id: "sender-plugin".to_owned(),
        hosts: Vec::new(),
    }]);
    assert_eq!(
        code_of(through_folio(&ways, home.path(), "a.md", false)),
        UNAVAILABLE
    );
}

#[test]
fn a_document_folio_already_holds_stays_with_folio_whatever_was_chosen() {
    let home = tempfile::tempdir().unwrap();
    chosen_in(home.path(), plugin("sender-plugin"));
    assert!(through_folio(&Ways::folio_only(), home.path(), "a.md", true).is_ok());
    assert!(through_folio(&offering("sender-plugin"), home.path(), "a.md", true).is_ok());
}

#[test]
fn a_way_set_for_one_document_does_not_touch_another() {
    let home = tempfile::tempdir().unwrap();
    let mut chosen = Chosen::default();
    chosen.sent("a.md", plugin("sender-plugin"));
    chosen.write(home.path()).unwrap();
    let ways = offering("sender-plugin");
    assert_eq!(
        code_of(through_folio(&ways, home.path(), "a.md", false)),
        ELSEWHERE
    );
    assert!(through_folio(&ways, home.path(), "b.md", false).is_ok());
}

#[test]
fn a_plugin_called_folio_is_not_taken_for_folio() {
    let home = tempfile::tempdir().unwrap();
    std::fs::write(
        home.path().join("share-ways.json"),
        br#"{"usual":"plugin:folio"}"#,
    )
    .unwrap();
    let answer = through_folio(&Ways::folio_only(), home.path(), "a.md", false);
    assert_eq!(code_of(answer), UNAVAILABLE);
}
