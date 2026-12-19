use std::collections::BTreeMap;

use jiff::Timestamp;
use tisty_share_proto::identity::{Root, ShareKey};

use super::*;
use crate::manifest;
use crate::package::REVIEW;
use crate::trust::{Level, Roots, reviewed};
use crate::{Admission, admit};

const MANIFEST: &str = r#"{"id":"kanban-board","name":"Board","version":"1.0.0","api":"1.0.0",
"permissions":[{"id":"ui.views","required":true},{"id":"ui.commands","required":true}],
"contributes":{"views":[{"id":"board","title":"Board","icon":"kanban","entry":"board.html"}],
"commands":[{"id":"sort","title":"Sort"}]}}"#;

fn contents(locales: &[(&str, &str)]) -> BTreeMap<String, Vec<u8>> {
    let mut all = BTreeMap::new();
    all.insert("manifest.json".to_owned(), MANIFEST.as_bytes().to_vec());
    all.insert("board.html".to_owned(), b"<p>".to_vec());
    all.insert("index.html".to_owned(), b"<p>".to_vec());
    for (path, text) in locales {
        all.insert((*path).to_owned(), text.as_bytes().to_vec());
    }
    all
}

fn admitted(locales: &[(&str, &str)]) -> Result<Admission, Refusal> {
    let package = Package::from_contents(contents(locales)).unwrap();
    admit(
        &package,
        Roots {
            maker: "m",
            directory: "d",
        },
        &[],
    )
}

fn refused_why(locales: &[(&str, &str)]) -> &'static str {
    match admitted(locales) {
        Err(Refusal::BadLocale { why, .. }) => why,
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_package_without_locales_has_none() {
    assert!(admitted(&[]).unwrap().locales().is_empty());
}

#[test]
fn each_language_tisty_speaks_is_read_with_its_name_and_titles() {
    let admission = admitted(&[
        (
            "locales/es.json",
            r#"{"name":"Tablero","views":{"board":"Tablero"},"commands":{"sort":"Ordenar"}}"#,
        ),
        (
            "locales/fr.json",
            r#"{"name":"Tableau","description":"Un tableau."}"#,
        ),
    ])
    .unwrap();

    let es = &admission.locales()["es"];
    assert_eq!(es.name.as_deref(), Some("Tablero"));
    assert_eq!(es.views["board"], "Tablero");
    assert_eq!(es.commands["sort"], "Ordenar");
    assert_eq!(
        admission.locales()["fr"].description.as_deref(),
        Some("Un tableau.")
    );
    assert_eq!(admission.locales().len(), 2);
}

#[test]
fn a_file_of_a_language_tisty_does_not_speak_is_left_to_the_plugin() {
    let admission = admitted(&[
        ("locales/de.json", "not json"),
        ("locales/es/app.json", "{}"),
    ])
    .unwrap();

    assert!(admission.locales().is_empty());
}

#[test]
fn a_title_for_something_the_manifest_does_not_add_is_refused() {
    for said in [
        r#"{"views":{"other":"X"}}"#,
        r#"{"commands":{"board":"X"}}"#,
        r#"{"bars":{"sort":"X"}}"#,
        r#"{"blocks":{"board":"X"}}"#,
    ] {
        assert_eq!(
            refused_why(&[("locales/es.json", said)]),
            "it titles something the manifest does not add",
            "{said}"
        );
    }
}

#[test]
fn an_empty_long_or_hidden_text_is_refused() {
    let long = "x".repeat(61);
    for said in [
        r#"{"name":""}"#.to_owned(),
        r#"{"name":" Tablero"}"#.to_owned(),
        format!(r#"{{"name":"{long}"}}"#),
        "{\"name\":\"Tab\\u202elero\"}".to_owned(),
        format!(r#"{{"views":{{"board":"{long}"}}}}"#),
        format!(r#"{{"description":"{}"}}"#, "y".repeat(301)),
    ] {
        assert!(
            matches!(
                admitted(&[("locales/es.json", &said)]),
                Err(Refusal::BadLocale { .. })
            ),
            "{said}"
        );
    }
}

#[test]
fn a_field_tisty_does_not_read_or_broken_json_is_refused() {
    assert_eq!(
        refused_why(&[("locales/es.json", r#"{"name":"T","texts":{}}"#)]),
        "not the JSON Tisty reads"
    );
    assert_eq!(
        refused_why(&[("locales/en.json", "{")]),
        "not the JSON Tisty reads"
    );
}

#[test]
fn a_locale_past_its_size_is_refused() {
    let said = format!(
        r#"{{"name":"T","description":"{}"}}"#,
        " ".repeat(LONGEST_LOCALE)
    );

    assert_eq!(refused_why(&[("locales/es.json", &said)]), "too long");
}

#[test]
fn the_words_are_signed_with_the_package() {
    let share = ShareKey::from_bytes(&[2; 32]);
    let at = Timestamp::from_second(1_000).unwrap();
    let certificate = Root::from_bytes(&[1; 32]).certify(&share.public(), at);
    let signed = contents(&[("locales/es.json", r#"{"name":"Tablero"}"#)]);
    let bare = Package::from_contents(signed.clone()).unwrap();
    let parsed = manifest::read(bare.manifest()).unwrap();
    let seal = reviewed(&share, &certificate, Level::Reviewed, &parsed, &bare).unwrap();
    let mut changed = contents(&[("locales/es.json", r#"{"name":"Otro"}"#)]);
    changed.insert(REVIEW.to_owned(), serde_json::to_vec(&seal).unwrap());
    let maker = Root::from_bytes(&[1; 32]).person().shown();

    let got = admit(
        &Package::from_contents(changed).unwrap(),
        Roots {
            maker: &maker,
            directory: &maker,
        },
        &[],
    );

    assert!(matches!(got, Err(Refusal::Seal { .. })), "{got:?}");
}

#[test]
fn file_of_and_is_locale_agree_for_each_language() {
    for tongue in crate::guide::TONGUES {
        assert!(is_locale(&file_of(tongue)));
    }
    assert!(!is_locale("locales/xx.json"));
    assert!(!is_locale("es.json"));
    assert_eq!(FALLBACK, "en");
}

const WITH_BAR: &str = r#"{"id":"kanban-board","name":"Board","version":"1.0.0","api":"1.0.0",
"permissions":[{"id":"ui.bars","required":true},{"id":"ui.commands","required":true}],
"contributes":{"commands":[{"id":"sort","title":"Sort"}],
"bars":[{"id":"go","title":"Go","where":"doc","command":"sort"}]}}"#;

#[test]
fn a_bar_title_is_read_for_a_bar_the_manifest_adds() {
    let mut all = contents(&[(
        "locales/es.json",
        r#"{"bars":{"go":"Ir"},"commands":{"sort":"Ordenar"}}"#,
    )]);
    all.insert("manifest.json".to_owned(), WITH_BAR.as_bytes().to_vec());
    let package = Package::from_contents(all).unwrap();

    let admission = admit(
        &package,
        Roots {
            maker: "m",
            directory: "d",
        },
        &[],
    )
    .unwrap();

    assert_eq!(admission.locales()["es"].bars["go"], "Ir");
}

#[test]
fn a_locale_present_only_in_english_is_read_alone() {
    let admission = admitted(&[("locales/en.json", r#"{"name":"Board"}"#)]).unwrap();

    assert_eq!(admission.locales().keys().collect::<Vec<_>>(), ["en"]);
}

#[test]
fn an_empty_object_is_a_locale_that_says_nothing() {
    let admission = admitted(&[("locales/fr.json", "{}")]).unwrap();

    assert_eq!(admission.locales()["fr"], Said::default());
}

#[test]
fn a_byte_order_mark_or_a_wrong_type_is_not_the_json_tisty_reads() {
    for said in [
        "\u{feff}{}",
        r#"{"name":5}"#,
        r#"{"views":["board"]}"#,
        "null",
        "",
    ] {
        assert_eq!(
            refused_why(&[("locales/es.json", said)]),
            "not the JSON Tisty reads",
            "{said:?}"
        );
    }
}

#[test]
fn bytes_that_are_not_utf8_are_refused() {
    let mut all = contents(&[]);
    all.insert("locales/es.json".to_owned(), vec![b'{', 0xff, b'}']);
    let package = Package::from_contents(all).unwrap();

    let got = admit(
        &package,
        Roots {
            maker: "m",
            directory: "d",
        },
        &[],
    );

    assert!(matches!(got, Err(Refusal::BadLocale { .. })), "{got:?}");
}

#[test]
fn the_limits_count_characters_and_accept_their_exact_size() {
    let name = "ñ".repeat(LONGEST_NAME);
    let description = "é".repeat(LONGEST_DESCRIPTION);
    let title = "ü".repeat(LONGEST_TITLE);
    let said = format!(
        r#"{{"name":"{name}","description":"{description}","views":{{"board":"{title}"}}}}"#
    );

    let admission = admitted(&[("locales/es.json", &said)]).unwrap();

    assert_eq!(
        admission.locales()["es"].name.as_deref(),
        Some(name.as_str())
    );
}

#[test]
fn a_package_built_from_parts_cannot_carry_a_locale_it_did_not_read() {
    let mut files = BTreeMap::new();
    files.insert(
        "manifest.json".to_owned(),
        crate::package::sha256(MANIFEST.as_bytes()),
    );
    files.insert("board.html".to_owned(), crate::package::sha256(b"<p>"));
    files.insert("index.html".to_owned(), crate::package::sha256(b"<p>"));
    files.insert("locales/es.json".to_owned(), crate::package::sha256(b"{}"));
    let package = Package::from_parts(files, MANIFEST.as_bytes().to_vec(), None, None).unwrap();

    let got = admit(
        &package,
        Roots {
            maker: "m",
            directory: "d",
        },
        &[],
    );

    assert!(package.locales().is_empty());
    assert!(
        matches!(
            got,
            Err(Refusal::BadLocale {
                why: "not read with the package",
                ..
            })
        ),
        "{got:?}"
    );
}

#[test]
fn a_block_is_titled_by_the_language_its_fences_are_written_in() {
    let manifest = r#"{"id":"kanban-board","name":"Board","version":"1.0.0","api":"1.0.0",
"permissions":[{"id":"ui.blocks","required":true}],
"contributes":{"blocks":[{"language":"kanban-board:lane","title":"Lane","entry":"lane.html"}]}}"#;
    let mut all = BTreeMap::new();
    all.insert("manifest.json".to_owned(), manifest.as_bytes().to_vec());
    all.insert("lane.html".to_owned(), b"<p>".to_vec());
    all.insert(
        "locales/es.json".to_owned(),
        br#"{"blocks":{"kanban-board:lane":"Carril"}}"#.to_vec(),
    );
    let package = Package::from_contents(all).unwrap();
    let admission = admit(
        &package,
        Roots {
            maker: "m",
            directory: "d",
        },
        &[],
    )
    .unwrap();

    assert_eq!(
        admission.locales()["es"].blocks["kanban-board:lane"],
        "Carril"
    );
}
