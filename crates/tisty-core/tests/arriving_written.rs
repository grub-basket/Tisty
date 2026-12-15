//! HTML written into a Markdown file by a person: a tag left alone, a pair the language has no name for, and a pair
//! of real elements on one line, the same through an import, an agent's write and leaving the Markdown view.

use tisty_core::arriving::{Titles, arrived, arrived_among, from_pasted_html, tidied};
use tisty_core::docs::speaks;

/// The three ways written Markdown comes in agree, say it in the language and settle on a second pass.
fn written(said: &str) -> String {
    let made = tidied(said).body;
    assert_eq!(arrived(said).body, made, "an agent's write of {said:?}");
    assert_eq!(
        arrived_among(said, &Titles::default()).body,
        made,
        "an import of {said:?}"
    );
    assert!(speaks(&made).is_ok(), "{said:?} -> {made:?}");
    assert_eq!(tidied(&made).body, made, "{said:?} settles");
    made
}

#[test]
fn a_tag_alone_on_its_line_without_its_pair_stays_as_code() {
    assert_eq!(written("<div>\n"), "`<div>`\n");
    assert_eq!(
        written("Antes\n\n<div>\n\nDespues\n"),
        "Antes\n\n`<div>`\n\nDespues\n"
    );
    assert_eq!(
        written("Antes\n\n<div class=\"caja\">\n\nDespues\n"),
        "Antes\n\n`<div class=\"caja\">`\n\nDespues\n"
    );
}

#[test]
fn a_closing_tag_alone_stays_as_code() {
    assert_eq!(
        written("Antes\n\n</div>\n\nDespues\n"),
        "Antes\n\n`</div>`\n\nDespues\n"
    );
}

#[test]
fn an_unclosed_tag_with_words_keeps_its_words_as_a_paste_does() {
    assert_eq!(
        written("Antes\n\n<div>con palabras\n\nDespues\n"),
        "Antes\n\ncon palabras\n\nDespues\n"
    );
}

#[test]
fn a_tag_alone_in_a_list_item_or_a_quote_leaves_the_rest_whole() {
    assert_eq!(
        written("- uno\n- <div>\n- tres\n"),
        "- uno\n- `<div>`\n- tres\n"
    );
    assert_eq!(
        written("- uno\n- </div>\n- tres\n"),
        "- uno\n- `</div>`\n- tres\n"
    );
    assert_eq!(
        written("> uno\n>\n> <div>\n>\n> tres\n"),
        "> uno\n>\n> `<div>`\n>\n> tres\n"
    );
}

#[test]
fn a_pair_with_no_words_goes_without_taking_the_next_line_with_it() {
    assert_eq!(
        written("Antes\n\n<div></div>\n\nDespues\n"),
        "Antes\n\nDespues\n"
    );
    let listed = written("- uno\n- <div></div>\n- tres\n");
    assert_eq!(listed.lines().count(), 3, "{listed:?}");
    assert!(
        listed.starts_with("- uno\n-") && listed.ends_with("\n- tres\n"),
        "{listed:?}"
    );
    let quoted = written("> uno\n>\n> <div></div>\n>\n> tres\n");
    assert!(quoted.ends_with(">\n> tres\n"), "{quoted:?}");
    assert!(!quoted.contains("div"), "{quoted:?}");
}

#[test]
fn a_tag_whose_closing_comes_further_down_wraps_the_markdown_between() {
    assert_eq!(
        written("<div class=\"caja\">\n\ndentro **de** la caja\n\n</div>\n"),
        "dentro **de** la caja\n"
    );
    assert_eq!(
        written("Antes\n\n<div class=\"caja\">\n\n- uno\n- dos\n\n</div>\n\nDespues\n"),
        "Antes\n\n- uno\n- dos\n\nDespues\n"
    );
    assert_eq!(
        written("<div>\n\n<section>\n\n# Titulo\n\ntexto\n\n</section>\n\n</div>\n"),
        "# Titulo\n\ntexto\n"
    );
    let opened = written("<div>\n\n<div>\n\nuno\n\n</div>\n");
    assert_eq!(opened.matches("`<div>`").count(), 1, "{opened:?}");
    assert!(
        opened.contains("uno") && !opened.contains("</div>"),
        "{opened:?}"
    );
}

#[test]
fn a_div_closed_further_down_and_a_tag_it_cannot_say_come_through_an_import() {
    let imported = [
        "# Importado",
        "",
        "<div class=\"caja\">",
        "",
        "dentro de la caja",
        "",
        "</div>",
        "",
        "a <foo>b",
        "c</foo> d",
        "",
        "<span style=\"color:#dc2626\">rojo</span> aparte",
        "",
        "Un [enlace][ref] de referencia",
        "",
        "[ref]: https://example.com \"Titulo del enlace\"",
        "",
        "Fin importado",
        "",
    ]
    .join("\n");
    let made = arrived_among(&imported, &Titles::default()).body;
    for line in [
        "dentro de la caja",
        "a `<foo>`b",
        "c`</foo>` d",
        "==rojo=={red} aparte",
        "Un [enlace][ref] de referencia",
        "[ref]: https://example.com \"Titulo del enlace\"",
    ] {
        assert!(made.lines().any(|one| one == line), "{line:?} in {made:?}");
    }
    assert!(!made.contains("div"), "{made:?}");
}

#[test]
fn a_pair_the_language_has_no_name_for_keeps_both_ends_on_one_line_or_two() {
    assert_eq!(
        written("Una <foo>rara</foo> aqui\n"),
        "Una `<foo>`rara`</foo>` aqui\n"
    );
    assert_eq!(
        written("a <foo>b\nc</foo> d\n"),
        "a `<foo>`b\nc`</foo>` d\n"
    );
    assert_eq!(
        written("Una <Foo bar=\"1\">rara</Foo> aqui\n"),
        "Una `<Foo bar=\"1\">`rara`</Foo>` aqui\n"
    );
    assert_eq!(
        written("Una <foo><key>x</key></foo> aqui\n"),
        "Una `<foo><key>`x`</key></foo>` aqui\n"
    );
}

#[test]
fn a_real_element_with_no_word_in_the_language_keeps_its_words() {
    assert_eq!(
        written("Una <abbr title=\"x\">ABC</abbr> aqui\n"),
        "Una ABC aqui\n"
    );
    assert_eq!(
        written("Una <center>centro</center> aqui\n"),
        "Una centro aqui\n"
    );
}

#[test]
fn a_type_with_a_parameter_and_an_empty_pair_stay_as_code() {
    assert_eq!(written("Usa Vec<T> aqui\n"), "Usa `Vec<T>` aqui\n");
    assert_eq!(
        written("Un <foo></foo> vacio\n"),
        "Un `<foo></foo>` vacio\n"
    );
}

#[test]
fn a_page_pasted_with_a_tag_of_its_own_says_its_words_as_before() {
    let pasted = from_pasted_html("<p>Una <foo>rara</foo> aqui</p>");
    assert_eq!(arrived(&pasted).body, "Una rara aqui");
}

#[test]
fn a_pair_of_real_elements_on_one_line_comes_in_as_a_paste_would() {
    for (said, wanted, html) in [
        (
            "Ver <a href=\"https://e.com\">sitio</a> aqui\n",
            "Ver [sitio](https://e.com) aqui\n",
            "<p>Ver <a href=\"https://e.com\">sitio</a> aqui</p>",
        ),
        (
            "Es x<sup>2</sup> aqui\n",
            "Es x² aqui\n",
            "<p>Es x<sup>2</sup> aqui</p>",
        ),
        (
            "Pulsa <kbd>Ctrl</kbd> ya\n",
            "Pulsa `Ctrl` ya\n",
            "<p>Pulsa <kbd>Ctrl</kbd> ya</p>",
        ),
        (
            "Mira <img src=\"a.png\" alt=\"gato\"> aqui\n",
            "Mira ![gato](a.png) aqui\n",
            "<p>Mira <img src=\"a.png\" alt=\"gato\"> aqui</p>",
        ),
    ] {
        assert_eq!(written(said), wanted, "{said:?}");
        assert_eq!(
            format!("{}\n", from_pasted_html(html).trim_end()),
            wanted,
            "{html:?} pasted"
        );
    }
}

#[test]
fn a_pair_inside_a_list_a_heading_or_beside_markdown_is_said_in_place() {
    assert_eq!(
        written("- Ver <a href=\"https://e.com\">sitio</a>\n## Pulsa <kbd>Esc</kbd>\n"),
        "- Ver [sitio](https://e.com)\n## Pulsa `Esc`\n"
    );
    assert_eq!(
        written("Un <a href=\"https://e.com\"><b>fuerte</b></a> y **x**\n"),
        "Un [**fuerte**](https://e.com) y **x**\n"
    );
    assert_eq!(
        written("`<kbd>x</kbd>` y <kbd>y</kbd>\n"),
        "`<kbd>x</kbd>` y `y`\n"
    );
}

#[test]
fn a_link_written_in_html_that_runs_a_script_comes_in_as_its_words() {
    assert_eq!(
        written("Ver <a href=\"javascript:alert(1)\">sitio</a> aqui\n"),
        "Ver sitio aqui\n"
    );
}

#[test]
fn a_formula_and_a_break_in_a_cell_stay_as_they_were() {
    for said in ["Una $x<sup>2</sup>$ aqui\n", "$$\n<kbd>k</kbd>\n$$\n"] {
        assert_eq!(tidied(said).body, said);
        assert_eq!(arrived(said).body, said);
    }
    assert_eq!(
        tidied("| a | b |\n| - | - |\n| x<br>y | z |\n").body,
        "| a | b |\n| - | - |\n| x y | z |\n"
    );
}

#[test]
fn a_tag_mended_in_the_markdown_view_is_mended_as_the_whole_page_is() {
    let said = "Una <foo>rara</foo> y <kbd>Ctrl</kbd>\n";
    let mended: Vec<String> = tisty_core::mending::mends(said)
        .into_iter()
        .map(|one| one.fixed)
        .collect();
    assert_eq!(mended, ["Una `<foo>`rara`</foo>` y `Ctrl`"]);
}

#[test]
fn a_tag_wrapping_markdown_is_mended_away_with_its_pair() {
    let said = "<div class=\"caja\">\n\ndentro\n\n</div>\n";
    let mended: Vec<(String, String)> = tisty_core::mending::mends(said)
        .into_iter()
        .map(|one| (said[one.from..one.to].to_string(), one.fixed))
        .collect();
    assert_eq!(
        mended,
        [
            ("<div class=\"caja\">\n\n".to_string(), String::new()),
            ("\n</div>\n".to_string(), String::new())
        ]
    );
    let alone: Vec<String> = tisty_core::mending::mends("<div>\n")
        .into_iter()
        .map(|one| one.fixed)
        .collect();
    assert_eq!(alone, ["`<div>`"]);
}

#[test]
fn html_that_shuts_by_itself_and_a_wrapper_with_a_name_of_its_own_stay_as_before() {
    assert_eq!(written("<ul><li>uno<li>dos</ul>\n"), "- uno\n- dos\n");
    assert_eq!(
        written("Antes\n\n<hr>\n\nDespues\n"),
        "Antes\n\n---\n\nDespues\n"
    );
    assert_eq!(written("<img src=\"a.png\">\n"), "![](a.png)\n");
    assert_eq!(
        written("<Tabs>\n\ncontenido\n\n</Tabs>\n"),
        "`<Tabs>`\n\ncontenido\n\n`</Tabs>`\n"
    );
    assert_eq!(
        written("Pulsa <kbd>Ctrl</kbd>+<kbd>C</kbd>\n"),
        "Pulsa `Ctrl`+`C`\n"
    );
}

#[test]
fn an_element_a_paste_would_say_nothing_of_keeps_its_words_on_its_line() {
    assert_eq!(
        written("Pulsa <button>Guardar</button> ya\n"),
        "Pulsa Guardar ya\n"
    );
    assert_eq!(
        written("Usa la etiqueta <img> aqui\n"),
        "Usa la etiqueta `<img>` aqui\n"
    );
    let attached = "Ver ![foto](<IMG 2041.jpg>) aqui\n";
    assert_eq!(tidied(attached).body, attached);
}

#[test]
fn elements_side_by_side_or_beside_written_code_make_one_run_of_code() {
    assert_eq!(written("Abre <kbd>⌘</kbd><kbd>K</kbd>\n"), "Abre `⌘K`\n");
    assert_eq!(written("`a`<kbd>b</kbd> y\n"), "`ab` y\n");
    assert_eq!(written("<kbd>a</kbd>`b` y\n"), "`ab` y\n");
}

#[test]
fn a_wrapper_whose_opening_keeps_words_it_cannot_say_keeps_its_closing_too() {
    let made = written("<div align=\"center\"><button>Ir</button>\n\ntexto\n\n</div>\n");
    assert!(made.contains("Ir") && made.contains("texto"), "{made:?}");
    assert!(made.contains("`</div>`"), "{made:?}");
}

#[test]
fn a_tag_kept_as_code_is_not_told_as_html_said_in_markdown() {
    let made = tidied("Antes\n\n<div>\n\nDespues\n");
    assert_eq!(made.changed, ["HTML with nothing markdown can say"]);
}

#[test]
fn a_wrapper_mended_block_by_block_ends_as_the_whole_page_does() {
    let said = "<p align=\"center\">\n\n<img src=\"logo.png\">\n\n</p>\n";
    let whole = tidied(said).body;
    assert_eq!(whole, "![](logo.png)\n");
    assert_eq!(mended(said).trim_end(), whole.trim_end());
    let wrapped = "Antes\n\n<div class=\"caja\">\n\ndentro\n\n</div>\n\nDespues\n";
    assert_eq!(mended(wrapped), tidied(wrapped).body);
}

fn mended(said: &str) -> String {
    let mut out = said.to_string();
    for one in tisty_core::mending::mends(said).into_iter().rev() {
        out.replace_range(one.from..one.to, &one.fixed);
    }
    out
}

#[test]
fn many_elements_left_open_are_read_in_one_pass() {
    let said = "<p>texto\n\n".repeat(2_000);
    let started = std::time::Instant::now();
    let made = tidied(&said).body;
    assert!(started.elapsed() < std::time::Duration::from_secs(5));
    assert_eq!(made.matches("texto").count(), 2_000);
}

#[test]
fn many_inline_elements_on_one_line_are_read_in_one_pass() {
    let beside_code = "`a`<kbd>b</kbd> ".repeat(3_000);
    let started = std::time::Instant::now();
    let made = tidied(&beside_code).body;
    assert!(started.elapsed() < std::time::Duration::from_secs(5));
    assert_eq!(
        made.matches("`ab`").count(),
        3_000,
        "{}",
        made.chars().take(200).collect::<String>()
    );
    let unknown_beside = "<kbd>a</kbd><foo>b</foo> ".repeat(3_000);
    let started = std::time::Instant::now();
    tidied(&unknown_beside);
    assert!(started.elapsed() < std::time::Duration::from_secs(5));
}

#[test]
fn a_tag_alone_in_any_list_or_a_list_in_a_quote_stays_as_code() {
    assert_eq!(written("1. <div>\n2. b\n"), "1. `<div>`\n2. b\n");
    assert_eq!(written("> - <div>\n> - b\n"), "> - `<div>`\n> - b\n");
}

#[test]
fn a_wrapper_inside_a_list_item_keeps_its_words_in_the_item() {
    assert_eq!(
        written("- a\n- <div>\n\n  uno\n\n  </div>\n- c\n"),
        "- a\n- uno\n- c\n"
    );
}

#[test]
fn two_wrappers_one_after_the_other_go_whole() {
    assert_eq!(
        written("<div>\n\nuno\n\n</div>\n<div>\n\ndos\n\n</div>\n"),
        "uno\n\ndos\n"
    );
}

#[test]
fn markdown_written_inside_a_pair_stays_as_written() {
    assert_eq!(
        written("Ver <a href=\"/x\">**sitio**</a> aqui\n"),
        "Ver [**sitio**](/x) aqui\n"
    );
    assert_eq!(
        written("Una <abbr title=\"x\">[[Otra nota]]</abbr> aqui\n"),
        "Una [[Otra nota]] aqui\n"
    );
    let linked = tisty_markdown::read("[[Otra nota]]").blocks()[0]
        .spans
        .iter()
        .any(|one| one.mark != tisty_markdown::Mark::Text);
    let wanted = match linked {
        true => "Pulsa [[Otra nota]] ya\n",
        false => "Pulsa `[[Otra nota]]` ya\n",
    };
    assert_eq!(written("Pulsa <kbd>[[Otra nota]]</kbd> ya\n"), wanted);
    assert_eq!(
        written("Un <span style=\"color:#dc2626\">**rojo**</span> aqui\n"),
        "Un ==**rojo**=={red} aqui\n"
    );
}

#[test]
fn a_tag_written_over_two_lines_is_read_whole() {
    assert_eq!(
        written("Un <abbr\n title=\"x\">ABC</abbr> aqui\n"),
        "Un ABC aqui\n"
    );
    assert_eq!(
        written("Antes\n\n<div\n  class=\"x\">\n\nDespues\n"),
        "Antes\n\n`<div   class=\"x\">`\n\nDespues\n"
    );
}

#[test]
fn a_closing_tag_alone_leaves_a_picture_beside_it_as_written() {
    assert_eq!(
        written("x</kbd> y ![f](<a b.png>)\n"),
        "x`</kbd>` y ![f](<a b.png>)\n"
    );
    assert_eq!(written("<img src=\"a.png\"><foo>\n"), "![](a.png)`<foo>`\n");
}

#[test]
fn code_from_html_beside_other_code_is_one_run() {
    assert_eq!(written("<code>a</code><kbd>b</kbd>\n"), "`ab`\n");
    assert_eq!(
        written("Pulsa <kbd>a</kbd><foo>b</foo> ya\n"),
        "Pulsa `a<foo>`b`</foo>` ya\n"
    );
    assert_eq!(written("<kbd>a</kbd>`` b ``\n"), "`ab`\n");
    assert_eq!(written("Un <code>a`b</code> y\n"), "Un ``a`b`` y\n");
}

#[test]
fn a_picture_with_no_source_stays_as_code() {
    assert_eq!(
        written("Ver <img data-src=\"a.png\"> aqui\n"),
        "Ver `<img data-src=\"a.png\">` aqui\n"
    );
}

#[test]
#[ignore = "pending decision: a tag holding an address is read as an autolink by `docs::markup`, so it stays raw"]
fn a_tag_whose_attribute_holds_an_address_is_said_as_the_rest() {
    assert_eq!(
        written("<a href=\"https://e.com\">\n\n![](logo.png)\n\n</a>\n"),
        "![](logo.png)\n"
    );
    assert_eq!(
        written("Mira <img src=\"https://e.com/a.png\"> aqui\n"),
        "Mira ![](https://e.com/a.png) aqui\n"
    );
}

#[test]
fn a_link_said_after_a_bang_stays_a_link() {
    assert_eq!(
        written("Wow!<a href=\"https://e.com\">click</a>\n"),
        "Wow\\![click](https://e.com)\n"
    );
}

#[test]
fn marks_around_nothing_are_dropped_rather_than_read_as_a_rule() {
    assert_eq!(
        written("Antes\n\n<s></s>\n\nDespues\n"),
        "Antes\n\nDespues\n"
    );
    assert_eq!(written("a <b> </b> b\n"), "a   b\n");
}

#[test]
fn an_empty_element_side_by_side_is_mended_without_overlap() {
    let said = "<div>\n\n</div>\n\nTexto\n";
    let fixes = tisty_core::mending::mends(said);
    for pair in fixes.windows(2) {
        assert!(pair[0].to <= pair[1].from, "{:?}", fixes);
    }
    assert_eq!(mended(said).trim_start(), tidied(said).body);
}

#[test]
fn an_html_comment_stays_exactly_as_written() {
    for said in [
        "a <!-- <b>x</b> --> b\n",
        "a <!-- uno\ndos --> b\n",
        "<!-- nota -->\n",
    ] {
        let out = tidied(said);
        assert_eq!(out.body, said, "{said:?}");
        assert!(out.changed.is_empty(), "{said:?} -> {:?}", out.changed);
    }
}

#[test]
fn a_mark_that_crosses_a_pair_settles_and_keeps_its_words() {
    let made = written("*a <kbd>b* c</kbd>\n");
    for word in ["a", "b", "c"] {
        assert!(made.contains(word), "{made:?}");
    }
}

#[test]
fn a_wrapper_whose_opening_holds_an_address_settles_until_its_gate_is_decided() {
    let said = "<a href=\"https://e.com\">\n\n![](logo.png)\n\n</a>\n";
    assert_eq!(
        written(said),
        "<a href=\"https://e.com\">\n\n![](logo.png)\n\n`</a>`\n"
    );
    let beside = format!("{said}\nUna <foo>rara</foo>\n");
    assert_eq!(mended(&beside), tidied(&beside).body);
}

#[test]
fn a_wrapper_beside_maths_is_mended_as_the_whole_page_is() {
    let said = "$$\nx\n$$\n\n<div class=\"caja\">\n\ndentro\n\n</div>\n";
    assert_eq!(mended(said), tidied(said).body);
}

#[test]
fn a_body_that_does_not_change_reports_nothing() {
    for said in ["<?php echo 1; ?>\n", "Texto <?php x ?> aqui\n"] {
        let out = tidied(said);
        if out.body == said {
            assert!(out.changed.is_empty(), "{said:?} -> {:?}", out.changed);
        }
    }
}

#[test]
fn a_paragraph_of_tags_that_say_nothing_goes_whole_in_a_list_item_and_a_quote() {
    let listed = written("- uno\n- <s></s>\n- tres\n");
    assert!(
        !listed.contains("<s>") && !listed.contains("~~"),
        "{listed:?}"
    );
    assert!(
        listed.contains("uno") && listed.contains("tres"),
        "{listed:?}"
    );
    assert_eq!(listed.lines().count(), 3, "{listed:?}");
    let quoted = written("> uno\n>\n> <b></b>\n>\n> tres\n");
    assert!(
        !quoted.contains("<b>") && !quoted.contains("**"),
        "{quoted:?}"
    );
    assert!(
        quoted.contains("uno") && quoted.contains("tres"),
        "{quoted:?}"
    );
}

#[test]
fn a_link_written_after_an_escaped_bang_keeps_the_bang_as_written() {
    assert_eq!(
        written("Wow\\!<a href=\"https://e.com\">click</a>\n"),
        "Wow\\![click](https://e.com)\n"
    );
    assert_eq!(
        written("Wow!<a href=\"https://e.com\">click</a>\n"),
        "Wow\\![click](https://e.com)\n"
    );
    assert_eq!(
        written("Wow\\\\!<a href=\"https://e.com\">click</a>\n"),
        "Wow\\\\\\![click](https://e.com)\n"
    );
}

#[test]
fn code_written_inline_decodes_entities_as_a_paste_does() {
    let made = written("Un <code>a &lt; b</code> y\n");
    assert_eq!(made, "Un `a < b` y\n");
    assert_eq!(
        made,
        format!(
            "{}\n",
            from_pasted_html("<p>Un <code>a &lt; b</code> y</p>").trim_end()
        )
    );
}

#[test]
fn code_written_inline_with_markdown_inside_keeps_it_as_written() {
    let made = written("Un <code>**x**</code> y\n");
    assert!(made.contains("`**x**`"), "{made:?}");
}

#[test]
fn a_tag_written_over_two_lines_in_a_quote_is_read_whole() {
    assert_eq!(
        written("> Un <abbr\n> title=\"x\">ABC</abbr> aqui\n"),
        "> Un ABC aqui\n"
    );
    let made = written("> Un <foo\n> a=\"1\">x</foo> y\n");
    assert!(made.contains("`<foo"), "{made:?}");
}

#[test]
fn a_type_nested_in_another_keeps_the_whole_word_in_code() {
    let made = written("Usa Option<Vec<T>> aqui\n");
    assert!(made.contains("`Option<Vec<T>`"), "{made:?}");
}
