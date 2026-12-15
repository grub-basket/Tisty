// What a page's marks, pens and code come in as: the converter's mark handlers answer for these.
use tisty_core::arriving::{from_pasted_html, tidied};
use tisty_core::docs::speaks;

const CHROME_PAGE: &str = r#"<meta charset='utf-8'><h2 style="color: rgb(34, 34, 34); font-family: Arial; font-size: 24px;">Guia rapida</h2><p style="margin: 0px;">Esto es <strong>importante</strong> y aqui hay un <a href="https://example.com/doc">enlace</a>.</p><ul><li>uno</li><li>dos</li></ul><table><thead><tr><th>Nombre</th><th>Edad</th></tr></thead><tbody><tr><td>Ana</td><td>30</td></tr><tr><td>Luis</td><td>25</td></tr></tbody></table>"#;
const EDGE_PAGE_HTML: &str = include_str!("fixtures/clipboard/edge-page.html");
const EDGE_COLORED_HTML: &str = include_str!("fixtures/clipboard/edge-colored.html");

fn spoken(said: &str) -> String {
    assert!(
        speaks(said).is_ok(),
        "still refused: {said:?} ({:?})",
        speaks(said)
    );
    said.to_string()
}

fn html(said: &str) -> String {
    spoken(&tidied(&from_pasted_html(said)).body)
}

fn landed(html: &str) -> String {
    tidied(&from_pasted_html(html)).body.trim().to_string()
}

#[test]
fn a_web_page_copied_from_chrome_keeps_its_bold() {
    let out = html(CHROME_PAGE);
    assert!(out.contains("**importante**"), "{out:?}");
}

#[test]
fn edge_page_html_keeps_its_bold_and_slant() {
    let body = landed(EDGE_PAGE_HTML);
    assert!(body.contains("**negrita**"), "{body}");
    assert!(body.contains("*cursiva*"), "{body}");
}

#[test]
fn edge_page_html_keeps_its_code() {
    let body = landed(EDGE_PAGE_HTML);
    assert!(body.contains("`código_inline()`"), "{body}");
    assert!(body.contains("```"), "{body}");
    assert!(body.contains("fn main() {"), "{body}");
}

#[test]
fn edge_page_html_keeps_its_red_pen_alone() {
    let body = landed(EDGE_PAGE_HTML);
    assert!(body.contains("==texto rojo=={red}"), "{body}");
    assert_eq!(body.matches("==").count(), 2, "{body}");
    assert_eq!(body.matches("=={").count(), 1, "{body}");
    assert!(body.contains("con **negrita**"), "{body:?}");
}

#[test]
fn a_no_break_space_between_tags_becomes_a_plain_space() {
    assert_eq!(landed("a<span>\u{a0}</span><strong>b</strong>"), "a **b**");
}

#[test]
fn a_styled_no_break_space_between_tags_is_still_a_plain_space() {
    for style in [
        "color: rgb(208, 0, 0);",
        "font-weight: 700;",
        "font-style: italic;",
    ] {
        let html = format!("a<span style=\"{style}\">\u{a0}</span><strong>b</strong>");
        assert_eq!(landed(&html), "a **b**", "{style}");
    }
}

#[test]
fn edge_colored_html_has_plain_spaces() {
    let body = landed(EDGE_COLORED_HTML);
    assert!(!body.contains('\u{a0}'), "{body:?}");
    assert!(body.contains("con **negrita**"), "{body}");
    assert!(body.contains("*cursiva*"), "{body}");
    assert!(body.contains("[enlace](https://ejemplo.cl)"), "{body}");
    assert_eq!(
        body,
        "Un párrafo con **negrita**, *cursiva* y [enlace](https://ejemplo.cl) final.\n\nTodo en negrita con *cursiva* dentro."
    );
}

#[test]
fn a_page_of_html_keeps_its_marks_and_pens() {
    let html = r#"<html><head><style>p{}</style><script>x()</script></head><body>
<h2>Plan</h2>
<p>Un <strong>dato</strong>, <em>otro</em>, <u>subrayado</u> y <a href="https://x.y">un enlace</a>.</p>
<ul><li>uno</li><li>dos</li></ul>
<p><mark>amarillo</mark> <mark style="background-color:#bbf7d0">verde</mark> <span style="color:#dc2626">rojo</span> <span style="color:#000">negro</span></p>
<details><summary>Más  datos</summary><p>adentro</p></details>
<table><tr><th>a</th><th>b</th></tr><tr><td>1</td><td>2</td></tr></table>
</body></html>"#;

    let said = tidied(&tisty_core::arriving::from_html(html)).body;

    for piece in [
        "**dato**",
        "*otro*",
        "++subrayado++",
        "==amarillo==",
        "==verde=={green}",
        "==rojo=={red}",
    ] {
        assert!(said.contains(piece), "{piece:?} missing from {said}");
    }
    assert!(
        !said.contains("=={black}") && !said.contains("==negro"),
        "{said}"
    );
}

#[test]
fn what_the_html_review_found_in_colours_and_code_comes_in_right() {
    let from = tisty_core::arriving::from_html;
    assert!(
        from(r#"<p>Paga<span style="color: rgb(220, 38, 38);"> la luz </span>hoy</p>"#)
            .contains("Paga ==la luz=={red} hoy")
    );
    let code = from(
        r#"<pre><code><span style="color:#d73a49">let</span> a = <mark>1</mark>;</code></pre>"#,
    );
    assert!(code.contains("let a = 1;"), "{code}");
    assert!(!code.contains("=="), "{code}");
}

#[test]
fn a_copy_from_google_docs_keeps_its_bold_and_its_links_plain() {
    let docs = r#"<meta charset="utf-8"><b style="font-weight:normal;" id="docs-internal-guid-1"><p dir="ltr"><span style="font-weight:700">Importante</span><span style="font-weight:400"> y </span><a href="https://x.y"><span style="color:#1155cc;text-decoration:underline">aquí</span></a></p></b>"#;

    let said = tisty_core::arriving::from_html(docs);

    assert!(
        said.contains("**Importante** y [aquí](https://x.y)"),
        "{said}"
    );
    assert!(
        !said.starts_with("**Importante** y [aquí](https://x.y)**"),
        "{said}"
    );
    assert!(!said.contains("=={blue}"), "{said}");
}

#[test]
fn a_clear_colour_leaves_nothing_behind_and_a_share_of_red_is_red() {
    let said = tisty_core::arriving::from_html(
        r#"<p>Foto <img src="data:image/png;base64,AAAA" alt="logo"> y <span style="background-color: rgba(255, 255, 0, 0)">nada</span> y <span style="color: rgb(100%, 0%, 0%)">rojo</span></p>"#,
    );
    assert!(!said.contains("==nada"), "{said}");
    assert!(said.contains("==rojo=={red}"), "{said}");
}

// Synthetic: GitHub as it puts it on the clipboard, until real samples land.
#[test]
fn a_github_pre_without_code_arrives_as_a_fenced_block() {
    let body = landed(
        "<p>Antes</p><div class=\"highlight highlight-source-rust notranslate position-relative overflow-auto\" dir=\"auto\"><pre><span class=\"pl-k\">fn</span> <span class=\"pl-en\">main</span>() {\n    <span class=\"pl-en\">println!</span>(<span class=\"pl-s\">\"hi\"</span>);\n}</pre></div><p>Despues</p>",
    );
    assert!(
        body.contains("```rust\nfn main() {\n    println!(\"hi\");\n}\n```"),
        "{body}"
    );
}

// Synthetic: GitHub as it puts it on the clipboard, until real samples land.
#[test]
fn a_github_html_highlight_names_its_language_html() {
    let body = landed(
        "<p>Antes</p><div class=\"highlight highlight-text-html-basic\"><pre><span class=\"pl-kos\">&lt;</span><span class=\"pl-ent\">b</span><span class=\"pl-kos\">&gt;</span>x<span class=\"pl-kos\">&lt;/</span><span class=\"pl-ent\">b</span><span class=\"pl-kos\">&gt;</span></pre></div><p>Despues</p>",
    );
    assert!(body.contains("```html\n<b>x</b>\n```"), "{body}");
}

// Synthetic: a docs site as it puts it on the clipboard, until real samples land.
#[test]
fn a_pre_with_a_language_class_and_no_code_names_its_language() {
    let body = landed("<p>Antes</p><pre class=\"language-python\">print(1)</pre><p>Despues</p>");
    assert!(body.contains("```python\nprint(1)\n```"), "{body}");
}

// Synthetic: a web page as it puts it on the clipboard, until real samples land.
#[test]
fn a_plain_pre_between_paragraphs_keeps_its_indent_in_a_fence() {
    let body = landed("<p>Antes</p><pre>plain\n  text</pre><p>Despues</p>");
    assert!(body.contains("```\nplain\n  text\n```"), "{body}");
}

// Synthetic: a web page as it puts it on the clipboard, until real samples land.
#[test]
fn a_pre_holding_a_fence_is_wrapped_in_a_longer_one() {
    let body = landed("<p>Antes</p><pre>a\n```\nb</pre><p>Despues</p>");
    assert!(body.contains("````\na\n```\nb\n````"), "{body}");
}

// Synthetic: a web page as it puts it on the clipboard, until real samples land.
#[test]
fn a_br_inside_a_pre_is_a_line_of_the_block() {
    let body = landed("<p>Antes</p><pre>uno<br>dos</pre><p>Despues</p>");
    assert!(body.contains("```\nuno\ndos\n```"), "{body}");
    assert!(!body.contains("<br"), "{body}");
}

// Synthetic: GitHub as it puts it on the clipboard, until real samples land.
#[test]
fn a_pre_with_code_and_a_language_stays_as_it_is() {
    let body = landed(
        "<p>Antes</p><pre><code class=\"language-rust\">fn main() {}</code></pre><p>Despues</p>",
    );
    assert!(body.contains("```rust\nfn main() {}\n```"), "{body}");
}

// Synthetic: GitHub as it puts it on the clipboard, until real samples land.
#[test]
fn a_github_task_list_keeps_its_boxes() {
    assert_eq!(
        landed(
            "<ul class=\"contains-task-list\"><li class=\"task-list-item\"><input type=\"checkbox\" class=\"task-list-item-checkbox\" disabled=\"\"> uno</li><li class=\"task-list-item\"><input type=\"checkbox\" class=\"task-list-item-checkbox\" checked=\"\" disabled=\"\"> dos</li></ul>"
        ),
        "- [ ] uno\n- [x] dos"
    );
}

// Synthetic: Notion as it puts it on the clipboard, until real samples land.
#[test]
fn a_notion_to_do_list_keeps_its_boxes() {
    assert_eq!(
        landed(
            "<ul><li><p><input type=\"checkbox\" checked=\"checked\">Comprar pan</p></li><li><p><input type=\"checkbox\">Llamar</p></li></ul>"
        ),
        // A paragraph inside each item makes the list loose; how tight it is belongs to the lists.
        "- [x] Comprar pan\n\n- [ ] Llamar"
    );
}

// Synthetic: a web page as it puts it on the clipboard, until real samples land.
#[test]
fn a_checkbox_outside_a_list_leaves_no_box_behind() {
    let body = landed("<p><strong>Nota</strong> <input type=\"checkbox\"> suelto</p>");
    assert!(!body.contains("[ ]") && !body.contains("[x]"), "{body}");
}

// Synthetic: Docs and Word as they put it on the clipboard, until real samples land.
#[test]
fn s_del_and_strike_arrive_struck_through() {
    assert_eq!(
        landed("<p><strong>a</strong> <s>uno</s> <del>dos</del> <strike>tres</strike></p>"),
        "**a** ~~uno~~ ~~dos~~ ~~tres~~"
    );
}

// Synthetic: Google Docs as it puts it on the clipboard, until real samples land.
#[test]
fn a_google_docs_line_through_arrives_struck_through() {
    let body = landed(
        "<b style=\"font-weight:normal;\" id=\"docs-internal-guid-x\"><span style=\"text-decoration:line-through;-webkit-text-decoration-skip:none;\">viejo</span></b>",
    );
    assert!(body.contains("~~viejo~~"), "{body}");
}

// Synthetic: a web page as it puts it on the clipboard, until real samples land.
#[test]
fn a_strike_inside_code_leaves_no_tildes() {
    let body = landed("<pre><code><del>x</del></code></pre>");
    assert!(!body.contains("~~"), "{body}");
}

// Synthetic: Docs and Word as they put it on the clipboard, until real samples land.
#[test]
fn sup_and_sub_arrive_as_unicode_scripts() {
    assert_eq!(
        landed("<p><strong>F</strong>: x<sup>2</sup>, H<sub>2</sub>O, x<sup>n+1</sup></p>"),
        "**F**: x\u{b2}, H\u{2082}O, x\u{207f}\u{207a}\u{b9}"
    );
}

// Synthetic: Docs and Word as they put it on the clipboard, until real samples land.
#[test]
fn a_sup_with_no_unicode_letter_falls_back_to_a_formula() {
    let body = landed("<p><strong>F</strong>: x<sup>q</sup></p>");
    // Read as a formula where the language reads formulas; `tisty-core` builds `tisty-markdown` without them.
    assert_eq!(body, "**F**: x$^{q}$");
}

// Synthetic: Docs and Word as they put it on the clipboard, until real samples land.
#[test]
fn a_sub_with_no_unicode_letter_falls_back_to_a_formula() {
    assert_eq!(
        landed("<p><strong>F</strong> a<sub>b</sub></p>"),
        "**F** a$_{b}$"
    );
}

// Synthetic: Google Docs as it puts it on the clipboard, until real samples land.
#[test]
fn a_google_docs_vertical_align_super_arrives_as_a_superscript() {
    let body = landed(
        "<b style=\"font-weight:normal;\"><span>x</span><span style=\"font-size:0.6em;vertical-align:super;\">2</span></b>",
    );
    assert!(body.contains("x\u{b2}"), "{body}");
}

// Synthetic: Wikipedia as it puts it on the clipboard, until real samples land.
#[test]
fn a_wikipedia_citation_mark_is_not_a_formula() {
    let body = landed(
        "<p><strong>T</strong> texto<sup class=\"reference\"><a href=\"#cite_note-1\">[1]</a></sup></p>",
    );
    assert!(!body.contains('$'), "{body}");
}

// Synthetic: a web page as it puts it on the clipboard, until real samples land.
#[test]
fn a_kbd_shortcut_keeps_its_keys() {
    let body = html("<p><strong>Atajo:</strong> <kbd>Ctrl</kbd>+<kbd>C</kbd></p>");
    assert_eq!(body.trim(), "**Atajo:** `Ctrl`\\+`C`");
}

// Synthetic: a web page as it puts it on the clipboard, until real samples land.
#[test]
fn a_javascript_link_arrives_as_its_words() {
    assert_eq!(
        landed("<p><strong>Ojo</strong> <a href=\"javascript:alert(1)\">enlace</a></p>"),
        "**Ojo** enlace"
    );
}

// Synthetic: a web page as it puts it on the clipboard, until real samples land.
#[test]
fn a_disguised_script_scheme_never_arrives() {
    for href in [
        " JaVaScRiPt:void(0)",
        "java&#9;script:alert(1)",
        "vbscript:msgbox",
        "data:text/html,<b>x</b>",
    ] {
        let html = format!("<p><strong>Ojo</strong> <a href=\"{href}\">enlace</a></p>");
        assert_eq!(landed(&html), "**Ojo** enlace", "{href}");
    }
}

// Synthetic: a web page as it puts it on the clipboard, until real samples land.
#[test]
fn a_https_link_beside_a_bad_one_is_kept() {
    let body = landed(
        "<p><strong>Ojo</strong> <a href=\"https://x.y\">bueno</a> <a href=\"javascript:alert(1)\">malo</a></p>",
    );
    assert!(body.contains("[bueno](https://x.y)"), "{body}");
    assert!(!body.contains("javascript"), "{body}");
}

// Synthetic: an imported html file, until real samples land.
#[test]
fn an_imported_html_never_brings_a_javascript_link() {
    let said = tisty_core::arriving::from_html(
        "<p><strong>Ojo</strong> <a href=\"javascript:alert(1)\">enlace</a></p>",
    );
    assert!(!said.contains("javascript"), "{said}");
}

// Synthetic: a web page as it puts it on the clipboard, until real samples land.
#[test]
fn a_pre_with_code_and_a_trailing_newline_is_one_block() {
    let body = landed("<p>a</p><pre><code class=\"language-rust\">fn x() {}</code>\n</pre>");
    assert_eq!(body, "a\n\n```rust\nfn x() {}\n```");
}

// Synthetic: GitHub as it puts it on the clipboard, until real samples land.
#[test]
fn a_github_pre_with_code_takes_its_language_from_the_box() {
    let body = landed(
        "<p>a</p><div class=\"highlight highlight-source-rust\"><pre><code>fn x() {}</code></pre></div>",
    );
    assert_eq!(body, "a\n\n```rust\nfn x() {}\n```");
}

// Synthetic: a web page as it puts it on the clipboard, until real samples land.
#[test]
fn a_pre_keeps_the_spaces_ending_its_last_line() {
    let body = landed("<p>a</p><pre>uno  \ndos  </pre>");
    assert!(body.contains("```\nuno  \ndos  \n```"), "{body:?}");
}

// Synthetic: MDN as it puts it on the clipboard, until real samples land.
#[test]
fn keys_inside_a_key_are_one_code_span() {
    let body = html("<p><strong>Atajo:</strong> <kbd><kbd>Ctrl</kbd>+<kbd>C</kbd></kbd></p>");
    assert_eq!(body.trim(), "**Atajo:** `Ctrl+C`");
}

// Synthetic: Javadoc as it puts it on the clipboard, until real samples land.
#[test]
fn marks_inside_a_pre_arrive_as_its_letters() {
    let body = landed("<p>a</p><pre><b>x</b> <a href=\"https://x.y\">y</a> <em>z</em></pre>");
    assert_eq!(body, "a\n\n```\nx y z\n```");
}

// Synthetic: a web page as it puts it on the clipboard, until real samples land.
#[test]
fn a_pre_inside_a_table_cell_opens_no_fence() {
    let body = landed("<table><tr><th>h</th></tr><tr><td><pre>a\nb</pre></td></tr></table>");
    assert!(!body.contains("```"), "{body}");
}

// Synthetic: a web page as it puts it on the clipboard, until real samples land.
#[test]
fn a_pre_with_code_inside_a_table_cell_is_one_code_span() {
    let body = landed(
        "<table><tr><th>Ej</th><th>Dice</th></tr>\
         <tr><td><pre><code>let x = `a`;\n  x|y</code></pre></td><td>uno</td></tr></table>",
    );
    assert!(body.contains(r"| ``let x = `a`; x\|y`` | uno  |"), "{body}");
}

// Synthetic: Pygments as it puts numbered code on the clipboard, until real samples land.
#[test]
fn a_pre_in_a_table_laid_out_in_one_row_keeps_its_fence() {
    let body =
        landed("<table><tr><td><pre>1\n2</pre></td><td><pre>fn a()\n{}</pre></td></tr></table>");
    assert!(body.contains("```\nfn a()\n{}\n```"), "{body}");
}

// Synthetic: a chat as it puts it on the clipboard, until real samples land.
#[test]
fn a_key_in_a_plain_line_keeps_its_key() {
    assert_eq!(landed("<div>Pulsa <kbd>Ctrl</kbd></div>"), "Pulsa `Ctrl`");
}

// Synthetic: a chat as it puts it on the clipboard, until real samples land.
#[test]
fn a_key_in_lines_typed_as_markdown_keeps_its_key() {
    let body = landed("<div>- pulsa <kbd>Ctrl</kbd></div><div>- fin</div>");
    assert!(body.contains("`Ctrl`"), "{body}");
}

#[test]
fn a_formula_pasted_in_the_formatted_route_comes_back_as_written() {
    let said = landed(
        "<h1>Física</h1><p>La velocidad es $v = d/t$ y cuesta $5 o $10.</p><ul><li>Metano: $\\mathrm{CH_4}$</li></ul>",
    );
    assert!(said.contains("La velocidad es $v = d/t$ y"), "{said}");
    assert!(said.contains("\\$5 o \\$10"), "{said}");
    assert!(said.contains("Metano: $\\mathrm{CH_4}$"), "{said}");
    assert!(!said.contains("\\$v"), "{said}");
}

#[test]
fn a_display_formula_on_one_line_comes_back_as_written() {
    let said = landed("<h1>T</h1><p>Antes $$E = mc^2$$ después</p>");
    assert!(said.contains("$$E = mc^2$$"), "{said}");
}

#[test]
fn prices_and_digit_after_a_dollar_stay_escaped() {
    let said = landed("<h1>T</h1><p>Pagó $3$4 hoy</p>");
    assert!(said.contains("\\$3\\$4"), "{said}");
    let said = landed("<h1>T</h1><p>vale $ x $ aquí</p>");
    assert!(
        !said.contains("$ x $") || said.contains("\\$ x \\$"),
        "{said}"
    );
}

#[test]
fn dollars_in_code_stay_untouched_and_a_literal_escape_stays_escaped() {
    let said = landed("<h1>T</h1><p>usa <code>$a$</code> y $b$</p>");
    assert!(said.contains("`$a$`"), "{said}");
    assert!(said.contains("y $b$"), "{said}");
    let said = landed("<h1>T</h1><p>un \\$ suelto y $c$</p>");
    assert!(said.contains("\\\\\\$"), "{said}");
    assert!(said.contains("$c$"), "{said}");
    let said = landed("<h1>T</h1><pre><code>precio $a$ y $b$</code></pre>");
    assert!(
        said.contains("$a$ y $b$") && !said.contains("\\$"),
        "{said}"
    );
}
