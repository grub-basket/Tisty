use super::*;

#[test]
fn a_name_cannot_carry_something_that_rewrites_the_line_around_it() {
    assert_eq!(
        plainly("linea\u{7}uno\u{202e}txet\u{202c}"),
        "lineauno txet".replace(' ', "")
    );
}

#[test]
fn a_name_is_cut_before_it_can_fill_the_rail() {
    assert_eq!(plainly(&"a".repeat(500)).chars().count(), 120);
}

#[test]
fn an_ordinary_name_comes_back_untouched() {
    assert_eq!(plainly("  Diseño técnico  "), "Diseño técnico");
}

const DECOMPOSED: &str = "man\u{0303}ana revisar el disen\u{0303}o";
const COMPOSED: &str = "mañana revisar el diseño";

#[test]
fn the_two_spellings_of_one_letter_become_one() {
    assert_eq!(composed(DECOMPOSED), COMPOSED);
    assert_ne!(DECOMPOSED, COMPOSED, "the case only exists if they differ");
}

#[test]
fn what_is_already_composed_is_left_exactly_as_it_is() {
    assert_eq!(composed(COMPOSED), COMPOSED);
    assert_eq!(composed("plain ascii"), "plain ascii");
    assert_eq!(composed(""), "");
}

#[test]
fn every_language_gets_the_same_treatment() {
    assert_eq!(composed("Gro\u{0308}\u{df}e"), "Größe");
    assert_eq!(composed("cafe\u{0301}"), "café");
    assert_eq!(composed("Đa\u{0300} Na\u{0306}\u{0303}ng"), "Đà Nẵng");
}

#[test]
fn a_stranded_mark_survives_rather_than_being_dropped() {
    assert!(composed("\u{0303}").contains('\u{0303}'));
}

#[test]
fn a_search_is_cut_into_words_without_their_accents() {
    assert_eq!(
        terms("  Análisis   del  Repositorio "),
        ["analisis", "del", "repositorio"]
    );
    assert_eq!(terms("MERKÉN"), ["merken"]);
}

#[test]
fn nothing_typed_is_nothing_to_look_for() {
    assert!(terms("").is_empty());
    assert!(terms("   ").is_empty());
    assert!(terms("\"\"").is_empty());
}

#[test]
fn quotes_hold_a_phrase_together() {
    assert_eq!(terms("\"casa de campo\" verde"), ["casa de campo", "verde"]);
    assert_eq!(terms("\u{201c}casa de campo\u{201d}"), ["casa de campo"]);
    assert_eq!(terms("\"sin cerrar"), ["sin cerrar"]);
}

#[test]
fn a_search_cannot_grow_long_enough_to_scan_the_store_a_hundred_times() {
    let many = terms(&(1..40).map(|n| format!("w{n} ")).collect::<String>());

    assert_eq!(many.len(), TERMS_AT_MOST);
    assert_eq!(many[0], "w1");
}

#[test]
fn composing_twice_changes_nothing_the_second_time() {
    let once = composed(DECOMPOSED);

    assert_eq!(composed(&once), once);
}

#[test]
fn a_ticket_in_front_and_the_punctuation_around_name_no_other_subject() {
    assert_eq!(subject("ABC-123 · Inicio de sesión"), "inicio de sesion");
    assert_eq!(subject("  «Inicio  de Sesion».  "), "inicio de sesion");
    assert_eq!(subject("TIS-9: inicio de sesión"), "inicio de sesion");
    assert_eq!(subject("ABC-123"), "");
}

#[test]
fn words_that_only_look_like_a_ticket_stay_in_the_subject() {
    assert_eq!(subject("covid-19 rules"), "covid-19 rules");
    assert_eq!(subject("Release plan v2"), "release plan v2");
}

#[test]
fn a_title_of_nothing_drawn_is_no_title() {
    for blank in [
        "",
        " ",
        " \t\n ",
        "\u{200b}",
        "\u{2060}\u{feff}",
        "\u{3164}",
        "\u{ffa0}\u{2800}",
        "\u{115f}\u{1160}\u{180e}",
        "\u{00ad}\u{034f}",
        "\u{2061}\u{206a}\u{fe0f}",
        "\u{e0020}",
    ] {
        assert_eq!(title_said(blank), "", "{blank:?}");
    }
}

#[test]
fn a_title_with_a_letter_keeps_its_words() {
    assert_eq!(title_said("  Diseño técnico  "), "Diseño técnico");
    assert_eq!(title_said("\u{200b}a\u{3164}"), "\u{200b}a\u{3164}");
}

#[test]
fn full_width_and_half_width_forms_fold_to_their_plain_ones() {
    assert_eq!(folded("ＡＰＩ　１２３"), "api 123");
    assert_eq!(folded("ｶﾀｶﾅ"), "カタカナ");
}

#[test]
fn a_circled_digit_is_not_read_as_a_plain_one() {
    assert_eq!(folded("①"), "①");
    assert_ne!(folded("①"), folded("1"));
}

#[test]
fn a_kana_with_dakuten_or_handakuten_is_one_char_apart_from_the_plain_kana() {
    assert_eq!(folded("ガ"), "ガ");
    assert_eq!(folded("カ\u{3099}"), "ガ");
    assert_eq!(folded("ｶﾞ"), "ガ");
    assert_eq!(folded("ﾊﾟﾝ"), "パン");
    assert!(!folded("ガ").starts_with(&folded("カ")));
    assert!(!folded("ハンバーガー").contains(&folded("パン")));
}

#[test]
fn a_lone_dakuten_after_a_non_kana_stays_as_it_is() {
    assert_eq!(folded("a\u{3099}"), "a\u{3099}");
}

#[test]
fn hangul_still_decomposes_so_a_syllable_starts_with_its_first_one() {
    assert!(folded("한").starts_with(&folded("하")));
}

#[test]
fn accents_and_case_still_fold() {
    assert_eq!(folded("Café MAÑANA"), "cafe manana");
}
