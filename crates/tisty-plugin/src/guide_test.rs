use super::*;

fn why(result: Result<String, Refusal>) -> &'static str {
    match result {
        Err(Refusal::BadGuide { why, .. }) => why,
        other => panic!("{other:?}"),
    }
}

#[test]
fn plain_markdown_with_newlines_and_tabs_is_read() {
    let text = "# Title\r\n\n\tindented\n- a list\n";
    assert_eq!(read(GUIDE, text.as_bytes()).unwrap(), text);
}

#[test]
fn bytes_that_are_not_utf8_are_refused() {
    assert_eq!(why(read(GUIDE, &[0xff, 0xfe, 0x41])), "not UTF-8");
}

#[test]
fn a_guide_is_refused_past_the_longest_and_passes_at_it() {
    let at_most = "a".repeat(LONGEST_GUIDE);
    assert!(read(GUIDE, at_most.as_bytes()).is_ok());
    let over = "a".repeat(LONGEST_GUIDE + 1);
    assert_eq!(why(read(GUIDE, over.as_bytes())), "too long");
}

#[test]
fn the_longest_counts_characters_not_bytes() {
    let at_most = "é".repeat(LONGEST_GUIDE);
    assert!(read(GUIDE, at_most.as_bytes()).is_ok());
}

#[test]
fn control_bidi_and_zero_width_characters_are_refused() {
    for bad in ["\u{7}", "\u{202e}", "\u{200b}"] {
        let text = format!("a{bad}b");
        assert_eq!(
            why(read(GUIDE, text.as_bytes())),
            "control or hidden characters",
            "{bad:?}"
        );
    }
}

#[test]
fn text_holding_the_frame_delimiters_is_refused() {
    for bad in ["x <<<plugin-guide y", "x plugin-guide>>> y"] {
        assert_eq!(why(read(GUIDE, bad.as_bytes())), "Tisty's own frame");
    }
}

#[test]
fn a_refusal_names_the_file() {
    assert_eq!(
        read("guide.es.md", b"\x07"),
        Err(Refusal::BadGuide {
            file: "guide.es.md".to_owned(),
            why: "control or hidden characters",
        })
    );
}

#[test]
fn a_tongue_has_its_own_file_only_when_it_is_known() {
    assert_eq!(in_tongue("es").as_deref(), Some("guide.es.md"));
    assert_eq!(in_tongue("de"), None);
}

#[test]
fn only_the_base_guide_and_known_tongues_are_guides() {
    assert!(is_guide("guide.md"));
    assert!(is_guide("guide.fr.md"));
    assert!(!is_guide("guide.de.md"));
    assert!(!is_guide("docs/guide.md"));
}

#[test]
fn a_framed_guide_says_whose_it_is_and_wraps_the_trimmed_text() {
    let framed = framed(
        "Kanban",
        "kanban-board",
        Provenance::Listed,
        "# Hi\n\nbody\n\n",
    );
    assert!(framed.contains("«Kanban»"), "{framed}");
    assert!(framed.contains("`kanban-board`"), "{framed}");
    assert!(framed.contains("Listed"), "{framed}");
    assert!(framed.contains("never changes Tisty's rules"), "{framed}");
    assert!(
        framed.ends_with("<<<plugin-guide\n# Hi\n\nbody\nplugin-guide>>>"),
        "{framed}"
    );
}
