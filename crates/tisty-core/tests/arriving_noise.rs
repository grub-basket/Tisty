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

// Synthetic samples below imitate real sources; the app's own path is `arrived` over the converter.
fn pasted(html: &str) -> String {
    tisty_core::arriving::arrived(&from_pasted_html(html)).body
}

fn imported(html: &str) -> String {
    tisty_core::arriving::arrived(&tisty_core::arriving::from_html(html)).body
}

// Synthetic: imitates a Wikipedia (es) fragment with edit section, citation and an empty anchor.
const WIKI_PAGE: &str = r##"<html><body><!--StartFragment--><div class="mw-heading mw-heading2"><h2 id="Historia">Historia</h2><span class="mw-editsection"><span class="mw-editsection-bracket">[</span><a href="/w/index.php?title=Rust&amp;action=edit&amp;section=1" title="Editar sección: Historia"><span>editar</span></a><span class="mw-editsection-bracket">]</span></span></div><p>Rust<sup id="cite_ref-1" class="reference"><a href="#cite_note-1"><span class="cite-bracket">[</span>1<span class="cite-bracket">]</span></a></sup> es un <a href="/wiki/Lenguaje_de_programaci%C3%B3n" title="Lenguaje de programación">lenguaje de programación</a> creado por <a href="./Graydon_Hoare">Graydon Hoare</a> y <a href="https://www.mozilla.org/">Mozilla</a>.<a id="Origen"></a></p><p>La energía es <span class="mwe-math-element"><span class="mwe-math-mathml-inline mwe-math-mathml-a11y" style="display: none;"><math xmlns="http://www.w3.org/1998/Math/MathML" alttext="{\displaystyle E=mc^{2}}"><semantics><mrow class="MJX-TeXAtom-ORD"><mstyle displaystyle="true" scriptlevel="0"><mi>E</mi><mo>=</mo><mi>m</mi><msup><mi>c</mi><mrow class="MJX-TeXAtom-ORD"><mn>2</mn></mrow></msup></mstyle></mrow><annotation encoding="application/x-tex">{\displaystyle E=mc^{2}}</annotation></semantics></math></span><img src="https://wikimedia.org/api/rest_v1/media/math/render/svg/abc" class="mwe-math-fallback-image-inline mw-invert skin-invert" aria-hidden="true" style="vertical-align: -0.338ex;" alt="{\displaystyle E=mc^{2}}"></span>.</p><!--EndFragment--></body></html>"##;

// Synthetic: imitates a GitHub README fragment (anchor permalink and clipboard button).
const GITHUB_PAGE: &str = r##"<html><body><!--StartFragment--><div class="markdown-heading" dir="auto"><h2 tabindex="-1" class="heading-element" dir="auto">Install</h2><a id="user-content-install" class="anchor" aria-label="Permalink: Install" href="#install"><svg class="octicon octicon-link" viewBox="0 0 16 16" width="16" height="16" aria-hidden="true"><path d="m7.775"></path></svg></a></div><p dir="auto">See <a href="/rust-lang/rust/blob/master/CONTRIBUTING.md">CONTRIBUTING</a>.</p><div class="highlight highlight-source-shell notranslate position-relative overflow-auto" dir="auto"><pre>cargo build</pre><div class="zeroclipboard-container"><clipboard-copy aria-label="Copy" class="ClipboardButton btn btn-invisible js-clipboard-copy m-2 p-0 d-flex flex-justify-center flex-items-center" data-copy-feedback="Copied!" data-tooltip-direction="w" value="cargo build" tabindex="0" role="button"><svg aria-hidden="true" height="16" viewBox="0 0 16 16" version="1.1" width="16" class="octicon octicon-copy js-clipboard-copy-icon"><path d="M0 6.75"></path></svg><span class="sr-only">Copy</span></clipboard-copy></div></div><!--EndFragment--></body></html>"##;

// Synthetic: imitates an MDN fragment (copy button) with a real paragraph that starts with "Copy".
const MDN_PAGE: &str = r##"<html><body><!--StartFragment--><h2 id="syntax"><a href="#syntax">Syntax</a></h2><div class="code-example"><div class="example-header"><span class="language-name">js</span><button type="button" class="icon copy-icon"><span class="visually-hidden">Copy to Clipboard</span></button></div><pre class="brush: js notranslate"><code>map(callbackFn)</code></pre></div><p>See <a href="/en-US/docs/Web/JavaScript/Reference/Global_Objects/Array/forEach"><code>forEach()</code></a>.</p><div class="copy-wrap"><span class="copy">Copy</span></div><p>Copy the file.</p><!--EndFragment--></body></html>"##;

// Synthetic: imitates a KaTeX render (MathML for readers plus aria-hidden glyph spans).
const KATEX_PAGE: &str = r##"<p>Sea <span class="katex"><span class="katex-mathml"><math><semantics><mrow><mi>x</mi></mrow><annotation encoding="application/x-tex">x^2</annotation></semantics></math></span><span class="katex-html" aria-hidden="true"><span class="base"><span class="mord mathnormal">x</span><span class="msupsub">2</span></span></span></span> real.</p>"##;

// Synthetic: imitates the Windows clipboard CF_HTML wrapper with a SourceURL header.
const CF_HTML: &str = "Version:0.9\r\nStartHTML:0000000105\r\nEndHTML:0000000300\r\nStartFragment:0000000141\r\nEndFragment:0000000264\r\nSourceURL:https://es.wikipedia.org/wiki/Rust\r\n<html><body><!--StartFragment--><p>Ver <a href=\"/wiki/Mozilla_(empresa)\" title='La \"fundación\"'>Mozilla</a>, <a href=\"Cargo\">Cargo</a>, <a href=\"#x\">aquí</a> y <a href=\"//example.org/a b\">otro</a>.</p><!--EndFragment--></body></html>";

// Synthetic: imitates Google Docs nested lists where the inner <ul> is a sibling of the <li>.
const DOCS_SIBLING: &str = r##"<meta charset="utf-8"><b style="font-weight:normal;" id="docs-internal-guid-1"><ul style="margin-top:0;margin-bottom:0;padding-inline-start:48px;"><li dir="ltr" aria-level="1" style="list-style-type:disc;font-size:11pt;"><p dir="ltr" style="line-height:1.38;margin-top:0pt;margin-bottom:0pt;" role="presentation"><span style="font-size:11pt;">Uno</span></p></li><ul style="margin-top:0;margin-bottom:0;padding-inline-start:48px;"><li dir="ltr" aria-level="2" style="list-style-type:circle;font-size:11pt;"><p dir="ltr" role="presentation"><span>Uno a</span></p></li><ul><li dir="ltr" aria-level="3" style="list-style-type:square;"><p dir="ltr" role="presentation"><span>Uno a i</span></p></li></ul></ul><li dir="ltr" aria-level="1" style="list-style-type:disc;"><p dir="ltr" role="presentation"><span>Dos</span></p></li></ul></b>"##;

// Synthetic: imitates a flat Google Docs list whose depth lives in aria-level only.
const DOCS_FLAT: &str = r##"<meta charset="utf-8"><b style="font-weight:normal;" id="docs-internal-guid-2"><ul style="margin-top:0;margin-bottom:0;"><li dir="ltr" aria-level="1" style="list-style-type:disc;margin-left:0pt"><p dir="ltr" role="presentation"><span>Uno</span></p></li><li dir="ltr" aria-level="2" style="list-style-type:circle;margin-left:36pt"><p dir="ltr" role="presentation"><span>Uno a</span></p></li><li dir="ltr" aria-level="1" style="list-style-type:disc;"><p dir="ltr" role="presentation"><span>Dos</span></p></li></ul></b>"##;

// Synthetic: imitates Google Docs sibling <ol> lists whose depth is only a margin-left.
const DOCS_MARGIN: &str = r##"<meta charset="utf-8"><b style="font-weight:normal;" id="docs-internal-guid-3"><ol style="margin-top:0;margin-bottom:0;"><li dir="ltr" style="list-style-type:decimal;"><p dir="ltr" role="presentation"><span>Uno</span></p></li></ol><ol style="margin-top:0;margin-bottom:0;margin-left:36pt"><li dir="ltr" style="list-style-type:lower-alpha;"><p dir="ltr" role="presentation"><span>Uno a</span></p></li></ol><ol style="margin-top:0;margin-bottom:0;" start="2"><li dir="ltr" style="list-style-type:decimal;"><p dir="ltr" role="presentation"><span>Dos</span></p></li></ol></b>"##;

#[test]
fn a_pasted_wikipedia_page_drops_its_edit_links_and_citation_marks() {
    let said = pasted(WIKI_PAGE);

    assert!(!said.contains("editar"), "{said}");
    assert!(
        !said.contains("[editar]") && !said.contains("\\[editar\\]"),
        "{said}"
    );
    assert!(!said.contains("cite_note"), "{said}");
    assert!(!said.contains("[1]") && !said.contains("\\[1\\]"), "{said}");
    assert!(!said.contains("[]"), "{said}");
    assert!(said.contains("Historia"), "{said}");
}

#[test]
fn a_pasted_wikipedia_formula_arrives_once_as_tex() {
    let said = pasted(WIKI_PAGE);

    assert_eq!(said.matches("$E=mc^{2}$").count(), 1, "{said}");
    assert!(!said.contains("displaystyle"), "{said}");
    assert!(!said.contains("wikimedia.org"), "{said}");
}

#[test]
fn a_pasted_katex_formula_arrives_once_without_its_glyphs() {
    let said = pasted(KATEX_PAGE);

    assert_eq!(said.matches("$x^2$").count(), 1, "{said}");
    assert!(!said.contains("x2"), "{said}");
    assert!(said.contains("real"), "{said}");
}

#[test]
fn a_pasted_github_readme_drops_its_permalink_and_copy_button() {
    let said = pasted(GITHUB_PAGE);

    assert!(!said.contains("[](#install)"), "{said}");
    assert!(!said.contains("Copy"), "{said}");
    assert!(said.contains("cargo build"), "{said}");
}

#[test]
fn a_pasted_mdn_page_drops_its_copy_button_and_heading_link_but_keeps_a_real_copy() {
    let said = pasted(MDN_PAGE);

    assert!(!said.contains("Copy to Clipboard"), "{said}");
    assert!(!said.lines().any(|l| l.trim() == "Copy"), "{said}");
    assert!(said.contains("## Syntax"), "{said}");
    assert!(!said.contains("[Syntax]"), "{said}");
    assert!(said.contains("Copy the file."), "{said}");
}

#[test]
fn pasted_relative_links_without_a_base_stay_as_plain_text() {
    let said = pasted(WIKI_PAGE);
    let hub = pasted(GITHUB_PAGE);

    assert!(said.contains("lenguaje de programación"), "{said}");
    assert!(!said.contains("(/wiki/"), "{said}");
    assert!(!said.contains("(./"), "{said}");
    assert!(
        said.contains("Graydon Hoare") && !said.contains("[Graydon Hoare]"),
        "{said}"
    );
    assert!(
        hub.contains("CONTRIBUTING") && !hub.contains("(/rust-lang/"),
        "{hub}"
    );
    assert!(
        said.contains("[Mozilla](https://www.mozilla.org/)"),
        "{said}"
    );
}

#[test]
fn a_cf_html_paste_resolves_relative_links_against_its_source_url() {
    let said = pasted(CF_HTML);

    assert!(
        !said.contains("Version:") && !said.contains("StartHTML"),
        "{said}"
    );
    assert!(
        said.contains(
            "(https://es.wikipedia.org/wiki/Mozilla_%28empresa%29 \"La \\\"fundación\\\"\")"
        ),
        "{said}"
    );
    assert!(
        said.contains("[Cargo](https://es.wikipedia.org/wiki/Cargo)"),
        "{said}"
    );
    assert!(!said.contains("(#x)") && said.contains("aquí"), "{said}");
    assert!(said.contains("(https://example.org/a%20b)"), "{said}");
}

#[test]
fn a_base_href_in_the_page_resolves_relative_links() {
    let said = pasted(
        r#"<html><head><base href="https://ejemplo.org/docs/"></head><body><p>Ver <a href="guia">la guía</a>.</p></body></html>"#,
    );

    assert!(
        said.contains("[la guía](https://ejemplo.org/docs/guia)"),
        "{said}"
    );
}

#[test]
fn a_mailto_link_is_left_to_this_lane_untouched() {
    let said = pasted(r#"<p>Escribe a <a href="mailto:x@y.z">Equipo</a>.</p>"#);

    assert!(said.contains("[Equipo](mailto:x@y.z)"), "{said}");
}

#[test]
fn google_docs_sibling_lists_nest_three_levels_in_one_tight_list() {
    let said = pasted(DOCS_SIBLING);

    assert_eq!(
        said.trim(),
        "- Uno\n  - Uno a\n    - Uno a i\n- Dos",
        "{said:?}"
    );
}

#[test]
fn a_flat_google_docs_list_nests_by_its_aria_level() {
    let said = pasted(DOCS_FLAT);

    assert_eq!(said.trim(), "- Uno\n  - Uno a\n- Dos", "{said:?}");
}

#[test]
fn sibling_ordered_lists_nest_by_their_margin_left() {
    let said = pasted(DOCS_MARGIN);

    assert_eq!(said.trim(), "1. Uno\n   1. Uno a\n2. Dos", "{said:?}");
}

#[test]
fn a_huge_aria_level_is_capped_instead_of_blowing_up() {
    let said = pasted(
        r#"<meta charset="utf-8"><b id="docs-internal-guid-9"><ul><li aria-level="1"><p role="presentation"><span>Uno</span></p></li><li aria-level="999999"><p role="presentation"><span>Hondo</span></p></li></ul></b>"#,
    );

    let deepest = said
        .lines()
        .filter(|l| l.contains("Hondo"))
        .map(|l| (l.len() - l.trim_start().len()) / 2)
        .max()
        .expect("the deep item is missing");
    assert!(deepest <= 9, "{deepest} levels in {said:?}");
    assert!(said.contains("Uno"), "{said}");
}

#[test]
fn a_paste_whose_only_formatting_is_noise_arrives_as_plain_text() {
    let said = pasted(r#"<div>Hola <a id="x"></a>mundo</div>"#);

    assert_eq!(said.trim(), "Hola mundo", "{said:?}");
}

#[test]
fn a_paste_with_a_keyboard_key_takes_the_formatted_path() {
    let said = pasted("<div>Usa **dos** y <kbd>Ctrl</kbd></div>");

    assert!(said.contains(r"\*\*dos\*\*"), "{said:?}");
    assert!(said.contains("Ctrl"), "{said:?}");
}

#[test]
fn a_copyright_line_classed_copy_is_kept() {
    let said = pasted(r#"<p>Hola</p><div class="copy">Copyright 2026 Acme</div>"#);

    assert!(said.contains("Copyright 2026 Acme"), "{said:?}");
}

#[test]
fn an_imported_wikipedia_page_keeps_its_relative_links_and_anchors() {
    let said = imported(WIKI_PAGE);

    assert!(
        said.contains("(/wiki/Lenguaje_de_programaci%C3%B3n"),
        "{said}"
    );
    assert!(said.contains("./Graydon_Hoare"), "{said}");
    assert!(said.contains("(https://www.mozilla.org/)"), "{said}");
}

#[test]
fn an_imported_tisty_footnote_keeps_its_link() {
    let said = imported(
        r##"<p>Dato<sup class="fnref"><a href="#fn-1">1</a></sup></p><ol><li id="fn-1"><p>Nota</p></li></ol>"##,
    );

    assert!(said.contains("[1](#fn-1)"), "{said}");
}

#[test]
fn a_hand_written_edit_bracket_survives_a_paste() {
    let said = pasted("<p>Pulsa [editar] para cambiarlo.</p>");

    assert!(said.contains("editar"), "{said}");
    assert!(
        said.contains("[editar]") || said.contains("\\[editar\\]"),
        "{said}"
    );
}

#[test]
fn the_edge_page_pastes_the_same_as_before_the_noise_hooks() {
    let said = pasted(EDGE_PAGE_HTML);

    assert_eq!(
        said.trim(),
        "# Título principal\n\n## Sección número 2\n\nUn párrafo con **negrita**, *cursiva*, un [enlace](https://ejemplo.cl/ruta), `código_inline()` y ==texto rojo=={red}. Año 2026, canción, niño, 42 unidades.\n\n- Primero\n  - Anidado uno\n- Segundo\n- Tercero\n\n1. Paso uno\n2. Paso dos\n\n| Nombre | Edad {number} |\n| ------ | ------------- |\n| Ana    | 31            |\n| José   | 45            |\n\n```\nfn main() {\n    println!(\"hola, mundo\");\n}\n```"
    );
}

#[test]
fn a_real_paragraph_in_a_div_called_copy_is_kept() {
    let said = pasted(r#"<div class="copy">Ahorra tiempo</div>"#);

    assert!(said.contains("Ahorra tiempo"), "{said:?}");
}

#[test]
fn two_web_lists_where_the_first_has_a_bigger_margin_stay_flat() {
    let said = pasted(r#"<ul style="margin-left:20px"><li>a</li></ul><ul><li>b</li></ul>"#);

    assert!(said.contains("- a") && said.contains("- b"), "{said:?}");
    assert!(
        said.lines().all(|l| !l.starts_with(' ') && l.trim() != "-"),
        "{said:?}"
    );
}

// Synthetic: imitates a Wikipedia display formula (mwe-math-mathml-display with an x-tex annotation) inside a table cell.
#[test]
fn a_wikipedia_block_formula_in_a_table_cell_stays_inline_and_keeps_the_row() {
    let said = pasted(
        r#"<table><tr><th>F</th></tr><tr><td><span class="mwe-math-element"><span class="mwe-math-mathml-display mwe-math-mathml-a11y" style="display: none;"><math display="block"><semantics><mrow><mi>E</mi><mo>=</mo><mi>m</mi></mrow><annotation encoding="application/x-tex">{\displaystyle E=m}</annotation></semantics></math></span><img src="https://wikimedia.org/x" alt="{\displaystyle E=m}"></span></td></tr></table>"#,
    );

    assert!(
        said.lines()
            .any(|l| l.starts_with('|') && l.contains("$$") && l.contains("E=m")),
        "{said:?}"
    );
    assert!(!said.contains("displaystyle"), "{said:?}");
}

#[test]
fn a_typed_list_with_a_keyboard_key_takes_the_formatted_path() {
    let said = pasted("<div>- pulsa <kbd>Ctrl</kbd></div><div>- fin</div>");

    assert!(said.starts_with(r"\- pulsa"), "{said:?}");
    assert!(said.contains("Ctrl"), "{said:?}");
}

#[test]
fn a_level_one_lettered_marker_stays_as_words_at_the_top() {
    let out = pasted_html(&word(&[
        word_item("l0", 1, "1.", "uno"),
        word_item("l0", 1, "a)", "primero"),
    ]));
    let all: Vec<&str> = out.lines().collect();
    let at = all.iter().position(|l| *l == "a) primero").expect(&out);
    assert!(at > 0 && !all[at].starts_with(' '), "{out:?}");
}

#[test]
fn a_level_two_outline_number_stays_inside_its_item_as_words() {
    let out = pasted_html(&word(&[
        word_item("l0", 1, "1.", "uno"),
        word_item("l0", 2, "1.1.", "Alcance"),
    ]));
    let all: Vec<&str> = out.lines().collect();
    let at = all
        .iter()
        .position(|l| l.trim() == "1.1. Alcance")
        .expect(&out);
    assert!(all[at].starts_with("   "), "{out:?}");
}

#[test]
fn a_level_two_roman_numeral_stays_inside_its_numbered_item() {
    let out = pasted_html(&word(&[
        word_item("l0", 1, "1.", "uno"),
        word_item("l0", 2, "i.", "uno i"),
        word_item("l0", 2, "ii.", "uno ii"),
        word_item("l0", 1, "2.", "dos"),
    ]));
    let all: Vec<&str> = out.lines().collect();
    let i = all.iter().position(|l| l.trim() == "i. uno i").expect(&out);
    let ii = all
        .iter()
        .position(|l| l.trim() == "ii. uno ii")
        .expect(&out);
    let dos = all.iter().position(|l| *l == "2. dos").expect(&out);
    assert!(
        all[i].starts_with("   ") && all[ii].starts_with("   "),
        "{out:?}"
    );
    assert!(i < ii && ii < dos, "{out:?}");
}

#[test]
fn a_level_two_lettered_paragraph_with_no_item_before_it_is_a_plain_paragraph() {
    let out = pasted_html(&word(&[word_item("l0", 2, "c.", "suelto")]));
    assert_eq!(out, "c. suelto");
}

#[test]
fn a_level_two_lettered_paragraph_after_a_level_two_item_is_not_put_inside_it() {
    let out = pasted_html(&word(&[
        word_item("l0", 1, "·", "x"),
        word_item("l0", 2, "o", "y"),
        word_item("l0", 2, "a)", "z"),
    ]));
    let all: Vec<&str> = out.lines().collect();
    let y = all.iter().position(|l| l.trim() == "- y").expect(&out);
    let z = all.iter().position(|l| l.trim() == "a) z").expect(&out);
    let depth = |l: &str| l.len() - l.trim_start().len();
    assert!(depth(all[z]) <= depth(all[y]), "{out:?}");
}
