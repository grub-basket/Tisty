use super::*;

fn with(head: &str, permissions: &str) -> Vec<u8> {
    format!(r#"{{{head}"permissions":[{permissions}]}}"#).into_bytes()
}

const HEAD: &str = r#""id":"kanban-board","name":"Kanban","version":"1.2.3","api":"1.0.0","#;

fn perms(permissions: &str) -> Result<Manifest, Refusal> {
    read(&with(HEAD, permissions))
}

fn head(id: &str, name: &str, version: &str, api: &str) -> Vec<u8> {
    with(
        &format!(r#""id":"{id}","name":"{name}","version":"{version}","api":"{api}","#),
        "",
    )
}

fn unfitting(id: &str, field: &'static str) -> Refusal {
    Refusal::Unfitting {
        id: id.to_owned(),
        field,
    }
}

#[test]
fn a_valid_manifest_parses() {
    let manifest = read(
        br#"{"id":"kanban-board","name":"Kanban","version":"1.2.3","api":"1.0.5",
        "description":"A board.","permissions":[
        {"id":"tasks.read","required":true,"list":"Work"},
        {"id":"network","required":false,"hosts":["b.com","a.com"]},
        {"id":"events.hear","required":true,"on":"docs"}]}"#,
    )
    .unwrap();

    assert_eq!(manifest.id, "kanban-board");
    assert_eq!(manifest.version, Version::new(1, 2, 3));
    assert_eq!(manifest.api, Version::new(1, 0, 5));
    assert_eq!(manifest.description.as_deref(), Some("A board."));
    assert_eq!(manifest.permissions.len(), 3);
    assert_eq!(
        manifest.permissions[0].reach,
        Reach::List("Work".to_owned())
    );
    assert_eq!(
        manifest.permissions[1].reach,
        Reach::Hosts(vec!["a.com".to_owned(), "b.com".to_owned()])
    );
    assert_eq!(
        manifest.permissions[2].reach,
        Reach::Event("docs".to_owned())
    );
}

#[test]
fn a_manifest_without_permissions_parses() {
    let manifest = read(&head("abc", "Name", "0.1.0", "1.0.0")).unwrap();

    assert!(manifest.permissions.is_empty());
}

#[test]
fn a_field_tisty_does_not_know_is_unreadable() {
    for extra in [r#""styles":"x.css""#, r#""theme":{"styles":"x.css"}"#] {
        let bytes = format!(r#"{{{HEAD}{extra},"permissions":[]}}"#);
        assert!(
            matches!(read(bytes.as_bytes()), Err(Refusal::Unreadable(_))),
            "{extra}"
        );
    }
}

#[test]
fn a_manifest_with_a_valid_theme_carries_it() {
    let bytes =
        format!(r##"{{{HEAD}"theme":{{"dark":{{"hover":"#ffffff0b"}}}},"permissions":[]}}"##);

    let manifest = read(bytes.as_bytes()).unwrap();

    let theme = manifest.theme.unwrap();
    assert_eq!(theme.tokens(crate::theme::Mode::Dark).len(), 1);
}

#[test]
fn a_manifest_without_a_theme_has_none() {
    assert!(
        read(&head("abc", "Name", "1.0.0", "1.0.0"))
            .unwrap()
            .theme
            .is_none()
    );
}

#[test]
fn a_manifest_with_an_empty_theme_is_refused() {
    let bytes = format!(r#"{{{HEAD}"theme":{{}},"permissions":[]}}"#);

    assert_eq!(read(bytes.as_bytes()), Err(Refusal::EmptyTheme));
}

#[test]
fn a_theme_that_fails_its_rules_refuses_the_manifest() {
    let bytes =
        format!(r##"{{{HEAD}"theme":{{"light":{{"brand":"#ffffff"}}}},"permissions":[]}}"##);

    assert_eq!(
        read(bytes.as_bytes()),
        Err(Refusal::UnknownToken("brand".to_owned()))
    );
}

#[test]
fn a_field_a_permission_does_not_know_is_unreadable() {
    assert!(matches!(
        perms(r#"{"id":"store.own","required":true,"extra":1}"#),
        Err(Refusal::Unreadable(_))
    ));
}

#[test]
fn bytes_that_are_not_json_are_unreadable() {
    assert!(matches!(read(b"nope"), Err(Refusal::Unreadable(_))));
}

#[test]
fn a_permission_tisty_does_not_have_is_unknown() {
    assert_eq!(
        perms(r#"{"id":"tasks.delete","required":true}"#),
        Err(Refusal::UnknownPermission("tasks.delete".to_owned()))
    );
}

#[test]
fn a_class_that_differs_from_the_table_is_refused() {
    assert_eq!(
        perms(r#"{"id":"network","required":true,"class":"minimal","hosts":["x.com"]}"#),
        Err(Refusal::WrongClass {
            id: "network".to_owned(),
            declared: "minimal".to_owned(),
            class: Class::Risky,
        })
    );
}

#[test]
fn a_class_word_that_does_not_exist_is_refused() {
    assert!(matches!(
        perms(r#"{"id":"store.own","required":true,"class":"opcional"}"#),
        Err(Refusal::WrongClass { declared, .. }) if declared == "opcional"
    ));
}

#[test]
fn a_class_that_matches_the_table_is_accepted() {
    let manifest =
        perms(r#"{"id":"network","required":true,"class":"risky","hosts":["x.com"]}"#).unwrap();

    assert_eq!(manifest.permissions[0].rule.class, Class::Risky);
}

#[test]
fn a_permission_without_required_is_unreadable() {
    assert!(matches!(
        perms(r#"{"id":"store.own"}"#),
        Err(Refusal::Unreadable(_))
    ));
}

#[test]
fn locked_docs_cannot_be_required_but_can_be_optional() {
    assert_eq!(
        perms(r#"{"id":"docs.locked","required":true}"#),
        Err(Refusal::MustBeOptional("docs.locked".to_owned()))
    );
    assert!(perms(r#"{"id":"docs.locked","required":false}"#).is_ok());
}

#[test]
fn an_id_that_is_not_lowercase_words_and_single_dashes_is_refused() {
    let long = "a".repeat(41);
    for id in [
        "ab",
        "Kanban",
        "9lives",
        "a--b",
        "abc-",
        long.as_str(),
        "a_b",
        "a b",
    ] {
        assert_eq!(
            read(&head(id, "Name", "1.0.0", "1.0.0")),
            Err(Refusal::BadId(id.to_owned())),
            "{id}"
        );
    }
}

#[test]
fn an_id_of_the_longest_size_is_accepted() {
    let longest = "a".repeat(40);

    assert!(read(&head(&longest, "Name", "1.0.0", "1.0.0")).is_ok());
    assert!(read(&head("a-1", "Name", "1.0.0", "1.0.0")).is_ok());
}

#[test]
fn a_name_that_is_empty_padded_or_has_control_characters_is_refused() {
    for name in [
        "",
        " x",
        "x ",
        "a\\u0007b",
        "   ",
        "Kanban\\u202enori",
        "Kan\\u200bban",
        "\\ufeffKanban",
        "a\\u2066b",
    ] {
        assert!(
            matches!(
                read(&head("abc", name, "1.0.0", "1.0.0")),
                Err(Refusal::BadName(_))
            ),
            "{name:?}"
        );
    }
}

#[test]
fn a_name_over_sixty_characters_is_refused() {
    let name = "n".repeat(61);

    assert!(matches!(
        read(&head("abc", &name, "1.0.0", "1.0.0")),
        Err(Refusal::BadName(_))
    ));
}

#[test]
fn a_description_that_is_empty_or_too_long_is_refused() {
    for description in ["", &"d".repeat(301)] {
        let bytes = format!(r#"{{{HEAD}"description":"{description}","permissions":[]}}"#);
        assert_eq!(read(bytes.as_bytes()), Err(Refusal::BadDescription));
    }
}

#[test]
fn a_version_that_is_not_semver_is_refused() {
    for version in ["1.0", "v1.0.0", "x"] {
        assert_eq!(
            read(&head("abc", "Name", version, "1.0.0")),
            Err(Refusal::BadVersion(version.to_owned()))
        );
    }
}

#[test]
fn an_api_major_tisty_does_not_serve_is_refused() {
    assert!(matches!(
        read(&head("abc", "Name", "1.0.0", "2.0.0")),
        Err(Refusal::ApiMajor(_))
    ));
}

#[test]
fn network_needs_hosts() {
    assert_eq!(
        perms(r#"{"id":"network","required":true}"#),
        Err(unfitting("network", "hosts"))
    );
    assert_eq!(
        perms(r#"{"id":"network","required":true,"hosts":[]}"#),
        Err(unfitting("network", "hosts"))
    );
}

#[test]
fn a_host_that_is_not_a_plain_lowercase_name_is_refused() {
    for host in [
        "*.x.com",
        "x.com:443",
        "https://x.com",
        "X.com",
        "127.0.0.1",
        "localhost",
        "-a.com",
        "a-.com",
        "a..com",
    ] {
        let one = format!(r#"{{"id":"network","required":true,"hosts":["{host}"]}}"#);
        assert_eq!(
            perms(&one),
            Err(Refusal::BadHost(host.to_owned())),
            "{host}"
        );
    }
}

#[test]
fn a_repeated_host_is_refused() {
    assert_eq!(
        perms(r#"{"id":"network","required":true,"hosts":["x.com","y.com","x.com"]}"#),
        Err(Refusal::BadHost("x.com".to_owned()))
    );
}

#[test]
fn a_narrowing_the_permission_does_not_take_is_unfitting() {
    assert_eq!(
        perms(r#"{"id":"docs.read","required":true,"list":"Work"}"#),
        Err(unfitting("docs.read", "list"))
    );
    assert_eq!(
        perms(r#"{"id":"tasks.read","required":true,"folder":"Work"}"#),
        Err(unfitting("tasks.read", "folder"))
    );
    assert_eq!(
        perms(r#"{"id":"store.own","required":true,"hosts":["x.com"]}"#),
        Err(unfitting("store.own", "hosts"))
    );
}

#[test]
fn a_list_or_folder_that_is_empty_is_unfitting() {
    assert_eq!(
        perms(r#"{"id":"tasks.read","required":true,"list":""}"#),
        Err(unfitting("tasks.read", "list"))
    );
    assert_eq!(
        perms(r#"{"id":"docs.read","required":true,"folder":" x"}"#),
        Err(unfitting("docs.read", "folder"))
    );
}

#[test]
fn hearing_events_needs_a_known_event() {
    assert_eq!(
        perms(r#"{"id":"events.hear","required":true}"#),
        Err(unfitting("events.hear", "on"))
    );
    assert_eq!(
        perms(r#"{"id":"events.hear","required":true,"on":"mail"}"#),
        Err(unfitting("events.hear", "on"))
    );
    assert!(perms(r#"{"id":"events.hear","required":true,"on":"sync"}"#).is_ok());
}

#[test]
fn the_same_permission_twice_is_refused() {
    assert_eq!(
        perms(r#"{"id":"store.own","required":true},{"id":"store.own","required":false}"#),
        Err(Refusal::Repeated("store.own".to_owned()))
    );
    assert_eq!(
        perms(
            r#"{"id":"tasks.read","required":true,"list":"A"},{"id":"tasks.read","required":true,"list":"A"}"#
        ),
        Err(Refusal::Repeated("tasks.read".to_owned()))
    );
}

#[test]
fn the_same_permission_on_two_different_lists_is_fine() {
    let manifest = perms(
        r#"{"id":"tasks.read","required":true,"list":"A"},{"id":"tasks.read","required":true,"list":"B"}"#,
    )
    .unwrap();

    assert_eq!(manifest.permissions.len(), 2);
}

#[test]
fn network_twice_with_different_hosts_is_refused() {
    assert_eq!(
        perms(
            r#"{"id":"network","required":true,"hosts":["a.com"]},{"id":"network","required":false,"hosts":["b.com"]}"#
        ),
        Err(Refusal::Repeated("network".to_owned()))
    );
}

fn reach_of(permission: &str) -> Reach {
    perms(permission).unwrap().permissions.remove(0).reach
}

#[test]
fn the_folder_named_diary_on_docs_read_reads_as_the_diary_reach() {
    assert_eq!(
        reach_of(r#"{"id":"docs.read","required":true,"folder":"diary"}"#),
        Reach::Diary
    );
}

#[test]
fn any_other_folder_on_docs_read_stays_a_folder_reach() {
    assert_eq!(
        reach_of(r#"{"id":"docs.read","required":true,"folder":"Diary"}"#),
        Reach::Folder("Diary".to_owned())
    );
    assert_eq!(
        reach_of(r#"{"id":"docs.read","required":true,"folder":"work"}"#),
        Reach::Folder("work".to_owned())
    );
}

fn linked_manifest(permissions: &str, linked: &str) -> Result<Manifest, Refusal> {
    read(format!(r#"{{{HEAD}"permissions":[{permissions}],"linked":{linked}}}"#).as_bytes())
}

const LINKED_READ: &str = r#"{"id":"linked.read","required":true}"#;

#[test]
fn a_linked_permission_without_linked_targets_is_refused() {
    assert_eq!(perms(LINKED_READ), Err(unfitting("linked.read", "linked")));
}

#[test]
fn a_linked_permission_with_an_empty_linked_list_is_refused() {
    assert_eq!(
        linked_manifest(LINKED_READ, "[]"),
        Err(unfitting("linked.read", "linked"))
    );
}

#[test]
fn the_first_linked_permission_is_the_one_named_when_linked_is_missing() {
    let both = r#"{"id":"linked.status","required":true},{"id":"linked.write","required":true}"#;

    assert_eq!(perms(both), Err(unfitting("linked.status", "linked")));
}

#[test]
fn linked_targets_without_a_linked_permission_are_refused() {
    assert_eq!(
        linked_manifest(
            r#"{"id":"tasks.read","required":true}"#,
            r#"["{home}/.claude/skills/**"]"#
        ),
        Err(unfitting("linked", "linked"))
    );
}

#[test]
fn a_bad_linked_pattern_is_refused_naming_it() {
    assert_eq!(
        linked_manifest(LINKED_READ, r#"["{home}/.claude/**"]"#),
        Err(Refusal::BadTarget("{home}/.claude/**".to_owned()))
    );
}

#[test]
fn a_repeated_linked_pattern_is_refused() {
    assert_eq!(
        linked_manifest(
            LINKED_READ,
            r#"["{home}/.claude/skills/**","{home}/.Claude/skills/**"]"#
        ),
        Err(Refusal::BadTarget("{home}/.Claude/skills/**".to_owned()))
    );
}

#[test]
fn a_good_linked_list_is_read_into_the_manifest() {
    let manifest = linked_manifest(
        LINKED_READ,
        r#"["{home}/.claude/skills/**","{env:CODEX_HOME}/skills/**"]"#,
    )
    .unwrap();

    assert_eq!(
        manifest.linked,
        vec![
            "{home}/.claude/skills/**".to_owned(),
            "{env:CODEX_HOME}/skills/**".to_owned()
        ]
    );
}

#[test]
fn a_manifest_without_linked_has_no_targets() {
    assert!(perms("").unwrap().linked.is_empty());
}
