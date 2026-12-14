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
