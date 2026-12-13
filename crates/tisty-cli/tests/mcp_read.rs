use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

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
            into: Some(into),
            from,
            next: 0,
        }
    }
}

struct Connection {
    child: Child,
    into: Option<ChildStdin>,
    from: BufReader<ChildStdout>,
    next: u64,
}

impl Connection {
    fn answer(&mut self, name: &str, args: Value) -> Value {
        self.next += 1;
        let asked = json!({
            "jsonrpc": "2.0", "id": self.next, "method": "tools/call",
            "params": { "name": name, "arguments": args },
        });
        let into = self.into.as_mut().unwrap();
        writeln!(into, "{asked}").unwrap();
        into.flush().unwrap();
        let mut line = String::new();
        self.from.read_line(&mut line).unwrap();
        serde_json::from_str::<Value>(&line).unwrap()["result"].clone()
    }

    fn call(&mut self, name: &str, args: Value) -> Value {
        let said = self.answer(name, args);
        assert_ne!(said["isError"], true, "{name}: {said}");
        said
    }

    fn refused(&mut self, name: &str, args: Value) -> String {
        let said = self.answer(name, args);
        assert_eq!(said["isError"], true, "{name} should be refused: {said}");
        said["content"][0]["text"].as_str().unwrap().to_string()
    }
}

// Ending at the close of its input, it writes what coverage counted; a killed process never does.
impl Drop for Connection {
    fn drop(&mut self) {
        drop(self.into.take());
        let until = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while matches!(self.child.try_wait(), Ok(None)) && std::time::Instant::now() < until {
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn shown(said: &Value) -> &Value {
    &said["structuredContent"]
}

fn text(said: &Value) -> &str {
    said["content"][0]["text"].as_str().unwrap()
}

fn proposed(talk: &mut Connection, title: &str) -> String {
    let said = talk.call(
        "task_create",
        json!({ "for": "agent", "title": title, "list": "Personal", "steps": ["one", "two"] }),
    );
    shown(&said)["id"].as_str().unwrap().to_string()
}

#[test]
fn read_takes_a_task_or_a_doc_and_never_both_nor_neither() {
    let served = Served::new();
    let doc = served.person().writes_doc("# Recetas\n\narroz\n");
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");

    let both = talk.refused("workspace_read", json!({ "task": task, "doc": doc }));
    assert!(both.contains("not both"), "{both}");
    let neither = talk.refused("workspace_read", json!({}));
    assert!(
        neither.contains("requires a `task` ID or a `doc` ID"),
        "{neither}"
    );

    let by_task = talk.call("workspace_read", json!({ "task": task }));
    assert_eq!(shown(&by_task)["title"], "Plan the week");
    let by_doc = talk.call("workspace_read", json!({ "doc": doc }));
    assert_eq!(shown(&by_doc)["body"], "# Recetas\n\narroz\n");
}

#[test]
fn a_field_of_one_kind_sent_with_the_other_is_refused_and_named() {
    let served = Served::new();
    let doc = served.person().writes_doc("# Recetas\n\narroz\n");
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");

    for (field, value) in [("fields", json!(["steps"])), ("notes", json!(2))] {
        let why = talk.refused("workspace_read", json!({ "doc": doc, field: value }));
        assert!(
            why.starts_with(&format!("`{field}` is for reading a `task`")),
            "{why}"
        );
    }
    for (field, value, err_field) in [
        ("section", json!(0), "section"),
        ("from", json!(1), "from"),
        ("to", json!(2), "to"),
    ] {
        let why = talk.refused("workspace_read", json!({ "task": task, field: value }));
        assert!(
            why.starts_with(&format!("`{err_field}` is for reading a `doc`")),
            "{why}"
        );
    }
    let why = talk.refused("workspace_read", json!({ "task": task, "chars": 10 }));
    assert!(
        why.contains("`full: true`") && why.contains("`notes: 0`"),
        "{why}"
    );
    for view_kind in ["markdown", "marks"] {
        let why = talk.refused("workspace_read", json!({ "task": task, "view": view_kind }));
        assert!(
            why.contains("`doc`") && !why.contains("`as`") && !why.contains("`marks`"),
            "{why}"
        );
    }
}

#[test]
fn read_doc_answers_only_with_where_it_went() {
    let served = Served::new();
    let doc = served.person().writes_doc("# Recetas\n\narroz\n");
    let mut talk = served.connect();
    let why = talk.refused("read_doc", json!({ "doc": doc }));
    assert!(
        why.starts_with("`read_doc` moved into `workspace_read`: call `workspace_read`"),
        "{why}"
    );
}

#[test]
fn a_hidden_tasks_page_read_as_a_document_is_not_there() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Private errand");
    talk.call(
        "doc_edit",
        json!({ "mode": "append", "doc": task, "content": "Something to keep." }),
    );
    let state = served.person().state();
    let id: tisty_core::TaskId = task.parse().unwrap();
    let page = tisty_core::task_docs::of(&state, id).unwrap().file.clone();
    served.person().hides(id);

    let hidden = talk.answer("workspace_read", json!({ "doc": page }));
    let missing = talk.answer("workspace_read", json!({ "doc": "zzzzzzzz-9999" }));
    assert_eq!(hidden["isError"], true, "{hidden}");
    assert_eq!(
        text(&hidden).replace(&page, "X"),
        text(&missing).replace("zzzzzzzz-9999", "X"),
        "the same answer as a document that does not exist"
    );
}

#[test]
fn a_task_read_again_with_its_print_says_only_that_nothing_changed() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");

    let first = talk.call("workspace_read", json!({ "task": task }));
    let print = shown(&first)["print"].as_str().unwrap().to_string();
    assert!(
        print.contains('.'),
        "the print carries when it was read: {print}"
    );

    let again = talk.call("workspace_read", json!({ "task": task, "print": print }));
    assert_eq!(shown(&again)["unchanged"], true, "{again}");
    assert_eq!(shown(&again)["status"], "open");
    assert!(shown(&again).get("steps").is_none(), "{again}");
    assert!(
        text(&again).contains("changed since you read it, "),
        "{again}"
    );

    talk.call(
        "task_edit_steps",
        json!({ "action": "tick", "task": task, "step": "one" }),
    );
    let moved = talk.call("workspace_read", json!({ "task": task, "print": print }));
    assert!(shown(&moved).get("unchanged").is_none(), "{moved}");
    assert!(shown(&moved)["steps"].is_array(), "{moved}");
}

#[test]
fn a_narrower_read_of_the_same_task_is_another_print() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");

    let whole = talk.call("workspace_read", json!({ "task": task }));
    let print = shown(&whole)["print"].as_str().unwrap().to_string();
    let narrow = talk.call(
        "workspace_read",
        json!({ "task": task, "fields": ["steps"], "print": print }),
    );
    assert!(shown(&narrow).get("unchanged").is_none(), "{narrow}");
    assert!(shown(&narrow)["steps"].is_array(), "{narrow}");
}

#[test]
fn a_print_without_its_time_still_says_unchanged() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    let first = talk.call("workspace_read", json!({ "task": task }));
    let print = shown(&first)["print"].as_str().unwrap();
    let bare = print.split('.').next().unwrap();

    let again = talk.call("workspace_read", json!({ "task": task, "print": bare }));
    assert_eq!(shown(&again)["unchanged"], true, "{again}");
    assert!(
        text(&again).contains("changed since you read it:"),
        "{again}"
    );
}

#[test]
fn a_document_read_again_with_its_print_says_only_that_nothing_changed() {
    let served = Served::new();
    let doc = served.person().writes_doc("# Recetas\n\narroz\n");
    let mut talk = served.connect();

    let first = talk.call("workspace_read", json!({ "doc": doc }));
    let print = shown(&first)["print"].as_str().unwrap().to_string();
    let again = talk.call("workspace_read", json!({ "doc": doc, "print": print }));
    assert_eq!(shown(&again)["unchanged"], true, "{again}");
    assert!(shown(&again).get("body").is_none(), "{again}");
    assert!(text(&again).contains("without `print`"), "{again}");

    served
        .person()
        .saves_doc(&doc, "# Recetas\n\narroz y porotos\n");
    let moved = talk.call("workspace_read", json!({ "doc": doc, "print": print }));
    assert_eq!(shown(&moved)["changed"], true, "{moved}");
    assert_eq!(shown(&moved)["body"], "# Recetas\n\narroz y porotos\n");
    assert!(text(&moved).starts_with("(It was written since the print you sent"));
}

#[test]
fn a_part_asked_with_the_print_still_comes_whole() {
    let served = Served::new();
    let doc = served
        .person()
        .writes_doc("# Recetas\n\narroz\n\n## Postres\n\nflan\n");
    let mut talk = served.connect();
    let first = talk.call("workspace_read", json!({ "doc": doc, "section": 0 }));
    let print = shown(&first)["print"].as_str().unwrap().to_string();

    for part in [
        json!({ "section": 1 }),
        json!({ "from": 5, "to": 7 }),
        json!({ "chars": 50 }),
        json!({ "view": "marks" }),
        json!({ "view": "markdown" }),
    ] {
        let mut args = part.clone();
        args["doc"] = json!(doc);
        args["print"] = json!(print);
        let said = talk.call("workspace_read", args);
        assert!(shown(&said).get("unchanged").is_none(), "{part}: {said}");
        assert!(shown(&said).get("changed").is_none(), "{part}: {said}");
    }
}

#[test]
fn an_old_print_beside_a_cursor_or_a_first_budget_says_it_changed() {
    let served = Served::new();
    let doc = served.person().writes_doc("# Recetas\n\narroz\n");
    let mut talk = served.connect();
    let first = talk.call("workspace_read", json!({ "doc": doc }));
    let print = shown(&first)["print"].as_str().unwrap().to_string();
    served
        .person()
        .saves_doc(&doc, "# Recetas\n\narroz y porotos\n");

    for asked in [json!({ "cursor": 2 }), json!({ "chars": 50, "cursor": 1 })] {
        let mut args = asked.clone();
        args["doc"] = json!(doc);
        args["print"] = json!(print);
        let said = talk.call("workspace_read", args);
        assert_eq!(shown(&said)["changed"], true, "{asked}: {said}");
    }
}

#[test]
fn a_document_carried_out_with_an_old_print_says_it_changed() {
    let served = Served::new();
    let doc = served.person().writes_doc("# Recetas\n\narroz\n");
    let mut talk = served.connect();
    let first = talk.call("workspace_read", json!({ "doc": doc }));
    let print = shown(&first)["print"].as_str().unwrap().to_string();
    served
        .person()
        .saves_doc(&doc, "# Recetas\n\narroz y porotos\n");

    let carried = talk.call(
        "workspace_read",
        json!({ "doc": doc, "view": "markdown", "print": print }),
    );
    assert_eq!(shown(&carried)["changed"], true, "{carried}");
}

#[test]
fn a_tasks_page_comes_with_the_print_edit_doc_takes() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    talk.call(
        "doc_edit",
        json!({ "mode": "append", "doc": task, "content": "Something to keep." }),
    );

    let read = talk.call("workspace_read", json!({ "task": task }));
    let page = &shown(&read)["document"];
    let file = page["file"].as_str().unwrap();
    let as_doc = talk.call("workspace_read", json!({ "doc": file }));
    assert_eq!(page["print"], shown(&as_doc)["print"], "{read}");
    assert_ne!(page["print"], shown(&read)["print"]);
}

#[test]
fn an_unchanged_document_marked_since_still_says_so() {
    let served = Served::new();
    let doc = served.person().writes_doc("# Recetas\n\narroz\n");
    let mut talk = served.connect();
    let first = talk.call("workspace_read", json!({ "doc": doc }));
    let print = shown(&first)["print"].as_str().unwrap().to_string();
    talk.call(
        "doc_annotate",
        json!({ "action": "flag", "docs": [doc], "reason": "obsolete", "body": "Nadie cocina arroz ya." }),
    );

    let again = talk.call("workspace_read", json!({ "doc": doc, "print": print }));
    assert_eq!(shown(&again)["unchanged"], true, "{again}");
    assert!(
        shown(&again)["notice"]
            .as_str()
            .unwrap()
            .contains("Nadie cocina arroz ya."),
        "{again}"
    );
}

#[test]
fn a_print_carried_on_with_a_cursor_still_joins_the_parts() {
    let served = Served::new();
    let doc = served
        .person()
        .writes_doc("# Recetas\n\nuno\n\ndos\n\ntres\n\ncuatro\n");
    let mut talk = served.connect();
    let first = talk.call("workspace_read", json!({ "doc": doc, "chars": 12 }));
    let print = shown(&first)["print"].as_str().unwrap().to_string();
    let next = shown(&first)["next"].as_u64().unwrap();

    let rest = talk.call(
        "workspace_read",
        json!({ "doc": doc, "chars": 200, "cursor": next, "print": print }),
    );
    assert!(shown(&rest).get("unchanged").is_none(), "{rest}");
    assert!(shown(&rest)["body"].as_str().unwrap().contains("cuatro"));
}

#[test]
fn marks_bring_the_highlighted_and_bold_passages_by_section() {
    let served = Served::new();
    let doc = served.person().writes_doc(
        "# Plan\n\nThe walk is **cached**.\n\n## Later\n\nA ==pen=={green} line and plain words.\n",
    );
    let mut talk = served.connect();

    let said = talk.call("workspace_read", json!({ "doc": doc, "view": "marks" }));
    assert_eq!(
        shown(&said)["marks"],
        json!([
            { "at": 0, "section": "Plan", "marks": [{ "line": 3, "said": "**cached**" }] },
            { "at": 1, "section": "Later", "marks": [{ "line": 7, "said": "==pen=={green}" }] },
        ]),
        "{said}"
    );
    assert!(shown(&said).get("body").is_none(), "{said}");
    assert!(shown(&said)["print"].is_string(), "{said}");

    let carried = talk.refused(
        "workspace_read",
        json!({ "doc": doc, "view": "marks", "from": 2 }),
    );
    assert!(
        carried.contains("`view: \"marks\"` reads the whole document"),
        "{carried}"
    );
}

#[test]
fn a_projects_parts_say_once_what_every_part_shares() {
    let served = Served::new();
    let mut talk = served.connect();
    let said = talk.call(
        "task_create",
        json!({ "for": "agent", "title": "Move house", "list": "Personal", "parts": [
            { "title": "Pack the books", "steps": ["one"] },
            { "title": "Book the van", "steps": ["one"] },
        ]}),
    );
    let whole = shown(&said)["id"].as_str().unwrap().to_string();

    let found = talk.call(
        "workspace_search",
        json!({ "query": "the", "part_of": whole }),
    );
    let each = &shown(&found)["each"]["matches"];
    assert_eq!(each["list"], "Personal", "{found}");
    assert_eq!(each["part_of"], whole, "{found}");
    for row in shown(&found)["matches"].as_array().unwrap() {
        assert!(
            row.get("list").is_none() && row.get("part_of").is_none(),
            "{row}"
        );
        assert!(row["title"].is_string(), "{row}");
    }
}

fn facts_of(said: &Value, id: &str) -> Vec<String> {
    text(said)
        .replace(id, "[id]")
        .lines()
        .filter(|one| one.contains(" · ") || one.starts_with("date ") || one.starts_with("tags "))
        .map(str::to_string)
        .collect()
}

#[test]
fn a_text_read_of_a_task_carries_its_facts_line_whatever_the_client_shows_of_the_json() {
    for layered in [false, true] {
        let served = Served::new();
        let person = served.person();
        let id = person.id_of("algo mio");
        person.dates(id, "2030-03-04");
        person.tags(id, "home");
        person.tags(id, "work");
        if !layered {
            person.kept_before_layers();
        }
        let mut talk = served.connect();

        let said = talk.call("workspace_read", json!({ "task": id.to_string() }));

        let facts = facts_of(&said, &id.to_string());
        assert_eq!(facts.len(), 1, "layered {layered}: {}", text(&said));
        assert!(facts[0].starts_with("date 2030-03-04"), "{facts:?}");
        assert!(facts[0].ends_with("tags #home #work"), "{facts:?}");
    }
}

#[test]
fn the_facts_line_keeps_only_what_fields_kept() {
    for layered in [false, true] {
        let served = Served::new();
        let person = served.person();
        let id = person.id_of("algo mio");
        person.dates(id, "2030-03-04");
        person.tags(id, "home");
        if !layered {
            person.kept_before_layers();
        }
        let mut talk = served.connect();
        let task = id.to_string();

        let steps = talk.call(
            "workspace_read",
            json!({ "task": task, "fields": ["steps"] }),
        );
        assert!(facts_of(&steps, &task).is_empty(), "{}", text(&steps));
        assert!(!text(&steps).contains("2030-03-04"), "{}", text(&steps));

        let tags = talk.call(
            "workspace_read",
            json!({ "task": task, "fields": ["tags"] }),
        );
        assert_eq!(facts_of(&tags, &task), ["tags #home"], "{}", text(&tags));
        assert!(!text(&tags).contains("2030-03-04"), "{}", text(&tags));

        let date = talk.call(
            "workspace_read",
            json!({ "task": task, "fields": ["date"] }),
        );
        assert_eq!(
            facts_of(&date, &task),
            ["date 2030-03-04"],
            "{}",
            text(&date)
        );
    }
}

#[test]
fn a_task_with_no_facts_reads_with_no_facts_line() {
    let served = Served::new();
    let id = served.person().id_of("algo mio").to_string();
    let mut talk = served.connect();

    let said = talk.call("workspace_read", json!({ "task": id }));

    assert!(facts_of(&said, &id).is_empty(), "{}", text(&said));
}

#[test]
fn a_plain_text_read_of_a_dated_task_is_stable() {
    let served = Served::new();
    let person = served.person();
    let id = person.id_of("algo mio");
    person.dates(id, "2099-03-04");
    person.tags(id, "home");
    person.kept_before_layers();
    let mut talk = served.connect();

    let said = talk.call("workspace_read", json!({ "task": id.to_string() }));

    insta::assert_snapshot!(text(&said).replace(&id.to_string(), "[id]"));
}

#[test]
fn a_section_read_by_its_title_brings_that_section_and_its_marks() {
    let served = Served::new();
    let doc = served.person().writes_doc(
        "# Plan\n\nThe walk is **cached**.\n\n## Later\n\nA ==pen=={green} line and plain words.\n\n## End\n\nlast words\n",
    );
    let mut talk = served.connect();

    let part = talk.call(
        "workspace_read",
        json!({ "doc": doc, "section": "## later" }),
    );
    let body = shown(&part)["body"].as_str().unwrap();
    assert!(body.contains("plain words"), "{part}");
    assert!(!body.contains("cached"), "{part}");
    assert!(!body.contains("last words"), "{part}");

    let marks = talk.call(
        "workspace_read",
        json!({ "doc": doc, "view": "marks", "section": "Later" }),
    );
    assert_eq!(
        shown(&marks)["marks"],
        json!([{ "at": 1, "section": "Later", "marks": [{ "line": 7, "said": "==pen=={green}" }] }]),
        "{marks}"
    );

    let unknown = talk.refused(
        "workspace_read",
        json!({ "doc": doc, "view": "marks", "section": "Nope" }),
    );
    assert!(unknown.contains("Later"), "{unknown}");
}

fn filler(chars: usize) -> String {
    let mut body = String::new();
    let mut n = 0;
    while body.chars().count() < chars {
        n += 1;
        body.push_str(&format!("Line {n} with words that fill the space.\n\n"));
    }
    body
}

#[test]
fn a_long_document_read_whole_names_every_heading_in_its_text_with_its_at_and_lines() {
    let served = Served::new();
    let body = format!(
        "# Handbook\n\n## Chapter A\n\n### Part A1\n\n{}## Chapter B\n\n### Part B1\n\n#### Detail B1x\n\n{}",
        filler(6_000),
        filler(7_000)
    );
    assert!(body.chars().count() > 12_000);
    let doc = served.person().writes_doc(&body);
    let mut talk = served.connect();

    let said = talk.call("workspace_read", json!({ "doc": doc }));

    let told = text(&said);
    assert!(told.contains("rather than the whole of it"), "{told}");
    assert!(
        told.contains("Its outline, each heading with the `at` that `section` takes:"),
        "{told}"
    );
    let outline = shown(&said)["outline"].as_array().unwrap();
    assert_eq!(outline.len(), 5, "{said}");
    for one in outline {
        let line = format!(
            "{} (at {})  ·  lines {}-{}, {} chars",
            one["title"].as_str().unwrap(),
            one["at"],
            one["line"],
            one["to"],
            one["chars"]
        );
        assert!(told.contains(&line), "{line}\n{told}");
    }
    assert!(told.contains("\nHandbook (at 0)  ·  lines 1-"), "{told}");
    assert!(told.contains("\n  Chapter A (at 1)  ·  lines 3-"), "{told}");
    assert!(told.contains("\n    Part A1 (at 2)  ·  lines 5-"), "{told}");
    assert!(told.contains("\n  Chapter B (at 3)  ·  lines "), "{told}");
    let hint = shown(&said)["said"].as_str().unwrap_or_default();
    assert!(
        hint.contains("`section`") && !hint.contains("(at "),
        "{said}"
    );
    assert_eq!(shown(&said)["whole"], false, "{said}");
    assert!(shown(&said).get("body").is_none(), "{said}");
}

#[test]
fn a_long_document_without_headings_says_it_has_none_and_reads_by_lines_or_characters() {
    let served = Served::new();
    let body = format!("Plain notes\n\n{}", filler(13_000));
    let doc = served.person().writes_doc(&body);
    let mut talk = served.connect();

    let said = talk.call("workspace_read", json!({ "doc": doc }));

    let told = text(&said);
    assert!(
        told.contains("It has no headings, so it reads only by lines or by characters."),
        "{told}"
    );
    assert!(!told.contains("Its outline"), "{told}");
    let hint = shown(&said)["said"].as_str().unwrap_or_default();
    assert!(
        hint.contains("`section`") && !hint.contains("(at "),
        "{said}"
    );
}

#[test]
fn a_long_document_with_more_than_a_hundred_and_twenty_headings_says_how_many_are_left_out() {
    let served = Served::new();
    let mut body = String::from("# Log\n\n");
    for n in 1..=150 {
        body.push_str(&format!(
            "## Entry {n}\n\nWork done that day, in words, {}\n\n",
            "and more words. ".repeat(6)
        ));
    }
    assert!(body.chars().count() > 12_000);
    let doc = served.person().writes_doc(&body);
    let mut talk = served.connect();

    let said = talk.call("workspace_read", json!({ "doc": doc }));

    let left = shown(&said)["outline_left"].as_u64().unwrap();
    let held = shown(&said)["outline"].as_array().unwrap().len();
    assert!(left > 0, "{said}");
    assert_eq!(held as u64 + left, 151, "{said}");
    let told = text(&said);
    assert!(told.contains(&format!("{left} ")), "{told}");
    assert!(told.contains("Entry 1 (at 1)"), "{told}");
    let hint = shown(&said)["said"].as_str().unwrap_or_default();
    assert!(
        hint.contains("`section`") && !hint.contains("(at "),
        "{said}"
    );
}

#[test]
fn the_card_of_a_document_keeps_its_text_line_by_line() {
    let served = Served::new();
    let doc = served
        .person()
        .writes_doc("# Plan\n\nIntro.\n\n## One\n\nA.\n\n### Deep\n\nB.\n\n## Two\n\nC.\n");
    let mut talk = served.connect();

    let said = talk.call("workspace_read", json!({ "doc": doc, "view": "card" }));

    let told = text(&said);
    for line in [
        "Plan (at 0)  ·  lines 1-15, 53 chars",
        "\n  One (at 1)  ·  lines 5-11, 25 chars",
        "\n    Deep (at 2)  ·  lines 9-11, 13 chars",
        "\n  Two (at 3)  ·  lines 13-15, 11 chars",
    ] {
        assert!(told.contains(line), "{line}\n{told}");
    }
}

#[test]
fn reading_from_past_the_end_answers_empty_and_says_where_the_page_ends() {
    let served = Served::new();
    let doc = served.person().writes_doc("# Recetas\n\narroz\n");
    let mut talk = served.connect();

    for asked in [json!({ "from": 40 }), json!({ "from": 40, "to": 50 })] {
        let mut args = asked.clone();
        args["doc"] = json!(doc);
        let said = talk.call("workspace_read", args);
        assert_eq!(shown(&said)["past_end"], true, "{asked}: {said}");
        assert_eq!(shown(&said)["last"], 3, "{asked}: {said}");
        assert_eq!(shown(&said)["from"], 40, "{asked}: {said}");
        assert_eq!(shown(&said)["body"], "", "{asked}: {said}");
        assert_eq!(shown(&said)["whole"], false, "{asked}: {said}");
    }
}

#[test]
fn a_patch_by_lines_from_past_the_end_is_refused_and_leaves_the_document() {
    let served = Served::new();
    let doc = served.person().writes_doc("# Recetas\n\narroz\n");
    let mut talk = served.connect();
    let first = talk.call("workspace_read", json!({ "doc": doc }));
    let print = shown(&first)["print"].as_str().unwrap().to_string();

    let said = talk.refused(
        "doc_edit",
        json!({ "mode": "patch", "doc": doc, "print": print, "from": 40, "to": 41, "content": "otra cosa\n" }),
    );
    assert!(said.contains("ends at line"), "{said}");

    let after = talk.call("workspace_read", json!({ "doc": doc }));
    assert_eq!(shown(&after)["body"], "# Recetas\n\narroz\n");
    assert_eq!(shown(&after)["print"], json!(print));
}
