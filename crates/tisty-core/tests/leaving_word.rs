use std::io::Read;
use tisty_core::arriving::{from_html, from_pasted_html, from_word, tidied};
use tisty_core::leaving_word::{Dateline, to_word};

const PNG: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\0\0\x01\x90\0\0\0\xc8\x08\x02\0\0\0";

fn back(bytes: &[u8]) -> (String, usize) {
    let word = from_word(bytes).expect("a Word file Word can open");
    (tidied(&from_html(&word.html)).body, word.pictures.len())
}

#[test]
fn a_document_goes_out_as_word_and_comes_back_as_it_was() {
    let body = "# Plan\n\n**Dato** y ==marcado== y [web](https://x.y)\n\n- uno\n- dos\n\n1. primero\n\n```\nlet x = 1;\n  y\n```\n\n| a | b |\n| --- | --- |\n| 1 | 2 |";
    let bytes = to_word(&[body.to_string()], None, &mut |_| None).unwrap();
    let (said, _) = back(&bytes);

    for piece in [
        "# Plan",
        "**Dato**",
        "==marcado==",
        "[web](https://x.y)",
        "- uno",
        "1. primero",
        "```\nlet x = 1;\n  y\n```",
        "| a | b |",
    ] {
        assert!(said.contains(piece), "{piece:?} missing from {said}");
    }
}

#[test]
fn a_picture_travels_inside_and_one_word_cannot_show_stays_its_words() {
    let body = "![logo](logo-0006bf09.png)\n\n![otra](otra-0006bf10.webp)";
    let mut asked = Vec::new();
    let bytes = to_word(&[body.to_string()], None, &mut |src| {
        asked.push(src.to_string());
        Some(if src.ends_with(".png") {
            PNG.to_vec()
        } else {
            b"RIFF....WEBP".to_vec()
        })
    })
    .unwrap();
    let (said, pictures) = back(&bytes);

    assert_eq!(asked, ["logo-0006bf09.png", "otra-0006bf10.webp"]);
    assert_eq!(pictures, 1);
    assert!(said.contains("otra"), "{said}");
}

#[test]
fn pages_follow_one_another_and_a_link_to_another_document_is_its_words() {
    let pages = [
        "# Uno\n\n[ver](tisty:doc/abc.md)".to_string(),
        "# Dos".to_string(),
    ];
    let (said, _) = back(&to_word(&pages, None, &mut |_| None).unwrap());

    assert!(said.contains("# Uno"), "{said}");
    assert!(said.contains("# Dos"), "{said}");
    assert!(
        said.contains("ver") && !said.contains("tisty:doc"),
        "{said}"
    );
}

#[test]
fn a_cited_task_goes_out_as_its_words_and_nothing_of_the_task() {
    let body = "# Auto\n\n![Cambiar los neumáticos](tisty:task/01J00000000000000000000000)";
    let (said, pictures) = back(&to_word(&[body.to_string()], None, &mut |_| None).unwrap());

    assert!(said.contains("Cambiar los neumáticos"), "{said}");
    assert!(
        !said.contains("tisty:task") && !said.contains("01J0"),
        "{said}"
    );
    assert_eq!(pictures, 0);
}

const GIF: &[u8] = b"GIF89a\x20\x00\x10\x00\x00\x00\x00";
const JPEG: &[u8] =
    b"\xff\xd8\xff\xe0\x00\x04\x00\x00\xff\xc0\x00\x11\x08\x00\x30\x00\x40\x03\x01\x22\x00";

#[test]
fn a_gif_and_a_jpeg_travel_with_their_own_size() {
    let body = "![g](g-0006bf09.gif) ![j](j-0006bf10.jpg)";
    let bytes = to_word(&[body.to_string()], None, &mut |src| {
        Some(if src.ends_with(".gif") {
            GIF.to_vec()
        } else {
            JPEG.to_vec()
        })
    })
    .unwrap();
    let (_, pictures) = back(&bytes);
    assert_eq!(pictures, 2);
}

#[test]
fn quotes_callouts_tasks_and_a_numbered_list_from_three_come_through() {
    let body = "> dicho\n\n> [!WARNING]\n> cuidado\n\n- [x] hecho\n- [ ] falta\n\n3. tres\n4. cuatro\n   - dentro\n\n| a | b |\n| :-: | --: |\n| 1 | 2 |\n\n==rojo=={red} ==verde=={green} ==azul=={blue} ==rosa=={pink} ==café=={brown} ==gris=={gray} ~~fuera~~ *suave* ++sub++ `x`";
    let (said, _) = back(&to_word(&[body.to_string()], None, &mut |_| None).unwrap());

    for piece in [
        "dicho",
        "cuidado",
        "☑ hecho",
        "☐ falta",
        "tres",
        "dentro",
        "| a | b |",
        "*suave*",
    ] {
        assert!(said.contains(piece), "{piece:?} missing from {said}");
    }
}

#[test]
fn a_control_character_xml_forbids_is_left_out_so_word_still_opens_the_file() {
    let body = "# Plan\n\nuno\u{0B}dos\u{0C}tres\u{01} [ve\u{02}r](https://x.y)";
    let (said, _) = back(&to_word(&[body.to_string()], None, &mut |_| None).unwrap());

    assert!(said.contains("unodostres"), "{said}");
    assert!(said.contains("[ver](https://x.y)"), "{said}");
}

fn part(bytes: &[u8], name: &str) -> String {
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let mut said = String::new();
    zip.by_name(name)
        .unwrap()
        .read_to_string(&mut said)
        .unwrap();
    said
}

fn word_with(bodies: &[&str], dateline: Option<&Dateline>) -> String {
    let bodies: Vec<String> = bodies.iter().map(|one| one.to_string()).collect();
    part(
        &to_word(&bodies, dateline, &mut |_| None).unwrap(),
        "word/document.xml",
    )
}

const DAY: &str = "6 de diciembre de 2026";

fn day() -> Dateline {
    Dateline {
        said: DAY.into(),
        day: "2026-12-06".into(),
    }
}

fn dated_paragraph(text: &str) -> String {
    format!(
        r#"<w:p><w:pPr><w:pStyle w:val="Dateline"/></w:pPr><w:bookmarkStart w:id="0" w:name="_TistyDay20261206"/><w:bookmarkEnd w:id="0"/><w:r><w:t xml:space="preserve">{text}</w:t></w:r></w:p>"#
    )
}

#[test]
fn the_day_goes_right_after_the_title() {
    let xml = word_with(
        &["# Plan

Text"],
        Some(&day()),
    );
    let title = xml.find("Plan").unwrap();
    let day = xml.find(&dated_paragraph(DAY)).expect(&xml);
    let text = xml.find("Text").unwrap();
    assert!(title < day && day < text, "{xml}");
    assert_eq!(xml.matches("w:val=\"Dateline\"").count(), 1);
}

#[test]
fn front_matter_draws_nothing_so_the_title_after_it_is_the_first_block() {
    let xml = word_with(
        &["---
date: 2026-01-02
---

# Plan

Text"],
        Some(&day()),
    );
    let title = xml.find("Plan").unwrap();
    let day = xml.find(&dated_paragraph(DAY)).expect(&xml);
    assert!(title < day && day < xml.find("Text").unwrap(), "{xml}");
}

#[test]
fn a_paragraph_title_gets_the_day_too() {
    let xml = word_with(
        &["Solo un párrafo

Otro"],
        Some(&day()),
    );
    let first = xml.find("Solo un párrafo").unwrap();
    let day = xml.find(&dated_paragraph(DAY)).expect(&xml);
    assert!(first < day && day < xml.find("Otro").unwrap(), "{xml}");
}

#[test]
fn no_day_when_the_first_block_is_a_list_or_a_small_heading() {
    for body in [
        "- uno
- dos

Text",
        "#### Menor

Text",
    ] {
        let xml = word_with(&[body], Some(&day()));
        assert!(!xml.contains("Dateline"), "{body:?}: {xml}");
    }
}

#[test]
fn the_day_is_said_once_and_not_on_the_second_page() {
    let xml = word_with(
        &[
            "# Uno

A", "# Dos

B",
        ],
        Some(&day()),
    );
    assert_eq!(xml.matches("w:val=\"Dateline\"").count(), 1, "{xml}");
    assert!(xml.find("Dateline").unwrap() < xml.find("Dos").unwrap());
}

#[test]
fn nothing_is_added_when_there_is_no_day() {
    let xml = word_with(
        &["# Plan

Text"],
        None,
    );
    assert!(!xml.contains("Dateline"), "{xml}");
}

#[test]
fn the_day_is_escaped_for_xml() {
    let xml = word_with(
        &["# Plan"],
        Some(&Dateline {
            said: "<a & b>".into(),
            day: "2026-12-06".into(),
        }),
    );
    assert!(xml.contains("&lt;a &amp; b&gt;"), "{xml}");
    assert!(!xml.contains("<a & b>"), "{xml}");
}

#[test]
fn the_dateline_style_exists_and_a_dated_file_still_comes_back_as_it_was() {
    let bytes = to_word(
        &["# Plan

Text"
            .to_string()],
        Some(&day()),
        &mut |_| None,
    )
    .unwrap();
    assert!(part(&bytes, "word/styles.xml").contains(r#"w:styleId="Dateline""#));
    let (said, _) = back(&bytes);
    assert!(said.contains("# Plan") && said.contains("Text"), "{said}");
}

#[test]
fn no_day_when_the_page_opens_with_an_aligned_block() {
    let xml = word_with(
        &["<div align=\"center\">

Plan

</div>

Intro text"],
        Some(&day()),
    );
    assert!(!xml.contains("Dateline"), "{xml}");
}

fn said_on(day: &str) -> Dateline {
    Dateline {
        said: "domingo, 6 de diciembre de 2026".into(),
        day: day.into(),
    }
}

fn imported(body: &str, line: &Dateline) -> String {
    let bytes = to_word(&[body.to_string()], Some(line), &mut |_| None).unwrap();
    from_html(&from_word(&bytes).unwrap().html)
}

#[test]
fn the_day_is_kept_as_a_hidden_bookmark_only_when_it_is_a_calendar_day() {
    let good = word_with_line("# Plan", &said_on("2026-12-06"));
    assert!(good.contains(r#"w:name="_TistyDay20261206""#), "{good}");
    for bad in ["2026-02-31", "2026-13-01", "26-12-06", "2026-1-06", "x", ""] {
        let xml = word_with_line("# Plan", &said_on(bad));
        assert!(
            xml.contains("Dateline") && !xml.contains("_TistyDay"),
            "{bad:?}: {xml}"
        );
    }
}

fn word_with_line(body: &str, line: &Dateline) -> String {
    part(
        &to_word(&[body.to_string()], Some(line), &mut |_| None).unwrap(),
        "word/document.xml",
    )
}

#[test]
fn a_dated_file_comes_back_with_the_day_as_the_date_and_not_as_text() {
    let said = imported("# Plan\n\nText", &said_on("2026-12-06"));
    assert!(said.contains("date: 2026-12-06"), "{said}");
    assert!(said.contains("# Plan") && said.contains("Text"), "{said}");
    assert!(!said.contains("diciembre"), "{said}");
}

// Word draws no front matter, so a date written there never reaches the file: the only date a Word round trip can carry is the day under the title, once.
#[test]
fn a_word_round_trip_of_a_document_with_a_date_property_has_a_single_date() {
    let said = imported(
        "---
date: 2025-01-01
---

# Plan

Text",
        &said_on("2026-12-06"),
    );
    assert_eq!(said.matches("date:").count(), 1, "{said}");
    assert!(
        said.contains("# Plan") && !said.contains("diciembre"),
        "{said}"
    );
}

#[test]
fn a_day_the_calendar_does_not_have_stays_as_text_and_dates_nothing() {
    let said = imported("# Plan\n\nText", &said_on("2026-02-31"));
    assert!(!said.contains("date:"), "{said}");
    assert!(said.contains("diciembre"), "{said}");
}

#[test]
fn a_dateline_paragraph_from_elsewhere_without_the_bookmark_stays_as_text() {
    let bytes = to_word(
        &["# Plan\n\nText".to_string()],
        Some(&said_on("2026-12-06")),
        &mut |_| None,
    )
    .unwrap();
    let xml = part(&bytes, "word/document.xml");
    let plain = xml.replace(
        r#"<w:bookmarkStart w:id="0" w:name="_TistyDay20261206"/><w:bookmarkEnd w:id="0"/>"#,
        "",
    );
    assert_ne!(xml, plain);
    let rebuilt = rezipped(&bytes, "word/document.xml", &plain);
    let said = from_html(&from_word(&rebuilt).unwrap().html);
    assert!(
        !said.contains("date:") && said.contains("diciembre"),
        "{said}"
    );
}

fn rezipped(bytes: &[u8], name: &str, content: &str) -> Vec<u8> {
    use std::io::Write;
    let mut from = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let mut out = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for at in 0..from.len() {
        let mut file = from.by_index(at).unwrap();
        let called = file.name().unwrap().to_string();
        let mut data = Vec::new();
        file.read_to_end(&mut data).unwrap();
        out.start_file(called.clone(), zip::write::SimpleFileOptions::default())
            .unwrap();
        out.write_all(if called == name {
            content.as_bytes()
        } else {
            &data
        })
        .unwrap();
    }
    out.finish().unwrap().into_inner()
}

const ICON: &str =
    r#"<svg aria-hidden="true" viewBox="0 0 24 24" width="15" height="15"><path d="M4 7"/></svg>"#;

fn page(inside: &str) -> String {
    format!(r#"<article class="page">{inside}</article>"#)
}

fn dateline(attrs: &str) -> String {
    format!(r#"<p class="dateline"{attrs}>{ICON}<span>domingo, 6 de diciembre de 2026</span></p>"#)
}

#[test]
fn the_line_an_export_writes_under_the_title_becomes_the_date() {
    let html = page(&format!(
        r#"<h1 class="title-dated">Plan</h1>{}<p>Text</p>"#,
        dateline(r#" data-day="2026-12-06""#)
    ));
    let said = from_html(&html);
    assert!(said.contains("date: 2026-12-06"), "{said}");
    assert!(said.contains("# Plan") && said.contains("Text"), "{said}");
    assert!(!said.contains("diciembre"), "{said}");
}

#[test]
fn a_title_of_any_kind_takes_the_dateline_after_it() {
    for title in [
        "<h2>Plan</h2>",
        "<h3>Plan</h3>",
        r#"<p class="title">Plan</p>"#,
    ] {
        let said = from_html(&page(&format!(
            "{title}{}<p>Text</p>",
            dateline(r#" data-day="2026-12-06""#)
        )));
        assert!(
            said.contains("date: 2026-12-06") && !said.contains("diciembre"),
            "{title}: {said}"
        );
    }
}

#[test]
fn ordinary_lines_that_look_like_a_day_are_left_alone() {
    for line in ["<p>6 de diciembre de 2026</p>", "<p>2026-12-06</p>"] {
        let said = from_html(&page(&format!("<h1>Plan</h1>{line}<p>Text</p>")));
        assert!(!said.contains("date:"), "{line}: {said}");
        assert!(
            said.contains(line.trim_start_matches("<p>").trim_end_matches("</p>")),
            "{said}"
        );
    }
}

#[test]
fn a_dateline_without_a_calendar_day_stays_in_the_text() {
    for attrs in [
        "",
        r#" data-day="2026-02-31""#,
        r#" data-day="hoy""#,
        r#" data-day="""#,
    ] {
        let said = from_html(&page(&format!(
            "<h1>Plan</h1>{}<p>Text</p>",
            dateline(attrs)
        )));
        assert!(
            !said.contains("date:") && said.contains("diciembre"),
            "{attrs:?}: {said}"
        );
    }
}

#[test]
fn a_dateline_that_does_not_follow_a_title_stays_in_the_text() {
    let cases = [
        format!(
            "<ul><li>x</li></ul>{}<p>Text</p>",
            dateline(r#" data-day="2026-12-06""#)
        ),
        format!("{}<p>Text</p>", dateline(r#" data-day="2026-12-06""#)),
        format!(
            "<h1>Uno</h1><p>a</p><hr><h1>Dos</h1>{}",
            dateline(r#" data-day="2026-12-06""#)
        ),
        format!(
            "<h1>Plan</h1><p>Text</p>{}",
            dateline(r#" data-day="2026-12-06""#)
        ),
        format!(
            "<h4>Plan</h4>{}<p>Text</p>",
            dateline(r#" data-day="2026-12-06""#)
        ),
    ];
    for html in cases {
        let said = from_html(&page(&html));
        assert!(
            !said.contains("date:") && said.contains("diciembre"),
            "{html}: {said}"
        );
    }
}

#[test]
fn only_the_first_dateline_is_taken() {
    let line = dateline(r#" data-day="2026-12-06""#);
    let html = page(&format!(
        "<h1>Plan</h1>{line}<h2>Otro</h2>{line}<p>Text</p>"
    ));
    let said = from_html(&html);
    assert_eq!(said.matches("date:").count(), 1, "{said}");
    assert_eq!(said.matches("diciembre").count(), 1, "{said}");
}

#[test]
fn pasted_html_never_reads_a_dateline() {
    let html = page(&format!(
        "<h1>Plan</h1>{}<p>Text</p>",
        dateline(r#" data-day="2026-12-06""#)
    ));
    let said = from_pasted_html(&html);
    assert!(!said.contains("date:"), "{said}");
}

#[test]
fn a_paragraph_inside_a_paragraph_does_not_stop_the_import() {
    let html = page(&format!(
        "<h1>Plan</h1>{}<p>a<svg><foreignObject><p>b</p></foreignObject></svg></p>",
        dateline(r#" data-day="2026-12-06""#)
    ));
    let said = from_html(&html);
    assert!(said.contains("date: 2026-12-06"), "{said}");
}

fn styles_of(body: &str) -> String {
    part(
        &to_word(&[body.to_string()], None, &mut |_| None).unwrap(),
        "word/styles.xml",
    )
}

#[test]
fn korean_text_declares_a_korean_east_asian_font_and_language() {
    let styles = styles_of("# 회의록\n\n서버 설정");
    assert!(styles.contains(r#"w:eastAsia="Malgun Gothic""#), "{styles}");
    assert!(
        styles.contains(r#"<w:lang w:eastAsia="ko-KR"/>"#),
        "{styles}"
    );
}

#[test]
fn japanese_text_with_kana_and_kanji_declares_japanese() {
    let styles = styles_of("買い物リスト\n\n牛乳とパン");
    assert!(styles.contains(r#"w:eastAsia="Yu Gothic""#), "{styles}");
    assert!(
        styles.contains(r#"<w:lang w:eastAsia="ja-JP"/>"#),
        "{styles}"
    );
}

#[test]
fn han_alone_declares_simplified_chinese() {
    let styles = styles_of("项目计划\n\n数据库迁移");
    assert!(
        styles.contains(r#"w:eastAsia="Microsoft YaHei""#),
        "{styles}"
    );
    assert!(
        styles.contains(r#"<w:lang w:eastAsia="zh-CN"/>"#),
        "{styles}"
    );
}

#[test]
fn latin_text_leaves_the_styles_without_an_east_asian_font_or_language() {
    let styles = styles_of("# Plan\n\nNothing but café and ñ");
    assert!(!styles.contains("w:eastAsia"), "{styles}");
    assert!(!styles.contains("<w:lang"), "{styles}");
    assert!(styles.contains(r#"<w:rFonts w:ascii="Calibri" w:hAnsi="Calibri" w:cs="Calibri"/>"#));
}

#[test]
fn east_asian_styles_keep_every_other_style_and_stay_well_formed_for_word() {
    let styles = styles_of("日本語");
    assert!(styles.contains(r#"w:styleId="Heading1""#));
    assert!(styles.contains(r#"w:styleId="Dateline""#));
    assert_eq!(styles.matches("<w:docDefaults>").count(), 1);
}

// Only tags the page draws: one it does not know it shows as written, and Word shows it so too.
const RAW_HTML: [&str; 8] = [
    "details", "summary", "div", "kbd", "br", "sub", "mark", "u>",
];

fn shows_html(xml: &str) -> Option<String> {
    RAW_HTML.iter().find_map(|tag| {
        [
            format!("<{tag}"),
            format!("&lt;{tag}"),
            format!("&lt;/{tag}"),
        ]
        .into_iter()
        .find(|one| xml.contains(one.as_str()))
    })
}

#[test]
fn html_written_in_a_document_never_reaches_word_as_tags() {
    let xml = word_with(
        &[
            "# Marcas\n\n<details><summary>Plegable</summary>\n\nDentro\n\n</details>\n\n<div align=\"center\">Centro</div>\n\nPulsa <kbd>Ctrl</kbd> y sigue.<br>\nFin H<sub>2</sub>O <mark>visto</mark> <u>bajo</u>",
        ],
        None,
    );

    assert_eq!(shows_html(&xml), None, "{xml}");
    for words in [
        "Plegable", "Dentro", "Centro", "Ctrl", "sigue", "Fin", "visto", "bajo",
    ] {
        assert!(xml.contains(words), "{words:?} missing from {xml}");
    }
}

#[test]
fn a_widget_reaches_word_as_a_block_of_code_with_its_source_escaped() {
    let xml = word_with(
        &["# Panel\n\n```widget\n<div class=\"grid\"><b>1.240</b></div>\n```"],
        None,
    );
    let code = xml
        .split("<w:p>")
        .find(|one| {
            one.contains("&lt;div class=&quot;grid&quot;&gt;")
                || one.contains("&lt;div class=\"grid\"&gt;")
        })
        .unwrap_or_else(|| panic!("the widget's source is not in {xml}"));

    assert!(code.contains(r#"<w:pStyle w:val="Code"/>"#), "{code}");
    assert!(!xml.contains("<div"), "{xml}");
}

#[test]
fn an_aligned_block_a_link_definition_and_written_html_keep_their_words_in_word() {
    let xml = word_with(
        &[
            "# Bloques\n\n<div align=\"center\">\n\nCentrado\n\n</div>\n\n[guía]: https://tisty.app/guia\n\n<p>Uno &amp; dos</p>\n<!-- una pista que no se lee -->\n<script>oculto()</script>\n\n> <p>Citado</p>",
        ],
        None,
    );

    for words in [
        "Centrado",
        "[guía] https://tisty.app/guia",
        "Uno &amp; dos",
        "Citado",
    ] {
        assert!(xml.contains(words), "{words:?} missing from {xml}");
    }
    for unsaid in ["pista", "oculto", "&lt;p", "&lt;!--"] {
        assert!(!xml.contains(unsaid), "{unsaid:?} reached {xml}");
    }
}

#[test]
fn written_html_in_a_list_item_cells_a_lone_less_than_and_a_stray_closing_keep_their_words() {
    let xml = word_with(
        &[
            "# Html\n\n- uno\n\n  <p>Detalle</p>\n\n<table><tr><td>Nombre</td><td>Edad</td></tr></table>\n\n<p>1 < 2 y sigue</p>\n\n</style>\n<p>Tras el cierre</p>",
        ],
        None,
    );

    for words in [
        "Detalle",
        "Nombre Edad",
        "1 &lt; 2 y sigue",
        "Tras el cierre",
    ] {
        assert!(xml.contains(words), "{words:?} missing from {xml}");
    }
}

// A PNG whose header says `wide` by `high`: all `measured` reads.
fn png_of(wide: u32, high: u32) -> Vec<u8> {
    let mut bytes = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
    bytes.extend(wide.to_be_bytes());
    bytes.extend(high.to_be_bytes());
    bytes.extend(b"\x08\x02\0\0\0");
    bytes
}

const GRAPH: &str = "graph TD\nA-->B";

fn word_drawn(body: &str, drawn: &dyn Fn(&str) -> Option<Vec<u8>>) -> Vec<u8> {
    tisty_core::leaving_word::to_word_drawn(&[body.to_string()], None, &mut |_| None, drawn)
        .unwrap()
}

fn has_part(bytes: &[u8], name: &str) -> bool {
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    zip.by_name(name).is_ok()
}

#[test]
fn a_drawn_diagram_goes_in_as_a_picture_at_half_its_pixels_and_not_as_code() {
    let body = format!("```mermaid\n{GRAPH}\n```");
    let bytes = tisty_core::leaving_word::to_word_drawn(&[body], None, &mut |_| None, &|key| {
        assert_eq!(key, GRAPH);
        Some(png_of(400, 200))
    })
    .unwrap();
    let doc = part(&bytes, "word/document.xml");

    assert!(doc.contains("<w:drawing>"), "{doc}");
    assert!(!doc.contains("A--&gt;B") && !doc.contains("<w:t"), "{doc}");
    assert!(
        doc.contains(&format!(r#"cx="{}""#, 400 * 9525 / 2)),
        "{doc}"
    );
    assert!(
        doc.contains(&format!(r#"cy="{}""#, 200 * 9525 / 2)),
        "{doc}"
    );
    assert!(has_part(&bytes, "word/media/image1.png"));
    assert!(part(&bytes, "[Content_Types].xml").contains("png"));
    assert!(part(&bytes, "word/_rels/document.xml.rels").contains("media/image1.png"));
}

#[test]
fn a_diagram_key_ignores_crlf_and_trailing_blanks() {
    let body = "```mermaid\r\ngraph TD\r\nA-->B\r\n\r\n```";
    let bytes = word_drawn(body, &|key| (key == GRAPH).then(|| png_of(10, 10)));
    assert!(part(&bytes, "word/document.xml").contains("<w:drawing>"));
    assert_eq!(tisty_core::leaving_word::drawn_key("a\r\nb  \n\n"), "a\nb");
}

#[test]
fn a_diagram_nobody_drew_or_with_unreadable_bytes_stays_as_its_code() {
    let body = format!("```mermaid\n{GRAPH}\n```");
    for drawn in [
        (&|_: &str| None) as &dyn Fn(&str) -> Option<Vec<u8>>,
        &|_| Some(b"not a picture at all".to_vec()),
        &|_| Some(vec![]),
    ] {
        let bytes = word_drawn(&body, drawn);
        let doc = part(&bytes, "word/document.xml");
        assert!(!doc.contains("<w:drawing>"), "{doc}");
        assert!(
            doc.contains("graph TD") && doc.contains("A--&gt;B"),
            "{doc}"
        );
        assert!(!has_part(&bytes, "word/media/image1.png"));
    }
}

#[test]
fn a_widget_stays_as_code_even_if_bytes_are_given_for_it() {
    let body = "```widget\nhello\n```";
    let bytes = word_drawn(body, &|_| Some(png_of(10, 10)));
    let doc = part(&bytes, "word/document.xml");
    assert!(!doc.contains("<w:drawing>"), "{doc}");
    assert!(doc.contains("hello"), "{doc}");
}

#[test]
fn a_diagram_inside_a_quote_or_a_list_is_drawn_too() {
    for body in [
        format!("> ```mermaid\n> {}\n> ```", GRAPH.replace('\n', "\n> ")),
        format!("- ```mermaid\n  {}\n  ```", GRAPH.replace('\n', "\n  ")),
    ] {
        let bytes = word_drawn(&body, &|key| (key == GRAPH).then(|| png_of(20, 20)));
        let doc = part(&bytes, "word/document.xml");
        assert!(doc.contains("<w:drawing>"), "{body}\n{doc}");
    }
}

#[test]
fn a_wide_drawing_is_capped_to_the_page_width() {
    let body = format!("```mermaid\n{GRAPH}\n```");
    let bytes = word_drawn(&body, &|_| Some(png_of(4000, 2000)));
    let doc = part(&bytes, "word/document.xml");
    assert!(doc.contains(r#"cx="5486400""#), "{doc}");
    assert!(doc.contains(r#"cy="2743200""#), "{doc}");
}

#[test]
fn to_word_leaves_a_diagram_as_its_code() {
    let body = format!("```mermaid\n{GRAPH}\n```");
    let plain = to_word(std::slice::from_ref(&body), None, &mut |_| None).unwrap();
    let drawn = word_drawn(&body, &|_| None);
    assert_eq!(
        part(&plain, "word/document.xml"),
        part(&drawn, "word/document.xml")
    );
    assert!(part(&plain, "word/document.xml").contains("graph TD"));
}

#[test]
fn a_drawn_page_leaves_no_raw_html_and_no_mermaid_source_in_word() {
    let body = format!(
        "# Todo\n\n```mermaid\n{GRAPH}\n```\n\n> ```mermaid\n> {}\n> ```\n\n<details><summary>Plegable</summary>\n\nDentro\n\n</details>",
        GRAPH.replace('\n', "\n> ")
    );
    let bytes = word_drawn(&body, &|key| (key == GRAPH).then(|| png_of(40, 20)));
    let xml = part(&bytes, "word/document.xml");

    assert_eq!(xml.matches("<w:drawing>").count(), 2, "{xml}");
    let shown: String = xml
        .split("<w:t")
        .skip(1)
        .filter_map(|one| {
            one.split_once('>')
                .and_then(|(_, rest)| rest.split_once("</w:t>"))
        })
        .map(|(words, _)| words)
        .collect();
    for source in ["graph", "mermaid", "--&gt;"] {
        assert!(!shown.contains(source), "{source:?} shows in {shown}");
    }
    assert!(
        !xml.contains("A--&gt;B") && !xml.contains("mermaid"),
        "{xml}"
    );
    assert_eq!(shows_html(&xml), None, "{xml}");
}
