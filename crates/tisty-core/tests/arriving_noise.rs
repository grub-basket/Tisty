// What a page brings that no one meant to bring, and its lists: the converter's noise and list handlers answer for these.
use tisty_core::arriving::{from_pasted_html, tidied};
use tisty_core::docs::speaks;

const WORD_LISTS: &str = r#"<html xmlns:o="urn:schemas-microsoft-com:office:office"
xmlns:w="urn:schemas-microsoft-com:office:word"
xmlns="http://www.w3.org/TR/REC-html40">
<head>
<meta charset=utf-8>
<style>
<!--
 /* List Definitions */
 @list l0:level1
	{mso-level-number-format:bullet;
	mso-level-text:\F0B7;
	mso-level-tab-stop:36.0pt;
	mso-level-number-position:left;
	text-indent:-18.0pt;
	font-family:Symbol;}
 @list l0:level2
	{mso-level-number-format:bullet;
	mso-level-text:o;
	text-indent:-18.0pt;
	font-family:"Courier New";}
 @list l1:level1
	{mso-level-number-format:alpha-lower;
	mso-level-text:"%1\)";}
-->
</style>
</head>
<body lang=ES>
<!--StartFragment-->
<p class=MsoListParagraphCxSpFirst style='text-indent:-18.0pt;mso-list:l0 level1 lfo1'><![if !supportLists]><span style='font-family:Symbol;mso-fareast-font-family:Symbol;mso-bidi-font-family:Symbol'><span style='mso-list:Ignore'>·<span style='font:7.0pt "Times New Roman"'>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp; </span></span></span><![endif]>Primero<o:p></o:p></p>
<p class=MsoListParagraphCxSpMiddle style='margin-left:72.0pt;mso-add-space:auto;text-indent:-18.0pt;mso-list:l0 level2 lfo1'><![if !supportLists]><span style='font-family:"Courier New"'><span style='mso-list:Ignore'>o<span style='font:7.0pt "Times New Roman"'>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp; </span></span></span><![endif]>Anidado<o:p></o:p></p>
<p class=MsoListParagraphCxSpMiddle style='text-indent:-18.0pt;mso-list:l0 level1 lfo1'><![if !supportLists]><span style='font-family:Symbol'><span style='mso-list:Ignore'>·<span style='font:7.0pt "Times New Roman"'>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp; </span></span></span><![endif]>Con <b>negrita</b> y <span style='color:red'>rojo</span><o:p></o:p></p>
<p class=MsoListParagraphCxSpLast style='text-indent:-18.0pt;mso-list:l0 level1 lfo1'><![if !supportLists]><span style='font-family:Symbol'><span style='mso-list:Ignore'>·<span style='font:7.0pt "Times New Roman"'>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp; </span></span></span><![endif]>Ultimo<o:p></o:p></p>
<p class=MsoNormal><o:p>&nbsp;</o:p></p>
<p class=MsoListParagraphCxSpFirst style='text-indent:-18.0pt;mso-list:l1 level1 lfo2'><![if !supportLists]><span style='mso-list:Ignore'>1.<span style='font:7.0pt "Times New Roman"'>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp; </span></span><![endif]>Uno<o:p></o:p></p>
<p class=MsoListParagraphCxSpLast style='text-indent:-18.0pt;mso-list:l1 level1 lfo2'><![if !supportLists]><span style='mso-list:Ignore'>2.<span style='font:7.0pt "Times New Roman"'>&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp; </span></span><![endif]>Dos<o:p></o:p></p>
<!--EndFragment-->
</body>
</html>"#;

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

fn lines(body: &str) -> Vec<&str> {
    body.lines().collect()
}

fn position(body: &str, line: &str) -> usize {
    lines(body)
        .iter()
        .position(|l| *l == line)
        .unwrap_or_else(|| panic!("line {line:?} missing in:\n{body}"))
}

fn page(markdown: &str) -> String {
    tisty_markdown::html(&tisty_markdown::read(markdown))
}

fn pasted_html(html: &str) -> String {
    tidied(&from_pasted_html(html)).body.trim().to_string()
}

fn word_item(list: &str, level: u8, marker: &str, text: &str) -> String {
    format!(
        "<p class=MsoListParagraphCxSpMiddle style='mso-list:{list} level{level} lfo1'><![if !supportLists]><span style='mso-list:Ignore'>{marker}<span style='font:7.0pt \"Times New Roman\"'>&nbsp;&nbsp; </span></span><![endif]>{text}</p>"
    )
}

fn word_note(text: &str) -> String {
    format!("<p class=MsoNormal>{text}</p>")
}

fn word(parts: &[String]) -> String {
    format!("<!--StartFragment-->{}<!--EndFragment-->", parts.concat())
}

#[test]
fn a_word_list_comes_in_as_nested_markdown_lists_without_its_bullet_glyphs() {
    let out = html(WORD_LISTS);
    assert!(out.contains("- Primero\n"), "{out:?}");
    assert!(out.contains("\n  - Anidado\n"), "{out:?}");
    assert!(out.contains("- Con **negrita** y"), "{out:?}");
    assert!(out.contains("- Ultimo"), "{out:?}");
    assert!(out.contains("1. Uno\n"), "{out:?}");
    assert!(out.contains("2. Dos"), "{out:?}");
    assert!(!out.contains('·') && !out.contains("\\·"), "{out:?}");
    assert!(
        !out.contains("mso-list") && !out.contains("StartFragment"),
        "{out:?}"
    );
}

#[test]
fn a_word_list_starting_at_three_keeps_its_numbers() {
    let out = pasted_html(&word(&[
        word_item("l0", 1, "3.", "tres"),
        word_item("l0", 1, "4.", "cuatro"),
    ]));
    assert_eq!(out, "3. tres\n4. cuatro");
}

#[test]
fn a_word_list_cut_by_a_paragraph_goes_on_counting() {
    let out = pasted_html(&word(&[
        word_item("l0", 1, "1.", "uno"),
        word_item("l0", 1, "2.", "dos"),
        word_note("Nota intermedia"),
        word_item("l0", 1, "3.", "tres"),
    ]));
    assert_eq!(out, "1. uno\n2. dos\n\nNota intermedia\n\n3. tres");
}

#[test]
fn a_word_outline_number_stays_as_words() {
    let out = pasted_html(&word(&[
        word_item("l0", 1, "1.1.", "Alcance"),
        word_item("l0", 1, "1.2.", "Plazos"),
    ]));
    assert!(out.contains("1.1. Alcance"), "{out:?}");
    assert!(out.contains("1.2. Plazos"), "{out:?}");
}

#[test]
fn a_word_article_marker_stays_with_every_word_and_digit() {
    let out = pasted_html(&word(&[
        word_item("l0", 1, "Artículo 1.", "Objeto"),
        word_item("l0", 1, "Artículo 2.", "Precio"),
    ]));
    assert!(out.contains("Artículo 1. Objeto"), "{out:?}");
    assert!(out.contains("Artículo 2. Precio"), "{out:?}");
}

#[test]
fn a_deep_bullet_after_a_words_paragraph_starts_at_the_top() {
    let md = pasted_html(&word(&[
        word_item("l0", 1, "a)", "primero"),
        word_item("l1", 3, "·", "hondo"),
    ]));
    let shown = page(&md);
    assert_eq!(shown.matches("<li").count(), 1, "{md:?} -> {shown:?}");
    assert!(md.contains("a) primero"), "{md:?}");
    assert!(md.contains("- hondo"), "{md:?}");
}

#[test]
fn a_nested_numbered_sublist_starting_at_two_gets_its_start() {
    let md = pasted_html(&word(&[
        word_item("l0", 1, "1.", "uno"),
        word_item("l0", 2, "2.", "sub dos"),
        word_item("l0", 2, "3.", "sub tres"),
    ]));
    let shown = page(&md);
    assert!(shown.contains("start=\"2\""), "{md:?} -> {shown:?}");
}

#[test]
fn edge_page_html_keeps_its_nested_and_numbered_lists() {
    let body = landed(EDGE_PAGE_HTML);
    assert_eq!(
        position(&body, "- Primero") + 1,
        position(&body, "  - Anidado uno"),
        "{body}"
    );
    assert!(body.contains("1. Paso uno"), "{body}");
}

#[test]
fn a_page_of_html_leaves_its_scripts_behind() {
    let html = r#"<html><head><style>p{}</style><script>x()</script></head><body>
<h2>Plan</h2>
<p>Un <strong>dato</strong>, <em>otro</em>, <u>subrayado</u> y <a href="https://x.y">un enlace</a>.</p>
<ul><li>uno</li><li>dos</li></ul>
<p><mark>amarillo</mark> <mark style="background-color:#bbf7d0">verde</mark> <span style="color:#dc2626">rojo</span> <span style="color:#000">negro</span></p>
<details><summary>Más  datos</summary><p>adentro</p></details>
<table><tr><th>a</th><th>b</th></tr><tr><td>1</td><td>2</td></tr></table>
</body></html>"#;

    let said = tidied(&tisty_core::arriving::from_html(html)).body;

    assert!(!said.contains("x()"), "{said}");
}
