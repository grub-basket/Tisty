use std::io::Write;
use std::process::{Command, Stdio};

use serde_json::{Value, json};
use tempfile::TempDir;

mod person;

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
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        {
            let mut asks = child.stdin.take().unwrap();
            let hello = json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize",
                "params": { "protocolVersion": "2025-06-18", "capabilities": {},
                            "clientInfo": { "name": "test", "version": "1" } } });
            let said = json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/call",
                "params": { "name": name, "arguments": args } });
            writeln!(asks, "{hello}").unwrap();
            writeln!(asks, "{said}").unwrap();
        }
        let out = child.wait_with_output().unwrap();
        String::from_utf8_lossy(&out.stdout)
            .lines()
            .filter_map(|line| serde_json::from_str::<Value>(line).ok())
            .find(|one| one["id"] == 2)
            .unwrap()
    }

    fn said(&self, name: &str, args: Value) -> String {
        let told = self.call(name, args);
        assert!(told["result"]["isError"].as_bool() != Some(true), "{told}");
        told_of(&told)
    }

    fn refused(&self, name: &str, args: Value) -> String {
        let told = self.call(name, args);
        assert_eq!(
            told["result"]["isError"].as_bool(),
            Some(true),
            "{name} went through: {told}"
        );
        told_of(&told)
    }

    fn wrote(&self, body: &str) -> String {
        self.call("doc_create", json!({ "body": body, "anyway": true }))["result"]
            ["structuredContent"]["doc"]
            .as_str()
            .unwrap()
            .to_string()
    }

    fn body_of(&self, doc: &str) -> String {
        self.call("workspace_read", json!({ "doc": doc }))["result"]["structuredContent"]["body"]
            .as_str()
            .unwrap_or_default()
            .to_string()
    }

    fn task(&self, args: Value) -> (Value, String) {
        let made = self.call("task_create", args);
        assert!(made["result"]["isError"].as_bool() != Some(true), "{made}");
        let id = made["result"]["structuredContent"]["id"]
            .as_str()
            .unwrap_or_else(|| panic!("{made}"))
            .to_string();
        (made, id)
    }

    fn list_of(&self, title: &str) -> Option<String> {
        let state = self.person().state();
        let task = state.tasks.values().find(|one| one.title == title).unwrap();
        task.list
            .and_then(|id| state.lists.get(&id))
            .map(|one| one.name.clone())
    }
}

fn told_of(said: &Value) -> String {
    said["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default()
        .to_string()
}

#[test]
fn reading_by_the_title_of_the_one_document_reads_it_and_says_so() {
    let served = Served::new();
    let doc = served.wrote("# Plan de viaje\n\nlas maletas.");

    let said = served.call("workspace_read", json!({ "doc": "Plan de viaje" }));

    assert!(said["result"]["isError"].as_bool() != Some(true), "{said}");
    assert!(
        said["result"]["structuredContent"]["body"]
            .as_str()
            .unwrap()
            .contains("las maletas"),
        "{said}"
    );
    assert!(
        told_of(&said).contains("as the one document titled so"),
        "{said}"
    );
    assert_eq!(served.body_of(&doc), served.body_of("plan DE víaje"));
}

#[test]
fn reading_a_title_two_documents_share_is_refused_naming_both() {
    let served = Served::new();
    let one = served.wrote("# Notas\n\nuna.");
    let two = served.wrote("# Notas\n\ndos.");

    let why = served.refused("workspace_read", json!({ "doc": "Notas" }));

    assert!(why.contains("2 documents are titled"), "{why}");
    assert!(why.contains(&one) && why.contains(&two), "{why}");
    assert!(why.contains("Name one by its id"), "{why}");
}

#[test]
fn an_edit_by_the_title_of_one_open_document_writes_into_it() {
    let served = Served::new();
    let doc = served.wrote("# Bitácora\n\nhoy.");

    let said = served.said(
        "doc_edit",
        json!({ "mode": "append", "doc": "Bitacora", "content": "\n\nmañana." }),
    );

    assert!(said.contains("as the one document titled so"), "{said}");
    let body = served.body_of(&doc);
    assert!(body.contains("hoy.") && body.contains("mañana."), "{body}");
}

#[test]
fn an_edit_by_the_title_of_an_archived_document_is_refused_but_reading_it_still_works() {
    let served = Served::new();
    let doc = served.wrote("# Viejo\n\nlo de antes.");
    served.said(
        "doc_annotate",
        json!({ "action": "archive", "docs": [&doc] }),
    );
    let before = served.body_of(&doc);

    let why = served.refused(
        "doc_edit",
        json!({ "mode": "append", "doc": "Viejo", "content": "\n\nnuevo." }),
    );

    assert!(why.contains("is archived"), "{why}");
    assert!(why.contains(&doc), "{why}");
    assert_eq!(served.body_of(&doc), before, "nothing was written");

    let read = served.call("workspace_read", json!({ "doc": "Viejo" }));
    assert!(read["result"]["isError"].as_bool() != Some(true), "{read}");
    assert!(
        read["result"]["structuredContent"]["body"]
            .as_str()
            .unwrap()
            .contains("lo de antes"),
        "{read}"
    );
    assert!(told_of(&read).contains("as the one document titled so"));
}

#[test]
fn a_write_on_a_title_two_open_documents_share_is_refused_and_changes_neither() {
    let served = Served::new();
    let one = served.wrote("# Repetido\n\nuno.");
    let two = served.wrote("# Repetido\n\ndos.");
    let (a, b) = (served.body_of(&one), served.body_of(&two));

    let why = served.refused(
        "doc_edit",
        json!({ "mode": "append", "doc": "Repetido", "content": "\n\nextra." }),
    );

    assert!(why.contains("2 documents are titled"), "{why}");
    assert_eq!(served.body_of(&one), a);
    assert_eq!(served.body_of(&two), b);
}

#[test]
fn a_step_anchor_that_matches_a_document_title_is_left_as_given() {
    let served = Served::new();
    let doc = served.wrote("# Paso uno\n\nun documento.");
    let (_, task) = served.task(json!({ "for": "agent", "title": "migrate",
        "steps": ["Paso uno", "Paso dos"] }));

    let said = served.said(
        "task_edit_steps",
        json!({ "action": "add", "task": task, "steps": ["Paso intermedio"], "after": "Paso uno" }),
    );

    assert!(!said.contains("as the one document titled so"), "{said}");
    assert!(!said.contains(&doc), "{said}");
    let steps: Vec<String> = served
        .person()
        .state()
        .tasks
        .values()
        .find(|one| one.title == "migrate")
        .unwrap()
        .steps
        .iter()
        .map(|one| one.text.clone())
        .collect();
    assert_eq!(steps, ["Paso uno", "Paso intermedio", "Paso dos"]);
}

#[test]
fn a_note_on_a_title_two_open_tasks_share_is_refused_naming_both() {
    let served = Served::new();
    let (_, one) = served.task(json!({ "for": "agent", "title": "X" }));
    let (_, two) = served.task(json!({ "for": "agent", "title": "X" }));

    let why = served.refused(
        "task_note",
        json!({ "action": "add", "task": "X", "body": "una nota" }),
    );

    assert!(why.contains("2 tasks are titled"), "{why}");
    assert!(why.contains(&one) && why.contains(&two), "{why}");
}

#[test]
fn a_part_with_no_list_goes_in_its_mothers_list_and_an_explicit_list_wins() {
    let served = Served::new();
    let (_, mother) = served.task(json!({ "for": "agent", "title": "Mudanza grande",
        "list": "Casa", "new_list": true }));

    let (made, _) = served.task(json!({ "for": "agent", "title": "Cajas", "part_of": mother }));
    assert_eq!(served.list_of("Cajas").as_deref(), Some("Casa"));
    let said = told_of(&made);
    assert!(said.contains("in Casa"), "{said}");
    assert!(!said.contains("in the inbox"), "{said}");

    served.task(json!({ "for": "agent", "title": "Cinta", "part_of": mother,
        "list": "Trabajo", "new_list": true }));
    assert_eq!(served.list_of("Cinta").as_deref(), Some("Trabajo"));
    assert_eq!(served.list_of("Mudanza grande").as_deref(), Some("Casa"));
}

#[test]
fn the_parts_of_a_whole_land_in_the_wholes_list() {
    let served = Served::new();
    let (made, _) = served.task(json!({ "for": "agent", "title": "Jardín entero",
        "list": "Casa", "new_list": true,
        "parts": [{ "title": "Podar" }, { "title": "Regar" }] }));

    for title in ["Jardín entero", "Podar", "Regar"] {
        assert_eq!(served.list_of(title).as_deref(), Some("Casa"), "{title}");
    }
    assert!(
        !told_of(&made).contains("in the inbox"),
        "{}",
        told_of(&made)
    );
}

fn tags_of(served: &Served, title: &str) -> Vec<String> {
    let state = served.person().state();
    let doc = state
        .papers()
        .find(|one| one.title.as_deref() == Some(title))
        .unwrap_or_else(|| panic!("no document titled {title}"));
    doc.tags.iter().map(|one| one.to_string()).collect()
}

#[test]
fn a_new_document_with_tags_on_its_title_line_gets_them_on_a_line_of_their_own() {
    let served = Served::new();

    let said = served.said(
        "doc_create",
        json!({ "body": "# Sonda #sonda #prueba\n\nTexto" }),
    );

    assert!(
        said.contains("Its tags went to their own line under the title"),
        "{said}"
    );
    let tags = tags_of(&served, "Sonda");
    assert!(
        tags.iter().any(|one| one.contains("sonda"))
            && tags.iter().any(|one| one.contains("prueba")),
        "{tags:?}"
    );
    let body = served.body_of("Sonda");
    assert_eq!(body.lines().nth(2), Some("#sonda #prueba"), "{body}");
}

#[test]
fn a_new_document_that_opens_with_only_tags_is_titled_by_the_line_with_words() {
    let served = Served::new();

    served.said(
        "doc_create",
        json!({ "body": "#sonda #prueba\n# Sonda\nTexto" }),
    );

    assert_eq!(tags_of(&served, "Sonda").len(), 2);
}

#[test]
fn a_new_document_with_nothing_to_move_says_nothing_of_tags() {
    let served = Served::new();

    let said = served.said("doc_create", json!({ "body": "# Plano\n\nTexto" }));

    assert!(!said.contains("Its tags went"), "{said}");
}
