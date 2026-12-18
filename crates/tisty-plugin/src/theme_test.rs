use std::collections::BTreeMap;

use super::*;

const LIGHT: [(&str, &str); 14] = [
    ("bg", "#ffffff"),
    ("panel", "#fbfbfd"),
    ("rail", "#f6f6f8"),
    ("desk", "#eceef1"),
    ("sheet", "#ffffff"),
    ("ink", "#1d1d1f"),
    ("soft", "#57575c"),
    ("faint", "#67676b"),
    ("accent", "#0060e3"),
    ("line", "#00000029"),
    ("hair", "#00000017"),
    ("hover", "#00000009"),
    ("active", "#0000000f"),
    ("accent-soft", "#0060e314"),
];

const DARK: [(&str, &str); 14] = [
    ("bg", "#1c1c1e"),
    ("panel", "#202022"),
    ("rail", "#191919"),
    ("desk", "#151516"),
    ("sheet", "#232326"),
    ("ink", "#f2f2f7"),
    ("soft", "#adadb4"),
    ("faint", "#9a9aa1"),
    ("accent", "#439bff"),
    ("line", "#ffffff33"),
    ("hair", "#ffffff1f"),
    ("hover", "#ffffff0b"),
    ("active", "#ffffff14"),
    ("accent-soft", "#439bff1c"),
];

const WHITE_SURFACES: [(&str, &str); 5] = [
    ("bg", "#ffffff"),
    ("panel", "#ffffff"),
    ("rail", "#ffffff"),
    ("desk", "#ffffff"),
    ("sheet", "#ffffff"),
];

fn mode_json(base: &[(&str, &str)], changes: &[(&str, &str)], drop: &[&str]) -> String {
    let mut tokens: BTreeMap<&str, &str> = base.iter().copied().collect();
    tokens.extend(changes.iter().copied());
    for name in drop {
        tokens.remove(name);
    }
    serde_json::to_string(&tokens).unwrap()
}

fn theme(json: &str) -> Result<Theme, Refusal> {
    read(serde_json::from_str::<SaidTheme>(json).unwrap())
}

fn light(changes: &[(&str, &str)]) -> Result<Theme, Refusal> {
    theme(&format!(
        r#"{{"light":{}}}"#,
        mode_json(&LIGHT, changes, &[])
    ))
}

fn light_on_white(changes: &[(&str, &str)]) -> Result<Theme, Refusal> {
    let mut all = WHITE_SURFACES.to_vec();
    all.extend_from_slice(changes);
    light(&all)
}

fn low(mode: &'static str, text: &'static str, surface: &'static str) -> Refusal {
    Refusal::LowContrast {
        mode,
        text,
        surface,
    }
}

#[test]
fn tisty_own_palettes_pass_in_both_modes_at_once() {
    let json = format!(
        r#"{{"light":{},"dark":{}}}"#,
        mode_json(&LIGHT, &[], &[]),
        mode_json(&DARK, &[], &[])
    );

    let theme = theme(&json).unwrap();

    assert_eq!(theme.tokens(Mode::Light).len(), 14);
    assert_eq!(theme.tokens(Mode::Dark).len(), 14);
    assert_eq!(
        theme.tokens(Mode::Dark)[&Token::AccentSoft].css(),
        "#439bff1c"
    );
}

#[test]
fn a_single_mode_leaves_the_other_empty() {
    let theme = light(&[]).unwrap();

    assert_eq!(theme.tokens(Mode::Light).len(), 14);
    assert!(theme.tokens(Mode::Dark).is_empty());
}

#[test]
fn only_translucent_tokens_in_one_mode_are_fine() {
    let theme = theme(r##"{"light":{"hover":"#00000010"}}"##).unwrap();

    assert_eq!(theme.tokens(Mode::Light).len(), 1);
    assert!(theme.tokens(Mode::Dark).is_empty());
}

#[test]
fn a_theme_that_sets_no_token_is_refused() {
    for json in [r#"{}"#, r#"{"light":{},"dark":{}}"#] {
        assert_eq!(theme(json), Err(Refusal::EmptyTheme), "{json}");
    }
}

#[test]
fn a_mode_tisty_does_not_have_is_unreadable() {
    assert!(serde_json::from_str::<SaidTheme>(r##"{"sepia":{"bg":"#ffffff"}}"##).is_err());
}

#[test]
fn a_token_tisty_does_not_have_is_unknown() {
    for name in ["brand", "hue-red", "urgent"] {
        let json = format!(r##"{{"dark":{{"{name}":"#ffffff"}}}}"##);
        assert_eq!(
            theme(&json),
            Err(Refusal::UnknownToken(name.to_owned())),
            "{name}"
        );
    }
}

#[test]
fn a_value_that_is_not_a_hex_colour_is_refused() {
    for value in [
        "red",
        "#fff",
        "#12345",
        "#1234567g",
        "rgb(0 0 0)",
        "var(--x)",
        "",
        "ffffff",
    ] {
        assert_eq!(
            light(&[("ink", value)]),
            Err(Refusal::BadColor {
                mode: "light",
                token: "ink"
            }),
            "{value}"
        );
    }
}

#[test]
fn alpha_is_refused_on_the_nine_palette_tokens() {
    for name in [
        "bg", "panel", "rail", "desk", "sheet", "ink", "soft", "faint", "accent",
    ] {
        assert_eq!(
            light(&[(name, "#ffffff80")]),
            Err(Refusal::BadColor {
                mode: "light",
                token: Token::named(name).unwrap().name()
            }),
            "{name}"
        );
    }
    assert!(matches!(
        light(&[("ink", "#ffffff00")]),
        Err(Refusal::BadColor { token: "ink", .. })
    ));
}

#[test]
fn an_explicit_opaque_alpha_is_fine_on_the_palette() {
    assert!(light(&[("bg", "#ffffffff")]).is_ok());
}

#[test]
fn an_overlay_thicker_than_a_tint_is_a_bad_colour() {
    assert!(light(&[("hover", "#00000040")]).is_ok());
    for colour in ["#00000041", "#000000ff", "#000000"] {
        assert_eq!(
            light(&[("hover", colour)]),
            Err(Refusal::BadColor {
                mode: "light",
                token: "hover"
            }),
            "{colour}"
        );
    }
}

#[test]
fn a_bad_colour_names_the_mode_it_came_in() {
    assert_eq!(
        theme(r##"{"dark":{"line":"blue"}}"##),
        Err(Refusal::BadColor {
            mode: "dark",
            token: "line"
        })
    );
}

#[test]
fn eight_of_the_nine_palette_tokens_are_a_partial_palette() {
    for name in [
        "bg", "panel", "rail", "desk", "sheet", "ink", "soft", "faint", "accent",
    ] {
        let json = format!(
            r#"{{"light":{},"dark":{}}}"#,
            mode_json(&LIGHT, &[], &[]),
            mode_json(&DARK, &[], &[name])
        );
        assert_eq!(theme(&json), Err(Refusal::PartPalette("dark")), "{name}");
    }
    let json = format!(r#"{{"light":{}}}"#, mode_json(&LIGHT, &[], &["accent"]));
    assert_eq!(theme(&json), Err(Refusal::PartPalette("light")));
}

#[test]
fn a_palette_without_the_translucent_tokens_is_fine() {
    let json = format!(
        r#"{{"light":{}}}"#,
        mode_json(
            &LIGHT,
            &[],
            &["line", "hair", "hover", "active", "accent-soft"]
        )
    );

    assert_eq!(theme(&json).unwrap().tokens(Mode::Light).len(), 9);
}

#[test]
fn ink_equal_to_the_background_is_low_contrast() {
    assert_eq!(light(&[("ink", "#ffffff")]), Err(low("light", "ink", "bg")));
}

#[test]
fn soft_at_four_to_one_is_low_contrast() {
    assert_eq!(
        light_on_white(&[("soft", "#808080")]),
        Err(low("light", "soft", "bg"))
    );
}

#[test]
fn soft_that_reads_on_every_surface_passes() {
    assert!(light_on_white(&[("soft", "#707070")]).is_ok());
}

#[test]
fn faint_at_two_and_a_half_to_one_is_low_contrast_but_three_and_a_bit_passes() {
    assert_eq!(
        light_on_white(&[("faint", "#a3a3a3")]),
        Err(low("light", "faint", "bg"))
    );
    assert!(light_on_white(&[("faint", "#8e8e8e")]).is_ok());
}

#[test]
fn an_accent_too_light_for_a_white_sheet_is_low_contrast() {
    assert_eq!(
        light_on_white(&[("accent", "#99ccff")]),
        Err(low("light", "accent", "bg"))
    );
}

#[test]
fn a_text_is_checked_against_each_surface_not_only_the_first() {
    assert_eq!(
        light(&[("sheet", "#1d1d1f")]),
        Err(low("light", "ink", "sheet"))
    );
}

#[test]
fn a_dark_theme_is_judged_in_its_own_mode() {
    let json = format!(
        r#"{{"dark":{}}}"#,
        mode_json(&DARK, &[("ink", "#1c1c1e")], &[])
    );

    assert_eq!(theme(&json), Err(low("dark", "ink", "bg")));
}

#[test]
fn a_colour_prints_back_as_lowercase_hex() {
    for said in ["#0060e3", "#0060e314", "#00000009"] {
        assert_eq!(Color::read(said).unwrap().css(), said);
    }
    assert_eq!(Color::read("#ABCDEF").unwrap().css(), "#abcdef");
    assert_eq!(Color::read("#ABCDEF80").unwrap().css(), "#abcdef80");
}

#[test]
fn an_opaque_colour_prints_six_digits() {
    assert_eq!(Color::read("#123456ff").unwrap().css(), "#123456");
}

#[test]
fn a_colour_that_is_not_hex_does_not_read() {
    for said in ["", "#", "#fff", "#12345", "#1234567", "#1234567g", "0060e3"] {
        assert_eq!(Color::read(said), None, "{said}");
    }
}

#[test]
fn every_token_is_found_again_by_its_name() {
    for token in Token::ALL {
        assert_eq!(Token::named(token.name()), Some(token));
    }
    assert_eq!(Token::named("Bg"), None);
}

#[test]
fn a_token_becomes_a_tisty_css_variable() {
    assert_eq!(Token::AccentSoft.css_variable(), "--tisty-accent-soft");
    assert_eq!(Token::Bg.css_variable(), "--tisty-bg");
}

#[test]
fn black_on_white_is_twenty_one_to_one_both_ways() {
    let black = Color::read("#000000").unwrap();
    let white = Color::read("#ffffff").unwrap();

    assert!((black.contrast(white) - 21.0).abs() < 0.01);
    assert!((white.contrast(black) - 21.0).abs() < 0.01);
    assert!((white.contrast(white) - 1.0).abs() < 0.01);
}

#[test]
fn modes_have_their_lowercase_names() {
    assert_eq!(Mode::Light.name(), "light");
    assert_eq!(Mode::Dark.name(), "dark");
}
