use tisty_markdown::{grid, html, html_placed, printed, read};

fn page(text: &str) -> String {
    html(&read(text))
}

#[test]
fn a_number_no_character_has_is_drawn_as_written_and_a_real_entity_as_its_character() {
    for drawn in [
        page("a\n&#87654321;\nb"),
        html_placed(&read("a\n&#87654321;\nb")),
    ] {
        assert!(drawn.contains("&amp;#87654321;"), "{drawn}");
    }
    for drawn in [
        page("a\n&#x2014;\nb"),
        page("a\n&copy;\nb"),
        page("&#8212;"),
    ] {
        assert!(!drawn.contains("&amp;"), "{drawn}");
    }
    assert!(!page("una &#x2014; raya").contains("class=\"tag\""));
}

#[test]
fn a_definition_written_over_several_lines_is_drawn_once() {
    let drawn = page("   [foo]: \n      /url  \n           'the title'  \n\n[foo]\n");
    assert_eq!(drawn.matches("refdef-label").count(), 1, "{drawn}");
    assert!(drawn.contains("<a href=\"/url\">foo</a>"), "{drawn}");
}

#[test]
fn words_after_a_block_inside_an_item_are_drawn_after_it() {
    let drawn = page("- step\n  ```\n  code\n  ```\n  after\n");
    let (code, after) = (
        drawn.find("</figure>").unwrap(),
        drawn.find("after").unwrap(),
    );
    assert!(code < after, "{drawn}");
    assert!(
        drawn.find("step").unwrap() < drawn.find("<figure").unwrap(),
        "{drawn}"
    );
    let drawn = page("- # Foo\n- Bar\n  ---\n  baz\n");
    assert!(
        drawn.find("Bar</h2>").unwrap() < drawn.find("baz").unwrap(),
        "{drawn}"
    );
    let printed = printed(&read("- Bar\n  ---\n  baz\n")).to_string();
    assert!(
        printed.find("Bar").unwrap() < printed.find("baz").unwrap(),
        "{printed}"
    );
}

#[test]
fn a_pipe_escaped_inside_code_in_a_cell_is_drawn_as_a_pipe() {
    let drawn = page("| x |\n| - |\n| `a \\| b` |\n| `Moo\\\\|ooo` |\n");
    assert!(drawn.contains("<code>a | b</code>"), "{drawn}");
    assert!(drawn.contains("<code>Moo\\|ooo</code>"), "{drawn}");
    assert!(page("`a \\| b`").contains("<code>a \\| b</code>"));
    let table = "| x |\n| - |\n| `c \\| d` |\n";
    assert_eq!(grid::shown(table)[0].rows, vec!["c | d"]);
    let printed = printed(&read(table)).to_string();
    assert!(printed.contains("\"c | d\""), "{printed}");
}
