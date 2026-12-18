use super::*;

fn plugin(id: &str) -> Way {
    Way::Plugin(id.to_owned())
}

fn offered(id: &str) -> Offered {
    Offered {
        id: id.to_owned(),
        hosts: vec!["a.example.com".to_owned()],
    }
}

fn offering(id: &str) -> Ways {
    Ways::with([offered(id)])
}

#[test]
fn folio_is_always_listed_first_even_with_nothing_offered() {
    assert_eq!(Ways::folio_only().listed(), vec![Way::Folio]);
    assert_eq!(
        offering("sender-plugin").listed(),
        vec![Way::Folio, plugin("sender-plugin")]
    );
}

#[test]
fn with_nothing_chosen_the_route_is_folio() {
    let ways = offering("sender-plugin");
    assert_eq!(
        ways.route_for(&Chosen::default(), "a.md", false),
        Route::Folio
    );
    assert_eq!(
        Ways::folio_only().route_for(&Chosen::default(), "a.md", false),
        Route::Folio
    );
}

#[test]
fn a_missing_file_reads_as_folio() {
    let home = tempfile::tempdir().unwrap();
    let chosen = Chosen::read(home.path());
    assert_eq!(chosen.usual(), Way::Folio);
    assert_eq!(chosen.way_for("a.md"), Way::Folio);
}

#[test]
fn an_unreadable_file_reads_as_folio() {
    let home = tempfile::tempdir().unwrap();
    std::fs::write(home.path().join(FILE), b"{ not json").unwrap();
    assert_eq!(Chosen::read(home.path()), Chosen::default());
}

#[test]
fn a_file_naming_an_unknown_way_reads_as_folio() {
    let home = tempfile::tempdir().unwrap();
    std::fs::write(home.path().join(FILE), br#"{"usual":"carrier-pigeon"}"#).unwrap();
    assert_eq!(Chosen::read(home.path()).usual(), Way::Folio);
}

#[test]
fn a_file_with_unknown_fields_reads_as_folio() {
    let home = tempfile::tempdir().unwrap();
    std::fs::write(
        home.path().join(FILE),
        br#"{"usual":"plugin:sender-plugin","x":1}"#,
    )
    .unwrap();
    assert_eq!(Chosen::read(home.path()).usual(), Way::Folio);
}

#[test]
fn the_usual_choice_routes_to_the_offered_plugin() {
    let ways = offering("sender-plugin");
    let mut chosen = Chosen::default();
    chosen.choose(plugin("sender-plugin"));
    assert_eq!(
        ways.route_for(&chosen, "a.md", false),
        Route::Plugin(&offered("sender-plugin"))
    );
}

#[test]
fn a_document_folio_already_holds_stays_folio_whatever_the_choice() {
    let ways = offering("sender-plugin");
    let mut chosen = Chosen::default();
    chosen.choose(plugin("sender-plugin"));
    chosen.sent("a.md", plugin("other-plugin"));
    assert_eq!(ways.route_for(&chosen, "a.md", true), Route::Folio);
    assert_eq!(
        Ways::folio_only().route_for(&chosen, "a.md", true),
        Route::Folio
    );
}

#[test]
fn a_way_set_for_a_document_wins_over_the_usual_one() {
    let ways = Ways::with([offered("sender-plugin"), offered("other-plugin")]);
    let mut chosen = Chosen::default();
    chosen.choose(plugin("sender-plugin"));
    chosen.sent("a.md", plugin("other-plugin"));
    assert_eq!(
        ways.route_for(&chosen, "a.md", false),
        Route::Plugin(&offered("other-plugin"))
    );
    assert_eq!(
        ways.route_for(&chosen, "b.md", false),
        Route::Plugin(&offered("sender-plugin"))
    );
}

#[test]
fn a_documents_way_does_not_change_when_the_usual_one_does() {
    let mut chosen = Chosen::default();
    chosen.sent("a.md", plugin("sender-plugin"));
    chosen.choose(plugin("other-plugin"));
    assert_eq!(chosen.way_for("a.md"), plugin("sender-plugin"));
    chosen.choose(Way::Folio);
    assert_eq!(chosen.way_for("a.md"), plugin("sender-plugin"));
}

#[test]
fn choosing_folio_clears_the_usual_choice() {
    let mut chosen = Chosen::default();
    chosen.choose(plugin("sender-plugin"));
    chosen.choose(Way::Folio);
    assert_eq!(chosen, Chosen::default());
    assert_eq!(chosen.usual(), Way::Folio);
}

#[test]
fn sending_a_document_through_folio_drops_its_own_way() {
    let mut chosen = Chosen::default();
    chosen.sent("a.md", plugin("sender-plugin"));
    chosen.sent("a.md", Way::Folio);
    assert_eq!(chosen, Chosen::default());
}

#[test]
fn stopping_a_share_drops_the_documents_way_and_leaves_the_rest() {
    let mut chosen = Chosen::default();
    chosen.choose(plugin("sender-plugin"));
    chosen.sent("a.md", plugin("other-plugin"));
    chosen.sent("b.md", plugin("other-plugin"));
    chosen.stopped("a.md");
    assert_eq!(chosen.way_for("a.md"), plugin("sender-plugin"));
    assert_eq!(chosen.way_for("b.md"), plugin("other-plugin"));
}

#[test]
fn stopping_a_document_that_has_no_way_changes_nothing() {
    let mut chosen = Chosen::default();
    chosen.choose(plugin("sender-plugin"));
    let before = chosen.clone();
    chosen.stopped("a.md");
    assert_eq!(chosen, before);
}

#[test]
fn the_choices_round_trip_through_the_file() {
    let home = tempfile::tempdir().unwrap();
    let mut chosen = Chosen::default();
    chosen.choose(plugin("sender-plugin"));
    chosen.sent("a.md", plugin("other-plugin"));
    chosen.write(home.path()).unwrap();
    assert_eq!(Chosen::read(home.path()), chosen);
}

#[test]
fn writing_creates_the_home_folder_when_it_is_missing() {
    let home = tempfile::tempdir().unwrap();
    let inner = home.path().join("deeper").join("home");
    Chosen::default().write(&inner).unwrap();
    assert!(inner.join(FILE).is_file());
}

#[test]
fn the_file_spells_folio_and_plugin_with_its_id() {
    let mut chosen = Chosen::default();
    chosen.choose(plugin("sender-plugin"));
    chosen.sent("a.md", plugin("other-plugin"));
    let json: serde_json::Value = serde_json::to_value(&chosen).unwrap();
    assert_eq!(json["usual"], "plugin:sender-plugin");
    assert_eq!(json["docs"]["a.md"], "plugin:other-plugin");
    assert_eq!(serde_json::to_string(&Way::Folio).unwrap(), "\"folio\"");
    assert_eq!(
        serde_json::from_str::<Way>("\"folio\"").unwrap(),
        Way::Folio
    );
}

#[test]
fn a_chosen_plugin_that_is_not_offered_is_denied_and_never_routed_to_folio() {
    let mut chosen = Chosen::default();
    chosen.choose(plugin("sender-plugin"));
    assert_eq!(
        Ways::folio_only().route_for(&chosen, "a.md", false),
        Route::Denied(plugin("sender-plugin"))
    );
    assert_eq!(
        offering("other-plugin").route_for(&chosen, "a.md", false),
        Route::Denied(plugin("sender-plugin"))
    );
}

#[test]
fn a_documents_plugin_that_is_not_offered_is_denied() {
    let mut chosen = Chosen::default();
    chosen.sent("a.md", plugin("sender-plugin"));
    assert_eq!(
        Ways::folio_only().route_for(&chosen, "a.md", false),
        Route::Denied(plugin("sender-plugin"))
    );
}

#[test]
fn a_plugin_called_folio_never_routes_as_folio() {
    let ways = Ways::folio_only();
    assert_eq!(ways.route(&plugin("folio")), Route::Denied(plugin("folio")));
    assert_ne!(plugin("folio"), Way::Folio);
    assert_eq!(plugin("folio").name(), "plugin:folio");
    assert_eq!(Way::named("plugin:folio"), Some(plugin("folio")));
    assert_ne!(Way::named("plugin:folio"), Way::named("folio"));
}

#[test]
fn offering_drops_bad_ids_empty_hosts_and_duplicates() {
    let ways = Ways::with([
        offered("Bad_Id"),
        offered("ab"),
        offered("-lead"),
        Offered {
            id: "no-hosts".to_owned(),
            hosts: Vec::new(),
        },
        offered("sender-plugin"),
        Offered {
            id: "sender-plugin".to_owned(),
            hosts: vec!["z.example.com".to_owned()],
        },
    ]);
    assert_eq!(ways.listed(), vec![Way::Folio, plugin("sender-plugin")]);
    assert_eq!(
        ways.route(&plugin("sender-plugin")),
        Route::Plugin(&offered("sender-plugin"))
    );
}

#[test]
fn a_way_is_named_only_folio_or_plugin_with_a_well_formed_id() {
    assert_eq!(Way::named("folio"), Some(Way::Folio));
    assert_eq!(
        Way::named("plugin:sender-plugin"),
        Some(plugin("sender-plugin"))
    );
    for bad in [
        "",
        "Folio",
        "plugin:",
        "plugin:ab",
        "plugin:Sender",
        "plugin:1abc",
        "plugin:abc-",
        "plugin:a--b",
        "plugin:ab_c",
        "plugin:a/../b",
        "plugin: abc",
        "pluginsender-plugin",
        "email:sender-plugin",
        "carrier-pigeon",
        "plugin:plugin:abc",
    ] {
        assert_eq!(Way::named(bad), None, "{bad:?}");
    }
    let longest = format!("plugin:{}", "a".repeat(40));
    let too_long = format!("plugin:{}", "a".repeat(41));
    assert!(Way::named(&longest).is_some());
    assert_eq!(Way::named(&too_long), None);
}

#[test]
fn a_way_is_named_back_as_it_was_spelled() {
    for said in ["folio", "plugin:sender-plugin"] {
        assert_eq!(Way::named(said).unwrap().name(), said);
    }
}
