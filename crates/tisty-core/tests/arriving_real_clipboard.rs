use tisty_core::arriving::{from_pasted_html, from_text, tidied};

const EDGE_PAGE_HTML: &str = include_str!("fixtures/clipboard/edge-page.html");
const EDGE_PAGE_TXT: &str = include_str!("fixtures/clipboard/edge-page.txt");
const EDGE_CHAT_HTML: &str = include_str!("fixtures/clipboard/edge-chat.html");
const EDGE_CHAT_TXT: &str = include_str!("fixtures/clipboard/edge-chat.txt");
const CONHOST_TXT: &str = include_str!("fixtures/clipboard/powershell-conhost.txt");
const TERMINAL_TXT: &str = include_str!("fixtures/clipboard/windows-terminal.txt");
const TERMINAL_HTML: &str = include_str!("fixtures/clipboard/windows-terminal-formatted.html");
const TERMINAL_FORMATTED_TXT: &str =
    include_str!("fixtures/clipboard/windows-terminal-formatted.txt");

const MAC_EXCEL_HTML: &str = include_str!("fixtures/clipboard/mac-excel-table.html");
const MAC_WORD_HTML: &str = include_str!("fixtures/clipboard/mac-word-doc.html");

const BACKSLASH: char = '\\';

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

fn in_order(body: &str, wanted: &[&str]) {
    let mut from = 0;
    for want in wanted {
        let at = body[from..]
            .find(want)
            .unwrap_or_else(|| panic!("{want:?} missing or out of order in:\n{body}"));
        from += at + want.len();
    }
}

fn fenced_terminal(said: &str) {
    assert!(said.starts_with("```"), "{said}");
    assert!(said.trim_end().ends_with("```"), "{said}");
    assert!(!said.contains('\r'), "{said:?}");
    in_order(
        said,
        &["Windows PowerShell", "Name", "AggregatorHost", "PS C:\\"],
    );
}

#[test]
fn edge_page_html_keeps_every_mark() {
    let body = landed(EDGE_PAGE_HTML);
    assert!(body.contains("# Título principal"), "{body}");
    assert!(body.contains("## Sección número 2"), "{body}");
    assert!(body.contains("[enlace](https://ejemplo.cl/ruta)"), "{body}");
}

#[test]
fn edge_page_html_has_no_stray_escapes_or_spaces() {
    let body = landed(EDGE_PAGE_HTML);
    assert!(!body.contains('\u{a0}'), "{body:?}");
    for escape in [r"\#", r"\*", r"\["] {
        assert!(!body.contains(escape), "{escape} in {body}");
    }
}

#[test]
fn edge_chat_html_stays_the_markdown_the_person_typed() {
    let body = landed(EDGE_CHAT_HTML);
    assert!(!body.contains(BACKSLASH), "{body}");
    let first = position(&body, "# Título");
    assert_eq!(position(&body, "- uno"), first + 1, "{body}");
    assert_eq!(position(&body, "- dos"), first + 2, "{body}");
    let rows = position(&body, "| A | B |");
    assert_eq!(position(&body, "|---|---|"), rows + 1, "{body}");
    assert_eq!(position(&body, "| 1 | 2 |"), rows + 2, "{body}");
    assert_eq!(position(&body, "| 3 | 4 |"), rows + 3, "{body}");
    let all = lines(&body);
    let rule = all.iter().rposition(|l| *l == "---").unwrap();
    assert_eq!(all[rule - 1], "", "{body}");
    assert_eq!(all[rule + 1], "", "{body}");
    assert_eq!(body.matches("# Título").count(), 2, "both messages: {body}");
}

#[test]
fn console_text_lands_as_one_fenced_block() {
    for plain in [CONHOST_TXT, TERMINAL_TXT, TERMINAL_FORMATTED_TXT] {
        fenced_terminal(&from_text(plain).expect("a console copy is fenced"));
    }
}

#[test]
fn formatted_terminal_html_lands_as_one_fenced_block() {
    let body = landed(TERMINAL_HTML);
    fenced_terminal(&body);
    assert_eq!(body.matches("```").count(), 2, "{body}");
    assert!(!body.contains("=="), "{body}");
}

#[test]
fn edge_plain_text_is_left_for_the_page_with_its_real_crlf() {
    assert_eq!(from_text(EDGE_PAGE_TXT), None);
    assert_eq!(from_text(EDGE_CHAT_TXT), None);
    assert!(EDGE_PAGE_TXT.contains("\r\n"));
    assert!(EDGE_CHAT_TXT.contains("\r\n"));
}

#[test]
fn a_run_of_no_break_spaces_keeps_its_gap() {
    let body = landed("<p>Total:<span>\u{a0}\u{a0}\u{a0}</span>42</p>");
    assert_eq!(body, "Total:   42");
}

#[test]
fn a_leading_run_of_no_break_spaces_at_a_line_start_is_kept() {
    let body = landed("<p>uno</p><p>\u{a0}\u{a0}\u{a0}\u{a0}dos\u{a0}\u{a0}tres</p>");
    assert!(
        body.contains("\u{a0}\u{a0}\u{a0}\u{a0}dos  tres"),
        "{body:?}"
    );
}

#[test]
fn a_rule_between_typed_markdown_lines_stays_markdown() {
    assert_eq!(
        landed("<div># T</div><hr><div>- a</div><div>- b</div>"),
        "# T\n\n---\n\n- a\n- b"
    );
}

#[test]
fn a_page_with_a_rule_and_no_markdown_goes_through_the_converter() {
    let body = landed("<p>uno</p><hr><p>dos</p>");
    assert!(body.contains("---"), "{body}");
    assert!(!body.contains(BACKSLASH), "{body}");
    assert!(body.contains("uno") && body.contains("dos"), "{body}");
}

fn pipe_rows(body: &str) -> Vec<Vec<String>> {
    body.lines()
        .filter(|l| l.starts_with('|'))
        .filter(|l| {
            !l.trim_matches(|c| c == '|' || c == '-' || c == ' ')
                .is_empty()
        })
        .map(|l| {
            l.trim_matches('|')
                .replace("\\|", "\u{1}")
                .split('|')
                .map(|c| c.trim().replace('\u{1}', "\\|"))
                .collect()
        })
        .collect()
}

#[test]
fn mac_excel_html_lands_as_one_pipe_table_with_its_header_first() {
    let body = landed(MAC_EXCEL_HTML);
    let rows = pipe_rows(&body);
    assert_eq!(rows.len(), 5, "{body}");
    let header: Vec<&str> = rows[0]
        .iter()
        .map(|c| c.split(" {").next().unwrap())
        .collect();
    assert_eq!(header, ["Producto", "Cantidad", "Precio", "Nota"], "{body}");
    assert_eq!(
        body.lines().filter(|l| l.contains("---")).count(),
        1,
        "{body}"
    );
    assert_eq!(rows[1][0], "Manzanas");
    assert_eq!(rows[2][0], "Peras");
}

#[test]
fn mac_excel_html_escapes_the_bar_and_keeps_the_accents() {
    let body = landed(MAC_EXCEL_HTML);
    assert!(body.contains(r"con \| barra"), "{body}");
    assert!(body.contains("Ñandú «raro»"), "{body}");
    assert!(body.contains("ácida"), "{body}");
    assert!(!body.contains('\u{a0}'), "{body:?}");
}

#[test]
fn mac_excel_html_keeps_the_total_row_width_with_its_amount_under_precio() {
    let body = landed(MAC_EXCEL_HTML);
    let rows = pipe_rows(&body);
    let total = rows.last().unwrap();
    assert_eq!(total.len(), 4, "{body}");
    assert_eq!(total[0], "Total");
    assert_eq!(total[2], "5600,5", "{body}");
    assert_eq!(total[3], "");
}

#[test]
fn mac_word_html_keeps_bold_and_italic() {
    let body = landed(MAC_WORD_HTML);
    assert!(body.contains("Informe de prueba"), "{body}");
    assert!(body.contains("**negrita**"), "{body}");
    assert!(body.contains("*cursiva*"), "{body}");
    assert!(!body.contains("mso-"), "{body}");
}

#[test]
fn mac_word_html_nests_the_bullet_list_three_levels() {
    let body = landed(MAC_WORD_HTML);
    let indent = |text: &str| {
        let line = lines(&body)
            .into_iter()
            .find(|l| l.trim_start().starts_with("- ") && l.ends_with(text))
            .unwrap_or_else(|| panic!("bullet {text:?} missing in:\n{body}"));
        line.len() - line.trim_start().len()
    };
    let top = indent("Uno");
    let second = indent("Uno punto uno");
    let third = indent("Tercer nivel");
    assert_eq!(top, 0, "{body}");
    assert!(second > top && third > second, "{body}");
    assert_eq!(indent("Uno punto dos"), second, "{body}");
    assert_eq!(indent("Dos"), top, "{body}");
    in_order(
        &body,
        &[
            "- Uno",
            "Uno punto uno",
            "Tercer nivel",
            "Uno punto dos",
            "- Dos",
        ],
    );
}

#[test]
fn mac_word_html_lands_its_table_as_a_pipe_table_with_the_header_first() {
    let body = landed(MAC_WORD_HTML);
    let rows = pipe_rows(&body);
    assert_eq!(rows.len(), 3, "{body}");
    let header: Vec<&str> = rows[0]
        .iter()
        .map(|c| c.split(" {").next().unwrap())
        .collect();
    assert_eq!(header, ["Nombre", "Ciudad", "Edad"], "{body}");
    assert_eq!(rows[1], ["Ana", "Concepción", "34"]);
    assert_eq!(rows[2], ["Luis", "Valparaíso", "41"]);
}

#[test]
fn mac_word_html_keeps_the_lettered_sublist_inside_the_numbered_list() {
    let body = landed(MAC_WORD_HTML);
    let all = lines(&body);
    let first = position(&body, "1. Primero");
    let a = all
        .iter()
        .position(|l| l.trim() == "a. Primero a")
        .expect(&body);
    let b = all
        .iter()
        .position(|l| l.trim() == "b. Primero b")
        .expect(&body);
    let second = position(&body, "2. Segundo");
    assert!(first < a && a < b && b < second, "{body}");
    assert!(all[a].starts_with("   a."), "{body}");
    assert!(all[b].starts_with("   b."), "{body}");
    assert!(
        all[first + 1..second]
            .iter()
            .all(|l| l.is_empty() || l.starts_with("   ")),
        "{body}"
    );
}
