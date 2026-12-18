use super::*;

fn grant(id: &str, required: bool, reach: Reach) -> Grant {
    Grant {
        id: id.to_owned(),
        required,
        reach,
    }
}

fn record(id: &str, api: &str, provenance: Provenance) -> Installed {
    Installed {
        id: id.to_owned(),
        name: "Kanban".to_owned(),
        version: "1.0.0".to_owned(),
        api: api.to_owned(),
        print: "abc".to_owned(),
        provenance,
        declared: vec![
            grant("docs.read", false, Reach::Folder("A".to_owned())),
            grant("network", false, Reach::Hosts(vec!["a.com".to_owned()])),
        ],
        granted: vec![grant("docs.read", false, Reach::Folder("A".to_owned()))],
    }
}

#[test]
fn an_installed_record_round_trips_through_json() {
    let was = record("kanban-board", "1.0.0", Provenance::Listed);
    let text = serde_json::to_string(&was).unwrap();
    assert_eq!(serde_json::from_str::<Installed>(&text).unwrap(), was);
}

#[test]
fn a_served_api_is_ready() {
    let one = record("kanban-board", "1.0.0", Provenance::Loose);
    assert_eq!(one.standing(&[(1, 0)]), Standing::Ready);
}

#[test]
fn an_api_major_no_longer_served_is_disabled() {
    let one = record("kanban-board", "1.0.0", Provenance::Loose);
    assert_eq!(
        one.standing(&[(2, 0)]),
        Standing::Disabled(Refusal::ApiMajor(Version::new(1, 0, 0)))
    );
}

#[test]
fn an_api_ahead_of_tisty_is_disabled() {
    let one = record("kanban-board", "1.3.0", Provenance::Loose);
    assert_eq!(
        one.standing(&[(1, 0)]),
        Standing::Disabled(Refusal::ApiAhead(Version::new(1, 3, 0)))
    );
}

#[test]
fn an_unreadable_api_is_disabled() {
    let one = record("kanban-board", "garbage", Provenance::Loose);
    assert_eq!(
        one.standing(&[(1, 0)]),
        Standing::Disabled(Refusal::ApiUnreadable("garbage".to_owned()))
    );
}

#[test]
fn only_a_reserved_id_with_a_review_is_official() {
    assert!(record("agentes", "1.0.0", Provenance::Reviewed).is_official());
    assert!(record("tisty", "1.0.0", Provenance::ReviewedToChangeTisty).is_official());
    assert!(!record("agentes", "1.0.0", Provenance::Listed).is_official());
    assert!(!record("agentes", "1.0.0", Provenance::Loose).is_official());
    assert!(!record("kanban-board", "1.0.0", Provenance::Reviewed).is_official());
}

#[test]
fn reach_serializes_in_lowercase_and_reads_back() {
    let list = Reach::List("Work".to_owned());
    assert_eq!(serde_json::to_string(&list).unwrap(), r#"{"list":"Work"}"#);
    assert_eq!(
        serde_json::from_str::<Reach>(r#"{"list":"Work"}"#).unwrap(),
        list
    );
    assert_eq!(
        serde_json::to_string(&Reach::Everything).unwrap(),
        r#""everything""#
    );
    assert_eq!(
        serde_json::from_str::<Reach>(r#""everything""#).unwrap(),
        Reach::Everything
    );
}

#[test]
fn a_grant_matches_by_id_and_reach_not_by_required() {
    let one = record("kanban-board", "1.0.0", Provenance::Loose);
    assert!(one.has_granted(&grant("docs.read", true, Reach::Folder("A".to_owned()))));
    assert!(!one.has_granted(&grant("docs.read", false, Reach::Everything)));
    assert!(one.has_declared(&grant(
        "network",
        true,
        Reach::Hosts(vec!["a.com".to_owned()])
    )));
    assert!(!one.has_granted(&grant(
        "network",
        false,
        Reach::Hosts(vec!["a.com".to_owned()])
    )));
}
