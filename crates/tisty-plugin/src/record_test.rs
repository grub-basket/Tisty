use super::*;

fn grant(id: &str, required: bool, reach: Reach) -> Grant {
    Grant {
        id: id.to_owned(),
        required,
        reach,
        within: None,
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
        guides: BTreeMap::new(),
        linked: Vec::new(),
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

fn guiding(id: &str, provenance: Provenance) -> Installed {
    let mut one = record(id, "1.0.0", provenance);
    one.granted
        .push(grant("mcp.guide", false, Reach::Everything));
    one.guides.insert("guide.md".to_owned(), "a".repeat(64));
    one
}

#[test]
fn an_official_plugin_with_a_granted_guide_offers_it() {
    assert!(guiding("agentes", Provenance::Reviewed).offers_guide(&[(1, 0)], false));
    assert!(guiding("agentes", Provenance::ReviewedToChangeTisty).offers_guide(&[(1, 0)], false));
}

#[test]
fn a_community_plugin_offers_its_guide_only_when_the_switch_is_on() {
    let one = guiding("kanban-board", Provenance::Listed);
    assert!(!one.offers_guide(&[(1, 0)], false));
    assert!(one.offers_guide(&[(1, 0)], true));
}

#[test]
fn a_reserved_id_without_a_review_is_not_official_for_guides() {
    assert!(!guiding("agentes", Provenance::Listed).offers_guide(&[(1, 0)], false));
}

#[test]
fn a_guide_is_not_offered_when_any_condition_is_missing() {
    let ready = guiding("agentes", Provenance::Reviewed);

    assert!(!ready.offers_guide(&[(2, 0)], true));

    let mut ungranted = ready.clone();
    ungranted.granted.retain(|one| one.id != "mcp.guide");
    assert!(!ungranted.offers_guide(&[(1, 0)], true));

    let mut unrecorded = ready.clone();
    unrecorded.guides.clear();
    assert!(!unrecorded.offers_guide(&[(1, 0)], true));

    let mut tongue_only = ready;
    tongue_only.guides.clear();
    tongue_only
        .guides
        .insert("guide.es.md".to_owned(), "a".repeat(64));
    assert!(!tongue_only.offers_guide(&[(1, 0)], true));
}

#[test]
fn a_record_written_without_guides_still_reads() {
    let mut value =
        serde_json::to_value(record("kanban-board", "1.0.0", Provenance::Loose)).unwrap();
    value.as_object_mut().unwrap().remove("guides");
    let read: Installed = serde_json::from_value(value).unwrap();
    assert!(read.guides.is_empty());
}

#[test]
fn the_diary_reach_serializes_in_lowercase_and_reads_back() {
    assert_eq!(serde_json::to_string(&Reach::Diary).unwrap(), r#""diary""#);
    assert_eq!(
        serde_json::from_str::<Reach>(r#""diary""#).unwrap(),
        Reach::Diary
    );
    let one = grant("docs.read", true, Reach::Diary);
    let back: Grant = serde_json::from_str(&serde_json::to_string(&one).unwrap()).unwrap();
    assert_eq!(back, one);
}

fn texts(all: &[&str]) -> Vec<String> {
    all.iter().map(|one| (*one).to_owned()).collect()
}

#[test]
fn approving_linked_patterns_adds_the_named_ones_once_and_sorted() {
    let mut one = record("kanban-board", "1.0.0", Provenance::Reviewed);
    let named = texts(&["b/**", "a/**", "c/**"]);

    one.approve_linked(&named, &texts(&["c/**", "a/**"]))
        .unwrap();
    one.approve_linked(&named, &texts(&["a/**", "b/**", "b/**"]))
        .unwrap();

    assert_eq!(one.linked, texts(&["a/**", "b/**", "c/**"]));
}

#[test]
fn approving_a_linked_pattern_the_manifest_does_not_name_is_refused_and_changes_nothing() {
    let mut one = record("kanban-board", "1.0.0", Provenance::Reviewed);
    let named = texts(&["a/**", "b/**"]);
    one.approve_linked(&named, &texts(&["a/**"])).unwrap();

    let refused = one.approve_linked(&named, &texts(&["b/**", "z/**"]));

    assert_eq!(refused, Err(Refusal::NotOffered("z/**".to_owned())));
    assert_eq!(one.linked, texts(&["a/**"]));
}

#[test]
fn a_record_saved_before_linked_existed_reads_with_none_approved() {
    let was = record("kanban-board", "1.0.0", Provenance::Listed);
    let mut value = serde_json::to_value(&was).unwrap();
    value.as_object_mut().unwrap().remove("linked");

    let read: Installed = serde_json::from_value(value).unwrap();

    assert!(read.linked.is_empty());
}

#[test]
fn a_record_with_no_linked_approved_is_saved_without_the_key() {
    let mut one = record("kanban-board", "1.0.0", Provenance::Listed);
    assert!(!serde_json::to_string(&one).unwrap().contains("linked"));

    one.approve_linked(&texts(&["a/**"]), &texts(&["a/**"]))
        .unwrap();

    assert!(serde_json::to_string(&one).unwrap().contains("linked"));
}
