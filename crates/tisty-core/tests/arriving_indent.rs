use tisty_core::arriving::from_text;

const PYTHON: &str = "def instalar(servicio):\n    for paso in [\"descargar\", \"verificar\"]:\n        if paso == \"verificar\":\n\t\tprint(f\"{servicio}: ok\")\n    return {\"ok\": True}\n\n\nclass Faro:\n    puerto = 8000\n";

fn fenced(lang: &str, code: &str) -> Option<String> {
    Some(format!("```{lang}\n{}\n```", code.trim_end_matches('\n')))
}

#[test]
fn python_pasted_as_plain_text_keeps_every_indent_and_blank_line() {
    assert_eq!(from_text(PYTHON), fenced("python", PYTHON));
}

#[test]
fn python_pasted_with_windows_line_ends_keeps_its_indent_and_comes_out_with_plain_ones() {
    let crlf = PYTHON.replace('\n', "\r\n");
    assert_eq!(from_text(&crlf), fenced("python", PYTHON));
}

#[test]
fn python_whose_body_is_only_assignments_is_code() {
    let said = "def f(a):\n    x = 1\n    y = 2\n    z = 3\n";
    assert_eq!(from_text(said), fenced("python", said));
}

#[test]
fn yaml_with_indented_lists_is_a_block_without_a_language() {
    let said = "services:\n  web:\n    image: nginx\n    ports:\n      - 80\n      - 443\n  db:\n    image: pg\n";
    assert_eq!(from_text(said), fenced("", said));
}

#[test]
fn yaml_with_a_comment_at_the_margin_first_is_a_block_without_a_language() {
    let said = "# comment\nservices:\n  web:\n    image: nginx\n    ports:\n      - 80\n  db:\n    image: pg\n";
    assert_eq!(from_text(said), fenced("", said));
}

#[test]
fn yaml_with_an_indented_comment_is_a_block_without_a_language() {
    let said = "services:\n  web:\n    image: nginx\n    # comment\n    ports:\n      - 80\n  db:\n    image: pg\n";
    assert_eq!(from_text(said), fenced("", said));
}

#[test]
fn a_makefile_keeps_its_tabs_inside_a_block() {
    let said =
        "CC = gcc\n\nbuild:\n\t$(CC) -o app main.c\n\t./app --check\n\nclean:\n\trm -f app\n";
    assert_eq!(from_text(said), fenced("", said));
}

#[test]
fn a_key_with_an_indented_list_of_words_stays_as_it_was() {
    assert_eq!(from_text("Ingredientes:\n  - harina\n  - azúcar\n"), None);
}

#[test]
fn a_nested_markdown_list_stays_as_it_was() {
    assert_eq!(from_text("- Compras:\n  - leche\n  - pan\n"), None);
}

#[test]
fn a_letter_with_indented_paragraphs_stays_as_it_was() {
    let said = "Querida Ana:\n    Te escribo desde casa para contarte lo que pasó.\n    Nos vemos el lunes en la oficina, como siempre.\n";
    assert_eq!(from_text(said), None);
}

#[test]
fn prose_without_indent_stays_as_it_was() {
    assert_eq!(
        from_text("Hola a todos.\nHoy fue un buen dia.\nNos vemos pronto.\n"),
        None
    );
}

#[test]
fn markdown_at_the_margin_with_indented_lines_under_a_key_stays_as_it_was() {
    assert_eq!(from_text("# Título\n\nAlgo:\n    uno\n    dos\n"), None);
}

#[test]
fn braced_javascript_still_comes_out_as_a_block() {
    let said = "function f(a) {\n  if (a) {\n    return 1;\n  }\n  return 2;\n}\n";
    assert_eq!(from_text(said), fenced("javascript", said));
}

#[test]
fn braced_rust_still_comes_out_as_a_block() {
    let said = "fn main() {\n    let a = 1;\n    println!(\"{}\", a);\n}\n";
    assert_eq!(from_text(said), fenced("rust", said));
}

#[test]
fn yaml_with_a_margin_comment_between_set_in_keys_keeps_its_indent() {
    let yaml = "services:\n  web:\n    image: nginx\n    ports:\n      - 80\n      - 443\n# comment\n  db:\n    image: pg\n";
    assert_eq!(
        tisty_core::arriving::from_text(yaml).as_deref(),
        Some(
            "```\nservices:\n  web:\n    image: nginx\n    ports:\n      - 80\n      - 443\n# comment\n  db:\n    image: pg\n```"
        )
    );
}

#[test]
fn an_indented_letter_with_a_keyword_in_it_stays_prose() {
    let letter = "Hola equipo:\n    Recuerden que el import de datos (CSV) corre mañana.\n    Gracias por la paciencia de todos.\n";
    assert_eq!(tisty_core::arriving::from_text(letter), None);
}

#[test]
fn yaml_whose_value_reads_like_a_sentence_keeps_its_indent() {
    let yaml = "app:\n  name: tisty\n  description: A local workspace for tasks and documents.\n";
    assert_eq!(
        tisty_core::arriving::from_text(yaml).as_deref(),
        Some(
            "```\napp:\n  name: tisty\n  description: A local workspace for tasks and documents.\n```"
        )
    );
}

#[test]
fn a_markdown_fence_or_quote_set_in_under_a_label_is_not_fenced_again() {
    for markdown in [
        "Ejemplo:\n   ```\n   npm install\n   npm test\n   ```\n",
        "Ella dijo:\n   > primero\n   > después\n",
        "Tabla:\n  | a | b |\n  |---|---|\n  | 1 | 2 |\n",
    ] {
        let out = tisty_core::arriving::from_text(markdown).unwrap_or_default();
        assert!(!out.starts_with("```"), "{markdown:?} -> {out:?}");
    }
}

#[test]
fn a_markdown_list_of_labelled_items_stays_a_list() {
    assert_eq!(
        tisty_core::arriving::from_text("Reunión:\n  - Hora: 10\n  - Lugar: sala 3\n"),
        None
    );
}

#[test]
fn a_python_body_that_opens_on_a_worded_comment_keeps_its_indent() {
    let code = "def total(items):\n    # Compute the total of all the items.\n    acc = 0\n    acc = acc + 1\n    out = acc\n";
    assert_eq!(
        tisty_core::arriving::from_text(code).as_deref(),
        Some(
            "```python\ndef total(items):\n    # Compute the total of all the items.\n    acc = 0\n    acc = acc + 1\n    out = acc\n```"
        )
    );
}
