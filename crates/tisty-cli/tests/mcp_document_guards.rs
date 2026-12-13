use std::io::Write;
use std::process::{Command, Stdio};

use serde_json::{Value, json};
use tempfile::TempDir;

mod person;

fn said(answer: &Value) -> String {
    answer["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_else(|| panic!("{answer}"))
        .to_string()
}

fn refused(answer: &Value) -> bool {
    answer["result"]["isError"] == true
}

fn kept(answer: &Value) -> &Value {
    &answer["result"]["structuredContent"]
}

const SHOPPING: &str = "# Compras

## Despensa

| Producto | Precio {money CLP sum} | Llegó {date} | Listo {check} |
| --- | --- | --- | --- |
| Arroz | 1290 | 2026-10-01 | [x] |
| Aceite | 4590 | 2026-10-03 | [ ] |
| Café | 7990 |  | [ ] |
";

fn long_body(chars: usize) -> String {
    let mut body = String::from("Informe largo\n\n");
    let mut n = 0;
    while body.chars().count() < chars {
        n += 1;
        body.push_str(&format!(
            "Linea numero {n} con palabras que rellenan el espacio.\n\n"
        ));
    }
    body
}

struct Served {
    home: TempDir,
}

impl Served {
    fn new() -> Self {
        let served = Self {
            home: tempfile::tempdir().unwrap(),
        };
        let person = served.person();
        person.begins("algo mio");
        person.lets_the_agent_in();
        served
    }

    fn person(&self) -> person::Person {
        person::Person::at(self.home.path())
    }

    fn call(&self, name: &str, args: Value) -> Value {
        let root = self.home.path();
        let asked = json!({
            "jsonrpc": "2.0", "id": 1, "method": "tools/call",
            "params": { "name": name, "arguments": args },
        })
        .to_string();
        let mut child = Command::new(env!("CARGO_BIN_EXE_tisty"))
            .env("TISTY_DATA", root.join("data"))
            .env("TISTY_CONFIG", root.join("config"))
            .env("TISTY_CACHE", root.join("cache"))
            .env("TZ", "America/Santiago")
            .env("NO_COLOR", "1")
            .env("LANG", "en_US.UTF-8")
            .env_remove("LC_ALL")
            .arg("mcp")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        writeln!(child.stdin.take().unwrap(), "{asked}").unwrap();
        let out = child.wait_with_output().unwrap();
        serde_json::from_str(String::from_utf8_lossy(&out.stdout).trim()).unwrap()
    }

    /// Calls as a named MCP client: the greeting and the call share one session.
    fn call_as(&self, client: &str, name: &str, args: Value) -> Value {
        let root = self.home.path();
        let hello = json!({
            "jsonrpc": "2.0", "id": 1, "method": "initialize",
            "params": { "protocolVersion": "2025-06-18", "capabilities": {},
                        "clientInfo": { "name": client, "version": "1" } },
        })
        .to_string();
        let asked = json!({
            "jsonrpc": "2.0", "id": 2, "method": "tools/call",
            "params": { "name": name, "arguments": args },
        })
        .to_string();
        let mut child = Command::new(env!("CARGO_BIN_EXE_tisty"))
            .env("TISTY_DATA", root.join("data"))
            .env("TISTY_CONFIG", root.join("config"))
            .env("TISTY_CACHE", root.join("cache"))
            .env("TZ", "America/Santiago")
            .env("NO_COLOR", "1")
            .env("LANG", "en_US.UTF-8")
            .env_remove("LC_ALL")
            .arg("mcp")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        writeln!(child.stdin.take().unwrap(), "{hello}\n{asked}").unwrap();
        let out = child.wait_with_output().unwrap();
        String::from_utf8_lossy(&out.stdout)
            .lines()
            .filter_map(|line| serde_json::from_str::<Value>(line).ok())
            .find(|one| one["id"] == 2)
            .unwrap()
    }

    fn print_of(&self, doc: &str) -> String {
        self.call("workspace_read", json!({ "doc": doc }))["result"]["structuredContent"]["print"]
            .as_str()
            .unwrap()
            .to_string()
    }

    fn wrote(&self, body: &str) -> String {
        let made = self.call("doc_create", json!({ "body": body }));
        made["result"]["structuredContent"]["doc"]
            .as_str()
            .unwrap_or_else(|| panic!("{made}"))
            .to_string()
    }

    fn body(&self, doc: &str) -> String {
        self.call("workspace_read", json!({ "doc": doc }))["result"]["structuredContent"]["body"]
            .as_str()
            .unwrap()
            .to_string()
    }
}

// influencer L107-L109: two items added under the last heading came out with a blank line between.
#[test]
fn items_added_under_a_heading_one_after_another_stay_one_list() {
    let served = Served::new();
    let doc = served.wrote(
        "Respuestas a comentarios\n\n## Plantillas\n- Pregunta de precio\n- Crítica\n\n## Diario\n",
    );
    for item in ["- 2026-12-17 YouTube: 12", "- 2026-12-17 TikTok: 40"] {
        let done = served.call(
            "doc_edit",
            json!({ "mode": "append", "doc": &doc, "under": "Diario", "content": item }),
        );
        assert!(done["result"]["isError"] != true, "{done}");
    }
    let body = served.body(&doc);
    assert!(
        body.contains("- 2026-12-17 YouTube: 12\n- 2026-12-17 TikTok: 40"),
        "{body:?}"
    );
}

// dev-qa-tl L10: the text of doc_create must carry the print for a client that reads only the text.
#[test]
fn a_created_document_s_text_ends_with_the_short_print() {
    let served = Served::new();
    let made = served.call("doc_create", json!({ "body": "Nota\n\nuno\n" }));
    let print = kept(&made)["print"].as_str().unwrap();
    let text = said(&made);
    assert!(
        text.trim_end()
            .ends_with(&format!("(print: {})", &print[..12])),
        "{text}"
    );
}

// arquitecto L10, L56; dev-qa-tl L46; influencer L30-L31: the card in text carries print and each section's place.
#[test]
fn the_card_text_carries_the_print_and_where_each_section_is() {
    let served = Served::new();
    let doc = served.wrote("Titulo\n\n## Resumen\n\nviejo\n\n## Siguiente\n\nmas\n");
    let card = served.call("workspace_read", json!({ "doc": &doc, "view": "card" }));
    let text = said(&card);
    let print = kept(&card)["print"].as_str().unwrap();
    assert!(text.contains(&format!("print: {}", &print[..12])), "{text}");
    assert!(text.contains("Resumen (at 0)"), "{text}");
    assert!(text.contains("Siguiente (at 1)"), "{text}");
}

// arquitecto L14: an echoed patch says in the text the lines as they read now.
#[test]
fn a_patch_with_echo_says_in_the_text_the_lines_as_they_read_now() {
    let served = Served::new();
    let doc = served.wrote("Nota\n\nprimera linea\nsegunda linea\ntercera linea\n");
    let done = served.call(
        "doc_edit",
        json!({ "mode": "patch", "doc": &doc, "old": "segunda linea", "content": "segunda cambiada", "echo": true }),
    );
    assert!(!refused(&done), "{done}");
    let text = said(&done);
    let at = text.find("Lines ").unwrap_or_else(|| panic!("{text}"));
    let tail = &text[at..];
    assert!(tail.contains(" as they read now:"), "{text}");
    assert!(tail.contains("segunda cambiada"), "{text}");
}

// arquitecto L25: a table edit says the print and the columns in the text.
#[test]
fn a_table_edit_text_carries_the_print_and_its_columns() {
    let served = Served::new();
    let doc = served.wrote(SHOPPING);
    for args in [
        json!({ "action": "set", "doc": &doc, "row": "Arroz", "column": "Precio", "value": "1500" }),
        json!({ "action": "add_row", "doc": &doc, "values": { "Producto": "Sal" } }),
    ] {
        let done = served.call("doc_edit_table", args);
        assert!(!refused(&done), "{done}");
        let text = said(&done);
        let print = kept(&done)["print"].as_str().unwrap();
        assert!(text.contains(&format!("print: {}", &print[..12])), "{text}");
        assert!(text.contains("Its columns: "), "{text}");
        assert!(text.contains("Producto"), "{text}");
    }
}

// dev-qa-tl L87: the versions view lists each version in the text.
#[test]
fn the_versions_text_lists_each_version_by_its_id() {
    let served = Served::new();
    let doc = served.wrote("# Acta\n\nUno, como lo dejo el asistente.\n");
    served
        .person()
        .rewrites_doc(&doc, "# Acta\n\nDos, como lo dejo la persona.\n");
    let done = served.call_as(
        "claude-code",
        "doc_edit",
        json!({ "mode": "patch", "doc": &doc, "old": "Dos, como lo dejo la persona.", "content": "Tres, otra vez el asistente." }),
    );
    assert!(!refused(&done), "{done}");
    let listed = served.call_as(
        "claude-code",
        "workspace_read",
        json!({ "doc": &doc, "view": "versions" }),
    );
    let rows = kept(&listed)["versions"].as_array().unwrap();
    assert!(!rows.is_empty(), "{listed}");
    let text = said(&listed);
    for row in rows {
        let id = row["version"].as_str().unwrap();
        assert_eq!(id.len(), 12, "{row}");
        assert!(text.contains(&format!("- {id}: ")), "{text}");
    }
}

// arquitecto L142-L143: a note's id is in the answer, and a later note replaces it by that id.
#[test]
fn a_note_s_id_is_in_the_text_and_a_second_note_replaces_it() {
    let served = Served::new();
    let made = served.call(
        "task_create",
        json!({ "for": "agent", "title": "Probar notas" }),
    );
    let task = kept(&made)["id"].as_str().unwrap().to_string();
    let first = served.call(
        "task_note",
        json!({ "action": "add", "task": &task, "body": "Decidido: A." }),
    );
    assert!(!refused(&first), "{first}");
    let note = kept(&first)["note"]
        .as_str()
        .unwrap_or_else(|| panic!("{first}"));
    assert!(
        said(&first).contains(&format!("note: {note}")),
        "{}",
        said(&first)
    );
    let second = served.call(
        "task_note",
        json!({ "action": "add", "task": &task, "body": "Decidido: B.", "replaces": note }),
    );
    assert!(!refused(&second), "{second}");
}

// arquitecto L113: a 12-hex prefix of the print stands for it; anything else does not.
#[test]
fn a_twelve_character_print_prefix_is_accepted_and_a_wrong_one_is_not() {
    let served = Served::new();
    let doc = served.wrote("Nota\n\nuno\n");
    let print = served.print_of(&doc);
    let short = &print[..12];

    let same = served.call("workspace_read", json!({ "doc": &doc, "print": short }));
    assert!(kept(&same).get("body").is_none(), "{same}");
    for wrong in ["nope", "000000000000"] {
        let read = served.call("workspace_read", json!({ "doc": &doc, "print": wrong }));
        assert!(kept(&read)["body"].is_string(), "{read}");
    }

    let bad = served.call(
        "doc_edit",
        json!({ "mode": "rewrite", "doc": &doc, "print": "000000000000", "content": "Nota\n\ndos\n" }),
    );
    assert!(refused(&bad), "{bad}");
    assert_eq!(served.body(&doc), "Nota\n\nuno\n");

    let done = served.call(
        "doc_edit",
        json!({ "mode": "rewrite", "doc": &doc, "print": short, "content": "Nota\n\ndos\n" }),
    );
    assert!(!refused(&done), "{done}");
    assert_eq!(served.body(&doc), "Nota\n\ndos\n");
}

// arquitecto L74-L76: a rewrite that drops most of the text is refused and points to compact.
#[test]
fn a_rewrite_that_drops_most_of_a_long_document_is_refused_naming_compact() {
    let served = Served::new();
    let long = long_body(2200);
    let doc = served.wrote(&long);
    let before = served.body(&doc);
    let print = served.print_of(&doc);
    let short = "Informe\n\nResumen de unas pocas palabras, nada mas que eso.\n";
    let done = served.call(
        "doc_edit",
        json!({ "mode": "rewrite", "doc": &doc, "print": print, "content": short }),
    );
    assert!(refused(&done), "{done}");
    assert!(said(&done).contains("compact"), "{}", said(&done));
    assert_eq!(served.body(&doc), before);
}

// arquitecto L74-L76: a rewrite that loses a link is refused too.
#[test]
fn a_rewrite_that_drops_a_link_is_refused() {
    let served = Served::new();
    let other = served.wrote("Otra\n\ncosa\n");
    for (title, link) in [
        ("Primera", "[x](https://example.com)".to_string()),
        ("Segunda", format!("[otra](tisty:doc/{other})")),
    ] {
        let was = format!("{title}\n\nver {link} para mas.\n");
        let doc = served.wrote(&was);
        let print = served.print_of(&doc);
        let done = served.call(
            "doc_edit",
            json!({ "mode": "rewrite", "doc": &doc, "print": print, "content": format!("{title}\n\nver para mas.\n") }),
        );
        assert!(refused(&done), "{link}: {done}");
        assert_eq!(served.body(&doc), was);
    }
}

// arquitecto L74-L76: a small loss, or keeping half, still rewrites.
#[test]
fn a_rewrite_that_loses_little_or_keeps_half_still_works() {
    let served = Served::new();
    let small = served.wrote("Nota\n\nuna cosa larga de decir aqui\n");
    let done = served.call(
        "doc_edit",
        json!({ "mode": "rewrite", "doc": &small, "print": served.print_of(&small), "content": "Nota\n\nbreve\n" }),
    );
    assert!(!refused(&done), "{done}");

    let long = long_body(2000);
    let doc = served.wrote(&long);
    let cut = &long[..long.len() * 6 / 10];
    let cut = cut.rfind("\n\n").map_or(cut, |at| &cut[..at]).to_string() + "\n";
    let done = served.call(
        "doc_edit",
        json!({ "mode": "rewrite", "doc": &doc, "print": served.print_of(&doc), "content": cut }),
    );
    assert!(!refused(&done), "{done}");
}

// dev-qa-tl L82-L86: the refusal does not say to copy character for character, and names who wrote since.
#[test]
fn a_missed_patch_names_who_wrote_the_line_since_the_agent_s_last_write() {
    let served = Served::new();
    let doc = served.wrote("Nota\n\nprimera linea\nsegunda linea\n");
    let other = served.call_as(
        "codex",
        "doc_edit",
        json!({ "mode": "patch", "doc": &doc, "old": "segunda linea", "content": "segunda de codex" }),
    );
    assert!(!refused(&other), "{other}");

    let missed = served.call(
        "doc_edit",
        json!({ "mode": "patch", "doc": &doc, "old": "segunda linea", "content": "otra" }),
    );
    assert!(refused(&missed), "{missed}");
    let text = said(&missed);
    assert!(!text.contains("Copy it character for character"), "{text}");
    assert!(text.contains("codex"), "{text}");
    assert!(text.contains("Read it again"), "{text}");
}

// dev-qa-tl L82-L86: the same when the person wrote it.
#[test]
fn a_missed_patch_names_the_person_when_they_wrote_after_the_agent() {
    let served = Served::new();
    let doc = served.wrote("Nota\n\nprimera linea\nsegunda linea\n");
    served
        .person()
        .rewrites_doc(&doc, "Nota\n\nprimera linea\nsegunda de la persona\n");
    let missed = served.call(
        "doc_edit",
        json!({ "mode": "patch", "doc": &doc, "old": "segunda linea", "content": "otra" }),
    );
    assert!(refused(&missed), "{missed}");
    let text = said(&missed);
    assert!(!text.contains("Copy it character for character"), "{text}");
    assert!(
        text.contains("The last to write in") && text.contains("was the person"),
        "an agent's write from another session is not this one's last write: {text}"
    );
    assert!(text.contains("Read it again"), "{text}");
}

// dev-qa-tl L82-L86: when the nearest line is a table row, the refusal points to doc_edit_table.
#[test]
fn a_missed_patch_near_a_table_row_names_doc_edit_table() {
    let served = Served::new();
    let doc = served.wrote(SHOPPING);
    let missed = served.call(
        "doc_edit",
        json!({ "mode": "patch", "doc": &doc, "old": "| Arroz | 1290 | 2026-10-01 | [y] |", "content": "| Arroz | 1 | 2026-10-01 | [x] |" }),
    );
    assert!(refused(&missed), "{missed}");
    let text = said(&missed);
    assert!(text.contains("doc_edit_table"), "{text}");
    assert!(!text.contains("Copy it character for character"), "{text}");
}

// dev-qa-tl L85-L86, estudiante L110: a patch inside a table is refused, naming doc_edit_table.
#[test]
fn a_patch_on_a_row_or_a_cell_of_a_table_is_refused_naming_doc_edit_table() {
    let served = Served::new();
    let doc = served.wrote(SHOPPING);
    for old in ["| Aceite | 4590 | 2026-10-03 | [ ] |", "4590"] {
        let done = served.call(
            "doc_edit",
            json!({ "mode": "patch", "doc": &doc, "old": old, "content": "| Aceite | 1 | 2026-10-03 | [ ] |" }),
        );
        assert!(refused(&done), "{old}: {done}");
        assert!(said(&done).contains("doc_edit_table"), "{}", said(&done));
        assert_eq!(served.body(&doc), SHOPPING);
    }
}

// dev-qa-tl L85-L86: naming the whole table still patches it.
#[test]
fn a_patch_that_names_the_whole_table_still_works() {
    let served = Served::new();
    let doc = served.wrote(SHOPPING);
    let start = SHOPPING.find("| Producto").unwrap();
    let table = SHOPPING[start..].trim_end();
    let new = table.replace("4590", "1111");
    let done = served.call(
        "doc_edit",
        json!({ "mode": "patch", "doc": &doc, "old": table, "content": new }),
    );
    assert!(!refused(&done), "{done}");
    assert!(served.body(&doc).contains("1111"));
}

// arquitecto L46, L50: a section patch keeps the heading when the content has none.
#[test]
fn a_section_patch_keeps_its_heading_and_what_follows() {
    let served = Served::new();
    let doc = served.wrote("Title\n\n## Resumen\n\nold text\n\n## Next\n\nmore\n");
    let card = served.call("workspace_read", json!({ "doc": &doc, "view": "card" }));
    let print = kept(&card)["print"].as_str().unwrap().to_string();
    let text = said(&card);
    let at: u64 = text
        .split("Resumen (at ")
        .nth(1)
        .and_then(|rest| rest.split(')').next())
        .and_then(|n| n.parse().ok())
        .unwrap_or_else(|| panic!("{text}"));
    let done = served.call(
        "doc_edit",
        json!({ "mode": "patch", "doc": &doc, "section": at, "print": print, "content": "new text" }),
    );
    assert!(!refused(&done), "{done}");
    assert_eq!(
        served.body(&doc),
        "Title\n\n## Resumen\n\nnew text\n\n## Next\n\nmore\n"
    );
}

// arquitecto L46, L50: content that opens with a heading replaces the old heading.
#[test]
fn a_section_patch_that_brings_its_own_heading_does_not_double_it() {
    let served = Served::new();
    let doc = served.wrote("Title\n\n## Resumen\n\nold text\n\n## Next\n\nmore\n");
    let print = served.print_of(&doc);
    let done = served.call(
        "doc_edit",
        json!({ "mode": "patch", "doc": &doc, "section": 0, "print": print, "content": "## Resumen nuevo\n\nnew text\n" }),
    );
    assert!(!refused(&done), "{done}");
    let body = served.body(&doc);
    assert!(body.contains("## Resumen nuevo\n\nnew text"), "{body:?}");
    assert!(!body.contains("## Resumen\n"), "{body:?}");
    assert!(body.contains("## Next\n\nmore"), "{body:?}");
}

// arquitecto L46: a deeper heading in the content goes under the section's own, never in its place.
#[test]
fn a_section_patch_that_opens_with_a_deeper_heading_keeps_the_section_s_own() {
    let served = Served::new();
    let doc = served.wrote("Title\n\n## Resumen\n\nold text\n\n## Next\n\nmore\n");
    let print = served.print_of(&doc);
    let done = served.call(
        "doc_edit",
        json!({ "mode": "patch", "doc": &doc, "section": 0, "print": print, "content": "### Detalle\n\nnew text\n" }),
    );
    assert!(!refused(&done), "{done}");
    let body = served.body(&doc);
    assert!(
        body.contains("## Resumen\n\n### Detalle\n\nnew text"),
        "{body:?}"
    );
    assert!(body.contains("## Next\n\nmore"), "{body:?}");
}

// arquitecto L76; estudiante L109; influencer L97; dev-qa-tl L89: restore says it went back.
#[test]
fn a_restore_says_what_it_went_back_to() {
    let served = Served::new();
    let doc = served.wrote("Nota\n\nuno\n");
    let done = served.call(
        "doc_edit",
        json!({ "mode": "patch", "doc": &doc, "old": "uno", "content": "dos" }),
    );
    assert!(!refused(&done), "{done}");
    let back = served.call("doc_edit", json!({ "mode": "restore", "doc": &doc }));
    assert!(!refused(&back), "{back}");
    let text = said(&back);
    assert!(text.starts_with("Went back to"), "{text}");
    assert!(!text.contains("again, whole"), "{text}");
    assert_eq!(served.body(&doc), "Nota\n\nuno\n");
}

// influencer L107-L109: a paragraph under a heading still gets its blank line.
#[test]
fn a_paragraph_appended_under_a_heading_keeps_its_blank_line() {
    let served = Served::new();
    let doc =
        served.wrote("# Acta\n\n## El riego\n\nqueda para mayo.\n\n## El porton\n\npara abril.\n");
    let done = served.call(
        "doc_edit",
        json!({ "mode": "append", "doc": &doc, "under": "El riego", "content": "Lo vio Ana." }),
    );
    assert!(!refused(&done), "{done}");
    assert_eq!(
        served.body(&doc),
        "# Acta\n\n## El riego\n\nqueda para mayo.\n\nLo vio Ana.\n\n## El porton\n\npara abril.\n"
    );
}

// hogar L117: a missing file in a reachable folder says there is no file, without a verbatim prefix.
#[test]
fn attaching_a_missing_file_says_there_is_no_file_there() {
    let served = Served::new();
    let doc = served.wrote("Nota\n\nuno\n");
    let missing = std::env::temp_dir().join("tisty-guards-no-such-file.pdf");
    let done = served.call(
        "file_transfer",
        json!({ "action": "attach", "doc": &doc, "path": missing.to_string_lossy() }),
    );
    assert!(refused(&done), "{done}");
    let text = said(&done);
    assert!(text.contains("no file"), "{text}");
    assert!(!text.contains(r"\\?\"), "{text}");
}

// hogar L117: a folder outside the reachable ones keeps the old refusal.
#[test]
fn attaching_from_an_unreachable_folder_keeps_the_old_refusal() {
    let served = Served::new();
    let doc = served.wrote("Nota\n\nuno\n");
    let outside =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tisty-nowhere-guards/x.pdf");
    let done = served.call(
        "file_transfer",
        json!({ "action": "attach", "doc": &doc, "path": outside.to_str().unwrap() }),
    );
    assert!(refused(&done), "{done}");
    let text = said(&done);
    assert!(text.contains("not somewhere an assistant may"), "{text}");
    assert!(!text.contains("no file"), "{text}");
}

// influencer L73-L74, freelance L189: a column is named with its type as it is listed.
#[test]
fn a_column_named_with_its_type_is_found() {
    let served = Served::new();
    let doc = served.wrote(SHOPPING);
    let set = served.call(
        "doc_edit_table",
        json!({ "action": "set", "doc": &doc, "row": "Arroz", "column": "Precio {money CLP sum}", "value": "1500" }),
    );
    assert!(!refused(&set), "{set}");
    assert!(served.body(&doc).contains("1500"));
    let gone = served.call(
        "doc_edit_table",
        json!({ "action": "remove_column", "doc": &doc, "column": "Llegó {date}" }),
    );
    assert!(!refused(&gone), "{gone}");
    assert!(!served.body(&doc).contains("Llegó"));
}

fn imported(served: &Served, file: &str, text: &str, title: Option<&str>) -> String {
    let dir = tempfile::tempdir_in(std::env::temp_dir()).unwrap();
    let at = dir.path().join(file);
    std::fs::write(&at, text).unwrap();
    let mut args = json!({ "action": "import_doc", "path": at.to_string_lossy() });
    if let Some(title) = title {
        args["title"] = json!(title);
    }
    let done = served.call("file_transfer", args);
    assert!(!refused(&done), "{done}");
    let doc = kept(&done)["doc"]
        .as_str()
        .unwrap_or_else(|| panic!("{done}"))
        .to_string();
    let read = served.call("workspace_read", json!({ "doc": &doc }));
    kept(&read)["title"]
        .as_str()
        .unwrap_or_else(|| panic!("{read}"))
        .to_string()
}

// estudiante L88, arquitecto L120: an imported file's first line names it, not the file.
#[test]
fn an_imported_file_takes_its_title_from_its_first_line() {
    let served = Served::new();
    let title = imported(
        &served,
        "nombre-de-archivo.md",
        "Resumen de Historia\n\nTexto.\n",
        None,
    );
    assert_eq!(title, "Resumen de Historia");
}

// estudiante L88, arquitecto L120: a title given wins over the first line.
#[test]
fn an_imported_file_s_given_title_wins() {
    let served = Served::new();
    let title = imported(
        &served,
        "nombre-de-archivo.md",
        "Resumen de Historia\n\nTexto.\n",
        Some("Otro titulo"),
    );
    assert_eq!(title, "Otro titulo");
}

fn shown_to_the_person(text: &str) -> usize {
    text.matches("To show the person").count()
}

// hogar L40: doc_create names the document for the person, before the print line that stays last.
#[test]
fn a_created_document_s_text_links_it_for_the_person_before_the_print() {
    let served = Served::new();
    let made = served.call("doc_create", json!({ "body": "Lista del hogar\n\nuno\n" }));
    let doc = kept(&made)["doc"].as_str().unwrap();
    let text = said(&made);
    let link = text
        .find("To show the person: [Lista del hogar](tisty://doc")
        .unwrap_or_else(|| panic!("{text}"));
    assert!(text.contains(&format!("?id={doc})")), "{text}");
    let print = text.find("(print: ").unwrap_or_else(|| panic!("{text}"));
    assert!(link < print, "{text}");
    assert!(text.trim_end().ends_with(')'), "{text}");
    assert!(text[print..].starts_with("(print: "), "{text}");
}

// hogar L4: task_create for the person carries the task link.
#[test]
fn a_task_created_for_the_person_is_linked_in_the_text() {
    let served = Served::new();
    let made = served.call(
        "task_create",
        json!({ "title": "Pagar la luz", "for": "person" }),
    );
    assert!(!refused(&made), "{made}");
    let id = kept(&made)["id"].as_str().unwrap();
    let text = said(&made);
    assert!(
        text.contains("To show the person: [Pagar la luz](tisty://task"),
        "{text}"
    );
    assert!(text.contains(&format!("?id={id})")), "{text}");
}

// hogar L4: a note's tail says the link first, then the note id.
#[test]
fn a_note_s_text_has_the_task_link_then_the_note_id() {
    let served = Served::new();
    let made = served.call(
        "task_create",
        json!({ "for": "agent", "title": "Probar enlaces" }),
    );
    let task = kept(&made)["id"].as_str().unwrap().to_string();
    let done = served.call(
        "task_note",
        json!({ "action": "add", "task": &task, "body": "Decidido: A." }),
    );
    assert!(!refused(&done), "{done}");
    let note = kept(&done)["note"].as_str().unwrap();
    let text = said(&done);
    let link = text
        .find(&format!(
            "To show the person: [Probar enlaces](tisty://task?id={task})"
        ))
        .unwrap_or_else(|| panic!("{text}"));
    let ids = text
        .find(&format!("(note: {note})"))
        .unwrap_or_else(|| panic!("{text}"));
    assert!(link < ids, "{text}");
}

// hogar L4: a task's page read by its own file name is linked as its task, not as a page file.
#[test]
fn reading_a_task_s_page_by_its_file_links_the_task() {
    let served = Served::new();
    let made = served.call(
        "task_create",
        json!({ "for": "agent", "title": "Pagina con enlace" }),
    );
    let task = kept(&made)["id"].as_str().unwrap().to_string();
    let noted = served.call(
        "doc_edit",
        json!({ "mode": "append", "doc": &task, "content": "Una linea en su pagina." }),
    );
    assert!(!refused(&noted), "{noted}");
    let index = served.call(
        "workspace_read",
        json!({ "task": &task, "fields": ["document"] }),
    );
    let file = kept(&index)["document"]["file"]
        .as_str()
        .unwrap_or_else(|| panic!("{index}"))
        .to_string();
    let read = served.call("workspace_read", json!({ "doc": &file }));
    assert!(!refused(&read), "{read}");
    let text = said(&read);
    assert!(text.contains(&format!("tisty://task?id={task})")), "{text}");
    assert!(!text.contains(&format!("tisty://doc?id={file}")), "{text}");
}

// hogar L4, L40: reading a task or a document carries the link once.
#[test]
fn reading_a_task_or_a_document_carries_the_link_once() {
    let served = Served::new();
    let made = served.call(
        "task_create",
        json!({ "for": "agent", "title": "Leer enlaces" }),
    );
    let task = kept(&made)["id"].as_str().unwrap().to_string();
    let doc = served.wrote("Documento leido\n\nuno\n");
    for args in [json!({ "task": &task }), json!({ "doc": &doc })] {
        let read = served.call("workspace_read", args);
        assert!(!refused(&read), "{read}");
        let text = said(&read);
        assert_eq!(shown_to_the_person(&text), 1, "{text}");
    }
}

// hogar L40: a table edit has no link_for_the_person, so the link is built from doc and title.
#[test]
fn a_table_edit_is_linked_from_its_doc_and_title() {
    let served = Served::new();
    let doc = served.wrote(SHOPPING);
    let done = served.call(
        "doc_edit_table",
        json!({ "action": "set", "doc": &doc, "row": "Arroz", "column": "Precio", "value": "1500" }),
    );
    assert!(!refused(&done), "{done}");
    let text = said(&done);
    assert!(
        text.contains("To show the person: [Compras](tisty://doc"),
        "{text}"
    );
    assert!(text.contains(&format!("?id={doc})")), "{text}");
}

// hogar L40: an answer whose text already holds the link does not repeat it.
#[test]
fn a_link_already_in_the_text_is_not_repeated() {
    let served = Served::new();
    let doc = served.wrote("Documento con enlace\n\nuno\n");
    let done = served.call(
        "doc_edit",
        json!({ "mode": "patch", "doc": &doc, "old": "uno", "content": "dos" }),
    );
    assert!(!refused(&done), "{done}");
    let text = said(&done);
    let link = kept(&done)["link_for_the_person"]
        .as_str()
        .unwrap_or_default();
    if !link.is_empty() {
        assert_eq!(text.matches(link).count(), 1, "{text}");
    }
    assert!(shown_to_the_person(&text) <= 1, "{text}");
}

// hogar L40: an ask stays the last words of the text, with the tail before it.
#[test]
fn an_ask_stays_last_with_the_tail_before_it() {
    let served = Served::new();
    let doc = served.wrote("# Album\n\nPhotos.\n");
    let dir = tempfile::Builder::new()
        .tempdir_in(std::env::temp_dir())
        .unwrap();
    let at = dir.path().join("IMG_2034.png");
    std::fs::write(&at, b"\x89PNG\r\n\x1a\nla foto").unwrap();
    let done = served.call(
        "file_transfer",
        json!({ "action": "attach", "doc": &doc, "path": at.to_str().unwrap() }),
    );
    assert!(!refused(&done), "{done}");
    let ask = kept(&done)["ask"]["said"]
        .as_str()
        .unwrap_or_else(|| panic!("{done}"));
    let text = said(&done);
    assert!(text.ends_with(ask), "{text}");
    let tail = text
        .find("To show the person")
        .unwrap_or_else(|| panic!("{text}"));
    assert!(tail < text.rfind(ask).unwrap(), "{text}");
}

// hogar L40: a long listing keeps no link line.
#[test]
fn a_search_by_text_carries_no_link_line() {
    let served = Served::new();
    served.wrote("Frutas del huerto\n\nmanzana y pera\n");
    let found = served.call("workspace_search", json!({ "query": "manzana" }));
    assert!(!refused(&found), "{found}");
    assert_eq!(shown_to_the_person(&said(&found)), 0, "{}", said(&found));
}

const PLANNED: &str = "Title\n\n## Plan\n\nintro\n\n### Plan de estudio\n\nlibros\n\n### Fechas\n\nmayo\n\n## Next\n\nmore\n";

fn section_patch(served: &Served, doc: &str, section: Value, content: &str, more: Value) -> Value {
    let mut args = json!({
        "mode": "patch", "doc": doc, "section": section, "content": content,
        "print": served.print_of(doc),
    });
    for (key, value) in more.as_object().into_iter().flatten() {
        args[key] = value.clone();
    }
    served.call("doc_edit", args)
}

#[test]
fn a_section_patch_that_would_take_sub_sections_out_is_refused_and_names_them() {
    let served = Served::new();
    let doc = served.wrote(PLANNED);

    let done = section_patch(&served, &doc, json!(0), "just this", json!({}));

    assert!(refused(&done), "{done}");
    let text = said(&done);
    assert!(text.contains("\"Plan de estudio\""), "{text}");
    assert!(text.contains("\"Fechas\""), "{text}");
    assert!(text.contains("even_if_shorter"), "{text}");
    assert_eq!(served.body(&doc), PLANNED);
}

#[test]
fn a_section_patch_that_takes_sub_sections_out_goes_through_with_even_if_shorter() {
    let served = Served::new();
    let doc = served.wrote(PLANNED);

    let done = section_patch(
        &served,
        &doc,
        json!(0),
        "just this",
        json!({ "even_if_shorter": true }),
    );

    assert!(!refused(&done), "{done}");
    let body = served.body(&doc);
    assert!(body.contains("## Plan\n\njust this"), "{body:?}");
    assert!(!body.contains("Plan de estudio"), "{body:?}");
    assert!(!body.contains("Fechas"), "{body:?}");
    assert!(body.contains("## Next\n\nmore"), "{body:?}");
}

#[test]
fn a_section_patch_that_brings_every_sub_heading_back_goes_through() {
    let served = Served::new();
    let doc = served.wrote(PLANNED);

    let done = section_patch(
        &served,
        &doc,
        json!(0),
        "nueva intro\n\n### Fechas\n\njunio\n\n### Plan de estudio\n\nvideos\n",
        json!({}),
    );

    assert!(!refused(&done), "{done}");
    let body = served.body(&doc);
    assert!(body.contains("nueva intro"), "{body:?}");
    assert!(body.contains("### Plan de estudio\n\nvideos"), "{body:?}");
    assert!(body.contains("### Fechas\n\njunio"), "{body:?}");
    assert!(!body.contains("libros"), "{body:?}");
    assert!(body.contains("## Next\n\nmore"), "{body:?}");
}

#[test]
fn a_deeper_sub_heading_counts_and_a_heading_line_inside_a_fence_does_not() {
    let served = Served::new();
    let deep = served.wrote("Title\n\n## Plan\n\nintro\n\n#### Detalle\n\nx\n\n## Next\n\nmore\n");
    let fenced = served
        .wrote("Cercado\n\n## Plan\n\nintro\n\n```\n### Not a heading\n```\n\n## Next\n\nmore\n");

    let dropped = section_patch(&served, &deep, json!(0), "just this", json!({}));
    let fence = section_patch(&served, &fenced, json!(0), "just this", json!({}));

    assert!(refused(&dropped), "{dropped}");
    assert!(said(&dropped).contains("\"Detalle\""), "{dropped}");
    assert!(
        served.body(&deep).contains("#### Detalle"),
        "{}",
        served.body(&deep)
    );
    assert!(!refused(&fence), "{fence}");
    assert!(served.body(&fenced).contains("## Plan\n\njust this"));
}

#[test]
fn a_section_named_by_its_title_is_patched_and_the_answer_names_it() {
    let served = Served::new();
    let doc = served.wrote("Title\n\n## Resumen\n\nold\n\n## Next\n\nmore\n");

    let done = section_patch(&served, &doc, json!("## next"), "newer", json!({}));

    assert!(!refused(&done), "{done}");
    let text = said(&done);
    assert!(
        text.contains("Changed what sits under \"Next\" (section 1, lines "),
        "{text}"
    );
    assert_eq!(kept(&done)["section"]["at"], 1, "{done}");
    assert_eq!(kept(&done)["section"]["title"], "Next", "{done}");
    assert!(kept(&done)["section"].get("was").is_none(), "{done}");
    assert_eq!(
        served.body(&doc),
        "Title\n\n## Resumen\n\nold\n\n## Next\n\nnewer\n"
    );
}

#[test]
fn a_title_two_headings_share_is_refused_listing_both_and_an_unknown_one_lists_the_outline() {
    let served = Served::new();
    let body = "Title\n\n## Notas\n\none\n\n## Otro\n\ntwo\n\n## Notas\n\nthree\n";
    let doc = served.wrote(body);

    let twice = section_patch(&served, &doc, json!("notas"), "x", json!({}));
    let none = section_patch(&served, &doc, json!("Nope"), "x", json!({}));

    assert!(refused(&twice), "{twice}");
    let text = said(&twice);
    assert!(text.contains("`at` 0"), "{text}");
    assert!(text.contains("`at` 2"), "{text}");
    assert!(refused(&none), "{none}");
    let text = said(&none);
    assert!(text.contains("Notas"), "{text}");
    assert!(text.contains("Otro"), "{text}");
    assert_eq!(served.body(&doc), body);
}

#[test]
fn a_section_sent_as_text_with_no_heading_so_titled_is_read_as_its_number() {
    let served = Served::new();
    let doc = served.wrote("Title\n\n## Resumen\n\nold\n\n## Next\n\nmore\n");

    let done = section_patch(&served, &doc, json!("1"), "newer", json!({}));

    assert!(!refused(&done), "{done}");
    assert_eq!(kept(&done)["section"]["at"], 1, "{done}");
    assert_eq!(
        served.body(&doc),
        "Title\n\n## Resumen\n\nold\n\n## Next\n\nnewer\n"
    );
}

#[test]
fn a_section_patch_that_opens_with_a_new_title_says_the_heading_was_renamed() {
    let served = Served::new();
    let doc = served.wrote("Title\n\n## Resumen\n\nold\n\n## Next\n\nmore\n");

    let done = section_patch(
        &served,
        &doc,
        json!("Resumen"),
        "## Sumario\n\nnew\n",
        json!({}),
    );

    assert!(!refused(&done), "{done}");
    let text = said(&done);
    assert!(
        text.contains("its heading renamed \"Resumen\" to \"Sumario\""),
        "{text}"
    );
    assert_eq!(kept(&done)["section"]["at"], 0, "{done}");
    assert_eq!(kept(&done)["section"]["title"], "Sumario", "{done}");
    assert_eq!(kept(&done)["section"]["was"], "Resumen", "{done}");
}
