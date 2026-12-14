use super::{named, only_tags, spots, trailing_from};

fn cases() -> serde_json::Value {
    serde_json::from_str(include_str!("../../../app/src/tests/tagcases.json")).unwrap()
}

fn said(one: &serde_json::Value) -> &str {
    one.as_str().unwrap()
}

// The window reads the same file, so the two cannot drift apart.
#[test]
fn a_word_becomes_the_tag_it_says() {
    for one in cases()["named"].as_array().unwrap() {
        assert_eq!(
            named(said(&one[0])).as_deref(),
            Some(said(&one[1])),
            "{}",
            one[0]
        );
    }
}

#[test]
fn a_tag_read_again_is_the_same_tag() {
    for one in cases()["named"].as_array().unwrap() {
        assert_eq!(
            named(said(&one[1])).as_deref(),
            Some(said(&one[1])),
            "{}",
            one[1]
        );
    }
}

#[test]
fn a_sentence_gives_the_tags_it_says() {
    for one in cases()["sentences"].as_array().unwrap() {
        let found: Vec<String> = spots(said(&one[0]))
            .into_iter()
            .map(|(_, tag)| tag)
            .collect();
        let told: Vec<&str> = one[1].as_array().unwrap().iter().map(said).collect();
        assert_eq!(found, told, "{}", one[0]);
    }
}

#[test]
fn a_tag_takes_the_whole_word_it_was_written_with() {
    let line = "hoy #\u{939}\u{93F}\u{928}\u{94D}\u{926}\u{940} fin";
    let (at, _) = &spots(line)[0];
    assert_eq!(
        &line[at.clone()],
        "#\u{939}\u{93F}\u{928}\u{94D}\u{926}\u{940}"
    );
}

#[test]
fn a_line_of_only_tags_is_told_from_one_with_words() {
    assert!(only_tags("#aa #bb"));
    assert!(only_tags("  #sonda  "));
    assert!(!only_tags("# T"));
    assert!(!only_tags("# T #xy"));
    assert!(!only_tags("texto #xy"));
    assert!(!only_tags(""));
    assert!(!only_tags("   "));
}

#[test]
fn the_tags_that_close_a_line_start_where_its_words_end() {
    let line = "# T #xy #zw";
    assert_eq!(trailing_from(line), Some(3));
    assert_eq!(&line[..3], "# T");
    assert_eq!(trailing_from("hola #xy"), Some(4));
    assert_eq!(trailing_from("hola #xy   "), Some(4));
}

#[test]
fn no_tags_close_a_line_that_has_none_or_only_tags() {
    assert_eq!(trailing_from("#xy #zw"), None);
    assert_eq!(trailing_from("# T"), None);
    assert_eq!(trailing_from("# T #xy texto"), None);
}

#[test]
fn a_hash_with_one_letter_is_no_tag_to_move() {
    assert!(!only_tags("#a"));
    assert_eq!(trailing_from("# T #x"), None);
}

fn read(line: &str) -> Vec<String> {
    spots(line).into_iter().map(|(_, tag)| tag).collect()
}

#[test]
fn a_numeric_entity_is_a_character_and_no_tag() {
    assert!(read("una raya &#x2014; y &#8212; y &#X2F; y &#abcdef0;").is_empty());
    // Only what reads as an entity is passed over: a hash after an ampersand with words is still a tag.
    assert_eq!(read("Tom &#general"), vec!["general"]);
}

#[test]
fn a_link_s_destination_is_where_it_goes_and_no_tag() {
    assert!(read("[ver](#seccion) y ![p](#dibujo) y [a]( <#lejos> )").is_empty());
    assert!(read("[nota]: #seccion").is_empty());
    assert!(read("   [nota]:   <#seccion> \"t\"").is_empty());
    assert_eq!(read("[ver](#seccion) y #real"), vec!["real"]);
}

#[test]
fn a_hash_inside_html_or_an_autolink_is_no_tag() {
    assert!(
        read("<a h*#ref=\"hi\"> y <a href=\"#arriba\">x</a> y <https://x.y/#parte>").is_empty()
    );
    assert!(read("<span title=\"#nada\">").is_empty());
}

#[test]
fn a_tag_beside_marks_brackets_and_quotes_is_still_a_tag() {
    assert_eq!(read("**#negrita** y *#suave*"), vec!["negrita", "suave"]);
    assert_eq!(
        read("(#urgente) y \"#citado\" y [#corchete]"),
        vec!["urgente", "citado", "corchete"]
    );
    assert_eq!(read("a < b #menor y c > d"), vec!["menor"]);
    assert_eq!(read("x <y #suelto sin cierre"), vec!["suelto"]);
}

#[test]
fn a_hash_in_a_link_destination_is_no_tag_but_one_in_parentheses_is() {
    assert!(read("[a](<#x>) y [b](#y) y [c]: #z").is_empty());
    assert_eq!(
        read("(#tag) y [a](#x) y [b](<#y>) #fin"),
        vec!["tag", "fin"]
    );
}
