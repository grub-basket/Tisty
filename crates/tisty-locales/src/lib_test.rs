use super::*;

use std::fs;

fn put(dir: &Path, rel: &str, text: &str) {
    let path = dir.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn lang(dir: &Path, code: &str, name: &str, files: &[(&str, &str)]) {
    put(
        dir,
        &format!("{code}/meta.json"),
        &format!("{{\"name\": \"{name}\"}}"),
    );
    for (file, text) in files {
        put(dir, &format!("{code}/shell/{file}.json"), text);
    }
}

fn basic() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    lang(
        dir.path(),
        "en",
        "English",
        &[("core", r#"{"hi": "Hi {{userName}}", "bye": "Bye"}"#)],
    );
    dir
}

fn failure(dir: &Path, groups: &[&str]) -> String {
    match read(dir, groups) {
        Ok(_) => panic!("expected a failure"),
        Err(why) => why,
    }
}

fn said_of<'a>(all: &'a [Resolved], code: &str, key: &str) -> Option<&'a (String, String, String)> {
    all.iter()
        .find(|one| one.code == code)?
        .said
        .iter()
        .find(|(one, _, _)| one == key)
}

#[test]
fn a_code_is_a_language_with_an_optional_script_and_region() {
    for code in [
        "es",
        "en",
        "fil",
        "es-CL",
        "es-419",
        "pt-BR",
        "zh-Hant",
        "zh-Hant-TW",
    ] {
        assert!(is_code(code), "{code}");
    }
}

#[test]
fn a_name_that_is_not_a_code_is_refused() {
    for code in [
        "",
        "e",
        "english",
        "ES",
        "es_CL",
        "es-cl",
        "es-C",
        "es-4190",
        "zh-hant",
        "zh-HANT",
        "zh-Hant-TW-x",
        "es-CL-419",
        "es-",
        "-es",
        "1s",
        "es-Hant-419-CL",
    ] {
        assert!(!is_code(code), "{code:?}");
    }
}

#[test]
fn a_chain_walks_from_the_region_to_the_language_and_ends_in_english() {
    assert_eq!(chain("es-CL"), ["es-CL", "es", "en"]);
    assert_eq!(chain("zh-Hant-TW"), ["zh-Hant-TW", "zh-Hant", "zh", "en"]);
    assert_eq!(chain("es"), ["es", "en"]);
}

#[test]
fn the_chain_of_english_or_an_english_region_has_english_once() {
    assert_eq!(chain("en"), ["en"]);
    assert_eq!(chain("en-GB"), ["en-GB", "en"]);
}

#[test]
fn a_plural_form_splits_into_its_base_and_form() {
    for form in PLURAL_FORMS {
        let key = format!("core.items_{form}");
        assert_eq!(plural_of(&key), Some(("core.items", form)));
    }
}

#[test]
fn a_key_that_is_not_a_plural_form_has_no_base() {
    assert_eq!(plural_of("core.items"), None);
    assert_eq!(plural_of("core.items_some"), None);
    assert_eq!(plural_of("_other"), None);
    assert_eq!(plural_of("core.my_item"), None);
    assert_eq!(plural_of(""), None);
}

#[test]
fn the_variables_of_a_text_are_its_names_without_spaces_once_each() {
    let found = variables("{{a}} and {{ b }} and {{a}}");
    assert_eq!(found.into_iter().collect::<Vec<_>>(), ["a", "b"]);
    assert!(variables("plain").is_empty());
    assert!(variables("").is_empty());
}

#[test]
fn an_unclosed_variable_is_not_one() {
    assert!(variables("a {{name").is_empty());
    let found = variables("{{a}} then {{open");
    assert_eq!(found.into_iter().collect::<Vec<_>>(), ["a"]);
}

#[test]
fn a_group_file_flattens_nested_keys_under_its_group() {
    let mut out = BTreeMap::new();
    group_texts(
        "core",
        r#"{"a": "A", "b": {"c": "C", "d": {"e": "E"}}}"#,
        &mut out,
    )
    .unwrap();
    let keys: Vec<_> = out.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
    assert_eq!(
        keys,
        [("core.a", "A"), ("core.b.c", "C"), ("core.b.d.e", "E")]
    );
}

#[test]
fn an_empty_group_file_adds_nothing() {
    let mut out = BTreeMap::new();
    group_texts("core", "{}", &mut out).unwrap();
    assert!(out.is_empty());
}

#[test]
fn a_group_file_may_start_with_a_byte_order_mark() {
    let mut out = BTreeMap::new();
    group_texts("core", "\u{feff}{\"a\": \"A\"}", &mut out).unwrap();
    assert_eq!(out.get("core.a").map(String::as_str), Some("A"));
}

#[test]
fn a_group_file_that_is_not_json_says_so() {
    let mut out = BTreeMap::new();
    let why = group_texts("core", "{\"a\": ", &mut out).unwrap_err();
    assert!(why.contains("is not valid JSON"), "{why}");
}

#[test]
fn a_group_file_that_is_not_an_object_says_so() {
    let mut out = BTreeMap::new();
    for raw in ["[]", "\"text\"", "3", "null"] {
        let why = group_texts("core", raw, &mut out).unwrap_err();
        assert!(why.contains("must start with {"), "{raw}: {why}");
    }
}

#[test]
fn a_value_that_is_not_text_names_its_key_without_the_group() {
    let mut out = BTreeMap::new();
    for raw in [
        r#"{"a": {"b": 3}}"#,
        r#"{"a": {"b": true}}"#,
        r#"{"a": {"b": null}}"#,
        r#"{"a": {"b": ["x"]}}"#,
    ] {
        let why = group_texts("core", raw, &mut out).unwrap_err();
        assert!(
            why.starts_with("«a.b» must be one text in quotes"),
            "{raw}: {why}"
        );
        assert!(why.contains("separated by commas"), "{raw}: {why}");
    }
}

#[test]
fn a_well_formed_set_of_languages_reads_with_english_first() {
    let dir = basic();
    lang(
        dir.path(),
        "es",
        "Español",
        &[("core", r#"{"bye": "Chao"}"#)],
    );
    lang(dir.path(), "de", "Deutsch", &[("core", "{}")]);
    let languages = read(dir.path(), &["core"]).unwrap();
    let codes: Vec<_> = languages.iter().map(|one| one.code.as_str()).collect();
    assert_eq!(codes, ["en", "de", "es"]);
    assert_eq!(languages[0].name, "English");
    assert_eq!(languages[2].name, "Español");
    assert_eq!(languages[0].said["core.hi"], "Hi {{userName}}");
}

#[test]
fn a_folder_without_meta_is_refused_naming_the_file() {
    let dir = basic();
    put(dir.path(), "notes/shell/core.json", "{}");
    let why = failure(dir.path(), &["core"]);
    assert!(why.contains("locales/notes/meta.json: missing"), "{why}");
}

#[test]
fn a_plain_file_at_the_root_is_ignored() {
    let dir = basic();
    put(dir.path(), "README.md", "x");
    put(dir.path(), "notes.json", "{}");
    assert_eq!(read(dir.path(), &["core"]).unwrap().len(), 1);
}

#[test]
fn only_json_files_in_shell_count() {
    let dir = basic();
    lang(dir.path(), "es", "Español", &[("core", "{}")]);
    put(dir.path(), "es/shell/README.md", "x");
    put(dir.path(), "es/shell/.DS_Store", "x");
    put(dir.path(), "es/shell/old/core.json", "{}");
    put(dir.path(), "en/shell/README.md", "x");
    put(dir.path(), "en/shell/folder.json/inner.txt", "x");
    assert!(read(dir.path(), &["core"]).is_ok());
}

#[test]
fn a_text_with_single_braces_is_refused() {
    for text in ["Hi {name}", "{ userName } here", "a {user.name} b", "{_x}"] {
        let dir = tempfile::tempdir().unwrap();
        lang(
            dir.path(),
            "en",
            "English",
            &[("core", &format!(r#"{{"hi": "{text}"}}"#))],
        );
        let why = failure(dir.path(), &["core"]);
        assert!(
            why.contains("locales/en/shell/core.json: «hi» uses single braces"),
            "{text}: {why}"
        );
    }
}

#[test]
fn single_braces_in_another_language_are_refused_too() {
    let dir = basic();
    lang(
        dir.path(),
        "es",
        "Español",
        &[("core", r#"{"hi": "Hola {{userName}} {name}"}"#)],
    );
    let why = failure(dir.path(), &["core"]);
    assert!(
        why.contains("locales/es/shell/core.json: «hi» uses single braces"),
        "{why}"
    );
}

#[test]
fn double_braces_and_literal_braces_are_not_single_braces() {
    for text in [
        "Hi {{name}}",
        "{{a}} and {{b}}",
        "empty {} braces",
        "json {\\\"a\\\": 1} here",
        "open { only",
        "{1} {-x} { }",
    ] {
        let dir = tempfile::tempdir().unwrap();
        lang(
            dir.path(),
            "en",
            "English",
            &[("core", &format!(r#"{{"hi": "{text}"}}"#))],
        );
        assert!(read(dir.path(), &["core"]).is_ok(), "{text}");
    }
}

#[test]
fn a_missing_key_in_a_language_is_fine() {
    let dir = basic();
    lang(
        dir.path(),
        "es",
        "Español",
        &[("core", r#"{"bye": "Chao"}"#)],
    );
    assert!(read(dir.path(), &["core"]).is_ok());
}

#[test]
fn a_group_that_is_not_requested_is_not_read() {
    let dir = basic();
    put(dir.path(), "en/shell/gui.json", "broken");
    lang(
        dir.path(),
        "es",
        "Español",
        &[("core", "{}"), ("gui", "broken")],
    );
    let languages = read(dir.path(), &["core"]).unwrap();
    assert!(
        languages
            .iter()
            .all(|one| one.said.keys().all(|key| key.starts_with("core.")))
    );
}

#[test]
fn invalid_json_names_its_file() {
    let dir = basic();
    lang(dir.path(), "es", "Español", &[("core", "{oops")]);
    let why = failure(dir.path(), &["core"]);
    assert!(
        why.contains("locales/es/shell/core.json: is not valid JSON"),
        "{why}"
    );
}

#[test]
fn a_leaf_that_is_not_text_names_its_file() {
    let dir = basic();
    lang(dir.path(), "es", "Español", &[("core", r#"{"bye": 4}"#)]);
    let why = failure(dir.path(), &["core"]);
    assert!(
        why.contains("locales/es/shell/core.json: «bye» must be one text in quotes"),
        "{why}"
    );
}

#[test]
fn a_file_a_language_lacks_names_the_file_and_offers_empty_braces() {
    let dir = basic();
    put(dir.path(), "en/shell/cli.json", r#"{"x": "X"}"#);
    lang(dir.path(), "es", "Español", &[("core", "{}")]);
    let why = failure(dir.path(), &["core"]);
    assert!(why.contains("locales/es/shell/cli.json: missing"), "{why}");
    assert!(why.contains("{}"), "{why}");
}

#[test]
fn a_file_english_lacks_names_the_file() {
    let dir = basic();
    lang(
        dir.path(),
        "es",
        "Español",
        &[("core", "{}"), ("extra", "{}")],
    );
    let why = failure(dir.path(), &["core"]);
    assert!(
        why.contains("locales/es/shell/extra.json: English has no such file"),
        "{why}"
    );
}

#[test]
fn a_language_may_leave_a_file_as_empty_braces() {
    let dir = basic();
    put(dir.path(), "en/shell/cli.json", r#"{"x": "X"}"#);
    lang(
        dir.path(),
        "es",
        "Español",
        &[("core", "{}"), ("cli", "{}")],
    );
    assert!(read(dir.path(), &["core", "cli"]).is_ok());
}

#[test]
fn a_key_english_lacks_names_the_key_and_file() {
    let dir = basic();
    lang(dir.path(), "es", "Español", &[("core", r#"{"nope": "x"}"#)]);
    let why = failure(dir.path(), &["core"]);
    assert!(
        why.contains("locales/es/shell/core.json: «nope» does not exist in English"),
        "{why}"
    );
}

#[test]
fn a_nested_key_english_lacks_is_named_without_the_group() {
    let dir = basic();
    lang(
        dir.path(),
        "es",
        "Español",
        &[("core", r#"{"a": {"b": "x"}}"#)],
    );
    let why = failure(dir.path(), &["core"]);
    assert!(why.contains("«a.b» does not exist in English"), "{why}");
}

#[test]
fn plural_forms_are_allowed_when_english_has_its_other_form() {
    let dir = tempfile::tempdir().unwrap();
    lang(
        dir.path(),
        "en",
        "English",
        &[(
            "core",
            r#"{"n_one": "{{count}} item", "n_other": "{{count}} items"}"#,
        )],
    );
    lang(
        dir.path(),
        "ru",
        "Русский",
        &[(
            "core",
            r#"{"n_one": "{{count}} a", "n_few": "b", "n_many": "{{count}} c", "n_other": "{{count}} d"}"#,
        )],
    );
    assert!(read(dir.path(), &["core"]).is_ok());
}

#[test]
fn a_plural_form_is_refused_when_english_has_no_other_form() {
    let dir = basic();
    lang(
        dir.path(),
        "es",
        "Español",
        &[("core", r#"{"bye_few": "x"}"#)],
    );
    let why = failure(dir.path(), &["core"]);
    assert!(why.contains("«bye_few» does not exist in English"), "{why}");
}

#[test]
fn a_variable_a_language_lacks_is_named() {
    let dir = basic();
    lang(
        dir.path(),
        "es",
        "Español",
        &[("core", r#"{"hi": "Hola"}"#)],
    );
    let why = failure(dir.path(), &["core"]);
    assert!(
        why.contains("locales/es/shell/core.json: «hi» is missing {{userName}}"),
        "{why}"
    );
}

#[test]
fn a_variable_english_lacks_is_named() {
    let dir = basic();
    lang(
        dir.path(),
        "es",
        "Español",
        &[("core", r#"{"hi": "Hola {{userName}} {{extra}}"}"#)],
    );
    let why = failure(dir.path(), &["core"]);
    assert!(
        why.contains("«hi» uses {{extra}}, which English does not"),
        "{why}"
    );
}

#[test]
fn a_variable_spelled_differently_is_both_missing_and_extra() {
    let dir = basic();
    lang(
        dir.path(),
        "es",
        "Español",
        &[("core", r#"{"hi": "Hola {{username}}"}"#)],
    );
    let why = failure(dir.path(), &["core"]);
    assert!(why.contains("is missing {{userName}}"), "{why}");
    assert!(why.contains("uses {{username}}"), "{why}");
}

#[test]
fn a_variable_may_have_spaces_inside_its_braces() {
    let dir = basic();
    lang(
        dir.path(),
        "es",
        "Español",
        &[("core", r#"{"hi": "Hola {{ userName }}"}"#)],
    );
    assert!(read(dir.path(), &["core"]).is_ok());
}

fn counted() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    lang(
        dir.path(),
        "en",
        "English",
        &[("core", r#"{"n_one": "one", "n_other": "{{count}} items"}"#)],
    );
    dir
}

#[test]
fn count_may_be_left_out_of_a_plural_form_other_than_other() {
    let dir = counted();
    lang(
        dir.path(),
        "es",
        "Español",
        &[(
            "core",
            r#"{"n_one": "un item", "n_other": "{{count}} cosas"}"#,
        )],
    );
    assert!(read(dir.path(), &["core"]).is_ok());
}

#[test]
fn count_may_be_added_to_a_plural_form_other_than_other() {
    let dir = counted();
    lang(
        dir.path(),
        "es",
        "Español",
        &[(
            "core",
            r#"{"n_one": "{{count}} item", "n_other": "{{count}} cosas"}"#,
        )],
    );
    assert!(read(dir.path(), &["core"]).is_ok());
}

#[test]
fn count_missing_from_the_other_form_is_refused() {
    let dir = counted();
    lang(
        dir.path(),
        "es",
        "Español",
        &[("core", r#"{"n_other": "cosas"}"#)],
    );
    let why = failure(dir.path(), &["core"]);
    assert!(why.contains("«n_other» is missing {{count}}"), "{why}");
}

#[test]
fn a_form_english_lacks_is_compared_with_the_other_form_of_english() {
    let dir = tempfile::tempdir().unwrap();
    lang(
        dir.path(),
        "en",
        "English",
        &[("core", r#"{"n_other": "{{count}} of {{place}}"}"#)],
    );
    lang(
        dir.path(),
        "ru",
        "Русский",
        &[(
            "core",
            r#"{"n_few": "{{place}}", "n_many": "{{place}} {{other}}"}"#,
        )],
    );
    let why = failure(dir.path(), &["core"]);
    assert!(why.contains("«n_many» uses {{other}}"), "{why}");
    assert!(!why.contains("«n_few»"), "{why}");
}

#[test]
fn a_variable_in_english_that_is_not_camel_case_is_refused() {
    for name in ["user_name", "UserName", "user-name", "1st", "user name"] {
        let dir = tempfile::tempdir().unwrap();
        lang(
            dir.path(),
            "en",
            "English",
            &[("core", &format!(r#"{{"hi": "Hi {{{{{name}}}}}"}}"#))],
        );
        let why = failure(dir.path(), &["core"]);
        assert!(why.contains("camelCase"), "{name}: {why}");
        assert!(why.contains("locales/en/shell/core.json"), "{name}: {why}");
    }
}

#[test]
fn a_camel_case_variable_with_digits_is_fine() {
    let dir = tempfile::tempdir().unwrap();
    lang(
        dir.path(),
        "en",
        "English",
        &[("core", r#"{"hi": "Hi {{user2Name}} {{x}}"}"#)],
    );
    assert!(read(dir.path(), &["core"]).is_ok());
}

#[test]
fn a_missing_name_in_meta_names_the_file() {
    let dir = basic();
    put(dir.path(), "es/meta.json", "{}");
    put(dir.path(), "es/shell/core.json", "{}");
    let why = failure(dir.path(), &["core"]);
    assert!(
        why.contains("locales/es/meta.json: needs \"name\""),
        "{why}"
    );
}

#[test]
fn an_empty_or_blank_name_in_meta_is_refused() {
    for meta in [r#"{"name": ""}"#, r#"{"name": "  "}"#, r#"{"name": 3}"#] {
        let dir = basic();
        put(dir.path(), "es/meta.json", meta);
        put(dir.path(), "es/shell/core.json", "{}");
        let why = failure(dir.path(), &["core"]);
        assert!(
            why.contains("locales/es/meta.json: needs \"name\""),
            "{meta}: {why}"
        );
    }
}

#[test]
fn a_meta_that_is_not_json_names_the_file() {
    let dir = basic();
    put(dir.path(), "es/meta.json", "{nope");
    put(dir.path(), "es/shell/core.json", "{}");
    let why = failure(dir.path(), &["core"]);
    assert!(
        why.contains("locales/es/meta.json: is not valid JSON"),
        "{why}"
    );
}

#[test]
fn a_folder_with_meta_that_is_not_a_code_is_refused() {
    for folder in ["english", "es_CL", "ES", "es-cl", "zh-hant"] {
        let dir = basic();
        put(
            dir.path(),
            &format!("{folder}/meta.json"),
            r#"{"name": "X"}"#,
        );
        let why = failure(dir.path(), &["core"]);
        assert!(
            why.contains(&format!(
                "locales/{folder}: a language folder is named by its code"
            )),
            "{folder}: {why}"
        );
    }
}

#[test]
fn a_requested_group_english_lacks_is_refused() {
    let dir = basic();
    let why = failure(dir.path(), &["core", "cli"]);
    assert!(
        why.contains(
            "locales/en/shell/cli.json: missing. Every group a crate reads must be in English first."
        ),
        "{why}"
    );
}

#[test]
fn a_missing_english_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    lang(dir.path(), "es", "Español", &[("core", "{}")]);
    assert!(read(dir.path(), &["core"]).is_err());
}

#[test]
fn english_without_a_shell_folder_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    put(dir.path(), "en/meta.json", r#"{"name": "English"}"#);
    let why = failure(dir.path(), &["core"]);
    assert!(why.contains("locales/en/shell"), "{why}");
}

#[test]
fn every_problem_is_listed_together() {
    let dir = basic();
    put(dir.path(), "en/shell/cli.json", r#"{"x": "X"}"#);
    lang(
        dir.path(),
        "es",
        "Español",
        &[("core", r#"{"nope": "x", "hi": "Hola"}"#)],
    );
    put(dir.path(), "de/meta.json", "{}");
    put(dir.path(), "de/shell/core.json", "{oops");
    put(dir.path(), "english/meta.json", r#"{"name": "X"}"#);
    let why = failure(dir.path(), &["core"]);
    for part in [
        "locales/es/shell/cli.json: missing",
        "locales/es/shell/core.json: «nope» does not exist in English",
        "locales/es/shell/core.json: «hi» is missing {{userName}}",
        "locales/de/meta.json: needs \"name\"",
        "locales/de/shell/core.json: is not valid JSON",
        "locales/english: a language folder is named by its code",
    ] {
        assert!(why.contains(part), "{part}\n{why}");
    }
}

#[test]
fn a_regional_with_empty_braces_inherits_everything_from_its_base() {
    let dir = basic();
    lang(
        dir.path(),
        "es",
        "Español",
        &[("core", r#"{"hi": "Hola {{userName}}", "bye": "Chao"}"#)],
    );
    lang(dir.path(), "es-CL", "Español (Chile)", &[("core", "{}")]);
    let all = resolve(&read(dir.path(), &["core"]).unwrap());
    let chile = all.iter().find(|one| one.code == "es-CL").unwrap();
    assert_eq!(chile.name, "Español (Chile)");
    assert_eq!(
        chile.said,
        [
            ("core.bye".to_string(), "Chao".to_string(), "es".to_string()),
            (
                "core.hi".to_string(),
                "Hola {{userName}}".to_string(),
                "es".to_string()
            ),
        ]
    );
}

#[test]
fn a_key_resolves_one_by_one_along_the_chain() {
    let dir = tempfile::tempdir().unwrap();
    lang(
        dir.path(),
        "en",
        "English",
        &[("core", r#"{"a": "A", "b": "B", "c": "C", "d": "D"}"#)],
    );
    lang(
        dir.path(),
        "es",
        "Español",
        &[("core", r#"{"b": "Be", "c": "Ce"}"#)],
    );
    lang(
        dir.path(),
        "es-CL",
        "Chile",
        &[("core", r#"{"c": "Ce chilena"}"#)],
    );
    let all = resolve(&read(dir.path(), &["core"]).unwrap());
    let one = |key: &str| said_of(&all, "es-CL", key).map(|(_, t, g)| (t.as_str(), g.as_str()));
    assert_eq!(one("core.a"), Some(("A", "en")));
    assert_eq!(one("core.b"), Some(("Be", "es")));
    assert_eq!(one("core.c"), Some(("Ce chilena", "es-CL")));
    assert_eq!(one("core.d"), Some(("D", "en")));
}

#[test]
fn a_regional_without_its_base_folder_falls_to_english() {
    let dir = basic();
    lang(
        dir.path(),
        "pt-BR",
        "Português",
        &[("core", r#"{"bye": "Tchau"}"#)],
    );
    let all = resolve(&read(dir.path(), &["core"]).unwrap());
    assert_eq!(said_of(&all, "pt-BR", "core.bye").unwrap().1, "Tchau");
    assert_eq!(said_of(&all, "pt-BR", "core.hi").unwrap().2, "en");
}

fn plural_dir() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    lang(
        dir.path(),
        "en",
        "English",
        &[(
            "core",
            r#"{"n_one": "{{count}} item", "n_other": "{{count}} items", "w": "W"}"#,
        )],
    );
    lang(
        dir.path(),
        "ru",
        "Русский",
        &[(
            "core",
            r#"{"n_one": "{{count}} штука", "n_few": "{{count}} штуки", "n_other": "{{count}} штук"}"#,
        )],
    );
    lang(
        dir.path(),
        "ru-UA",
        "Українська",
        &[("core", r#"{"n_other": "{{count}} шт"}"#)],
    );
    lang(dir.path(), "de", "Deutsch", &[("core", "{}")]);
    dir
}

fn family(all: &[Resolved], code: &str) -> Vec<(String, String, String)> {
    all.iter()
        .find(|one| one.code == code)
        .unwrap()
        .said
        .iter()
        .filter(|(key, _, _)| key.starts_with("core.n_"))
        .cloned()
        .collect()
}

#[test]
fn a_plural_family_is_taken_whole_from_the_nearest_language_with_any_form() {
    let all = resolve(&read(plural_dir().path(), &["core"]).unwrap());
    let ru_ua = family(&all, "ru-UA");
    assert_eq!(
        ru_ua,
        [(
            "core.n_other".to_string(),
            "{{count}} шт".to_string(),
            "ru-UA".to_string()
        )]
    );
    let ru = family(&all, "ru");
    assert_eq!(ru.len(), 3);
    assert!(ru.iter().all(|(_, _, giver)| giver == "ru"));
}

#[test]
fn a_plural_family_is_never_mixed_with_the_forms_of_another_language() {
    let all = resolve(&read(plural_dir().path(), &["core"]).unwrap());
    assert!(said_of(&all, "ru-UA", "core.n_one").is_none());
    assert!(said_of(&all, "ru-UA", "core.n_few").is_none());
}

#[test]
fn a_language_with_no_plural_form_takes_the_family_from_english_with_its_code() {
    let all = resolve(&read(plural_dir().path(), &["core"]).unwrap());
    let de = family(&all, "de");
    assert_eq!(de.len(), 2);
    assert!(de.iter().all(|(_, _, giver)| giver == "en"));
}

#[test]
fn english_is_resolved_first_and_the_rest_in_order() {
    let dir = basic();
    lang(dir.path(), "es", "Español", &[("core", "{}")]);
    lang(dir.path(), "de", "Deutsch", &[("core", "{}")]);
    lang(dir.path(), "es-CL", "Chile", &[("core", "{}")]);
    let codes: Vec<_> = resolve(&read(dir.path(), &["core"]).unwrap())
        .into_iter()
        .map(|one| one.code)
        .collect();
    assert_eq!(codes, ["en", "de", "es", "es-CL"]);
}

#[test]
fn resolved_texts_are_sorted_by_key() {
    let dir = tempfile::tempdir().unwrap();
    lang(
        dir.path(),
        "en",
        "English",
        &[("core", r#"{"z": "Z", "a": "A", "m": {"b": "B"}}"#)],
    );
    let all = resolve(&read(dir.path(), &["core"]).unwrap());
    let keys: Vec<_> = all[0].said.iter().map(|(key, _, _)| key.as_str()).collect();
    assert_eq!(keys, ["core.a", "core.m.b", "core.z"]);
}

#[test]
fn resolving_without_english_gives_nothing() {
    assert!(resolve(&[]).is_empty());
    let only = Language {
        code: "es".to_string(),
        name: "Español".to_string(),
        said: BTreeMap::new(),
    };
    assert!(resolve(&[only]).is_empty());
}

#[test]
fn the_tables_declare_the_locales_const_with_each_language_and_text() {
    let resolved = vec![
        Resolved {
            code: "en".to_string(),
            name: "English".to_string(),
            said: vec![("core.a".to_string(), "A".to_string(), "en".to_string())],
        },
        Resolved {
            code: "es".to_string(),
            name: "Español".to_string(),
            said: vec![("core.a".to_string(), "Ah".to_string(), "es".to_string())],
        },
    ];
    let text = tables(&resolved);
    assert!(text.starts_with(HEADER));
    assert!(HEADER.contains("pub(crate) const LOCALES: &[(&str, &str, Texts)] = &[\n"));
    assert!(text.ends_with("];\n"));
    assert!(text.contains("(\"en\", \"English\", &["));
    assert!(text.contains("(\"core.a\", \"Ah\", \"es\"),"));
    assert_eq!(text.matches("]),").count(), 2);
}

#[test]
fn the_tables_escape_quotes_backslashes_and_newlines() {
    let resolved = vec![Resolved {
        code: "en".to_string(),
        name: "English".to_string(),
        said: vec![(
            "core.a".to_string(),
            "say \"hi\"\\\nnext".to_string(),
            "en".to_string(),
        )],
    }];
    let text = tables(&resolved);
    assert!(
        text.contains(r#"("core.a", "say \"hi\"\\\nnext", "en"),"#),
        "{text}"
    );
}

#[test]
fn the_tables_of_no_language_are_an_empty_const() {
    assert_eq!(tables(&[]), format!("{HEADER}];\n"));
}

#[test]
fn locales_are_found_in_a_folder_above() {
    let dir = tempfile::tempdir().unwrap();
    lang(&dir.path().join("locales"), "en", "English", &[]);
    let deep = dir.path().join("crates").join("one");
    fs::create_dir_all(&deep).unwrap();
    assert_eq!(locales_above(&deep).unwrap(), dir.path().join("locales"));
}

#[test]
fn locales_not_found_say_where_they_were_looked_for() {
    let dir = tempfile::tempdir().unwrap();
    let why = locales_above(dir.path()).unwrap_err();
    assert!(why.starts_with("no locales/en/meta.json in "), "{why}");
}

#[test]
fn the_examples_of_the_translation_guide_load_as_locale_files() {
    let help = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/help");
    for page in ["Translate-Tisty.md", "Traducir-Tisty.md"] {
        let text = std::fs::read_to_string(help.join(page)).unwrap();
        let mut blocks = 0;
        let mut rest = text.as_str();
        while let Some((_, after)) = rest.split_once("```json\n") {
            let (block, next) = after.split_once("```").unwrap();
            let body = block.trim().trim_end_matches(',');
            let mut out = BTreeMap::new();
            group_texts("shell", &format!("{{{body}}}"), &mut out)
                .unwrap_or_else(|why| panic!("{page}: {why}\n{block}"));
            blocks += 1;
            rest = next;
        }
        assert!(blocks >= 3, "{page} shows {blocks} examples");
    }
}
