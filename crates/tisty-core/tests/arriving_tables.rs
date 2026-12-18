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
            "| Nombre | Edad {number} |
| ------ | ------------- |"
        ),
        "{out:?}"
    );
    assert!(out.contains("| Ana    | 30            |"), "{out:?}");
}

#[test]
fn edge_page_html_keeps_its_table() {
    let body = landed(EDGE_PAGE_HTML);
    assert!(body.contains("| Nombre | Edad {number} |"), "{body}");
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

// ---- Whole tables: every data table arrives as a pipe table, spans on a grid. ----

const EXCEL_TABLE: &str = include_str!("fixtures/clipboard/synthetic/excel-table.html");
const SHEETS_TABLE: &str = include_str!("fixtures/clipboard/synthetic/sheets-table.html");
const WORD_TABLE: &str = include_str!("fixtures/clipboard/synthetic/word-table.html");
const DOCS_TABLE: &str = include_str!("fixtures/clipboard/synthetic/docs-table.html");
const DOCS_TABLE_WITH_PARAGRAPH: &str =
    include_str!("fixtures/clipboard/synthetic/docs-table-with-paragraph.html");

fn pipe_lines(body: &str) -> Vec<&str> {
    body.lines().filter(|l| l.starts_with('|')).collect()
}

fn cells(line: &str) -> Vec<String> {
    let inner = line.trim().trim_start_matches('|');
    let inner = inner.strip_suffix('|').unwrap_or(inner);
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut prev_backslash = false;
    for c in inner.chars() {
        if c == '|' && !prev_backslash {
            out.push(cur.trim().to_string());
            cur.clear();
        } else {
            cur.push(c);
        }
        prev_backslash = c == '\\';
    }
    out.push(cur.trim().to_string());
    out
}

/// Header, separator and data rows of the one pipe table in `body`, as trimmed cells.
fn grid(body: &str) -> Vec<Vec<String>> {
    let lines = pipe_lines(body);
    assert!(!lines.is_empty(), "no pipe table in {body}");
    let width = cells(lines[0]).len();
    for l in &lines {
        assert_eq!(cells(l).len(), width, "ragged table line {l:?} in {body}");
    }
    assert!(
        cells(lines[1])
            .iter()
            .all(|c| !c.is_empty() && c.chars().all(|ch| ch == '-')),
        "second line is not the separator: {body}"
    );
    lines
        .iter()
        .enumerate()
        .filter(|(i, _)| *i != 1)
        .map(|(_, l)| cells(l))
        .collect()
}

fn row(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

#[test]
fn excel_cells_without_th_arrive_as_a_table_with_the_first_row_as_header() {
    let out = html(EXCEL_TABLE);
    for piece in [
        "| Producto | Cantidad {number} | Precio {number} |\n| -------- | ----------------- | --------------- |",
        "| Manzana  | 3                 | 1200            |",
        "| Pera     | 5                 | 900             |",
        "| Uva      | 12                | 2500            |",
    ] {
        assert!(out.contains(piece), "{piece:?} missing from {out:?}");
    }
    let header = pipe_lines(&out)[0];
    assert!(
        !header.contains("Manzana") && !header.contains("1200"),
        "{header}"
    );
    assert_eq!(grid(&out).len(), 4, "{out}");
}

#[test]
fn from_html_gives_the_excel_table_the_paste_path_gives() {
    let pasted = html(EXCEL_TABLE);
    let imported = tidied(&tisty_core::arriving::from_html(EXCEL_TABLE)).body;
    let imported = spoken(&imported);
    assert!(!pipe_lines(&pasted).is_empty(), "{pasted}");
    assert_eq!(pipe_lines(&pasted), pipe_lines(&imported), "{imported}");
}

#[test]
fn sheets_cells_without_th_arrive_as_a_table_and_a_br_parts_words_in_its_cell() {
    let out = html(SHEETS_TABLE);
    for piece in [
        "| Ciudad   | Habitantes {number} | Nota              |\n| -------- | ------------------- | ----------------- |",
        "| Santiago | 7000000             | capital linea dos |",
        "| Valdivia | 170000              | sur               |",
    ] {
        assert!(out.contains(piece), "{piece:?} missing from {out:?}");
    }
    assert_eq!(grid(&out).len(), 3, "{out}");
}

#[test]
fn docs_cells_without_th_arrive_as_a_table_with_the_first_row_as_header() {
    let out = html(DOCS_TABLE);
    for piece in [
        "| Tarea    | Responsable |\n| -------- | ----------- |",
        "| Informe  | Ana         |",
        "| Revisión | Luis        |",
    ] {
        assert!(out.contains(piece), "{piece:?} missing from {out:?}");
    }
    assert!(!pipe_lines(&out)[0].contains("Ana"), "{out}");
}

#[test]
fn docs_paragraph_before_the_table_stays_above_it() {
    let out = html(DOCS_TABLE_WITH_PARAGRAPH);
    let at = out
        .find("Antes de la tabla")
        .unwrap_or_else(|| panic!("{out:?}"));
    let table = out.find("| Tarea").unwrap_or_else(|| panic!("{out:?}"));
    assert!(at < table, "{out:?}");
    assert!(!pipe_lines(&out)[0].contains("Antes"), "{out}");
    assert_eq!(
        grid(&out),
        vec![row(&["Tarea", "Responsable"]), row(&["Informe", "Ana"])]
    );
}

#[test]
fn word_double_header_merges_per_column_and_spans_keep_their_columns() {
    let out = html(WORD_TABLE);
    let lines = pipe_lines(&out);
    let header = lines[0];
    assert_eq!(
        cells(header),
        row(&["Región", "Ventas · 2025", "Ventas · 2026 {number}"]),
        "{out}"
    );
    assert!(!header.contains("**"), "{header}");
    assert!(!out.contains("**Región"), "{out}");
    let g = grid(&out);
    assert_eq!(g.len(), 5, "a second header row fell into the body: {out}");
    assert_eq!(g[1], row(&["Norte", "10", "12"]), "{out}");
    assert_eq!(g[2], row(&["Sur", "7", "9"]), "{out}");
    // a body colspan: text in the first slot, the other slot empty, nothing shifts
    assert_eq!(g[3], row(&["Centro", "sin datos", ""]), "{out}");
    // a cell holds one line: two paragraphs part with a space
    assert_eq!(
        g[4],
        row(&["Austral", "primera línea segunda línea", ""]),
        "{out}"
    );
}

#[test]
fn th_header_with_rowspan_and_colspan_merges_the_same_way() {
    let out = html(
        "<table><tr><th rowspan=\"2\">Región</th><th colspan=\"2\">Ventas</th></tr>\
         <tr><th>2025</th><th>2026</th></tr>\
         <tr><td>Norte</td><td>10</td><td>12</td></tr></table>",
    );
    assert_eq!(
        grid(&out),
        vec![
            row(&["Región", "Ventas · 2025", "Ventas · 2026"]),
            row(&["Norte", "10", "12"])
        ],
        "{out}"
    );
}

#[test]
fn a_bold_wrapping_a_whole_header_cell_is_dropped_in_the_header() {
    let out = html(
        "<table><tr><td><b>Nombre</b></td><td><strong>Edad</strong></td></tr>\
         <tr><td>Ana</td><td>30</td></tr></table>",
    );
    assert_eq!(
        cells(pipe_lines(&out)[0]),
        row(&["Nombre", "Edad"]),
        "{out}"
    );
    assert!(!pipe_lines(&out)[0].contains("**"), "{out}");
}

#[test]
fn a_body_rowspan_in_the_middle_column_moves_no_cell() {
    let out = html(
        "<table><tr><th>A</th><th>B</th><th>C</th></tr>\
         <tr><td>1</td><td rowspan=\"2\">x</td><td>3</td></tr>\
         <tr><td>4</td><td>6</td></tr></table>",
    );
    assert_eq!(
        grid(&out),
        vec![
            row(&["A {number}", "B", "C {number}"]),
            row(&["1", "x", "3"]),
            row(&["4", "", "6"])
        ],
        "{out}"
    );
}

#[test]
fn a_title_row_spanning_the_whole_width_arrives_as_a_paragraph_above_the_table() {
    let out = html(
        "<table><tr><td colspan=\"2\">Informe de ventas</td></tr>\
         <tr><td>a</td><td>b</td></tr><tr><td>1</td><td>2</td></tr></table>",
    );
    let title = out
        .find("Informe de ventas")
        .unwrap_or_else(|| panic!("{out:?}"));
    let table = out.find('|').unwrap_or_else(|| panic!("{out:?}"));
    assert!(title < table, "{out:?}");
    assert!(
        out.lines().any(|l| l.trim() == "Informe de ventas"),
        "title is not a paragraph of its own: {out:?}"
    );
    assert_eq!(
        grid(&out),
        vec![row(&["a", "b"]), row(&["1", "2"])],
        "{out}"
    );
}

#[test]
fn a_pipe_in_a_cell_is_escaped() {
    let out = html("<table><tr><th>k</th><th>v</th></tr><tr><td>a|b</td><td>2</td></tr></table>");
    assert!(out.contains("a\\|b"), "{out:?}");
    assert_eq!(
        grid(&out),
        vec![row(&["k", "v"]), row(&["a\\|b", "2"])],
        "{out}"
    );
}

#[test]
fn a_one_by_one_table_is_layout_and_leaves_just_its_text() {
    let out = html("<table><tr><td>Solo texto</td></tr></table>");
    assert!(out.contains("Solo texto"), "{out:?}");
    assert!(!out.contains('|'), "{out:?}");
}

#[test]
fn a_layout_table_around_a_data_table_unwraps_and_keeps_the_inner_table() {
    let out = html(
        "<table><tr><td><p>Antes</p><table><tr><th>x</th><th>y</th></tr>\
         <tr><td>1</td><td>2</td></tr></table></td></tr></table>",
    );
    assert!(out.contains("Antes"), "{out:?}");
    assert_eq!(
        grid(&out),
        vec![row(&["x", "y"]), row(&["1", "2"])],
        "{out}"
    );
    assert_eq!(
        out.lines()
            .filter(|l| l.starts_with('|') && !l.contains(char::is_alphanumeric))
            .count(),
        1,
        "the outer table must not become a pipe table: {out}"
    );
}

#[test]
fn a_huge_colspan_neither_hangs_nor_blows_up() {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let out = tidied(&from_pasted_html(
            "<table><tr><th colspan=\"99999999\">a</th><th>b</th></tr>\
             <tr><td>1</td><td rowspan=\"99999999\">2</td></tr></table>",
        ))
        .body;
        let _ = tx.send(out);
    });
    let out = rx
        .recv_timeout(std::time::Duration::from_secs(20))
        .expect("the converter did not return in time");
    assert!(out.len() < 10_000, "output is {} bytes", out.len());
}

#[test]
fn guard_tabbed_text_already_becomes_a_pipe_table() {
    let out = tisty_core::arriving::from_text("Producto\tCantidad\r\nManzana\t3\r\nPera\t5\r\n")
        .expect("tabbed text is a table");
    assert_eq!(
        grid(&out),
        vec![
            row(&["Producto", "Cantidad {number}"]),
            row(&["Manzana", "3"]),
            row(&["Pera", "5"])
        ],
        "{out}"
    );
}

#[test]
fn an_excel_quoted_multiline_cell_stays_in_its_cell() {
    let out =
        tisty_core::arriving::from_text("Producto\tNota\r\nManzana\t\"uno\r\ndos\"\r\nPera\t5\r\n")
            .expect("tabbed text is a table");
    assert_eq!(
        grid(&out),
        vec![
            row(&["Producto", "Nota"]),
            row(&["Manzana", "uno dos"]),
            row(&["Pera", "5"])
        ],
        "{out}"
    );
}

#[test]
fn a_layout_table_with_blocks_leaves_them_as_blocks_without_any_pipe() {
    let out = html(
        "<table><tr><td><h2>Plan</h2><ul><li>uno</li><li>dos</li></ul></td>\
         <td><p>Texto</p></td></tr></table>",
    );
    assert!(pipe_lines(&out).is_empty() && !out.contains('|'), "{out:?}");
    for line in ["## Plan", "- uno", "- dos", "Texto"] {
        assert!(
            out.lines().any(|l| l.trim() == line),
            "{line:?} missing from {out:?}"
        );
    }
}

#[test]
fn a_header_rowspan_stays_in_its_section() {
    let out = html(
        "<table><thead><tr><th rowspan=0>A</th><th>B</th></tr></thead>\
         <tbody><tr><td>1</td><td>2</td></tr></tbody></table>",
    );
    assert_eq!(
        grid(&out),
        vec![row(&["A", "B"]), row(&["1", "2"])],
        "{out}"
    );

    let out = html(
        "<table><thead><tr><th rowspan=3>A</th><th>B</th></tr></thead>\
         <tbody><tr><td>1</td><td>2</td></tr><tr><td>3</td><td>4</td></tr></tbody></table>",
    );
    assert_eq!(
        grid(&out),
        vec![
            row(&["A {number}", "B {number}"]),
            row(&["1", "2"]),
            row(&["3", "4"])
        ],
        "{out}"
    );
}

#[test]
fn an_empty_thead_row_is_skipped() {
    let out = html(
        "<table><thead><tr></tr><tr><th>a</th><th>b</th></tr></thead>\
         <tbody><tr><td>1</td><td>2</td></tr></tbody></table>",
    );
    assert_eq!(
        grid(&out),
        vec![row(&["a", "b"]), row(&["1", "2"])],
        "{out}"
    );
}

#[test]
fn a_th_group_header_is_part_of_the_header_but_a_td_title_is_a_paragraph() {
    let out = html(
        "<table><tr><th colspan=2>Ventas</th></tr><tr><th>2025</th><th>2026</th></tr>\
         <tr><td>1</td><td>2</td></tr></table>",
    );
    assert_eq!(
        grid(&out),
        vec![row(&["Ventas · 2025", "Ventas · 2026"]), row(&["1", "2"])],
        "{out}"
    );
    assert!(
        !out.lines()
            .any(|l| !l.starts_with('|') && l.contains("Ventas")),
        "Ventas outside the table: {out:?}"
    );

    let out = html(
        "<table><tr><td colspan=2>Informe</td></tr><tr><td>a</td><td>b</td></tr>\
         <tr><td>1</td><td>2</td></tr></table>",
    );
    assert!(out.lines().any(|l| l.trim() == "Informe"), "{out:?}");
    assert!(out.find("Informe") < out.find('|'), "{out:?}");
    assert_eq!(
        grid(&out),
        vec![row(&["a", "b"]), row(&["1", "2"])],
        "{out}"
    );
}

#[test]
fn an_all_header_table_keeps_its_rows_and_the_second_goes_to_the_body() {
    for page in [
        "<table><tr><th>Nombre</th><th>Ana</th></tr><tr><th>Edad</th><th>30</th></tr></table>",
        "<table><thead><tr><th>Nombre</th><th>Ana</th></tr><tr><th>Edad</th><th>30</th></tr></thead></table>",
    ] {
        let out = html(page);
        assert_eq!(
            grid(&out),
            vec![row(&["Nombre", "Ana"]), row(&["Edad", "30"])],
            "{out}"
        );
        assert!(!out.contains('·'), "{out}");
    }
}

#[test]
fn an_escaped_br_written_as_text_stays_text() {
    let out = html(
        "<table><tr><th>k</th><th>v</th></tr>\
         <tr><td>usa &lt;br&gt; para saltar</td><td>1</td></tr></table>",
    );
    let line = pipe_lines(&out)
        .into_iter()
        .find(|l| l.contains("usa"))
        .unwrap_or_else(|| panic!("no body line in {out:?}"));
    assert!(line.contains("br>"), "{out:?}");
    assert!(!line.contains("usa \\ para"), "{out:?}");
}

#[test]
fn a_thless_single_column_is_not_a_table() {
    let out =
        html("<table><tr><td>uno</td></tr><tr><td>dos</td></tr><tr><td>tres</td></tr></table>");
    assert!(!out.contains('|'), "{out:?}");
    for word in ["uno", "dos", "tres"] {
        assert!(
            out.lines().any(|l| l.trim() == word),
            "{word:?} missing from {out:?}"
        );
    }
}

#[test]
fn a_thless_single_row_is_not_a_table_but_a_th_row_is() {
    let out = html("<table><tr><td>a</td><td>b</td></tr></table>");
    assert!(!out.contains('|'), "{out:?}");
    assert!(out.contains('a') && out.contains('b'), "{out:?}");

    let out = html("<table><tr><th>a</th><th>b</th></tr></table>");
    assert!(out.contains("| a | b |"), "{out:?}");
}

#[test]
fn an_html_table_whose_columns_read_as_one_type_gets_them() {
    let out = html(
        "<table><tr><th>Tema</th><th>Avance</th><th>Dia</th><th>Sitio</th><th>Mail</th></tr>\
         <tr><td>a</td><td>18%</td><td>2026-01-02</td><td>https://a.cl</td><td>a@x.cl</td></tr>\
         <tr><td>b</td><td>5 %</td><td>2026-03-04</td><td>http://b.cl</td><td>b@x.cl</td></tr>\
         <tr><td>c</td><td></td><td></td><td></td><td></td></tr></table>",
    );
    assert_eq!(
        grid(&out),
        vec![
            row(&[
                "Tema",
                "Avance {percent}",
                "Dia {date}",
                "Sitio {url}",
                "Mail {email}"
            ]),
            row(&["a", "18", "2026-01-02", "https://a.cl", "a@x.cl"]),
            row(&["b", "5", "2026-03-04", "http://b.cl", "b@x.cl"]),
            row(&["c", "", "", "", ""]),
        ],
        "{out}"
    );
}

#[test]
fn an_imported_html_table_is_typed_like_a_pasted_one() {
    let said = "<table><tr><th>pais</th><th>visitantes</th></tr>\
         <tr><td>Chile</td><td>1488</td></tr><tr><td>Perú</td><td>149</td></tr></table>";
    let imported = spoken(&tidied(&tisty_core::arriving::from_html(said)).body);
    assert_eq!(
        grid(&imported),
        vec![
            row(&["pais", "visitantes {number}"]),
            row(&["Chile", "1488"]),
            row(&["Perú", "149"])
        ],
        "{imported}"
    );
    assert_eq!(pipe_lines(&html(said)), pipe_lines(&imported));
}

#[test]
fn an_html_column_that_could_be_words_stays_text() {
    let out = html(
        "<table><tr><th>mix</th><th>miles</th><th>uno</th><th>marca {x}</th></tr>\
         <tr><td>1</td><td>1.488</td><td>5</td><td>1</td></tr>\
         <tr><td>dos</td><td>149</td><td></td><td>2</td></tr></table>",
    );
    assert_eq!(
        grid(&out)[0],
        row(&["mix", "miles", "uno", "marca {x}"]),
        "{out}"
    );
}

#[test]
fn a_picture_right_after_a_table_lands_as_its_own_block_and_not_as_a_row() {
    for after in [
        r#"<img src="https://example.com/x.png" alt="x">"#,
        r#"<p><img src="https://example.com/x.png" alt="x"></p>"#,
        "texto suelto",
    ] {
        let body = landed(&format!(
            "<table><tr><th>a</th><th>b</th></tr><tr><td>1</td><td>2</td></tr></table>{after}"
        ));
        let last_row = body.find("| 1 ").expect("the table");
        let rest = &body[last_row..];
        let gap = rest.find('\n').map(|at| &rest[at..]).unwrap_or_default();
        assert!(gap.starts_with("\n\n"), "{after}: {body:?}");
    }
}
