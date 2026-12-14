// What a page's tables come in as: the converter's table handlers answer for these.
use tisty_core::arriving::{from_pasted_html, tidied};
use tisty_core::docs::speaks;

const CHROME_PAGE: &str = r#"<meta charset='utf-8'><h2 style="color: rgb(34, 34, 34); font-family: Arial; font-size: 24px;">Guia rapida</h2><p style="margin: 0px;">Esto es <strong>importante</strong> y aqui hay un <a href="https://example.com/doc">enlace</a>.</p><ul><li>uno</li><li>dos</li></ul><table><thead><tr><th>Nombre</th><th>Edad</th></tr></thead><tbody><tr><td>Ana</td><td>30</td></tr><tr><td>Luis</td><td>25</td></tr></tbody></table>"#;
const EDGE_PAGE_HTML: &str = include_str!("fixtures/clipboard/edge-page.html");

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
fn a_web_page_copied_from_chrome_keeps_its_table() {
    let out = html(CHROME_PAGE);
    assert!(
        out.contains(
            "| Nombre | Edad |
| ------ | ---- |"
        ),
        "{out:?}"
    );
    assert!(out.contains("| Ana    | 30   |"), "{out:?}");
}

#[test]
fn edge_page_html_keeps_its_table() {
    let body = landed(EDGE_PAGE_HTML);
    assert!(body.contains("| Nombre | Edad |"), "{body}");
    assert!(
        body.lines()
            .any(|l| l.starts_with('|') && l.contains("---") && !l.contains(char::is_alphanumeric)),
        "{body}"
    );
}

#[test]
fn a_page_of_html_keeps_its_table() {
    let html = r#"<html><head><style>p{}</style><script>x()</script></head><body>
<h2>Plan</h2>
<p>Un <strong>dato</strong>, <em>otro</em>, <u>subrayado</u> y <a href="https://x.y">un enlace</a>.</p>
<ul><li>uno</li><li>dos</li></ul>
<p><mark>amarillo</mark> <mark style="background-color:#bbf7d0">verde</mark> <span style="color:#dc2626">rojo</span> <span style="color:#000">negro</span></p>
<details><summary>Más  datos</summary><p>adentro</p></details>
<table><tr><th>a</th><th>b</th></tr><tr><td>1</td><td>2</td></tr></table>
</body></html>"#;

    let said = tidied(&tisty_core::arriving::from_html(html)).body;

    let piece = "| a | b |";
    assert!(said.contains(piece), "{piece:?} missing from {said}");
}
