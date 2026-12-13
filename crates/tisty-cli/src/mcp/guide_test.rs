use super::{TOPICS, sections};

#[test]
fn every_topic_names_a_section_in_both_languages() {
    for lang in ["en", "es"] {
        let found = sections(tisty_markdown::reference(lang));
        assert_eq!(
            found.len(),
            TOPICS.len(),
            "a section was added or taken out of the reference; name it in TOPICS: {:?}",
            found.iter().map(|(title, _)| title).collect::<Vec<_>>()
        );
    }
}

#[test]
fn a_topic_brings_its_own_section_and_nothing_else() {
    let found = sections(tisty_markdown::reference("en"));
    let pens = TOPICS.iter().position(|one| *one == "pens").unwrap();

    assert!(found[pens].1.starts_with("## Pens"), "{}", found[pens].1);
    assert!(!found[pens].1.contains("## Links"));
}

fn said(topic: &str) -> String {
    super::language(&serde_json::json!({ "topic": topic }))["content"][0]["text"]
        .as_str()
        .unwrap_or_default()
        .to_string()
}

#[test]
fn the_icons_topic_names_every_family_and_how_to_ask_for_more() {
    let said = said("icons");
    for (family, _) in tisty_core::model::icon::FAMILIES {
        assert!(said.contains(family), "{family}");
    }
    assert!(said.contains("icons/all"), "{said}");
    assert!(said.contains("1,381"), "{said}");
    assert!(
        !super::language(&serde_json::json!({ "topic": "pens" }))["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("icons/all")
    );
}

#[test]
fn an_icon_family_or_word_lists_its_names() {
    let dog = said("icons/dog");
    assert!(dog.contains("dog") && !dog.contains("cat"), "{dog}");
    assert!(said("icons/wild").contains("sun"));
    let all = said("icons/all");
    for name in tisty_core::model::icon::ICONS {
        assert!(all.contains(name), "{name}");
    }
}

#[test]
fn an_unknown_word_names_the_nearest_and_a_common_one_says_how_many_more() {
    let none = said("icons/dgo");
    assert!(none.contains("No icon name holds"), "{none}");
    assert!(none.contains("dog"), "{none}");
    assert!(said("icons/a").contains("more"));
}
