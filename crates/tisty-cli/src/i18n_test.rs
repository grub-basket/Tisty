use super::*;

#[test]
fn english_is_the_fallback() {
    assert_eq!(Lang::choose(None, None).0, "en");
    assert_eq!(Lang::choose(None, Some("xx_XX.UTF-8")).0, "en");
    assert_eq!(Lang::from_code("xx_XX.UTF-8").0, "en");
}

#[test]
fn a_locale_is_detected_from_any_variant() {
    for code in ["es", "es_CL.UTF-8", "ES_ES", "es-419"] {
        assert_eq!(Lang::from_code(code).0, "es", "{code}");
    }
}

#[test]
fn an_unsupported_first_choice_falls_to_the_next_one_tisty_speaks() {
    let codes = |list: &[&str]| list.iter().map(|s| s.to_string()).collect();

    assert_eq!(
        first_spoken(codes(&["xx-XX", "es-ES", "en-US"])),
        Some("es-ES".into())
    );
    assert_eq!(
        first_spoken(codes(&["en-GB", "es-CL"])),
        Some("en-GB".into())
    );
    assert_eq!(first_spoken(codes(&["xx-XX", "de-DE"])), None);
    assert_eq!(first_spoken(Vec::new()), None);
}

#[test]
fn configured_locale_wins_over_the_environment() {
    assert_eq!(Lang::choose(Some("es"), Some("en_US.UTF-8")).0, "es");
    assert_eq!(Lang::choose(Some("en"), Some("es_CL.UTF-8")).0, "en");
    assert_eq!(Lang::choose(None, Some("es_CL.UTF-8")).0, "es");
}

#[test]
fn a_missing_key_is_visible_not_fatal() {
    assert_eq!(Lang::from_code("en").get("no-such-key"), "⟨?⟩");
}

#[test]
fn arguments_are_substituted() {
    let out = Lang::from_code("en").fill("store-newer", &[("device", "abc")]);
    assert!(out.contains("abc"), "{out}");
    assert!(!out.contains('{'), "{out}");
}

#[test]
fn the_notice_over_a_credential_opens_as_the_brain_leaves_it_out() {
    for lang in Lang::every() {
        let said = lang.get("secret-warning");
        assert!(
            tisty_core::links::TISTY_NOTICES
                .iter()
                .any(|one| said.starts_with(one)),
            "{said}"
        );
    }
}

#[test]
fn the_refusals_of_a_write_are_told_in_every_language() {
    for lang in Lang::every() {
        let behind = lang.fill("behind-a-peer", &[("device", "dev_b")]);
        assert!(
            behind.contains("dev_b") && !behind.contains('{'),
            "{behind}"
        );
        let kept = lang.fill("not-kept-before", &[("why", "disk full")]);
        assert!(kept.contains("disk full") && !kept.contains('{'), "{kept}");
    }
}
