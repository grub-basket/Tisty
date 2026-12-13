use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use serde_json::{Value, json};
use tempfile::TempDir;

mod person;

#[allow(dead_code)]
const A_PNG: &[u8] = &[
    0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44, 0x52,
];

struct Served {
    home: TempDir,
}

impl Served {
    fn new() -> Self {
        let served = Self {
            home: tempfile::tempdir().unwrap(),
        };
        served.person().begins("algo mio");
        served.person().lets_the_agent_in();
        served
    }

    fn person(&self) -> person::Person {
        person::Person::at(self.home.path())
    }

    fn connect(&self) -> Connection {
        let root = self.home.path();
        let mut child = Command::new(env!("CARGO_BIN_EXE_tisty"))
            .arg("mcp")
            .env("TISTY_DATA", root.join("data"))
            .env("TISTY_CONFIG", root.join("config"))
            .env("TISTY_CACHE", root.join("cache"))
            .env("TZ", "America/Santiago")
            .env("NO_COLOR", "1")
            .env("LANG", "en_US.UTF-8")
            .env_remove("LC_ALL")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let into = child.stdin.take().unwrap();
        let from = BufReader::new(child.stdout.take().unwrap());
        Connection {
            child,
            into,
            from,
            next: 0,
        }
    }
}

struct Connection {
    child: Child,
    into: ChildStdin,
    from: BufReader<ChildStdout>,
    next: u64,
}

impl Connection {
    fn call(&mut self, name: &str, args: Value) -> Value {
        self.next += 1;
        let asked = json!({
            "jsonrpc": "2.0", "id": self.next, "method": "tools/call",
            "params": { "name": name, "arguments": args },
        });
        writeln!(self.into, "{asked}").unwrap();
        self.into.flush().unwrap();
        let mut line = String::new();
        self.from.read_line(&mut line).unwrap();
        let said: Value = serde_json::from_str(&line).unwrap();
        assert_ne!(said["result"]["isError"], true, "{name}: {said}");
        said["result"].clone()
    }

    fn body_of(&mut self, doc: &str) -> String {
        let said = self.call("workspace_read", json!({ "doc": doc }));
        said["structuredContent"]["body"]
            .as_str()
            .unwrap_or_default()
            .to_string()
    }
}

impl Drop for Connection {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn shown(said: &Value) -> &Value {
    &said["structuredContent"]
}

fn text(said: &Value) -> &str {
    said["content"][0]["text"].as_str().unwrap_or_default()
}

fn proposes(talk: &mut Connection, title: &str, description: &str) -> (String, Value) {
    let said = talk.call(
        "task_create",
        json!({ "for": "agent", "title": title, "steps": ["Write it"], "list": "Work", "description": description }),
    );
    (shown(&said)["id"].as_str().unwrap().to_string(), said)
}

fn back(said: &Value) -> &Value {
    &shown(said)["references"]["link_back"]
}

fn no_back(said: &Value) {
    assert!(back(said).is_null(), "{said}");
    assert!(
        !text(said).contains("Link each both ways"),
        "{}",
        text(said)
    );
}

const DESIGN: &str = "# Despensa: diseño\n\n## Resumen\n\nIdea.\n\n## Etapas\n\n### Etapa 1 · Inventario\n\nQué hay.\n\n### Etapa 10 · Cierre\n\nFin.\n";

#[test]
fn a_task_naming_a_document_by_its_exact_title_is_told_to_link_it_back() {
    let served = Served::new();
    let doc = served.person().writes_doc("# Despensa: diseño\n\nIdea.\n");
    let mut talk = served.connect();

    let (task, said) = proposes(&mut talk, "Build it", "Lleva a cabo \"Despensa: diseño\".");

    let entry = &back(&said)[0];
    assert_eq!(entry["doc"], json!(doc));
    assert_eq!(entry["doc_title"], json!("Despensa: diseño"));
    assert_eq!(entry["edit"], json!("doc"));
    assert_eq!(entry["tasks"][0]["task"], json!(task));
    assert_eq!(entry["tasks"][0]["title"], json!("Build it"));
    let call = &entry["tasks"][0]["call"];
    assert_eq!(call["tool"], json!("doc_edit"));
    assert_eq!(call["arguments"]["doc"], json!(doc));
    assert_eq!(call["arguments"]["mode"], json!("append"));
    assert_eq!(
        call["arguments"]["content"],
        json!(format!("![Build it](tisty:task/{task})"))
    );
    assert!(call["arguments"].get("under").is_none());
    let sentence = shown(&said)["references"]["said"].as_str().unwrap();
    assert!(sentence.contains("Link each both ways, so one finds the other:"));
    assert!(text(&said).contains("Link each both ways, so one finds the other:"));
}

#[test]
fn the_suggested_call_lands_the_card_and_silences_the_next_write() {
    let served = Served::new();
    let doc = served.person().writes_doc("# Despensa: diseño\n\nIdea.\n");
    let mut talk = served.connect();
    let (task, said) = proposes(&mut talk, "Build it", "Lleva a cabo \"Despensa: diseño\".");
    let call = back(&said)[0]["tasks"][0]["call"]["arguments"].clone();

    let edited = talk.call("doc_edit", call);

    no_back(&edited);
    assert!(talk.body_of(&doc).contains(&format!("tisty:task/{task}")));
}

#[test]
fn a_quoted_title_followed_by_a_section_is_where_the_card_goes() {
    let served = Served::new();
    served.person().writes_doc(DESIGN);
    let mut talk = served.connect();

    let (_, said) = proposes(
        &mut talk,
        "Build it",
        "Lleva a cabo \"Despensa: diseño\" § Etapa 1 · Inventario.",
    );

    let entry = &back(&said)[0]["tasks"][0];
    assert_eq!(entry["under"], json!("Etapa 1 · Inventario"));
    assert_eq!(
        entry["call"]["arguments"]["under"],
        json!("Etapa 1 · Inventario")
    );
}

#[test]
fn a_section_that_is_only_the_start_of_another_heading_sets_no_under() {
    let served = Served::new();
    served.person().writes_doc(DESIGN);
    let mut talk = served.connect();

    let (_, said) = proposes(
        &mut talk,
        "Build it",
        "Ver \"Despensa: diseño\" § Etapa 1000.",
    );

    assert!(back(&said)[0]["tasks"][0].get("under").is_none(), "{said}");
}

#[test]
fn parts_naming_the_same_document_come_in_one_entry() {
    let served = Served::new();
    let doc = served.person().writes_doc(DESIGN);
    let mut talk = served.connect();

    let said = talk.call(
        "task_create",
        json!({ "for": "agent", "title": "Build it", "list": "Work",
            "description": "Todo en \"Despensa: diseño\".",
            "parts": [
                { "title": "Inventario", "description": "Ver \"Despensa: diseño\" § Etapa 1 · Inventario." },
                { "title": "Cierre", "description": "Ver \"Despensa: diseño\" § Etapa 10 · Cierre." },
            ],
        }),
    );

    let all = back(&said).as_array().unwrap();
    assert_eq!(all.len(), 1, "{said}");
    assert_eq!(all[0]["doc"], json!(doc));
    let tasks = all[0]["tasks"].as_array().unwrap();
    assert_eq!(tasks.len(), 3, "{said}");
    let titles: Vec<&str> = tasks
        .iter()
        .map(|one| one["title"].as_str().unwrap())
        .collect();
    assert!(
        titles.contains(&"Build it")
            && titles.contains(&"Inventario")
            && titles.contains(&"Cierre")
    );
    let unders: Vec<&str> = tasks
        .iter()
        .filter_map(|one| one["under"].as_str())
        .collect();
    assert!(unders.contains(&"Etapa 1 · Inventario") && unders.contains(&"Etapa 10 · Cierre"));
}

#[test]
fn a_batch_of_tasks_naming_the_document_is_one_entry_too() {
    let served = Served::new();
    served.person().writes_doc(DESIGN);
    let mut talk = served.connect();

    let said = talk.call(
        "task_create",
        json!({ "tasks": [
            { "for": "agent", "title": "One", "list": "Work", "description": "Ver \"Despensa: diseño\"." },
            { "for": "agent", "title": "Two", "list": "Work", "description": "Ver \"Despensa: diseño\"." },
        ] }),
    );

    let all = back(&said).as_array().unwrap();
    assert_eq!(all.len(), 1, "{said}");
    assert_eq!(all[0]["tasks"].as_array().unwrap().len(), 2);
}

#[test]
fn a_task_update_description_naming_a_document_is_told_too() {
    let served = Served::new();
    let doc = served.person().writes_doc(DESIGN);
    let mut talk = served.connect();
    let (task, _) = proposes(&mut talk, "Build it", "Nothing yet.");

    let said = talk.call(
        "task_update",
        json!({ "task": task, "description": "Ahora \"Despensa: diseño\"." }),
    );

    assert_eq!(back(&said)[0]["doc"], json!(doc), "{said}");
}

#[test]
fn a_document_citing_an_open_task_with_its_card_is_told_to_note_it_on_the_task() {
    let served = Served::new();
    let mut talk = served.connect();
    let (task, _) = proposes(&mut talk, "Build it", "Plain.");
    talk.call(
        "doc_organize",
        json!({ "action": "create_folder", "name": "Personal" }),
    );

    let said = talk.call(
        "doc_create",
        json!({ "body": format!("# Informe de inventario\n\nResultado.\n\n![Build it](tisty:task/{task})\n"), "folder": "Personal" }),
    );

    let doc = shown(&said)["doc"].as_str().unwrap().to_string();
    let entry = &back(&said)[0];
    assert_eq!(entry["edit"], json!("task"));
    assert_eq!(entry["doc"], json!(doc));
    assert_eq!(entry["doc_title"], json!("Informe de inventario"));
    let call = &entry["tasks"][0]["call"];
    assert_eq!(call["tool"], json!("task_note"));
    assert_eq!(call["arguments"]["task"], json!(task));
    assert_eq!(call["arguments"]["action"], json!("add"));
    assert!(
        call["arguments"]["body"]
            .as_str()
            .unwrap()
            .starts_with(&format!("![Informe de inventario](tisty:doc/{doc})"))
    );
    assert!(text(&said).contains("Link each both ways"));
}

#[test]
fn a_doc_edit_that_adds_a_task_card_is_told_too() {
    let served = Served::new();
    let doc = served.person().writes_doc("# Informe\n\nResultado.\n");
    let mut talk = served.connect();
    let (task, _) = proposes(&mut talk, "Build it", "Plain.");

    let said = talk.call(
        "doc_edit",
        json!({ "doc": doc, "mode": "append", "content": format!("![Build it](tisty:task/{task})") }),
    );

    assert_eq!(back(&said)[0]["edit"], json!("task"), "{said}");
}

#[test]
fn a_reverse_link_already_there_asks_for_nothing() {
    let served = Served::new();
    let mut talk = served.connect();
    let (task, _) = proposes(&mut talk, "Build it", "Plain.");
    talk.call(
        "doc_organize",
        json!({ "action": "create_folder", "name": "Personal" }),
    );
    let said = talk.call(
        "doc_create",
        json!({ "body": format!("# Informe\n\n![Build it](tisty:task/{task})\n"), "folder": "Personal" }),
    );
    let report = shown(&said)["doc"].as_str().unwrap().to_string();
    talk.call(
        "task_note",
        json!({ "task": task, "action": "add", "body": format!("![Informe](tisty:doc/{report})\n\nHolds the result.") }),
    );

    let again = talk.call(
        "doc_edit",
        json!({ "doc": report, "mode": "append", "content": "More." }),
    );

    no_back(&again);
}

#[test]
fn a_task_already_naming_the_document_leaves_a_doc_citing_it_unprompted() {
    let served = Served::new();
    let doc = served.person().writes_doc("# Despensa: diseño\n\nIdea.\n");
    let mut talk = served.connect();
    let (task, _) = proposes(&mut talk, "Build it", "Lleva a cabo \"Despensa: diseño\".");

    let said = talk.call(
        "doc_edit",
        json!({ "doc": doc, "mode": "append", "content": format!("![Build it](tisty:task/{task})") }),
    );

    no_back(&said);
}

#[test]
fn the_document_already_citing_the_task_leaves_the_task_naming_it_unprompted() {
    let served = Served::new();
    let mut talk = served.connect();
    let (task, _) = proposes(&mut talk, "Build it", "Plain.");
    served.person().writes_doc(&format!(
        "# Despensa: diseño\n\n![Build it](tisty:task/{task})\n"
    ));

    let said = talk.call(
        "task_update",
        json!({ "task": task, "description": "Lleva a cabo \"Despensa: diseño\"." }),
    );

    no_back(&said);
}

#[test]
fn a_second_note_naming_the_same_document_with_a_card_asks_only_once() {
    let served = Served::new();
    let doc = served.person().writes_doc("# Despensa: diseño\n\nIdea.\n");
    let mut talk = served.connect();
    let (task, _) = proposes(&mut talk, "Build it", "Plain.");
    let card = format!("![Despensa: diseño](tisty:doc/{doc})");

    let first = talk.call(
        "task_note",
        json!({ "task": task, "action": "add", "body": format!("{card}\n\nDesign.") }),
    );
    let second = talk.call(
        "task_note",
        json!({ "task": task, "action": "add", "body": format!("{card}\n\nDesign again.") }),
    );

    assert_eq!(back(&first)[0]["doc"], json!(doc), "{first}");
    no_back(&second);
}

#[test]
fn an_inline_mention_in_a_document_asks_for_nothing() {
    let served = Served::new();
    let mut talk = served.connect();
    let (task, _) = proposes(&mut talk, "Build it", "Plain.");
    let doc = served.person().writes_doc("# Informe\n\nResultado.\n");

    let said = talk.call(
        "doc_edit",
        json!({ "doc": doc, "mode": "append", "content": format!("Mira [Build it](tisty:task/{task}) luego.") }),
    );

    no_back(&said);
}

#[test]
fn a_plain_link_to_a_document_in_a_task_note_asks_for_nothing() {
    let served = Served::new();
    let doc = served.person().writes_doc("# Despensa: diseño\n\nIdea.\n");
    let mut talk = served.connect();
    let (task, _) = proposes(&mut talk, "Build it", "Plain.");

    let said = talk.call(
        "task_note",
        json!({ "task": task, "action": "add", "body": format!("Ver [el diseño](tisty:doc/{doc}).") }),
    );

    no_back(&said);
}

#[test]
fn resolving_a_task_with_a_document_card_in_the_closing_note_asks_for_the_card_back() {
    let served = Served::new();
    let doc = served.person().writes_doc("# Despensa: diseño\n\nIdea.\n");
    let mut talk = served.connect();
    let (task, _) = proposes(&mut talk, "Build it", "Plain.");
    served.person().ticks(person::task(&task), 1);

    let said = talk.call(
        "task_resolve",
        json!({ "task": task, "outcome": "done", "body": format!("Built as ![Despensa: diseño](tisty:doc/{doc}) says.") }),
    );

    assert_eq!(back(&said)[0]["doc"], json!(doc), "{said}");
    assert_eq!(back(&said)[0]["edit"], json!("doc"));
}

#[test]
fn a_card_in_a_step_state_asks_for_the_card_back() {
    let served = Served::new();
    let doc = served.person().writes_doc("# Despensa: diseño\n\nIdea.\n");
    let mut talk = served.connect();
    let (task, _) = proposes(&mut talk, "Build it", "Plain.");

    let said = talk.call(
        "task_edit_steps",
        json!({ "task": task, "action": "tick", "step": "Write it", "state": format!("Done per ![Despensa: diseño](tisty:doc/{doc})") }),
    );

    assert_eq!(back(&said)[0]["doc"], json!(doc), "{said}");
}

#[test]
fn a_document_citing_a_closed_task_asks_for_nothing() {
    let served = Served::new();
    let mut talk = served.connect();
    let (task, _) = proposes(&mut talk, "Build it", "Plain.");
    served.person().ticks(person::task(&task), 1);
    served.person().closes(person::task(&task));
    let doc = served.person().writes_doc("# Informe\n\nResultado.\n");

    let said = talk.call(
        "doc_edit",
        json!({ "doc": doc, "mode": "append", "content": format!("![Build it](tisty:task/{task})") }),
    );

    no_back(&said);
}

#[test]
fn a_task_naming_a_locked_document_asks_for_nothing() {
    let served = Served::new();
    let doc = served.person().writes_doc("# Despensa: diseño\n\nIdea.\n");
    served.person().locks_doc(&doc);
    let mut talk = served.connect();

    let (_, said) = proposes(&mut talk, "Build it", "Lleva a cabo \"Despensa: diseño\".");

    no_back(&said);
}

#[test]
fn a_hidden_task_cited_by_a_document_asks_for_nothing() {
    let served = Served::new();
    let hidden = served.person().captures("Secret");
    served.person().hides(hidden);
    let doc = served.person().writes_doc("# Informe\n\nResultado.\n");
    let mut talk = served.connect();

    let said = talk.call(
        "doc_edit",
        json!({ "doc": doc, "mode": "append", "content": format!("![Secret](tisty:task/{hidden})") }),
    );

    no_back(&said);
}

#[test]
fn more_than_three_documents_name_three_in_the_sentence_and_count_the_rest() {
    let served = Served::new();
    for n in 1..=4 {
        served
            .person()
            .writes_doc(&format!("# Documento {n}\n\nTexto.\n"));
    }
    let mut talk = served.connect();

    let (_, said) = proposes(
        &mut talk,
        "Build it",
        "Ver \"Documento 1\", \"Documento 2\", \"Documento 3\" y \"Documento 4\".",
    );

    assert_eq!(back(&said).as_array().unwrap().len(), 4, "{said}");
    let sentence = shown(&said)["references"]["said"].as_str().unwrap();
    assert!(sentence.contains("1 more document(s)"), "{sentence}");
}

#[test]
fn a_linked_document_followed_by_a_section_is_where_the_card_goes() {
    let served = Served::new();
    let doc = served.person().writes_doc(DESIGN);
    let mut talk = served.connect();

    let (_, said) = proposes(
        &mut talk,
        "Build it",
        &format!("Lleva a cabo [Despensa: diseño](tisty:doc/{doc}) § Etapa 1 · Inventario."),
    );

    let entry = &back(&said)[0]["tasks"][0];
    assert_eq!(entry["under"], json!("Etapa 1 · Inventario"), "{said}");
    assert_eq!(
        entry["call"]["arguments"]["under"],
        json!("Etapa 1 · Inventario")
    );
}

#[test]
fn parts_naming_different_documents_each_get_their_own_entry() {
    let served = Served::new();
    let first = served.person().writes_doc(
        "# Documento A

Texto.
",
    );
    let second = served.person().writes_doc(
        "# Documento B

Texto.
",
    );
    let mut talk = served.connect();

    let said = talk.call(
        "task_create",
        json!({ "for": "agent", "title": "Build it", "list": "Work",
            "parts": [
                { "title": "Uno", "description": "Ver \"Documento A\"." },
                { "title": "Dos", "description": "Ver \"Documento B\"." },
            ],
        }),
    );

    let all = back(&said).as_array().unwrap();
    let docs: Vec<&str> = all.iter().map(|one| one["doc"].as_str().unwrap()).collect();
    assert_eq!(all.len(), 2, "{said}");
    assert!(docs.contains(&first.as_str()) && docs.contains(&second.as_str()));
    assert_eq!(all[0]["tasks"].as_array().unwrap().len(), 1);
}

#[test]
fn a_plain_quoted_task_title_in_a_document_is_no_reverse_for_the_task_side() {
    let served = Served::new();
    let mut talk = served.connect();
    let (task, _) = proposes(&mut talk, "Build it", "Plain.");
    let doc = served.person().writes_doc(
        "# Despensa: diseño

Ver \"Build it\" luego.
",
    );

    let said = talk.call(
        "task_update",
        json!({ "task": task, "description": "Lleva a cabo \"Despensa: diseño\"." }),
    );

    assert_eq!(back(&said)[0]["doc"], json!(doc), "{said}");
}

#[test]
fn a_plain_quoted_task_title_added_to_a_document_is_no_card_for_the_doc_side() {
    let served = Served::new();
    let mut talk = served.connect();
    let (_, _) = proposes(&mut talk, "Build it", "Plain.");
    let doc = served.person().writes_doc(
        "# Informe

Texto.
",
    );

    let said = talk.call(
        "doc_edit",
        json!({ "doc": doc, "mode": "append", "content": "Ver \"Build it\" otra vez." }),
    );

    no_back(&said);
}

#[test]
fn a_mother_naming_a_document_with_plain_parts_is_told_to_link_back() {
    let served = Served::new();
    let doc = served.person().writes_doc("# Despensa: diseño\n\nIdea.\n");
    let mut talk = served.connect();

    let said = talk.call(
        "task_create",
        json!({ "for": "agent", "title": "Build it", "list": "Work",
            "description": format!("Sigue [el diseño](tisty:doc/{doc})."),
            "parts": [{ "title": "Uno" }, { "title": "Dos" }, { "title": "Tres" }],
        }),
    );

    let all = back(&said).as_array().unwrap();
    assert_eq!(all.len(), 1, "{said}");
    assert_eq!(all[0]["doc"], json!(doc), "{said}");
    let titles: Vec<&str> = all[0]["tasks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one["title"].as_str().unwrap())
        .collect();
    assert!(titles.contains(&"Build it"), "{said}");
    assert!(
        titles.contains(&"Uno") && titles.contains(&"Dos") && titles.contains(&"Tres"),
        "link_back: {}",
        back(&said)
    );
}
