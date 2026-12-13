use std::io::Write;
use std::process::{Command, Stdio};

use tempfile::TempDir;

mod person;

struct Served {
    home: TempDir,
    told: std::cell::RefCell<Vec<(&'static str, std::path::PathBuf)>>,
}

impl Served {
    fn new() -> Self {
        let served = Self {
            home: tempfile::tempdir().unwrap(),
            told: std::cell::RefCell::default(),
        };
        let person = served.person();
        person.begins("algo mio");
        person.lets_the_agent_in();
        served
    }

    fn person(&self) -> person::Person {
        person::Person::at(self.home.path())
    }

    fn command(&self) -> Command {
        let root = self.home.path();
        let mut command = Command::new(env!("CARGO_BIN_EXE_tisty"));
        command
            .env("TISTY_DATA", root.join("data"))
            .env("TISTY_CONFIG", root.join("config"))
            .env("TISTY_CACHE", root.join("cache"))
            .env("TZ", "America/Santiago")
            .env("NO_COLOR", "1")
            .env("LANG", "en_US.UTF-8")
            .env_remove("LC_ALL");
        for (named, at) in self.told.borrow().iter() {
            command.env(named, at);
        }
        command
    }

    fn call(&self, name: &str, args: serde_json::Value) -> serde_json::Value {
        let said = serde_json::json!({
            "jsonrpc": "2.0",
            "id": 2,
            "method": "tools/call",
            "params": { "name": name, "arguments": args },
        })
        .to_string();
        self.talk(&[
            &serde_json::json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": "initialize",
                "params": { "protocolVersion": "2025-06-18", "capabilities": {},
                            "clientInfo": { "name": "test", "version": "1" } },
            })
            .to_string(),
            &said,
        ])
        .into_iter()
        .find(|one| one["id"] == 2)
        .unwrap()
    }

    fn talk(&self, said: &[&str]) -> Vec<serde_json::Value> {
        let mut child = self
            .command()
            .arg("mcp")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        {
            let mut asks = child.stdin.take().unwrap();
            for one in said {
                writeln!(asks, "{one}").unwrap();
            }
        }
        let out = child.wait_with_output().unwrap();
        String::from_utf8_lossy(&out.stdout)
            .lines()
            .filter_map(|line| serde_json::from_str(line).ok())
            .collect()
    }

    fn wrote(&self, body: &str, page_of: Option<&str>) -> String {
        let args = match page_of {
            Some(up) => serde_json::json!({ "body": body, "page_of": up, "anyway": true }),
            None => serde_json::json!({ "body": body, "anyway": true }),
        };
        self.call("doc_create", args)["result"]["structuredContent"]["doc"]
            .as_str()
            .unwrap()
            .to_string()
    }

    fn body_of(&self, doc: &str) -> String {
        self.call("workspace_read", serde_json::json!({ "doc": doc }))["result"]["structuredContent"]["body"]
            .as_str()
            .unwrap_or_default()
            .to_string()
    }

    fn print_of(&self, doc: &str) -> String {
        self.call("workspace_read", serde_json::json!({ "doc": doc }))["result"]["structuredContent"]["print"]
            .as_str()
            .unwrap_or_default()
            .to_string()
    }

    fn pages_read(&self, doc: &str) -> Vec<String> {
        let said = self.call("workspace_read", serde_json::json!({ "doc": doc }));
        said["result"]["structuredContent"]["pages"]
            .as_array()
            .unwrap()
            .iter()
            .map(|one| one.as_str().unwrap().to_string())
            .collect()
    }

    /// The order the log itself holds, read straight from the store. `pages_read` is derived from
    /// the text, so only this can say whether a write settled the keys behind it.
    fn pages_logged(&self, doc: &str) -> Vec<String> {
        let events = tisty_core::store::read_all(self.data().join("store")).unwrap();
        let state = tisty_core::State::replay(&events);
        let kept = state.docs.values().find(|one| one.file == doc).unwrap();
        state
            .pages_of(kept.id)
            .iter()
            .map(|one| one.file.clone())
            .collect()
    }

    fn data(&self) -> std::path::PathBuf {
        self.home.path().join("data")
    }
}

fn copied(from: &std::path::Path, into: &std::path::Path) {
    std::fs::create_dir_all(into).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let at = into.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copied(&entry.path(), &at);
        } else {
            std::fs::copy(entry.path(), at).unwrap();
        }
    }
}

#[test]
fn a_page_written_by_an_assistant_is_named_at_the_end_of_its_document() {
    let served = Served::new();
    let book = served.wrote("# Actas\n\nlas de este año.", None);
    let page = served.wrote("# Marzo\n\nlo que se dijo.", Some(&book));

    let body = served.body_of(&book);
    assert!(
        body.contains(&format!("![Marzo](tisty:doc/{page})")),
        "the document has to say where the page goes: {body}"
    );
    assert!(
        body.starts_with("# Actas\n\nlas de este año."),
        "and nothing that was written before may be touched: {body}"
    );
}

#[test]
fn a_page_titled_with_brackets_still_sits_where_its_document_names_it() {
    let served = Served::new();
    let book = served.wrote("# Actas\n\nlas de este ano.", None);
    let one = served.wrote("# Capitulo 1 [borrador]", Some(&book));
    let two = served.wrote("# Capitulo 2", Some(&book));

    assert_eq!(
        served.pages_read(&book),
        vec![one, two],
        "a title with brackets must not shove the page to the end"
    );
}

#[test]
fn moving_the_line_that_names_a_page_moves_the_page() {
    let served = Served::new();
    let book = served.wrote("# Actas\n\nlas de este año.", None);
    let one = served.wrote("# Marzo", Some(&book));
    let two = served.wrote("# Abril", Some(&book));

    assert_eq!(served.pages_read(&book), vec![one.clone(), two.clone()]);

    let said = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "patch",
            "doc": book,
            "old": format!("![Marzo](tisty:doc/{one})\n\n![Abril](tisty:doc/{two})"),
            "content": format!("![Abril](tisty:doc/{two})\n\n![Marzo](tisty:doc/{one})"),
        }),
    );

    assert!(said["result"]["isError"].as_bool() != Some(true), "{said}");
    assert_eq!(served.pages_read(&book), vec![two, one]);
}

fn cut_loose(served: &Served, book: &str, page: &str) {
    let body = served.body_of(book);
    let line = body
        .lines()
        .find(|one| one.contains(&format!("tisty:doc/{page}")))
        .expect("the page is named in the text")
        .to_string();
    served.call(
        "doc_edit",
        serde_json::json!({ "mode": "patch", "doc": book, "old": format!("\n{line}\n"), "content": "" }),
    );
}

#[test]
fn someone_else_s_document_is_never_hung_under_the_person_s_own() {
    let served = Served::new();
    let book = served.wrote(
        "# Actas

de este año.",
        None,
    );
    let hers = served.theirs(
        "# De Ana

lo suyo.",
    );

    let said = served.refused(
        "doc_organize",
        serde_json::json!({ "action": "add_page", "docs": [hers], "parent": book }),
    );
    assert!(said.contains("someone else's writing"), "{said}");
    assert!(!served.body_of(&book).contains(&hers));
}

#[test]
fn hanging_a_document_as_a_page_writes_the_line_that_names_it_at_the_end() {
    let served = Served::new();
    let book = served.wrote("# Actas\n\nde este año.", None);
    let one = served.wrote("# Marzo", Some(&book));
    let loose = served.wrote("# Suelto\n\nun documento aparte.", None);

    let said = served.call(
        "doc_organize",
        serde_json::json!({ "action": "add_page", "docs": [loose], "parent": book }),
    );
    assert!(said["result"]["isError"].as_bool() != Some(true), "{said}");

    assert_eq!(served.pages_read(&book), vec![one, loose.clone()]);

    let body = served.body_of(&book);
    assert!(
        body.contains(&format!("tisty:doc/{loose}")),
        "hanging it names it in the text, so it has a place to be read in: {body}"
    );
    assert_eq!(
        body.matches(&format!("tisty:doc/{loose}")).count(),
        1,
        "{body}"
    );

    let again = served.call(
        "doc_organize",
        serde_json::json!({ "action": "add_page", "docs": [loose], "parent": book }),
    );
    assert!(
        again["result"]["isError"].as_bool() != Some(true),
        "{again}"
    );
    assert_eq!(
        served.body_of(&book),
        body,
        "hanging what already hangs there writes nothing"
    );
}

#[test]
fn naming_a_hung_page_in_the_text_with_edit_doc_moves_it_from_the_end_to_where_it_is_named() {
    let served = Served::new();
    let book = served.wrote("# Actas\n\nde este año.", None);
    let one = served.wrote("# Marzo", Some(&book));
    let two = served.wrote("# Abril", Some(&book));
    let loose = served.wrote("# Enero\n\nun documento aparte.", None);

    served.call(
        "doc_organize",
        serde_json::json!({ "action": "add_page", "docs": [loose], "parent": book }),
    );
    assert_eq!(
        served.pages_read(&book),
        vec![one.clone(), two.clone(), loose.clone()]
    );

    let old = format!("![Marzo](tisty:doc/{one})\n\n");
    let new = format!("![Enero](tisty:doc/{loose})\n\n{old}");
    let said = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "patch", "doc": book, "old": old, "content": new }),
    );
    assert!(said["result"]["isError"].as_bool() != Some(true), "{said}");

    assert_eq!(served.pages_read(&book), vec![loose, one, two]);
}

#[test]
fn pages_hung_together_are_named_in_one_write_and_ordered_afterwards() {
    let served = Served::new();
    let book = served.wrote("# Actas\n\nde este año.", None);
    let one = served.wrote("# Marzo", Some(&book));
    let a = served.wrote("# Suelto A\n\ncontenido.", None);
    let b = served.wrote("# Suelto B\n\ncontenido.", None);

    served.call(
        "doc_organize",
        serde_json::json!({ "action": "add_page", "docs": [&a, &b], "parent": book }),
    );

    assert_eq!(
        served.pages_read(&book),
        vec![one.clone(), a.clone(), b.clone()]
    );
    let body = served.body_of(&book);
    for which in [&a, &b] {
        assert_eq!(
            body.matches(&format!("tisty:doc/{which}")).count(),
            1,
            "{body}"
        );
    }

    let said = served.call(
        "doc_organize",
        serde_json::json!({ "action": "reorder_pages", "parent": &book, "order": [&b, &a] }),
    );
    assert!(said["result"]["isError"].as_bool() != Some(true), "{said}");

    assert_eq!(served.pages_read(&book), vec![one, b, a]);
}

#[test]
fn a_page_order_pulled_in_from_another_machine_settles_to_match_this_machines_own_text_on_the_next_write()
 {
    let here = Served::new();
    let book = here.wrote("# Actas\n\nde este ano.", None);
    let one = here.wrote("# Marzo", Some(&book));
    let two = here.wrote("# Abril", Some(&book));
    assert_eq!(here.pages_read(&book), vec![one.clone(), two.clone()]);

    // A second machine pulls this store, then swaps the two pages on its own, offline.
    let there = Served::new();
    copied(&here.data().join("docs"), &there.data().join("docs"));
    copied(&here.data().join("store"), &there.data().join("store"));
    let old = format!("![Marzo](tisty:doc/{one})\n\n![Abril](tisty:doc/{two})");
    let new = format!("![Abril](tisty:doc/{two})\n\n![Marzo](tisty:doc/{one})");
    let said = there.call(
        "doc_edit",
        serde_json::json!({ "mode": "patch", "doc": book, "old": old, "content": new }),
    );
    assert!(said["result"]["isError"].as_bool() != Some(true), "{said}");
    assert_eq!(there.pages_read(&book), vec![two.clone(), one.clone()]);

    // Pulling that swap back into the first machine's own store, without touching its own copy
    // of the document's text, leaves the tree and the visible text disagreeing about the order.
    for device in std::fs::read_dir(there.data().join("store")).unwrap() {
        let device = device.unwrap();
        if !device.path().is_dir() {
            continue;
        }
        copied(
            &device.path(),
            &here.data().join("store").join(device.file_name()),
        );
    }
    assert_eq!(
        here.body_of(&book),
        format!("# Actas\n\nde este ano.\n\n{old}\n"),
        "this machine's own file on disk still reads the way it always did"
    );
    assert_eq!(
        here.pages_read(&book),
        vec![one.clone(), two.clone()],
        "and what it is read as follows that text, whatever order the log arrived carrying"
    );
    assert_eq!(
        here.pages_logged(&book),
        vec![two.clone(), one.clone()],
        "while the log underneath is still carrying the order that arrived"
    );

    // The next write on this machine settles the order back to what its own text says.
    let said = here.call(
        "doc_edit",
        serde_json::json!({ "mode": "append", "doc": book, "content": "Fin." }),
    );
    assert!(said["result"]["isError"].as_bool() != Some(true), "{said}");
    assert_eq!(
        here.pages_logged(&book),
        vec![one.clone(), two.clone()],
        "saving settles the log back to what the text in front of the person says"
    );
    assert_eq!(here.pages_read(&book), vec![one, two]);
}

impl Served {
    /// Someone else's writing, kept the way a copy received from them is.
    fn theirs(&self, body: &str) -> String {
        self.wrote(
            "# Mío

algo.",
            None,
        );
        let store = self.data().join("store");
        let events = tisty_core::store::read_all(&store).unwrap();
        let device = events.last().unwrap().device.clone();
        let made = tisty_core::docs::create(&self.data().join("docs"), &device, body).unwrap();
        tisty_core::Store::open(&store, device)
            .unwrap()
            .append(tisty_core::Op::DocAdd {
                id: ulid::Ulid::generate(),
                d: tisty_core::event::DocAdd {
                    file: made.id.clone(),
                    order: "z0".into(),
                    said: Some(tisty_core::event::Said::of(body)),
                    guest: true,
                    by: Some("ana".into()),
                    ..Default::default()
                },
            })
            .unwrap();
        made.id
    }

    fn bolt(&self, doc: &str) {
        let store = self.data().join("store");
        let events = tisty_core::store::read_all(&store).unwrap();
        let state = tisty_core::State::replay(&events);
        let kept = state.docs.values().find(|one| one.file == doc).unwrap();
        let device = events.last().unwrap().device.clone();
        let mut open = tisty_core::Store::open(&store, device).unwrap();
        open.append(tisty_core::Op::DocLock { id: kept.id })
            .unwrap();
    }

    fn said(&self, name: &str, args: serde_json::Value) -> String {
        let told = self.call(name, args);
        assert!(told["result"]["isError"].as_bool() != Some(true), "{told}");
        told["result"]["content"][0]["text"]
            .as_str()
            .unwrap_or_default()
            .to_string()
    }

    fn refused(&self, name: &str, args: serde_json::Value) -> String {
        let said = self.call(name, args);
        assert_eq!(
            said["result"]["isError"].as_bool(),
            Some(true),
            "{name} went through: {said}"
        );
        said["result"]["content"][0]["text"]
            .as_str()
            .unwrap_or_default()
            .to_string()
    }
}

#[test]
fn a_locked_document_turns_away_every_way_an_assistant_has_of_writing() {
    let served = Served::new();
    let book = served.wrote("# Minuta\n\nlo que dije", None);
    served.bolt(&book);

    for (name, args) in [
        (
            "doc_edit",
            serde_json::json!({ "mode": "append", "doc": &book, "content": "y algo mas" }),
        ),
        (
            "doc_edit",
            serde_json::json!({ "mode": "patch", "doc": &book, "old": "lo que dije", "content": "otra cosa" }),
        ),
    ] {
        let why = served.refused(name, args);
        assert!(why.contains("locked"), "{name} said: {why}");
    }
    assert_eq!(served.body_of(&book).trim_end(), "# Minuta\n\nlo que dije");
}

#[test]
fn a_locked_book_gains_no_page_and_keeps_the_ones_it_has() {
    let served = Served::new();
    let book = served.wrote("# Curso", None);
    let page = served.wrote("# Clase uno", Some(&book));
    let loose = served.wrote("# Suelto", None);
    served.bolt(&book);

    let why = served.refused(
        "doc_create",
        serde_json::json!({ "body": "# Clase dos", "page_of": &book }),
    );
    assert!(why.contains("locked"), "{why}");

    let why = served.refused(
        "doc_organize",
        serde_json::json!({ "action": "add_page", "docs": [&loose], "parent": &book }),
    );
    assert!(why.contains("locked"), "{why}");

    let why = served.refused(
        "doc_organize",
        serde_json::json!({ "action": "remove_page", "docs": [&page ]}),
    );
    assert!(why.contains("locked"), "{why}");
    assert_eq!(served.pages_read(&book), vec![page]);
}

#[test]
fn a_page_of_a_locked_book_is_shut_as_tightly_as_the_book() {
    let served = Served::new();
    let book = served.wrote("# Curso", None);
    let page = served.wrote("# Clase uno", Some(&book));
    served.bolt(&book);

    let why = served.refused(
        "doc_edit",
        serde_json::json!({ "mode": "append", "doc": &page, "content": "y algo mas" }),
    );

    assert!(why.contains("locked"), "{why}");
    assert!(
        served.call("workspace_read", serde_json::json!({ "doc": &page }))["result"]["structuredContent"]
            ["locked"]
            .as_bool()
            .unwrap(),
        "read has to say so before an assistant tries"
    );
}

#[test]
fn rewriting_a_document_leaves_none_of_its_pages_with_nothing_pointing_at_it() {
    let served = Served::new();
    let book = served.wrote("# Curso\n\nlo que hay", None);
    let page = served.wrote("# Clase uno", Some(&book));
    let print =
        served.call("workspace_read", serde_json::json!({ "doc": &book }))["result"]["structuredContent"]
            ["print"]
            .as_str()
            .unwrap()
            .to_string();

    let said = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "rewrite", "doc": &book, "print": print, "content": "# Curso\n\notra cosa" }),
    );

    assert_ne!(said["result"]["isError"].as_bool(), Some(true), "{said}");
    assert_eq!(served.pages_read(&book), vec![page.clone()]);
    let body = served.body_of(&book);
    assert!(
        body.contains(&format!("tisty:doc/{page}")),
        "the page was left with nothing pointing at it: {body}"
    );
    assert!(body.contains("otra cosa"), "what was sent is still there");
}

#[test]
fn an_edit_that_takes_out_the_line_naming_a_page_says_which_page_it_left_loose() {
    let served = Served::new();
    let book = served.wrote("# Curso\n\n## Notas\n\nlo que hay", None);
    let page = served.wrote("# Clase uno", Some(&book));
    let print = served.call(
        "workspace_read",
        serde_json::json!({ "doc": &book , "view": "card"}),
    )["result"]["structuredContent"]["print"]
        .as_str()
        .unwrap()
        .to_string();

    let said = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "patch", "doc": &book, "section": 1, "content": "## Notas\n\notra cosa\n", "print": print }),
    );

    assert_ne!(said["result"]["isError"].as_bool(), Some(true), "{said}");
    let told = said["result"]["content"][0]["text"].as_str().unwrap();
    assert!(
        told.contains("Clase uno") && told.contains("nothing in this document points there now"),
        "an edit that leaves a page unnamed has to say so: {told}"
    );
    assert_eq!(
        said["result"]["structuredContent"]["loose"],
        serde_json::json!([page]),
        "{said}"
    );
    assert_eq!(
        served.pages_read(&book),
        vec![page],
        "the page itself is not lost, only the line naming it"
    );
}

#[test]
fn an_edit_that_moves_the_line_naming_a_page_leaves_nothing_loose() {
    let served = Served::new();
    let book = served.wrote("# Curso\n\nuno\n\ndos", None);
    let page = served.wrote("# Clase uno", Some(&book));
    let card = format!("![Clase uno](tisty:doc/{page})");

    let said = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "patch",
            "doc": &book,
            "old": format!("uno\n\ndos\n\n{card}"),
            "content": format!("uno\n\n{card}\n\ndos"),
        }),
    );

    assert_ne!(said["result"]["isError"].as_bool(), Some(true), "{said}");
    let told = said["result"]["content"][0]["text"].as_str().unwrap();
    assert!(
        !told.contains("points there now"),
        "moving the line is not leaving it loose: {told}"
    );
    assert_eq!(
        said["result"]["structuredContent"]["loose"],
        serde_json::json!([]),
        "{said}"
    );
}

#[test]
fn a_page_is_moved_before_another_in_one_call_and_the_reading_order_follows() {
    let served = Served::new();
    let book = served.wrote("# Curso\n\nlo que hay", None);
    let one = served.wrote("# Clase uno", Some(&book));
    let two = served.wrote("# Clase dos", Some(&book));
    let three = served.wrote("# Clase tres", Some(&book));

    let said = served.call(
        "doc_organize",
        serde_json::json!({ "action": "add_page", "docs": [&three], "parent": &book, "before": &one }),
    );

    assert_ne!(said["result"]["isError"].as_bool(), Some(true), "{said}");
    assert_eq!(
        served.pages_read(&book),
        vec![three.clone(), one.clone(), two.clone()],
        "the page did not move"
    );
    let body = served.body_of(&book);
    let at = |id: &str| body.find(&format!("tisty:doc/{id}")).unwrap();
    assert!(at(&three) < at(&one) && at(&one) < at(&two), "{body}");
    assert_eq!(
        body.matches(&format!("tisty:doc/{three}")).count(),
        1,
        "the line was copied rather than moved: {body}"
    );
}

#[test]
fn a_page_hung_and_placed_in_one_call_is_named_where_it_was_asked_for() {
    let served = Served::new();
    let book = served.wrote("# Curso\n\nlo que hay", None);
    let one = served.wrote("# Clase uno", Some(&book));
    let loose = served.wrote("# Clase suelta", None);

    let said = served.call(
        "doc_organize",
        serde_json::json!({ "action": "add_page", "docs": [&loose], "parent": &book, "before": &one }),
    );

    assert_ne!(said["result"]["isError"].as_bool(), Some(true), "{said}");
    assert_eq!(served.pages_read(&book), vec![loose.clone(), one.clone()]);
    assert!(
        served
            .body_of(&book)
            .contains(&format!("tisty:doc/{loose}")),
        "a page hung with `before` is named in the body"
    );
}

#[test]
fn a_page_whose_line_carries_words_of_their_own_is_not_moved_over_them() {
    let served = Served::new();
    let book = served.wrote("# Curso\n\nlo que hay", None);
    let one = served.wrote("# Clase uno", Some(&book));
    let two = served.wrote("# Clase dos", Some(&book));
    let print =
        served.call("workspace_read", serde_json::json!({ "doc": &book }))["result"]["structuredContent"]
            ["print"]
            .as_str()
            .unwrap()
            .to_string();
    let mine = format!(
        "# Curso\n\n![Clase uno](tisty:doc/{one})\n\nLa puerta se ve en ![Clase dos](tisty:doc/{two}) y ahi se explica.\n"
    );
    served.call(
        "doc_edit",
        serde_json::json!({ "mode": "rewrite", "doc": &book, "print": print, "content": &mine }),
    );

    let said = served.call(
        "doc_organize",
        serde_json::json!({ "action": "add_page", "docs": [&two], "parent": &book, "before": &one }),
    );

    assert_eq!(said["result"]["isError"].as_bool(), Some(true), "{said}");
    let body = served.body_of(&book);
    assert!(
        body.contains("La puerta se ve en") && body.contains("y ahi se explica"),
        "the words around the line were carried off with it: {body}"
    );
}

fn shaped(served: &Served, body: &str) -> (String, Vec<String>) {
    let book = served.wrote("# Libro\n\nintro", None);
    let pages: Vec<String> = (0..3)
        .map(|n| served.wrote(&format!("# Cap {n}\n\nx."), Some(&book)))
        .collect();
    let print =
        served.call("workspace_read", serde_json::json!({ "doc": &book }))["result"]["structuredContent"]
            ["print"]
            .as_str()
            .unwrap()
            .to_string();
    let mine = body
        .replace("{0}", &pages[0])
        .replace("{1}", &pages[1])
        .replace("{2}", &pages[2]);
    let said = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "rewrite", "doc": &book, "print": print, "content": mine }),
    );
    assert_ne!(said["result"]["isError"].as_bool(), Some(true), "{said}");
    (book, pages)
}

#[test]
fn a_line_naming_two_pages_is_not_pulled_apart_to_move_one_of_them() {
    let served = Served::new();
    let (book, pages) = shaped(
        &served,
        "# Libro\n\nintro\n\n![A](tisty:doc/{0}) y ![B](tisty:doc/{1})\n\n![C](tisty:doc/{2})\n",
    );

    let said = served.call(
        "doc_organize",
        serde_json::json!({ "action": "add_page", "docs": [&pages[1]], "parent": &book, "after": &pages[2] }),
    );

    assert_eq!(said["result"]["isError"].as_bool(), Some(true), "{said}");
    let body = served.body_of(&book);
    assert!(
        body.contains(&format!("tisty:doc/{}", pages[0])) && body.contains(" y "),
        "the other page on that line went with it: {body}"
    );
}

#[test]
fn a_page_named_inside_a_table_is_not_a_place_to_write_beside() {
    let served = Served::new();
    let (book, pages) = shaped(
        &served,
        "# Libro\n\n| uno | dos |\n| --- | --- |\n| ![A](tisty:doc/{0}) | ok |\n| otra | ya |\n\n![B](tisty:doc/{1})\n\n![C](tisty:doc/{2})\n",
    );

    let said = served.call(
        "doc_organize",
        serde_json::json!({ "action": "add_page", "docs": [&pages[1]], "parent": &book, "after": &pages[0] }),
    );

    assert_eq!(said["result"]["isError"].as_bool(), Some(true), "{said}");
    assert!(
        served.body_of(&book).contains("| otra | ya |"),
        "the table was broken in two: {}",
        served.body_of(&book)
    );
}

#[test]
fn a_page_named_the_other_ways_markdown_allows_is_moved_and_not_copied() {
    for body in [
        "# Libro\n\nintro\n\n![A](<tisty:doc/{0}>)\n\n![B](tisty:doc/{1})\n\n![C](tisty:doc/{2})\n",
        "# Libro\n\nintro\n\n![A](tisty:doc/{0} \"la clase\")\n\n![B](tisty:doc/{1})\n\n![C](tisty:doc/{2})\n",
    ] {
        let served = Served::new();
        let (book, pages) = shaped(&served, body);

        let said = served.call(
            "doc_organize",
            serde_json::json!({ "action": "add_page", "docs": [&pages[0]], "parent": &book, "after": &pages[2] }),
        );

        assert_ne!(said["result"]["isError"].as_bool(), Some(true), "{said}");
        let now = served.body_of(&book);
        assert_eq!(
            now.matches(&format!("tisty:doc/{}", pages[0])).count(),
            1,
            "the line was copied rather than moved: {now}"
        );
        assert_eq!(
            served.pages_read(&book),
            vec![pages[1].clone(), pages[2].clone(), pages[0].clone()],
            "{now}"
        );
    }
}

#[test]
fn a_page_named_on_the_first_line_is_not_written_above() {
    let served = Served::new();
    let (book, pages) = shaped(
        &served,
        "![A](tisty:doc/{0})\n\n![B](tisty:doc/{1})\n\n![C](tisty:doc/{2})\n",
    );

    let said = served.call(
        "doc_organize",
        serde_json::json!({ "action": "add_page", "docs": [&pages[1]], "parent": &book, "before": &pages[0] }),
    );

    assert_eq!(said["result"]["isError"].as_bool(), Some(true), "{said}");
    assert!(
        served
            .body_of(&book)
            .starts_with(&format!("![A](tisty:doc/{}", pages[0])),
        "the document would have been given a new title"
    );
}

#[test]
fn a_page_moved_after_another_lands_on_the_far_side_of_it() {
    let served = Served::new();
    let book = served.wrote("# Libro\n\nintro", None);
    let one = served.wrote("# Uno", Some(&book));
    let two = served.wrote("# Dos", Some(&book));
    let three = served.wrote("# Tres", Some(&book));

    let said = served.call(
        "doc_organize",
        serde_json::json!({ "action": "add_page", "docs": [&one], "parent": &book, "after": &three }),
    );

    assert_ne!(said["result"]["isError"].as_bool(), Some(true), "{said}");
    assert_eq!(served.pages_read(&book), vec![two, three, one]);
}

#[test]
fn a_book_whose_pages_no_line_names_is_put_in_order_a_page_at_a_time() {
    let served = Served::new();
    let book = served.wrote("# Libro\n\nintro", None);
    let loose: Vec<String> = (0..3)
        .map(|n| {
            let one = served.wrote(&format!("# Cap {n}\n\nx."), None);
            served.call(
                "doc_organize",
                serde_json::json!({ "action": "add_page", "docs": [&one], "parent": &book }),
            );
            cut_loose(&served, &book, &one);
            one
        })
        .collect();
    assert!(
        !served.body_of(&book).contains("tisty:doc/"),
        "no line names any of them to begin with"
    );

    for one in &loose {
        let said = served.call(
            "doc_organize",
            serde_json::json!({ "action": "add_page", "docs": [one], "parent": &book, "position": "last" }),
        );
        assert_ne!(said["result"]["isError"].as_bool(), Some(true), "{said}");
    }

    assert_eq!(served.pages_read(&book), loose);
    let body = served.body_of(&book);
    for one in &loose {
        assert_eq!(
            body.matches(&format!("tisty:doc/{one}")).count(),
            1,
            "{body}"
        );
    }
    assert!(
        body.starts_with("# Libro"),
        "the title was left alone: {body}"
    );
}

#[test]
fn a_page_sent_first_goes_before_every_page_the_document_names() {
    let served = Served::new();
    let book = served.wrote("# Libro\n\nintro", None);
    let one = served.wrote("# Uno", Some(&book));
    let two = served.wrote("# Dos", Some(&book));
    let three = served.wrote("# Tres", Some(&book));

    let said = served.call(
        "doc_organize",
        serde_json::json!({ "action": "add_page", "docs": [&three], "parent": &book, "position": "first" }),
    );

    assert_ne!(said["result"]["isError"].as_bool(), Some(true), "{said}");
    assert_eq!(served.pages_read(&book), vec![three, one, two]);
}

#[test]
fn a_place_that_is_neither_first_nor_last_is_refused_and_so_are_two_at_once() {
    let served = Served::new();
    let book = served.wrote("# Libro\n\nintro", None);
    let one = served.wrote("# Uno", Some(&book));
    let two = served.wrote("# Dos", Some(&book));

    for args in [
        serde_json::json!({ "action": "add_page", "docs": [&two], "parent": &book, "position": "middle" }),
        serde_json::json!({ "action": "add_page", "docs": [&two], "parent": &book, "position": "last", "after": &one }),
    ] {
        let said = served.call("doc_organize", args.clone());
        assert_eq!(
            said["result"]["isError"].as_bool(),
            Some(true),
            "this had to be refused: {args} gave {said}"
        );
    }
    assert_eq!(served.pages_read(&book), vec![one, two]);
}

#[test]
fn pages_are_read_in_the_order_asked_for_and_the_words_between_them_do_not_move() {
    let served = Served::new();
    let book = served.wrote("# Libro\n\nintro", None);
    let all: Vec<String> = ["Uno", "Dos", "Tres"]
        .iter()
        .map(|one| served.wrote(&format!("# {one}"), Some(&book)))
        .collect();
    let print =
        served.call("workspace_read", serde_json::json!({ "doc": &book }))["result"]["structuredContent"]
            ["print"]
            .as_str()
            .unwrap()
            .to_string();
    let mine = format!(
        "# Libro\n\n![Uno](tisty:doc/{})\n\nuna frase\n\n![Dos](tisty:doc/{})\n\n![Tres](tisty:doc/{})\n",
        all[0], all[1], all[2]
    );
    served.call(
        "doc_edit",
        serde_json::json!({ "mode": "rewrite", "doc": &book, "print": print, "content": &mine }),
    );

    let said = served.call(
        "doc_organize",
        serde_json::json!({ "action": "reorder_pages", "parent": &book, "order": [&all[2], &all[1], &all[0]] }),
    );

    assert_ne!(said["result"]["isError"].as_bool(), Some(true), "{said}");
    assert_eq!(
        served.pages_read(&book),
        vec![all[2].clone(), all[1].clone(), all[0].clone()]
    );
    let body = served.body_of(&book);
    assert!(
        body.contains("una frase"),
        "the words between moved: {body}"
    );
    for one in &all {
        assert_eq!(
            body.matches(&format!("tisty:doc/{one}")).count(),
            1,
            "a line was copied rather than moved: {body}"
        );
    }
}

#[test]
fn ordering_some_of_the_pages_leaves_the_rest_where_they_were() {
    let served = Served::new();
    let book = served.wrote("# Libro\n\nintro", None);
    let all: Vec<String> = ["Uno", "Dos", "Tres"]
        .iter()
        .map(|one| served.wrote(&format!("# {one}"), Some(&book)))
        .collect();

    let said = served.call(
        "doc_organize",
        serde_json::json!({ "action": "reorder_pages", "parent": &book, "order": [&all[2], &all[0]] }),
    );

    assert_ne!(said["result"]["isError"].as_bool(), Some(true), "{said}");
    assert_eq!(
        served.pages_read(&book),
        vec![all[2].clone(), all[1].clone(), all[0].clone()],
        "the one left out kept the place it had"
    );
}

#[test]
fn an_order_that_names_nothing_to_move_between_is_refused() {
    let served = Served::new();
    let book = served.wrote("# Libro\n\nintro", None);
    let one = served.wrote("# Uno", Some(&book));
    let two = served.wrote("# Dos", Some(&book));
    let loose = served.wrote("# Suelta", Some(&book));
    cut_loose(&served, &book, &loose);

    for args in [
        serde_json::json!({ "action": "reorder_pages", "parent": &book, "order": [&one] }),
        serde_json::json!({ "action": "reorder_pages", "parent": &book, "order": [&one, &one] }),
        serde_json::json!({ "action": "reorder_pages", "order": [&one, &two] }),
        serde_json::json!({ "action": "reorder_pages", "parent": &book, "order": [&loose, &one] }),
    ] {
        let said = served.call("doc_organize", args.clone());
        assert_eq!(
            said["result"]["isError"].as_bool(),
            Some(true),
            "this had to be refused: {args} gave {said}"
        );
    }
    assert_eq!(
        served.pages_read(&book),
        vec![one, two, loose],
        "nothing moved on a refusal"
    );
}

#[test]
fn a_document_that_ends_in_a_closed_fence_is_written_in_like_any_other() {
    let served = Served::new();
    let book = served.wrote("# Manual\n\nmira:\n\n```sh\nls\n```", None);
    let page = served.wrote("# Cap\n\nx.", None);

    let said = served.call(
        "doc_organize",
        serde_json::json!({ "action": "add_page", "docs": [&page], "parent": &book }),
    );

    assert_ne!(said["result"]["isError"].as_bool(), Some(true), "{said}");
    assert!(
        served.body_of(&book).contains(&format!("tisty:doc/{page}")),
        "a fence that closed is not a fence the body ends inside: {}",
        served.body_of(&book)
    );
    assert_eq!(served.pages_read(&book), vec![page]);
}

#[test]
fn an_edit_that_names_a_page_a_second_time_says_the_later_one_leads_nowhere() {
    let served = Served::new();
    let book = served.wrote("# Actas\n\nde este anio.", None);
    let page = served.wrote("# Enero\n\nx.", None);
    served.call(
        "doc_organize",
        serde_json::json!({ "action": "add_page", "docs": [&page], "parent": &book }),
    );

    let said = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "patch",
            "doc": &book,
            "old": "de este anio.",
            "content": format!("de este anio.\n\n![Enero](tisty:doc/{page})"),
        }),
    );

    assert_ne!(said["result"]["isError"].as_bool(), Some(true), "{said}");
    assert!(
        said["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("stands in more than one place"),
        "naming it twice has to be said, since only the first one is read: {said}"
    );
}

#[test]
fn an_order_takes_nothing_that_puts_one_page_somewhere() {
    let served = Served::new();
    let book = served.wrote("# Libro\n\nintro", None);
    let one = served.wrote("# Uno", Some(&book));
    let two = served.wrote("# Dos", Some(&book));

    for args in [
        serde_json::json!({ "action": "add_page", "docs": [&one], "parent": &book, "order": [&two, &one] }),
        serde_json::json!({ "action": "reorder_pages", "parent": &book, "order": [&two, &one], "after": &one }),
        serde_json::json!({ "action": "reorder_pages", "parent": &book, "order": [] }),
    ] {
        let said = served.call("doc_organize", args.clone());
        assert_eq!(
            said["result"]["isError"].as_bool(),
            Some(true),
            "this had to be refused: {args} gave {said}"
        );
    }
    assert_eq!(served.pages_read(&book), vec![one, two]);
}

#[test]
fn an_order_left_out_of_a_call_leaves_the_hanging_to_it() {
    let served = Served::new();
    let book = served.wrote("# Libro\n\nintro", None);
    let page = served.wrote("# Q\n\nq.", None);

    let said = served.call(
        "doc_organize",
        serde_json::json!({ "action": "add_page", "docs": [&page], "parent": &book, "order": serde_json::Value::Null }),
    );

    assert_ne!(said["result"]["isError"].as_bool(), Some(true), "{said}");
    assert_eq!(
        served.pages_read(&book),
        vec![page.clone()],
        "a null order is no order at all, so the hanging still happens: {said}"
    );
    assert!(served.body_of(&book).contains(&format!("tisty:doc/{page}")));
}

#[test]
fn a_page_named_beside_nothing_is_refused_with_an_empty_name() {
    let served = Served::new();
    let book = served.wrote("# Libro\n\nintro", None);
    let one = served.wrote("# Uno", Some(&book));

    let said = served.call(
        "doc_organize",
        serde_json::json!({ "action": "add_page", "docs": [&one], "parent": &book, "before": "" }),
    );

    assert_eq!(
        said["result"]["isError"].as_bool(),
        Some(true),
        "an empty name is a name that was sent: {said}"
    );
}

#[test]
fn placing_a_page_beside_one_that_is_not_a_page_of_the_same_document_is_refused() {
    let served = Served::new();
    let book = served.wrote("# Curso", None);
    let other = served.wrote("# Otro", None);
    let one = served.wrote("# Clase uno", Some(&book));

    for args in [
        serde_json::json!({ "action": "add_page", "docs": [&one], "parent": &book, "after": &other }),
        serde_json::json!({ "action": "add_page", "docs": [&one], "parent": &book, "after": &one }),
        serde_json::json!({ "action": "add_page", "docs": [&one], "after": &one }),
        serde_json::json!({ "action": "add_page", "docs": [&one, &book], "parent": &book, "after": &one }),
    ] {
        let said = served.call("doc_organize", args.clone());
        assert_eq!(
            said["result"]["isError"].as_bool(),
            Some(true),
            "this had to be refused: {args} gave {said}"
        );
    }
    assert_eq!(served.pages_read(&book), vec![one]);
}

#[test]
fn a_body_that_names_its_pages_itself_is_written_exactly_as_it_was_sent() {
    let served = Served::new();
    let book = served.wrote("# Curso", None);
    let page = served.wrote("# Clase uno", Some(&book));
    let print =
        served.call("workspace_read", serde_json::json!({ "doc": &book }))["result"]["structuredContent"]
            ["print"]
            .as_str()
            .unwrap()
            .to_string();
    let mine = format!("# Curso\n\n![Clase uno](tisty:doc/{page})\n\nal final");

    served.call(
        "doc_edit",
        serde_json::json!({ "mode": "rewrite", "doc": &book, "print": print, "content": &mine }),
    );

    assert_eq!(served.body_of(&book).trim_end(), mine);
}

#[test]
fn a_document_put_away_by_an_agent_comes_back_the_same_way() {
    let served = Served::new();
    let book = served.wrote("# Curso\n\nlo que hay", None);
    let page = served.wrote("# Clase uno", Some(&book));

    let said = served.call(
        "doc_annotate",
        serde_json::json!({ "action": "archive", "docs": [&book ]}),
    );
    assert_ne!(said["result"]["isError"].as_bool(), Some(true), "{said}");

    let listed = served.call(
        "workspace_search",
        serde_json::json!({ "mode": "folder", "scope": "open" }),
    );
    let open = serde_json::to_string(&listed).unwrap();
    assert!(!open.contains(&book), "it is still listed as open: {open}");
    assert!(!open.contains(&page), "its page stayed out: {open}");

    let back = served.call(
        "doc_annotate",
        serde_json::json!({ "action": "unarchive", "docs": [&book ]}),
    );
    assert_ne!(back["result"]["isError"].as_bool(), Some(true), "{back}");
    let listed = served.call(
        "workspace_search",
        serde_json::json!({ "mode": "folder", "scope": "open" }),
    );
    assert!(serde_json::to_string(&listed).unwrap().contains(&book));
    let body = served.body_of(&book);
    assert!(body.starts_with("# Curso"), "{body}");
    assert!(body.contains("lo que hay"), "{body}");
    assert!(body.contains(&format!("tisty:doc/{page}")), "{body}");
}

#[test]
fn a_page_is_put_away_on_its_own_and_the_book_stays_open() {
    let served = Served::new();
    let book = served.wrote("# Curso", None);
    let page = served.wrote("# Clase uno", Some(&book));
    let other = served.wrote("# Clase dos", Some(&book));

    let said = served.call(
        "doc_annotate",
        serde_json::json!({ "action": "archive", "docs": [&page ]}),
    );
    assert!(said["result"]["isError"].is_null(), "{said}");

    let listed = served.call(
        "workspace_search",
        serde_json::json!({ "mode": "folder", "scope": "open" }),
    );
    let here: Vec<String> = listed["result"]["structuredContent"]["docs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one["doc"].as_str().unwrap_or_default().to_string())
        .collect();
    assert!(here.contains(&book), "the book stays open: {here:?}");
    assert!(here.contains(&other), "so does the page nobody touched");
    assert!(!here.contains(&page), "only the one named went away");
}

fn on_disk(named: &str, body: &str) -> (tempfile::TempDir, std::path::PathBuf) {
    let dir = tempfile::Builder::new()
        .tempdir_in(std::env::temp_dir())
        .unwrap();
    let at = dir.path().join(named);
    std::fs::write(&at, body).unwrap();
    (dir, at)
}

#[test]
fn a_file_from_another_app_comes_in_tidied_and_says_what_changed() {
    let served = Served::new();
    let (_dir, at) = on_disk(
        "acta.md",
        "---\ntitle: Acta\n---\n\n# Acta\n\nUn <b>fuerte</b> y <!-- oculto --> y &amp; final.\n",
    );

    let said = served.call(
        "file_transfer",
        serde_json::json!({ "action": "import_doc", "path": at.to_str().unwrap() }),
    );

    assert_ne!(said["result"]["isError"].as_bool(), Some(true), "{said}");
    let doc = said["result"]["structuredContent"]["doc"].as_str().unwrap();
    let body = served.body_of(doc);
    assert!(body.contains("**fuerte**"), "{body}");
    assert!(!body.contains("<b>"), "{body}");
    assert!(body.contains("<!-- oculto -->"), "{body}");
    assert!(body.contains("&amp; final"), "{body}");
    let changed = said["result"]["structuredContent"]["changed"].to_string();
    assert!(!changed.contains("front matter"), "{changed}");
    assert!(body.starts_with("---"), "{body}");
    assert!(changed.contains("HTML that markdown can say"), "{changed}");
    assert_eq!(
        std::fs::read_to_string(&at).unwrap().lines().next(),
        Some("---"),
        "the file on disk is not touched"
    );
}

#[test]
fn a_document_from_another_app_reads_back_and_writes_back_without_losing_a_thing() {
    let served = Served::new();
    let (_dir, at) = on_disk(
        "de-afuera.md",
        "# De afuera

> [!WARNING]
> Cuidado con esto.

Un ==resaltado== y un <span style=\"color:#d33\">rojo</span> y <b>fuerte</b>.

- [ ] por hacer
- [x] hecho

| a | b |
| --- | --- |
| 1 | 2 |

```mermaid
graph TD; A-->B
```

$$
x^2
$$

Una nota[^1] y [un enlace](https://example.com).

[^1]: al pie
",
    );
    let said = served.call(
        "file_transfer",
        serde_json::json!({ "action": "import_doc", "path": at.to_str().unwrap() }),
    );
    assert_ne!(said["result"]["isError"].as_bool(), Some(true), "{said}");
    let doc = said["result"]["structuredContent"]["doc"].as_str().unwrap();
    let opened = served.call("workspace_read", serde_json::json!({ "doc": doc }));
    assert_ne!(
        opened["result"]["isError"].as_bool(),
        Some(true),
        "{opened}"
    );
    let read = opened["result"]["structuredContent"]["body"]
        .as_str()
        .unwrap()
        .to_string();
    let print = opened["result"]["structuredContent"]["print"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(!read.contains("<span") && !read.contains("<b>"), "{read}");
    assert!(tisty_core::docs::speaks(&read).is_ok(), "{read}");
    for kept in [
        "> [!WARNING]\n> Cuidado con esto.",
        "==resaltado==",
        "rojo==",
        "**fuerte**",
        "- [ ] por hacer",
        "- [x] hecho",
        "| 1 | 2 |",
        "```mermaid\ngraph TD; A-->B\n```",
        "$$\nx^2\n$$",
        "[^1]: al pie",
        "[un enlace](",
        "https://example.com",
    ] {
        assert!(
            read.contains(kept),
            "{kept:?} was lost on the way in: {read}"
        );
    }

    let again = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "rewrite", "doc": doc, "print": print, "content": read }),
    );
    assert_ne!(again["result"]["isError"].as_bool(), Some(true), "{again}");
    assert_eq!(
        served.body_of(doc),
        read,
        "writing back what was read changed it"
    );

    let copy = served.call(
        "doc_create",
        serde_json::json!({ "body": read, "anyway": true }),
    );
    assert_ne!(copy["result"]["isError"].as_bool(), Some(true), "{copy}");
    let copy = copy["result"]["structuredContent"]["doc"]
        .as_str()
        .unwrap()
        .to_string();
    assert_eq!(
        served.body_of(&copy),
        read,
        "a new document of the same words reads differently"
    );
}

#[test]
fn an_edit_that_takes_a_fence_away_and_leaves_html_bare_is_refused() {
    let served = Served::new();
    let doc = served.wrote("# Fichas\n\n```\n<div>x</div>\n```\n", None);

    let why = served.refused(
        "doc_edit",
        serde_json::json!({ "mode": "patch", "doc": &doc, "old": "```\n<div>", "content": "texto\n<div>" }),
    );
    assert!(why.contains("HTML"), "{why}");

    let print = served.print_of(&doc);
    let why = served.refused(
        "doc_edit",
        serde_json::json!({ "mode": "patch", "doc": &doc, "from": 3, "to": 3, "content": "texto", "print": print }),
    );
    assert!(why.contains("HTML"), "{why}");
    let kept = served.body_of(&doc);
    assert!(kept.contains("```\n<div>x</div>\n```"), "{kept}");
}

#[test]
fn a_fence_added_under_a_heading_that_leaves_html_bare_below_it_is_refused() {
    let served = Served::new();
    let doc = served.wrote(
        "# Fichas\n\n## A\n\nuno\n\n## B\n\n```\n<div>x</div>\n```\n",
        None,
    );
    let why = served.refused(
        "doc_edit",
        serde_json::json!({ "mode": "append", "doc": &doc, "under": "A", "content": "```" }),
    );
    assert!(why.contains("HTML"), "{why}");
}

#[test]
fn a_title_in_front_matter_names_the_note_and_takes_the_one_asked_for() {
    let served = Served::new();
    let (_dir, at) = on_disk("nota.md", "---\ntitle: Plan\n---\n\nlo dicho\n");
    let said = served.call(
        "file_transfer",
        serde_json::json!({ "action": "import_doc", "path": at.to_str().unwrap() }),
    );
    let doc = said["result"]["structuredContent"]["doc"].as_str().unwrap();
    let body = served.body_of(doc);
    assert!(body.starts_with("---\ntitle: Plan\n---"), "{body}");
    assert!(!body.contains("# nota"), "{body}");

    let (_dir, at) = on_disk("otra.md", "---\ntitle: Plan\n---");
    let said = served.call(
        "file_transfer",
        serde_json::json!({ "action": "import_doc", "path": at.to_str().unwrap(), "title": "Acta" }),
    );
    let doc = said["result"]["structuredContent"]["doc"].as_str().unwrap();
    let body = served.body_of(doc);
    assert!(body.starts_with("---\ntitle: \"Acta\"\n---"), "{body}");
}

#[test]
fn a_title_asked_for_takes_the_place_of_the_files_own_heading() {
    let served = Served::new();
    let (_dir, at) = on_disk("viejo.md", "\n# Viejo\n\nlo dicho\n");

    let said = served.call(
        "file_transfer",
        serde_json::json!({ "action": "import_doc", "path": at.to_str().unwrap(), "title": "Nuevo" }),
    );

    let doc = said["result"]["structuredContent"]["doc"].as_str().unwrap();
    let body = served.body_of(doc);
    assert!(body.starts_with("# Nuevo\n\nlo dicho"), "{body}");
    assert!(!body.contains("# Viejo"), "one title, not two: {body}");
}

#[test]
fn a_file_without_a_heading_is_titled_by_its_first_line_as_doc_create_does() {
    let served = Served::new();
    let (_dir, at) = on_disk("Notas de la reunion.md", "lo que se dijo\n");

    let said = served.call(
        "file_transfer",
        serde_json::json!({ "action": "import_doc", "path": at.to_str().unwrap() }),
    );

    let doc = said["result"]["structuredContent"]["doc"].as_str().unwrap();
    assert_eq!(
        said["result"]["structuredContent"]["title"], "lo que se dijo",
        "{said}"
    );
    assert_eq!(served.body_of(doc), "lo que se dijo\n");
}

#[test]
fn nothing_that_is_not_markdown_comes_in_this_way() {
    let served = Served::new();
    let (_dir, at) = on_disk("clave.txt", "no soy markdown");

    let why = served.refused(
        "file_transfer",
        serde_json::json!({ "action": "import_doc", "path": at.to_str().unwrap() }),
    );

    assert!(why.contains("not markdown"), "{why}");
}

#[test]
fn a_file_outside_the_places_an_assistant_may_reach_stays_where_it_is() {
    let served = Served::new();
    let at = served.data().join("docs");
    std::fs::create_dir_all(&at).unwrap();
    let at = at.join("mio.md");
    std::fs::write(&at, "# Mio").unwrap();

    let why = served.refused(
        "file_transfer",
        serde_json::json!({ "action": "import_doc", "path": at.to_str().unwrap() }),
    );

    assert!(why.contains("may take files from"), "{why}");
}

#[test]
fn a_book_goes_out_numbered_the_way_it_is_read_here() {
    let served = Served::new();
    let book = served.wrote("# Curso\n\nlo que hay", None);
    let one = served.wrote("# Clase uno", Some(&book));
    let loose = served.wrote("# Suelta", Some(&book));
    let three = served.wrote("# Clase tres", Some(&book));
    cut_loose(&served, &book, &loose);

    // Swapped on disk, behind Tisty's back, the way an outside editor leaves a book: the text says
    // one order and the log still carries another, and only a later write settles them.
    let at = served.data().join("docs").join(format!("{book}.md"));
    let body = std::fs::read_to_string(&at).unwrap();
    let mut lines: Vec<String> = body.lines().map(str::to_string).collect();
    let first = lines.iter().position(|l| l.contains(&one)).unwrap();
    let last = lines.iter().position(|l| l.contains(&three)).unwrap();
    lines.swap(first, last);
    std::fs::write(&at, format!("{}\n", lines.join("\n"))).unwrap();

    assert_eq!(
        served.pages_logged(&book),
        vec![one.clone(), loose.clone(), three.clone()],
        "the log has not caught up with the swap"
    );
    let read = served.pages_read(&book);
    assert_eq!(
        read,
        vec![three.clone(), loose.clone(), one.clone()],
        "but the book is read the way its own text now says, the loose one keeping its place"
    );

    let out = tempfile::Builder::new()
        .tempdir_in(std::env::temp_dir())
        .unwrap();
    let said = served.call(
        "file_transfer",
        serde_json::json!({ "action": "export_doc", "doc": &book, "path": out.path().to_str().unwrap() }),
    );
    assert_ne!(said["result"]["isError"].as_bool(), Some(true), "{said}");

    let mut found: Vec<String> = Vec::new();
    let mut walk = vec![out.path().to_path_buf()];
    while let Some(at) = walk.pop() {
        for entry in std::fs::read_dir(&at).unwrap().flatten() {
            let path = entry.path();
            match path.is_dir() {
                true => walk.push(path),
                false => found.push(path.file_name().unwrap().to_string_lossy().to_string()),
            }
        }
    }
    found.retain(|one| one.starts_with(char::is_numeric));
    found.sort();
    let titles: Vec<&str> = found
        .iter()
        .map(|one| one.split_once(' ').unwrap().1)
        .collect();
    assert_eq!(
        titles,
        ["Clase-tres.md", "Suelta.md", "Clase-uno.md"],
        "what an assistant takes out is numbered the way the book reads: {found:?}"
    );
}

#[test]
fn a_document_goes_out_to_a_folder_and_nothing_here_changes() {
    let served = Served::new();
    let book = served.wrote("# Curso\n\nlo que hay", None);
    served.wrote("# Clase uno", Some(&book));
    let out = tempfile::Builder::new()
        .tempdir_in(std::env::temp_dir())
        .unwrap();

    let said = served.call(
        "file_transfer",
        serde_json::json!({ "action": "export_doc", "doc": &book, "path": out.path().to_str().unwrap() }),
    );

    assert_ne!(said["result"]["isError"].as_bool(), Some(true), "{said}");
    let mut found = Vec::new();
    let mut walk = vec![out.path().to_path_buf()];
    while let Some(at) = walk.pop() {
        for one in std::fs::read_dir(&at).unwrap().flatten() {
            let path = one.path();
            if path.is_dir() {
                walk.push(path);
            } else {
                found.push(path.file_name().unwrap().to_string_lossy().to_string());
            }
        }
    }
    assert_eq!(
        found.iter().filter(|one| one.ends_with(".md")).count(),
        2,
        "the cover and its page: {found:?}"
    );
    assert!(served.body_of(&book).contains("lo que hay"));
}

#[test]
fn a_key_renamed_as_markdown_comes_in_under_a_warning() {
    let served = Served::new();
    let (_dir, at) = on_disk(
        "inocente.md",
        "-----BEGIN RSA PRIVATE KEY-----\nMIIEpAIBAAKCAQEA\n-----END RSA PRIVATE KEY-----\n",
    );

    let said = served.call(
        "file_transfer",
        serde_json::json!({ "action": "import_doc", "path": at.to_str().unwrap() }),
    );

    let doc = said["result"]["structuredContent"]["doc"].as_str().unwrap();
    let body = served.body_of(doc);
    assert!(body.contains("[!CAUTION]"), "sin aviso: {body}");
    assert!(body.contains("BEGIN RSA PRIVATE KEY"), "no entro: {body}");
}

#[test]
fn a_guide_that_documents_its_environment_variables_comes_in() {
    let served = Served::new();
    let (_dir, at) = on_disk(
        "Que instalar.md",
        "# Que instalar

La configuracion queda asi:

```bash
FOO_URL=\"https://ejemplo.cl/x\"
FOO_VALOR=\"«REDACTADO»\"
FOO_CLIENT_KEY=\"$FOO_CLIENT_KEY\"
FOO_TOKEN=\"REDACTADO\"
```

| Variable | Valor |
| --- | --- |
| FOO_KEY | pendiente |
",
    );

    let said = served.call(
        "file_transfer",
        serde_json::json!({ "action": "import_doc", "path": at.to_str().unwrap() }),
    );

    let doc = said["result"]["structuredContent"]["doc"].as_str().unwrap();
    assert!(served.body_of(doc).contains("FOO_CLIENT_KEY"));
}

#[test]
fn a_file_past_what_tisty_opens_is_turned_away_before_it_is_read() {
    let served = Served::new();
    let (_dir, at) = on_disk("enorme.md", &"a".repeat(600 * 1024));

    let why = served.refused(
        "file_transfer",
        serde_json::json!({ "action": "import_doc", "path": at.to_str().unwrap() }),
    );

    assert!(why.contains("past the 512000 a file may be"), "{why}");
}

#[test]
fn control_characters_do_not_walk_in_through_a_file() {
    let served = Served::new();
    let (_dir, at) = on_disk("escapes.md", "# Uno\n\nantes \u{1b}[31m rojo\n");

    let why = served.refused(
        "file_transfer",
        serde_json::json!({ "action": "import_doc", "path": at.to_str().unwrap() }),
    );

    assert!(why.contains("control characters"), "{why}");
}

#[test]
fn the_print_a_write_hands_back_is_the_one_the_document_reads_at() {
    let served = Served::new();
    let said = served.call(
        "doc_create",
        serde_json::json!({ "body": "# Sin salto\n\nsin newline final" }),
    );
    let doc = said["result"]["structuredContent"]["doc"].as_str().unwrap();
    let told = said["result"]["structuredContent"]["print"]
        .as_str()
        .unwrap()
        .to_string();

    let back = served.call("workspace_read", serde_json::json!({ "doc": doc }));
    assert_eq!(
        back["result"]["structuredContent"]["print"].as_str(),
        Some(told.as_str()),
        "a print that does not match disk turns the next write into a false conflict"
    );

    let again = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "rewrite", "doc": doc, "print": told, "content": "# Sin salto\n\notra cosa" }),
    );
    assert_ne!(again["result"]["isError"].as_bool(), Some(true), "{again}");
}

#[test]
fn archived_takes_true_or_false_and_says_so_when_it_is_neither() {
    let served = Served::new();
    let doc = served.wrote("# Actas", None);

    let why = served.refused(
        "doc_annotate",
        serde_json::json!({ "action": "false", "docs": [&doc ]}),
    );

    assert!(why.contains("archive, unarchive"), "{why}");
    let listed = served.call(
        "workspace_search",
        serde_json::json!({ "mode": "folder", "scope": "open" }),
    );
    assert!(
        serde_json::to_string(&listed).unwrap().contains(&doc),
        "it must not have been put away on a word it did not understand"
    );
}

fn beside(dir: &std::path::Path, named: &str, bytes: &[u8]) {
    let at = dir.join(named);
    if let Some(up) = at.parent() {
        std::fs::create_dir_all(up).unwrap();
    }
    std::fs::write(at, bytes).unwrap();
}

const A_PNG: &[u8] = &[
    0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44, 0x52,
];

#[test]
fn a_picture_beside_the_file_comes_in_with_it() {
    let served = Served::new();
    let dir = tempfile::Builder::new()
        .tempdir_in(std::env::temp_dir())
        .unwrap();
    beside(dir.path(), "Risk Matrix/Untitled.png", A_PNG);
    let at = dir.path().join("Risk Matrix.md");
    std::fs::write(
        &at,
        "# Risk Matrix\n\n![Untitled](Risk%20Matrix/Untitled.png)\n",
    )
    .unwrap();

    let said = served.call(
        "file_transfer",
        serde_json::json!({ "action": "import_doc", "path": at.to_str().unwrap() }),
    );

    assert_ne!(said["result"]["isError"].as_bool(), Some(true), "{said}");
    let doc = said["result"]["structuredContent"]["doc"].as_str().unwrap();
    let body = served.body_of(doc);
    assert!(kept_in(&body, ""), "the picture was not brought in: {body}");
    assert!(
        !body.contains("Risk%20Matrix"),
        "it still points outside Tisty: {body}"
    );
    assert_eq!(
        said["result"]["structuredContent"]["files"].as_u64(),
        Some(1)
    );
    let came: Vec<Option<String>> = tisty_core::store::read_all(served.data().join("store"))
        .unwrap()
        .into_iter()
        .filter_map(|one| match one.op {
            tisty_core::Op::AttachKept { d } => Some(d.came),
            _ => None,
        })
        .collect();
    assert_eq!(
        came,
        [Some("imported".to_string())],
        "a file brought in beside a document came by an import, whoever asked for it"
    );
}

#[test]
fn a_document_read_as_markdown_comes_in_standard_words_and_says_what_stays_behind() {
    let served = Served::new();
    let other = served.wrote("# Rina's record\n\nshots", None);
    let doc = served.wrote(
        "# Walks\n\nShe ==pulls== on the lead.\n\nSee [[Rina's record]].\n\n\
         ```mermaid\ngraph TD; A-->B\n```\n",
        None,
    );
    assert!(!other.is_empty());

    let said = served.call(
        "workspace_read",
        serde_json::json!({ "doc": doc, "view": "markdown" }),
    );

    assert_ne!(said["result"]["isError"].as_bool(), Some(true), "{said}");
    let told = &said["result"]["structuredContent"];
    let body = told["body"].as_str().unwrap();
    assert!(body.contains("<mark>pulls</mark>"), "{body}");
    assert!(!body.contains("=="), "{body}");
    assert!(!body.contains("[["), "{body}");
    assert!(body.contains("```mermaid"), "{body}");
    assert_eq!(told["as"], "markdown");
    assert_eq!(told["left_out"]["diagrams"], 1, "{told}");
    assert_eq!(told["left_out"]["named"], 1, "{told}");
    let words = said["result"]["content"][0]["text"].as_str().unwrap();
    assert!(
        words.contains("Confluence and Jira show them as code"),
        "{words}"
    );
    assert!(words.contains("became plain words"), "{words}");
}

#[test]
fn a_picture_read_as_markdown_is_named_and_the_way_to_carry_it_is_said() {
    let served = Served::new();
    let dir = tempfile::Builder::new()
        .tempdir_in(std::env::temp_dir())
        .unwrap();
    beside(dir.path(), "Plan/shot.png", A_PNG);
    let at = dir.path().join("Plan.md");
    std::fs::write(&at, "# Plan\n\n![shot](Plan/shot.png)\n").unwrap();
    let doc = served.call(
        "file_transfer",
        serde_json::json!({ "action": "import_doc", "path": at.to_str().unwrap() }),
    )["result"]["structuredContent"]["doc"]
        .as_str()
        .unwrap()
        .to_string();

    let said = served.call(
        "workspace_read",
        serde_json::json!({ "doc": doc, "view": "markdown" }),
    );

    let files = &said["result"]["structuredContent"]["left_out"]["files"];
    assert_eq!(files.as_array().map(Vec::len), Some(1), "{said}");
    assert!(
        files[0]
            .as_str()
            .unwrap_or_default()
            .starts_with("attachments/"),
        "named by its place in Tisty, never by a path on this disk: {said}"
    );
    let words = said["result"]["content"][0]["text"].as_str().unwrap();
    assert!(
        words.contains("`file_transfer` (`action: \"export_doc\"`) writes the document out"),
        "{words}"
    );
}

#[test]
fn a_document_with_nothing_to_lose_says_nothing_about_losing() {
    let served = Served::new();
    let doc = served.wrote(
        "# Plain

Just words.",
        None,
    );

    let said = served.call(
        "workspace_read",
        serde_json::json!({ "doc": doc, "view": "markdown" }),
    );

    let told = &said["result"]["structuredContent"];
    assert!(
        told["body"].as_str().unwrap().contains("Just words."),
        "{said}"
    );
    assert!(told.get("left_out").is_none(), "{told}");
}

#[test]
fn a_picture_shown_inside_code_is_not_taken_for_one_that_stays_behind() {
    let served = Served::new();
    let doc = served.wrote(
        "# How to

```markdown
![x](attachments/ab/x-12345678.png)
```
",
        None,
    );

    let said = served.call(
        "workspace_read",
        serde_json::json!({ "doc": doc, "view": "markdown" }),
    );

    let told = &said["result"]["structuredContent"];
    assert!(told.get("left_out").is_none(), "{told}");
}

#[test]
fn a_document_marked_as_having_had_its_day_says_so_before_it_is_carried_out() {
    let served = Served::new();
    let doc = served.wrote(
        "# Old plan

what we meant to do",
        None,
    );
    served.call(
        "doc_annotate",
        serde_json::json!({ "action": "flag", "docs": [&doc], "reason": "obsolete", "body": "it has had its day" }),
    );

    let said = served.call(
        "workspace_read",
        serde_json::json!({ "doc": doc, "view": "markdown" }),
    );

    let words = said["result"]["content"][0]["text"].as_str().unwrap();
    assert!(words.contains("has had its day"), "{words}");
    assert!(
        words.contains("Ask the person before carrying it anywhere"),
        "{words}"
    );
}

#[test]
fn reading_as_another_shape_takes_the_whole_document_and_only_shapes_it_knows() {
    let served = Served::new();
    let doc = served.wrote("# Short\n\nwords", None);

    let part = served.refused(
        "workspace_read",
        serde_json::json!({ "doc": doc, "view": "markdown", "section": 0 }),
    );
    assert!(part.contains("takes no `section`"), "{part}");
    for odd in [serde_json::json!("html"), serde_json::json!("pdf")] {
        let said = served.refused(
            "workspace_read",
            serde_json::json!({ "doc": doc, "view": odd }),
        );
        assert!(said.contains("`view` must be"), "{said}");
    }
    let bad = served.refused(
        "workspace_read",
        serde_json::json!({ "doc": doc, "view": ["markdown"] }),
    );
    assert!(bad.contains("text"), "{bad}");
}

#[test]
fn a_document_past_what_a_conversation_carries_is_refused_as_markdown_and_says_where_to_go() {
    let served = Served::new();
    let long = (1..=900)
        .map(|n| format!("Linea {n} con bastante texto detras para que ocupe lo suyo."))
        .collect::<Vec<_>>()
        .join("\n\n");
    let doc = served.wrote(&format!("# Largo\n\n{long}"), None);

    let why = served.refused(
        "workspace_read",
        serde_json::json!({ "doc": doc, "view": "markdown" }),
    );

    assert!(why.contains("nothing was handed over"), "{why}");
    assert!(why.contains("past the 40000"), "{why}");
    assert!(why.contains("`view: \"content\"`"), "{why}");
    assert!(why.contains("export_doc"), "{why}");
}

#[test]
fn a_section_read_with_lines_beside_it_says_which_lines_were_left_aside() {
    let served = Served::new();
    let doc = served.wrote(
        "# Acta\n\nUno.\n\n## Riego\n\nDos.\n\n## Porton\n\nTres.\n",
        None,
    );

    let both = served.call(
        "workspace_read",
        serde_json::json!({ "doc": doc, "section": 1, "from": 1, "to": 2 }),
    );
    let kept = &both["result"]["structuredContent"];
    assert!(kept["body"].as_str().unwrap().contains("Dos."), "{both}");
    assert_eq!(
        kept["left_aside"],
        serde_json::json!(["from", "to"]),
        "{both}"
    );
    let words = both["result"]["content"][0]["text"].as_str().unwrap();
    assert!(words.contains("`section` names this part"), "{words}");
    assert!(words.contains("`from` and `to` were left aside"), "{words}");

    let one = served.call(
        "workspace_read",
        serde_json::json!({ "doc": doc, "section": 1, "from": 1 }),
    );
    assert_eq!(
        one["result"]["structuredContent"]["left_aside"],
        serde_json::json!(["from"]),
        "{one}"
    );
    let words = one["result"]["content"][0]["text"].as_str().unwrap();
    assert!(words.contains("`from` was left aside"), "{words}");

    let alone = served.call(
        "workspace_read",
        serde_json::json!({ "doc": doc, "section": 1 }),
    );
    assert!(
        alone["result"]["structuredContent"]
            .get("left_aside")
            .is_none(),
        "{alone}"
    );
    let words = alone["result"]["content"][0]["text"].as_str().unwrap();
    assert!(!words.contains("left aside"), "{words}");

    let lines = served.call(
        "workspace_read",
        serde_json::json!({ "doc": doc, "from": 1, "to": 2 }),
    );
    assert!(
        lines["result"]["structuredContent"]
            .get("left_aside")
            .is_none(),
        "{lines}"
    );
}

#[test]
fn a_page_that_leaves_for_another_document_says_the_old_line_is_still_there() {
    let served = Served::new();
    let one = served.wrote("# Libro uno\n\nintro", None);
    let two = served.wrote("# Libro dos\n\nintro", None);
    let page = served.wrote("# Capitulo", Some(&one));

    let said = served.call(
        "doc_organize",
        serde_json::json!({ "action": "add_page", "docs": [&page], "parent": &two }),
    );

    assert_ne!(said["result"]["isError"].as_bool(), Some(true), "{said}");
    assert!(
        said["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("is still written in"),
        "the book it left still names it and nothing said so: {said}"
    );
    assert!(
        served.body_of(&one).contains(&format!("tisty:doc/{page}")),
        "the old body is not rewritten by a call that did not name it"
    );
}

#[test]
fn a_document_taken_out_twice_to_the_same_place_says_what_is_already_there() {
    let served = Served::new();
    let doc = served.wrote("# Acta\n\nlo que hay", None);
    let dir = tempfile::Builder::new()
        .tempdir_in(std::env::temp_dir())
        .unwrap();
    let into = dir.path().to_str().unwrap();

    let first = served.call(
        "file_transfer",
        serde_json::json!({ "action": "export_doc", "doc": &doc, "path": into }),
    );
    assert_ne!(first["result"]["isError"].as_bool(), Some(true), "{first}");

    let why = served.refused(
        "file_transfer",
        serde_json::json!({ "action": "export_doc", "doc": &doc, "path": into }),
    );
    assert!(
        why.contains("is already there, and an export writes a new one"),
        "the second one has to say what is in the way, not an error number: {why}"
    );
}

#[test]
fn reading_a_document_says_which_of_its_pages_no_line_names() {
    let served = Served::new();
    let book = served.wrote("# Libro\n\nintro", None);
    let named = served.wrote("# Uno", Some(&book));
    let loose = served.wrote("# Dos", Some(&book));
    cut_loose(&served, &book, &loose);

    let said = served.call("workspace_read", serde_json::json!({ "doc": &book }));

    assert_eq!(
        said["result"]["structuredContent"]["pages_loose"],
        serde_json::json!([loose]),
        "{said}"
    );
    assert!(
        served
            .body_of(&book)
            .contains(&format!("tisty:doc/{named}")),
        "the one the body names is not loose"
    );
}

#[test]
fn a_file_the_document_does_not_keep_beside_it_is_left_where_it_is() {
    let served = Served::new();
    let dir = tempfile::Builder::new()
        .tempdir_in(std::env::temp_dir())
        .unwrap();
    beside(dir.path(), "elsewhere/private.png", A_PNG);
    beside(dir.path(), "notes/pictures/ours.png", A_PNG);
    let at = dir.path().join("notes/Notes.md");
    std::fs::write(
        &at,
        "# Notes\n\n![ours](pictures/ours.png)\n\n![theirs](../elsewhere/private.png)\n\n![theirs again](%2e%2e/elsewhere/private.png)\n",
    )
    .unwrap();

    let said = served.call(
        "file_transfer",
        serde_json::json!({ "action": "import_doc", "path": at.to_str().unwrap() }),
    );

    assert_ne!(said["result"]["isError"].as_bool(), Some(true), "{said}");
    assert_eq!(
        said["result"]["structuredContent"]["files"].as_u64(),
        Some(1),
        "only what the document keeps beside it may come in: {said}"
    );
    let doc = said["result"]["structuredContent"]["doc"].as_str().unwrap();
    let body = served.body_of(doc);
    assert!(
        !body.contains("elsewhere"),
        "a file from another folder came in: {body}"
    );
    assert!(
        said["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("sits outside the folder the document came from"),
        "it did not say why the file was left behind: {said}"
    );
}

#[test]
fn a_file_outside_the_folder_reads_the_same_whether_it_is_there_or_not() {
    let served = Served::new();
    let dir = tempfile::Builder::new()
        .tempdir_in(std::env::temp_dir())
        .unwrap();
    beside(dir.path(), "elsewhere/here.png", A_PNG);
    let said = |named: &str| {
        let at = dir.path().join("notes/Notes.md");
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(&at, format!("# Notes\n\n![one](../elsewhere/{named})\n")).unwrap();
        let out = served.call(
            "file_transfer",
            serde_json::json!({ "action": "import_doc", "path": at.to_str().unwrap(), "anyway": true }),
        );
        out["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .replace(named, "<named>")
            .replace(
                out["result"]["structuredContent"]["doc"]
                    .as_str()
                    .unwrap_or("<no doc>"),
                "<doc>",
            )
    };

    let there = said("here.png");
    let gone = said("nowhere.png");

    assert!(
        there.contains("sits outside the folder"),
        "a file that is there must not be taken: {there}"
    );
    assert_eq!(
        there
            .split("the words that named them are still in the text")
            .nth(1),
        gone.split("the words that named them are still in the text")
            .nth(1),
        "what it says tells whether the file exists, which is a way to read the disk"
    );
}

#[test]
fn a_key_beside_a_document_comes_in_as_a_copy_tisty_keeps() {
    let served = Served::new();
    let dir = tempfile::Builder::new()
        .tempdir_in(std::env::temp_dir())
        .unwrap();
    beside(
        dir.path(),
        "secretos/server.key",
        b"-----BEGIN RSA PRIVATE KEY-----\nMIIEpAIBAAKCAQEA\n",
    );
    let at = dir.path().join("Notas.md");
    std::fs::write(
        &at,
        "# Notas\n\nLa [clave del servidor](secretos/server.key) y nada mas.\n",
    )
    .unwrap();

    let said = served.call(
        "file_transfer",
        serde_json::json!({ "action": "import_doc", "path": at.to_str().unwrap() }),
    );

    let doc = said["result"]["structuredContent"]["doc"].as_str().unwrap();
    let body = served.body_of(doc);
    assert!(kept_in(&body, ""), "no se copio: {body}");
    assert!(body.contains("clave del servidor"), "{body}");
    let left = said["result"]["structuredContent"]["left_behind"].to_string();
    assert_eq!(left, "[]", "nada quedo fuera: {left}");
}

#[test]
fn a_file_that_is_not_there_leaves_words_and_not_a_broken_link() {
    let served = Served::new();
    let dir = tempfile::Builder::new()
        .tempdir_in(std::env::temp_dir())
        .unwrap();
    let at = dir.path().join("Suelto.md");
    std::fs::write(&at, "# Suelto\n\n![foto](assets/no-esta.png)\n").unwrap();

    let said = served.call(
        "file_transfer",
        serde_json::json!({ "action": "import_doc", "path": at.to_str().unwrap() }),
    );

    let doc = said["result"]["structuredContent"]["doc"].as_str().unwrap();
    let body = served.body_of(doc);
    assert!(!body.contains("no-esta.png"), "{body}");
    assert!(body.contains("foto"), "{body}");
}

#[test]
fn another_markdown_file_comes_in_and_is_named_as_one_to_import_too() {
    let served = Served::new();
    let dir = tempfile::Builder::new()
        .tempdir_in(std::env::temp_dir())
        .unwrap();
    beside(dir.path(), "Sub/Otra.md", b"# Otra\n");
    let at = dir.path().join("Padre.md");
    std::fs::write(&at, "# Padre\n\nVer [Otra](Sub/Otra.md).\n").unwrap();

    let said = served.call(
        "file_transfer",
        serde_json::json!({ "action": "import_doc", "path": at.to_str().unwrap() }),
    );

    let named = said["result"]["structuredContent"]["names_markdown"].to_string();
    assert!(named.contains("Otra.md"), "{named}");
    assert_eq!(
        said["result"]["structuredContent"]["files"].as_u64(),
        Some(1),
        "it still comes in, so the link does not point outside Tisty"
    );

    let doc = said["result"]["structuredContent"]["doc"].as_str().unwrap();
    let body = served.body_of(doc);
    assert!(kept_in(&body, ""), "{body}");
    assert!(!body.contains("Sub/Otra.md"), "{body}");
}

#[test]
fn a_path_on_this_machine_is_never_left_in_the_text() {
    let served = Served::new();
    let dir = tempfile::Builder::new()
        .tempdir_in(std::env::temp_dir())
        .unwrap();
    let at = dir.path().join("Rutas.md");
    std::fs::write(
        &at,
        "# Rutas\n\nUno [passwd](/etc/passwd), dos [ini](file:///C:/Windows/win.ini), tres [share](//servidor/x/y.png) y un [sitio](https://example.com) de verdad.\n",
    )
    .unwrap();

    let said = served.call(
        "file_transfer",
        serde_json::json!({ "action": "import_doc", "path": at.to_str().unwrap() }),
    );

    let doc = said["result"]["structuredContent"]["doc"].as_str().unwrap();
    let body = served.body_of(doc);
    for gone in ["/etc/passwd", "file:///", "//servidor"] {
        assert!(!body.contains(gone), "{gone} stayed in: {body}");
    }
    assert!(
        body.contains("https://example.com"),
        "a link to the web is not a path: {body}"
    );
    for kept in ["passwd", "ini", "share"] {
        assert!(body.contains(kept), "the words were lost: {body}");
    }
}

#[test]
fn a_link_shown_as_an_example_inside_code_is_not_followed() {
    let served = Served::new();
    let dir = tempfile::Builder::new()
        .tempdir_in(std::env::temp_dir())
        .unwrap();
    beside(dir.path(), "real.png", A_PNG);
    let at = dir.path().join("Ejemplo.md");
    std::fs::write(
        &at,
        "# Ejemplo\n\nAsi se escribe: `![alt](real.png)`\n\n```md\n![alt](real.png)\n```\n",
    )
    .unwrap();

    let said = served.call(
        "file_transfer",
        serde_json::json!({ "action": "import_doc", "path": at.to_str().unwrap() }),
    );

    assert_eq!(
        said["result"]["structuredContent"]["files"].as_u64(),
        Some(0),
        "an example is not a file to keep"
    );
    let doc = said["result"]["structuredContent"]["doc"].as_str().unwrap();
    let body = served.body_of(doc);
    assert_eq!(
        body.matches("![alt](real.png)").count(),
        2,
        "both examples read as they were written: {body}"
    );
}

#[test]
fn a_label_with_brackets_of_its_own_keeps_every_character() {
    let served = Served::new();
    let dir = tempfile::Builder::new()
        .tempdir_in(std::env::temp_dir())
        .unwrap();
    let at = dir.path().join("Corchetes.md");
    std::fs::write(
        &at,
        "# Corchetes\n\nAntes [a [b] c](no-existe.png) despues.\n",
    )
    .unwrap();

    let said = served.call(
        "file_transfer",
        serde_json::json!({ "action": "import_doc", "path": at.to_str().unwrap() }),
    );

    let doc = said["result"]["structuredContent"]["doc"].as_str().unwrap();
    let body = served.body_of(doc);
    assert!(body.contains("a [b] c"), "a bracket was eaten: {body}");
    assert!(!body.contains("no-existe.png"), "{body}");
}

#[test]
fn nothing_is_copied_in_when_the_document_itself_is_turned_away() {
    let served = Served::new();
    let dir = tempfile::Builder::new()
        .tempdir_in(std::env::temp_dir())
        .unwrap();
    beside(dir.path(), "real.png", A_PNG);
    let at = dir.path().join("Enorme.md");
    let body = format!(
        "# Enorme\n\n![foto](real.png)\n\n{}\n",
        "palabra ".repeat(9000)
    );
    std::fs::write(&at, body).unwrap();

    let said = served.call(
        "file_transfer",
        serde_json::json!({ "action": "import_doc", "path": at.to_str().unwrap() }),
    );

    assert_eq!(said["result"]["isError"].as_bool(), Some(true), "{said}");
    let shelf = served.data().join("attachments");
    let left = std::fs::read_dir(&shelf)
        .map(|one| one.count())
        .unwrap_or(0);
    assert_eq!(
        left, 0,
        "a refused import must leave no file no document names"
    );
}

#[test]
fn a_drawing_a_page_and_a_data_file_come_in_like_any_other() {
    let served = Served::new();
    let dir = tempfile::Builder::new()
        .tempdir_in(std::env::temp_dir())
        .unwrap();
    beside(
        dir.path(),
        "assets/dibujo.svg",
        b"<svg xmlns=\"http://www.w3.org/2000/svg\"><circle r=\"4\"/></svg>",
    );
    beside(
        dir.path(),
        "assets/pagina.html",
        b"<!doctype html><p>hola</p>",
    );
    beside(
        dir.path(),
        "assets/datos.xml",
        b"<?xml version=\"1.0\"?><a/>",
    );
    let at = dir.path().join("Export.md");
    std::fs::write(
        &at,
        "# Export\n\n![dibujo](assets/dibujo.svg)\n\n[pagina](assets/pagina.html)\n\n[datos](assets/datos.xml)\n",
    )
    .unwrap();

    let said = served.call(
        "file_transfer",
        serde_json::json!({ "action": "import_doc", "path": at.to_str().unwrap() }),
    );

    assert_eq!(
        said["result"]["structuredContent"]["files"].as_u64(),
        Some(3),
        "{said}"
    );
    let doc = said["result"]["structuredContent"]["doc"].as_str().unwrap();
    let body = served.body_of(doc);
    for kind in ["svg", "html", "xml"] {
        assert!(kept_in(&body, kind), "{kind} did not come in: {body}");
    }
    assert!(!body.contains("assets/"), "still pointing outside: {body}");
}

#[test]
fn a_target_with_spaces_nobody_encoded_is_still_the_target() {
    let served = Served::new();
    let dir = tempfile::Builder::new()
        .tempdir_in(std::env::temp_dir())
        .unwrap();
    beside(dir.path(), "Risk Matrix/Untitled.png", A_PNG);
    let at = dir.path().join("Crudo.md");
    std::fs::write(
        &at,
        "# Crudo\n\n![b](Risk Matrix/Untitled.png)\n\n![c](Risk%20Matrix/Untitled.png \"con titulo\")\n",
    )
    .unwrap();

    let said = served.call(
        "file_transfer",
        serde_json::json!({ "action": "import_doc", "path": at.to_str().unwrap() }),
    );

    assert_eq!(
        said["result"]["structuredContent"]["files"].as_u64(),
        Some(2),
        "the one written with spaces came in like the one written with %20: {said}"
    );
    let doc = said["result"]["structuredContent"]["doc"].as_str().unwrap();
    let body = served.body_of(doc);
    assert!(!body.contains("Risk Matrix/"), "{body}");
    assert!(!body.contains("Risk%20Matrix/"), "{body}");
    assert!(body.contains("con titulo"), "the title is kept: {body}");
}

#[test]
fn an_exported_book_reads_as_a_book_outside_tisty() {
    let served = Served::new();
    let book = served.wrote("# Curso\n\nlo que hay antes", None);
    for one in ["Marzo", "Abril", "Mayo"] {
        served.wrote(&format!("# {one}\n\ntexto de {one}"), Some(&book));
    }
    let out = tempfile::Builder::new()
        .tempdir_in(std::env::temp_dir())
        .unwrap();

    let said = served.call(
        "file_transfer",
        serde_json::json!({ "action": "export_doc", "doc": &book, "path": out.path().to_str().unwrap() }),
    );

    assert_eq!(
        said["result"]["structuredContent"]["pages_out"].as_u64(),
        Some(3),
        "{said}"
    );
    let mut found: Vec<String> = Vec::new();
    let mut walk = vec![out.path().to_path_buf()];
    while let Some(at) = walk.pop() {
        for one in std::fs::read_dir(&at).unwrap().flatten() {
            let path = one.path();
            if path.is_dir() {
                walk.push(path);
            } else {
                found.push(path.file_name().unwrap().to_string_lossy().to_string());
            }
        }
    }
    found.sort();
    assert_eq!(
        found,
        vec![
            "01 Marzo.md".to_string(),
            "02 Abril.md".to_string(),
            "03 Mayo.md".to_string(),
            "Curso.md".to_string(),
        ],
        "the pages come out numbered in reading order"
    );

    let cover = std::fs::read_to_string(
        std::fs::read_dir(out.path())
            .unwrap()
            .flatten()
            .find(|one| one.path().is_dir())
            .unwrap()
            .path()
            .join("Curso.md"),
    )
    .unwrap();
    for one in ["[Marzo](<01 Marzo.md>)", "[Abril](<02 Abril.md>)"] {
        assert!(
            cover.contains(one),
            "the cover points at its pages: {cover}"
        );
    }
    assert!(
        !cover.contains("tisty:doc/"),
        "nothing outside Tisty can follow that: {cover}"
    );
}

#[test]
fn a_token_an_assistant_sends_comes_in_under_a_warning_the_person_will_see() {
    let served = Served::new();

    let said = served.call(
        "doc_create",
        serde_json::json!({
            "body": "# Despliegue\n\nEl token es GITHUB_TOKEN=ghp_16C7e42F292c6912E7710c838347Ae178B4a\n"
        }),
    );

    let doc = said["result"]["structuredContent"]["doc"].as_str().unwrap();
    let body = served.body_of(doc);

    assert!(body.contains("[!CAUTION]"), "sin aviso: {body}");
    assert!(body.contains("GITHUB_TOKEN"), "no se guardo: {body}");
    assert!(
        body.starts_with("# Despliegue"),
        "el aviso se puso antes del titulo: {body}"
    );
}

#[test]
fn a_document_that_only_names_its_variables_gets_no_warning() {
    let served = Served::new();

    let said = served.call(
        "doc_create",
        serde_json::json!({
            "body": "# Que instalar\n\n```bash\nFOO_URL=\"https://ejemplo.cl/x\"\nFOO_CLIENT_KEY=\"REDACTADO\"\n```\n"
        }),
    );

    let doc = said["result"]["structuredContent"]["doc"].as_str().unwrap();
    let body = served.body_of(doc);

    assert!(!body.contains("[!CAUTION]"), "aviso de mas: {body}");
}

#[test]
fn many_secrets_get_one_warning_at_the_top_and_leave_the_body_alone() {
    let served = Served::new();
    let sent = "# Despliegue\n\nDB_PASSWORD=Tr0ub4dor3xK\n\nY mas abajo:\n\nDB_PASSWORD=Tr0ub4dor3xK\nSMTP_PASSWORD=h4nsel4ndGretel\n";

    let said = served.call("doc_create", serde_json::json!({ "body": sent }));

    let doc = said["result"]["structuredContent"]["doc"].as_str().unwrap();
    let body = served.body_of(doc);

    assert_eq!(
        body.matches("[!CAUTION]").count(),
        1,
        "mas de un aviso: {body}"
    );
    assert_eq!(
        body.matches("DB_PASSWORD").count(),
        3,
        "el nombre se repitio en el aviso o se perdio del cuerpo: {body}"
    );
    assert!(
        body.ends_with("SMTP_PASSWORD=h4nsel4ndGretel\n"),
        "el cuerpo cambio: {body}"
    );
}

const A_SECRET: &str = "GITHUB_TOKEN=ghp_16C7e42F292c6912E7710c838347Ae178B4a";

fn written(served: &Served, body: &str) -> String {
    let said = served.call("doc_create", serde_json::json!({ "body": body }));
    let doc = said["result"]["structuredContent"]["doc"].as_str().unwrap();
    served.body_of(doc)
}

#[test]
fn the_warning_is_a_block_of_its_own_with_blank_lines_around_it() {
    let served = Served::new();
    for sent in [
        format!("# Despliegue\nEl entorno usa esto:\n\n{A_SECRET}\n"),
        format!("| a | b |\n| --- | --- |\n| 1 | 2 |\n\n{A_SECRET}\n"),
        format!("Notas sueltas\n{A_SECRET}\n"),
    ] {
        let body = written(&served, &sent);
        let lines: Vec<&str> = body.lines().collect();
        let at = lines
            .iter()
            .position(|one| one.contains("[!CAUTION]"))
            .unwrap_or_else(|| panic!("sin aviso: {body}"));
        let shut = lines[at..]
            .iter()
            .position(|one| !one.trim_start().starts_with('>'))
            .map(|one| at + one)
            .unwrap_or(lines.len());

        assert!(
            at == 0 || lines[at - 1].trim().is_empty(),
            "sin hueco antes del aviso: {body}"
        );
        assert!(
            shut >= lines.len() || lines[shut].trim().is_empty(),
            "sin hueco despues del aviso, se traga lo de abajo: {body}"
        );
    }
}

#[test]
fn a_table_at_the_top_is_still_a_table() {
    let served = Served::new();
    let body = written(
        &served,
        &format!("| a | b |\n| --- | --- |\n| 1 | 2 |\n\n{A_SECRET}\n"),
    );

    for row in ["| a | b |", "| --- | --- |", "| 1 | 2 |"] {
        assert!(
            body.lines().any(|one| one.trim() == row),
            "la fila {row:?} dejo de ser fila: {body}"
        );
    }
    let rows = body
        .lines()
        .position(|one| one.trim() == "| a | b |")
        .expect("la tabla sigue");
    let mark = body
        .lines()
        .position(|one| one.contains("[!CAUTION]"))
        .expect("hay aviso");
    assert!(mark > rows, "el aviso partio la tabla por arriba: {body}");
}

#[test]
fn writing_the_same_body_again_does_not_stack_warnings() {
    let served = Served::new();
    let sent = format!("# Despliegue\n\n{A_SECRET}\n");
    let said = served.call("doc_create", serde_json::json!({ "body": sent }));
    let doc = said["result"]["structuredContent"]["doc"]
        .as_str()
        .unwrap()
        .to_string();

    let mut body = served.body_of(&doc);
    assert!(body.contains("[!CAUTION]"), "no hubo aviso: {body}");

    for round in 0..3 {
        let print = tisty_core::attach::printed(body.as_bytes());
        let again = served.call(
            "doc_edit",
            serde_json::json!({ "mode": "rewrite", "doc": doc, "print": print, "content": body.clone() }),
        );
        assert!(
            again["result"]["isError"] != serde_json::json!(true),
            "la reescritura {round} fallo: {again}"
        );
        body = served.body_of(&doc);
    }

    assert_eq!(
        body.matches("[!CAUTION]").count(),
        1,
        "se apilaron avisos: {body}"
    );
}

#[test]
fn adding_to_a_document_again_does_not_stack_warnings() {
    let served = Served::new();
    let said = served.call(
        "doc_create",
        serde_json::json!({ "body": "# Notas\n\nnada por aqui\n" }),
    );
    let doc = said["result"]["structuredContent"]["doc"]
        .as_str()
        .unwrap()
        .to_string();

    for _ in 0..3 {
        served.call(
            "doc_edit",
            serde_json::json!({ "mode": "append", "doc": doc, "content": format!("\n{A_SECRET}\n") }),
        );
    }

    let body = served.body_of(&doc);
    assert_eq!(
        body.matches("[!CAUTION]").count(),
        1,
        "se apilaron avisos: {body}"
    );
}

#[test]
fn a_warning_never_lands_inside_a_fence() {
    let served = Served::new();
    let said = served.call(
        "doc_create",
        serde_json::json!({ "body": "# Abierto\n\n```sh\necho hola\n" }),
    );
    let doc = said["result"]["structuredContent"]["doc"]
        .as_str()
        .unwrap()
        .to_string();

    served.call(
        "doc_edit",
        serde_json::json!({ "mode": "append", "doc": doc, "content": format!("{A_SECRET}\n") }),
    );

    let body = served.body_of(&doc);
    let fences = body.matches("```").count();
    assert!(
        !body.contains("[!CAUTION]") || fences.is_multiple_of(2),
        "el aviso quedo dentro del codigo: {body}"
    );
}

#[test]
fn the_warning_never_becomes_the_title() {
    let served = Served::new();
    for sent in [
        format!("Notas de despliegue\n\n{A_SECRET}\n"),
        format!("\n\n# Con hueco arriba\n\n{A_SECRET}\n"),
        format!("## Solo un subtitulo\n\n{A_SECRET}\n"),
        format!("| a | b |\n| --- | --- |\n\n{A_SECRET}\n"),
        format!("> Una cita\n>\n> {A_SECRET}\n"),
        format!("\u{feff}# Con marca de orden\n\n{A_SECRET}\n"),
    ] {
        let said = served.call("doc_create", serde_json::json!({ "body": sent }));
        let title = said["result"]["structuredContent"]["title"]
            .as_str()
            .unwrap_or_default()
            .to_string();
        assert!(
            !title.contains("credential") && !title.contains("credencial"),
            "el aviso se quedo de titulo: {title:?} para {sent:?}"
        );
    }
}

#[test]
fn a_markdown_file_written_on_windows_comes_in() {
    let served = Served::new();
    let dir = tempfile::Builder::new()
        .tempdir_in(std::env::temp_dir())
        .unwrap();
    let at = dir.path().join("Windows.md");
    std::fs::write(&at, "# Notas de Windows\r\n\r\nUna linea cualquiera.\r\n").unwrap();

    let said = served.call(
        "file_transfer",
        serde_json::json!({ "action": "import_doc", "path": at.to_str().unwrap() }),
    );

    let doc = said["result"]["structuredContent"]["doc"]
        .as_str()
        .unwrap_or_else(|| panic!("no entro: {said}"));
    let body = served.body_of(doc);
    assert!(!body.contains('\r'), "quedaron retornos de carro: {body:?}");
    assert!(body.contains("Una linea cualquiera."));
}

#[test]
fn a_body_the_editor_could_not_keep_is_never_written_by_the_warning() {
    let served = Served::new();
    for sent in [
        format!("# Titulo\n\n{A_SECRET}\n"),
        format!("> [!NOTE]\n> Una nota del principio\n\n{A_SECRET}\n"),
        format!("```math\nx = 1\n```\n\n{A_SECRET}\n"),
        format!("- una lista\n- con puntos\n\n{A_SECRET}\n"),
    ] {
        let said = served.call("doc_create", serde_json::json!({ "body": sent }));
        let doc = said["result"]["structuredContent"]["doc"]
            .as_str()
            .unwrap_or_else(|| panic!("no entro: {said} para {sent:?}"));
        let body = served.body_of(doc);

        let again = served.call(
            "doc_create",
            serde_json::json!({ "body": body.clone(), "anyway": true }),
        );
        assert!(
            again["result"]["isError"] != serde_json::json!(true),
            "lo que se guardo ya no se puede volver a escribir: {again} para {body:?}"
        );
    }
}

/// Every one of these once spliced the tail of the document back on as a whole second copy.
#[test]
fn an_edit_that_reaches_either_end_leaves_no_copy_of_the_document_behind() {
    let served = Served::new();
    let whole = "Repro\n\n## S\n\nx";

    let told = |doc: &str, what: &str| {
        let now = served.body_of(doc);
        assert!(now.len() < whole.len() * 2, "{what} duplicated it: {now:?}");
        assert!(
            now.matches("Repro").count() <= 1,
            "{what} duplicated it: {now:?}"
        );
    };

    let doc = served.wrote(whole, None);
    let said = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "append", "doc": &doc, "under": "S", "content": "Z" }),
    );
    assert!(said["result"]["isError"].as_bool() != Some(true), "{said}");
    told(&doc, "append_doc under the last heading");

    let doc = served.wrote(whole, None);
    let said = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "patch", "doc": &doc, "section": 0, "print": served.print_of(&doc), "content": "## S2" }),
    );
    assert!(said["result"]["isError"].as_bool() != Some(true), "{said}");
    told(&doc, "edit_doc over the last section");

    let doc = served.wrote(whole, None);
    let said = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "patch", "doc": &doc, "from": 3, "to": 5, "print": served.print_of(&doc), "content": "y" }),
    );
    assert!(said["result"]["isError"].as_bool() != Some(true), "{said}");
    told(&doc, "edit_doc to the last line");

    let doc = served.wrote(whole, None);
    let said = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "patch", "doc": &doc, "from": 3, "print": served.print_of(&doc), "content": "y" }),
    );
    assert!(said["result"]["isError"].as_bool() != Some(true), "{said}");
    told(&doc, "edit_doc with no `to` at all");

    let doc = served.wrote(whole, None);
    let said = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "patch", "doc": &doc, "from": 1, "to": 2, "print": served.print_of(&doc), "content": "Otro" }),
    );
    assert!(said["result"]["isError"].as_bool() != Some(true), "{said}");
    let now = served.body_of(&doc);
    assert_eq!(
        now.matches("## S").count(),
        1,
        "edit_doc from the first line duplicated it: {now:?}"
    );
    assert!(
        !now.contains("Repro"),
        "the first line was replaced, not kept: {now:?}"
    );

    let doc = served.wrote(whole, None);
    let said = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "patch", "doc": &doc, "from": 3, "to": 4, "print": served.print_of(&doc), "content": "y" }),
    );
    assert!(said["result"]["isError"].as_bool() != Some(true), "{said}");
    told(&doc, "edit_doc that touches neither end");
}

#[test]
fn what_a_write_replaced_can_be_put_back_and_putting_it_back_undoes_itself() {
    let served = Served::new();
    let doc = served.wrote("# Acta\n\nLo que se dijo.", None);
    let print = served.print_of(&doc);

    served.call(
        "doc_edit",
        serde_json::json!({ "mode": "patch", "doc": &doc, "old": "Lo que se dijo.", "content": "Otra cosa.", "print": print }),
    );
    assert!(served.body_of(&doc).contains("Otra cosa"));

    let said = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "restore", "doc": &doc }),
    );
    assert!(said["result"]["isError"].as_bool() != Some(true), "{said}");
    assert!(
        served.body_of(&doc).contains("Lo que se dijo"),
        "what the edit replaced came back: {}",
        served.body_of(&doc)
    );

    let said = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "restore", "doc": &doc }),
    );
    assert!(said["result"]["isError"].as_bool() != Some(true), "{said}");
    assert!(
        served.body_of(&doc).contains("Otra cosa"),
        "going back twice lands where it started, so trying it is safe: {}",
        served.body_of(&doc)
    );
}

#[test]
fn a_document_nothing_has_been_written_over_has_nothing_to_go_back_to() {
    let served = Served::new();
    let doc = served.wrote("# Acta\n\nLo que se dijo.", None);

    let said = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "restore", "doc": &doc }),
    );
    assert_eq!(said["result"]["isError"].as_bool(), Some(true), "{said}");
}

#[test]
fn every_write_says_how_much_the_document_grew_by() {
    let served = Served::new();
    let doc = served.wrote("# Acta\n\nUno.", None);

    let said = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "append", "doc": &doc, "content": "Dos." }),
    );
    let grew = said["result"]["structuredContent"]["grew"]
        .as_i64()
        .unwrap();
    assert_eq!(grew, "\n\nDos.".chars().count() as i64, "{said}");

    let print = served.print_of(&doc);
    let said = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "patch", "doc": &doc, "old": "Dos.", "content": "X", "print": print }),
    );
    assert_eq!(
        said["result"]["structuredContent"]["grew"].as_i64(),
        Some(-3),
        "an edit that takes text out says so with a minus: {said}"
    );
}

#[test]
fn an_edit_can_hand_back_what_it_reads_like_now_instead_of_being_read_again() {
    let served = Served::new();
    let doc = served.wrote("# Acta\n\nUno.\n\nDos.\n\nTres.\n\nCuatro.\n\nCinco.", None);
    let print = served.print_of(&doc);

    let said = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "patch", "doc": &doc, "old": "Tres.", "content": "Trece.", "print": print, "echo": true }),
    );
    let around = &said["result"]["structuredContent"]["around"];
    assert!(
        around["body"].as_str().unwrap().contains("Trece."),
        "the change is in what came back: {said}"
    );
    assert!(
        around["body"]
            .as_str()
            .unwrap()
            .lines()
            .all(|line| !line.starts_with(' ')),
        "an echoed line is never indented into code: {said}"
    );
    assert!(around["from"].as_u64().unwrap() >= 1, "{said}");

    let said = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "patch", "doc": &doc, "old": "Cuatro.", "content": "Catorce.", "print": served.print_of(&doc) }),
    );
    assert!(
        said["result"]["structuredContent"]["around"].is_null(),
        "nothing is handed back unless it was asked for: {said}"
    );
}

#[test]
fn putting_a_document_away_says_what_is_left_pointing_at_it() {
    let served = Served::new();
    let cited = served.wrote("# Citado\n\nAqui.", None);
    let pointing = served.wrote(
        &format!("# Apunta\n\nMira [esto](tisty:doc/{cited})."),
        None,
    );

    let said = served.call(
        "doc_annotate",
        serde_json::json!({ "action": "archive", "docs": [&cited ]}),
    );
    let told = said["result"]["structuredContent"]["pointed_at"]
        .as_array()
        .unwrap();
    assert_eq!(told, &[serde_json::json!(pointing)], "{said}");
}

#[test]
fn a_run_of_lines_is_held_to_the_same_budget_as_every_other_way_of_reading() {
    let served = Served::new();
    let long = (1..=400)
        .map(|n| {
            format!("Linea {n} con bastante texto detras para que ocupe lo suyo en el presupuesto.")
        })
        .collect::<Vec<_>>()
        .join("\n\n");
    let doc = served.wrote(&format!("# Largo\n\n{long}"), None);

    let said = served.call(
        "workspace_read",
        serde_json::json!({ "doc": &doc, "from": 1, "to": 900 }),
    );
    let kept = &said["result"]["structuredContent"];
    assert!(
        kept["next"].as_u64().is_some(),
        "a run too wide to fit says where to carry on: {}",
        kept["next"]
    );
    assert!(
        kept["body"].as_str().unwrap().chars().count() < long.chars().count(),
        "naming a run was the way round the budget"
    );
}

/// Adding to the end keeps no body of its own, and neither does the window's save. Either one
/// leaves what is kept beside the document further back than a single step.
#[test]
fn going_back_is_refused_when_it_would_undo_more_than_the_write_that_was_kept() {
    let served = Served::new();
    let doc = served.wrote("# Acta\n\nUno.", None);

    served.call(
        "doc_edit",
        serde_json::json!({ "mode": "patch", "doc": &doc, "old": "Uno.", "content": "Dos.", "print": served.print_of(&doc) }),
    );
    served.call(
        "doc_edit",
        serde_json::json!({ "mode": "append", "doc": &doc, "content": "Acuerdo importante." }),
    );

    let said = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "restore", "doc": &doc }),
    );
    assert_eq!(
        said["result"]["isError"].as_bool(),
        Some(true),
        "going back here would have taken the appended line with it: {said}"
    );
    assert!(
        served.body_of(&doc).contains("Acuerdo importante"),
        "and nothing was touched: {}",
        served.body_of(&doc)
    );
}

#[test]
fn a_section_is_held_to_the_same_budget_as_a_run_of_lines() {
    let served = Served::new();
    let long = (1..=400)
        .map(|n| {
            format!("Linea {n} con bastante texto detras para que ocupe lo suyo en el presupuesto.")
        })
        .collect::<Vec<_>>()
        .join("\n\n");
    let doc = served.wrote(&format!("# Largo\n\n{long}"), None);

    let said = served.call(
        "workspace_read",
        serde_json::json!({ "doc": &doc, "section": 0 }),
    );
    let kept = &said["result"]["structuredContent"];
    assert!(
        kept["next"].as_u64().is_some(),
        "one heading over the whole document was the way round the budget: {}",
        kept["next"]
    );
}

#[test]
fn indented_code_is_not_mistaken_for_a_paragraph_somebody_wrapped() {
    let served = Served::new();
    let doc = served.wrote("# Codigo\n\nLo de abajo.", None);

    let said = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "append",
            "doc": &doc,
            "content": "    let one = something_with_a_fairly_long_name(argument, another);\n    let two = something_with_a_fairly_long_name(argument, another);\n    let three = something_with_long_name(argument, another_one_here);",
        }),
    );
    let told = said["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default();
    assert!(
        !told.contains("wrapped"),
        "indented code is not prose anybody wrapped: {told}"
    );
}

#[test]
fn going_back_over_more_than_one_write_is_asked_for_and_is_itself_undone() {
    let served = Served::new();
    let doc = served.wrote("# Acta\n\nUno.", None);

    served.call(
        "doc_edit",
        serde_json::json!({ "mode": "patch", "doc": &doc, "old": "Uno.", "content": "Dos.", "print": served.print_of(&doc) }),
    );
    served.call(
        "doc_edit",
        serde_json::json!({ "mode": "append", "doc": &doc, "content": "Acuerdo importante." }),
    );
    let stood = served.body_of(&doc);

    let said = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "restore", "doc": &doc, "even_if_more": true }),
    );
    assert!(said["result"]["isError"].as_bool() != Some(true), "{said}");
    assert_eq!(
        said["result"]["structuredContent"]["over_more_than_one_write"],
        serde_json::json!(true),
        "it says it went further than one write: {said}"
    );
    let now = served.body_of(&doc);
    assert!(now.contains("Uno."), "it went all the way back: {now:?}");
    assert!(!now.contains("Acuerdo importante"), "{now:?}");

    // What it wrote over is kept in turn, so the same call again undoes the whole thing.
    let said = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "restore", "doc": &doc }),
    );
    assert!(
        said["result"]["isError"].as_bool() != Some(true),
        "going back over more than one write left something that could be put back: {said}"
    );
    assert_eq!(
        served.body_of(&doc),
        stood,
        "everything that was undone came back, without needing the flag again"
    );
}

/// A body handed in without a closing newline is written with one. Hashing the one that was handed
/// in rather than the one that reached the disk refused every step back the moment it was taken.
#[test]
fn a_body_written_over_can_be_put_back_whether_or_not_it_ended_in_a_newline() {
    for body in ["# Acta\n\nUno.", "# Acta\n\nUno.\n"] {
        let served = Served::new();
        let doc = served.wrote(body, None);

        let said = served.call(
            "doc_edit",
            serde_json::json!({ "mode": "rewrite", "doc": &doc, "content": "# Acta\n\nDos.", "print": served.print_of(&doc) }),
        );
        assert!(said["result"]["isError"].as_bool() != Some(true), "{said}");

        let said = served.call(
            "doc_edit",
            serde_json::json!({ "mode": "restore", "doc": &doc }),
        );
        assert!(
            said["result"]["isError"].as_bool() != Some(true),
            "nothing was written in between, so this is one step back: {said}"
        );
        assert!(
            said["result"]["structuredContent"]["over_more_than_one_write"].is_null(),
            "and it did not have to go further than one write: {said}"
        );
        assert!(
            served.body_of(&doc).contains("Uno."),
            "{}",
            served.body_of(&doc)
        );
    }
}

#[test]
fn looking_inside_a_document_for_a_name_with_a_digit_or_underscore_does_not_find_a_longer_name() {
    let served = Served::new();
    let doc = served.wrote(
        "# Claves\n\nPYPI_TOKEN_14 = a\nPYPI_TOKEN_140 = b\nPYPI_TOKEN_143 = c\nLas carpetas del proyecto\nX_140 y luego X_14 aqui\n",
        None,
    );
    let inside = |query: &str| {
        served.call(
            "workspace_search",
            serde_json::json!({ "mode": "in_doc", "doc": &doc, "query": query }),
        )["result"]
            .clone()
    };

    let whole = inside("PYPI_TOKEN_14");
    assert_eq!(whole["structuredContent"]["total"], 1, "{whole}");
    assert_eq!(whole["structuredContent"]["longer"], 2, "{whole}");
    assert!(
        whole["content"][0]["text"]
            .as_str()
            .unwrap_or_default()
            .contains("2 more line(s) hold it only inside a longer name"),
        "{whole}"
    );

    let prefix = inside("PYPI_TOKEN");
    assert_eq!(prefix["structuredContent"]["total"], 3, "{prefix}");

    let plural = inside("carpeta");
    assert_eq!(
        plural["structuredContent"]["total"], 1,
        "a plain word stays a substring: {plural}"
    );

    let later = inside("X_14");
    assert_eq!(
        later["structuredContent"]["total"], 1,
        "every occurrence is checked, not only the first: {later}"
    );
}

#[test]
fn looking_inside_a_document_takes_words_in_any_order_and_accents_decide_nothing() {
    let served = Served::new();
    let doc = served.wrote(
        "# Plan\n\nintro\n\n## El riego\n\nLa migración a Windows y macOS va en mayo.\n\n## El portón\n\nsin fecha\n",
        None,
    );
    let inside = |query: &str| {
        served.call(
            "workspace_search",
            serde_json::json!({ "mode": "in_doc", "doc": &doc, "query": query }),
        )["result"]["structuredContent"]
            .clone()
    };

    let kept = inside("macos windows");
    assert_eq!(kept["total"], 1, "two words in the other order: {kept}");
    assert_eq!(kept["lines"][0]["line"], 7);
    assert_eq!(kept["lines"][0]["section"]["at"], 1);
    assert_eq!(kept["lines"][0]["section"]["title"], "El riego");
    assert!(
        kept["lines"][0]["around"].is_null(),
        "blank lines on both sides add nothing to the line itself: {kept}"
    );

    let kept = inside("migracion");
    assert_eq!(kept["total"], 1, "typed without its accent: {kept}");

    let kept = inside("porton");
    assert_eq!(kept["lines"][0]["line"], 9);
    assert_eq!(
        kept["lines"][0]["section"]["at"], 2,
        "a hit on the heading line itself belongs to that section: {kept}"
    );

    let listed = served.wrote("# Lista\n\n- uno\n- dos\n- tres\n\nfin\n", None);
    let around = served.call(
        "workspace_search",
        serde_json::json!({ "mode": "in_doc", "doc": &listed, "query": "dos" }),
    )["result"]["structuredContent"]["lines"][0]["around"]
        .clone();
    assert_eq!(
        around, "- uno\n(line 4)\n- tres",
        "the line before and the line after, no more"
    );
    let reach = |lines: u64| {
        served.call(
            "workspace_search",
            serde_json::json!({ "mode": "in_doc", "doc": &listed, "query": "dos", "around": lines }),
        )["result"]["structuredContent"]["lines"][0]["around"]
            .clone()
    };
    assert!(reach(0).is_null(), "none asked for, none given");
    assert_eq!(
        reach(2),
        "\n- uno\n(line 4)\n- tres\n",
        "two on each side when asked"
    );

    let close = served.wrote(
        "# Lista\n\n- uno\n- dos riego\n- tres\n- cuatro riego\n- cinco\n",
        None,
    );
    let near = served.call(
        "workspace_search",
        serde_json::json!({ "mode": "in_doc", "doc": &close, "query": "riego", "around": 2 }),
    )["result"]["structuredContent"]["lines"]
        .clone();
    assert_eq!(
        near[0]["around"], "\n- uno\n(line 4)\n- tres",
        "the first hit stops short of the second: {near}"
    );
    assert_eq!(
        near[1]["around"], "(line 6)\n- cinco",
        "and the second starts after what the first already showed: {near}"
    );

    let long: String = (0..20)
        .map(|n| format!("- riego-{n} {}\n- vecino {n}\n", "x".repeat(890)))
        .collect();
    let heavy = served.wrote(&format!("# Patio\n\n{long}"), None);
    let kept = served.call(
        "workspace_search",
        serde_json::json!({ "mode": "in_doc", "doc": &heavy, "query": "riego", "around": 2, "limit": 100 }),
    )["result"]["structuredContent"]["lines"]
        .as_array()
        .unwrap()
        .clone();
    let weight: usize = kept
        .iter()
        .map(|one| {
            let of = |key: &str| one[key].as_str().unwrap_or_default().chars().count();
            of("text") + of("around")
        })
        .sum();
    assert!(
        kept.len() < 20 && weight <= 12_000,
        "{} hits, {weight}",
        kept.len()
    );
    let next = format!("riego-{} ", kept.len());
    assert!(
        !kept[kept.len() - 1]["around"]
            .as_str()
            .unwrap()
            .contains(&next),
        "a hit left out for room is not shown again as the neighbour of the last one: {}",
        kept[kept.len() - 1]
    );

    assert_eq!(
        inside("\"macos va\"")["total"],
        1,
        "a phrase in quotes, as written"
    );
    assert_eq!(
        inside("\"va macos\"")["total"],
        0,
        "a phrase in quotes is looked for whole"
    );
    assert_eq!(inside("va macos")["total"], 1, "the same two words loose");
    assert!(
        inside("\"\"")["error"].is_object() || inside("\"\"").get("total").is_none(),
        "nothing to look for is refused"
    );

    let bare = served.wrote(
        "Sin titulo con almohadilla\n\nuna linea que dice riego\n",
        None,
    );
    let kept = served.call(
        "workspace_search",
        serde_json::json!({ "mode": "in_doc", "doc": &bare, "query": "riego" }),
    )["result"]["structuredContent"]
        .clone();
    assert_eq!(kept["total"], 1);
    assert!(
        kept["lines"][0].get("section").is_none(),
        "no heading, so no section to sit in: {kept}"
    );
    let told = served.call(
        "workspace_search",
        serde_json::json!({ "mode": "in_doc", "doc": &bare, "query": "riego" }),
    )["result"]["content"][0]["text"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(told.contains("line 3 — una linea"), "{told}");
    let told = served.call(
        "workspace_search",
        serde_json::json!({ "mode": "in_doc", "doc": &doc, "query": "porton" }),
    )["result"]["content"][0]["text"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(told.contains("line 9 (section 2, El portón) — "), "{told}");
}

#[test]
fn the_outline_of_a_book_names_each_page_with_what_it_holds() {
    let served = Served::new();
    let book = served.wrote(
        "# Actas\n\n## Enero\n\nlo de enero\n\n## Febrero\n\nlo de febrero\n",
        None,
    );
    let first = served.wrote(
        "# Acta del 3\n\n## Riego\n\nuno dos tres #riego\n",
        Some(&book),
    );
    let second = served.wrote("# Acta del 10\n\ncuatro cinco\n", Some(&book));
    let third = served.wrote("seis siete ocho\n", Some(&book));
    served.call(
        "doc_annotate",
        serde_json::json!({ "action": "summarize", "docs": [&second], "summary": "the tenth, in short", "notes": "not for the list" }),
    );

    let said = served.call(
        "workspace_read",
        serde_json::json!({ "doc": &book , "view": "card"}),
    );
    let kept = &said["result"]["structuredContent"];
    let pages = kept["pages"].as_array().expect("a row per page");
    assert_eq!(pages.len(), 3);
    assert_eq!(pages[0]["doc"], first);
    assert_eq!(pages[0]["title"], "Acta del 3");
    assert_eq!(pages[0]["sections"], 2);
    assert_eq!(pages[0]["words"], 10);
    assert_eq!(
        pages[0]["about"],
        serde_json::json!(["riego"]),
        "{}",
        pages[0]
    );
    assert_eq!(pages[1]["doc"], second);
    assert_eq!(pages[1]["title"], "Acta del 10");
    assert_eq!(pages[1]["sections"], 1, "the title is a heading too");
    assert_eq!(pages[1]["gist"]["summary"], "the tenth, in short");
    assert!(
        pages[1]["gist"].get("notes").is_none(),
        "notes are not for a list: {}",
        pages[1]
    );
    assert_eq!(pages[2]["doc"], third);
    assert_eq!(pages[2]["words"], 3);
    assert!(
        pages[2].get("sections").is_none(),
        "no heading at all: {}",
        pages[2]
    );
    let told = said["result"]["content"][0]["text"].as_str().unwrap();
    assert!(
        told.contains("Pages, in the order they are read (3):"),
        "{told}"
    );
    assert!(
        told.contains(&format!("{first} — Acta del 3 (10 words, 2 sections)")),
        "{told}"
    );
    assert!(
        told.contains(&format!("{third} — seis siete ocho (3 words)")),
        "{told}"
    );
    assert!(
        told.contains("Enero (at 1)  ·  lines 3-5, 22 chars"),
        "{told}"
    );

    let enero = &kept["outline"][1];
    assert_eq!(enero["title"], "Enero");
    assert_eq!(enero["line"], 3);
    assert_eq!(enero["to"], 5, "the blank line before Febrero is nobody's");
    assert_eq!(enero["chars"], "## Enero\n\nlo de enero\n".chars().count());

    let said = served.call(
        "workspace_read",
        serde_json::json!({ "doc": &first , "view": "card"}),
    );
    assert_eq!(
        said["result"]["structuredContent"]["page_of"], book,
        "a page's outline says whose page it is"
    );
}

#[test]
fn a_long_document_read_whole_comes_back_as_an_outline_that_weighs_each_part() {
    let served = Served::new();
    let long = (1..=200)
        .map(|n| format!("Linea {n} con bastante texto detras para pasar del presupuesto."))
        .collect::<Vec<_>>()
        .join("\n");
    let body = format!("# Largo\n\n## Uno\n\n{long}\n\n## Dos\n\nfin\n");
    let doc = served.wrote(&body, None);

    let said = served.call("workspace_read", serde_json::json!({ "doc": &doc }));
    let kept = &said["result"]["structuredContent"];
    assert_eq!(kept["whole"], false);
    let uno = &kept["outline"][1];
    assert_eq!(uno["title"], "Uno");
    assert_eq!(uno["line"], 3);
    assert_eq!(uno["to"], 3 + 2 + 200 - 1);
    let held: usize = body
        .lines()
        .skip(2)
        .take(2 + 200)
        .map(|one| one.chars().count() + 1)
        .sum();
    assert_eq!(uno["chars"], held, "what reading section 1 would cost");
}

#[test]
fn a_page_the_archive_holds_is_sent_back_to_its_document_and_not_to_a_folder() {
    let served = Served::new();
    let book = served.wrote("# Actas\n\nlas de este año.", None);
    let page = served.wrote("# Marzo", Some(&book));
    served.call(
        "doc_annotate",
        serde_json::json!({ "action": "archive", "docs": [&book ]}),
    );

    let why = served.refused(
        "doc_annotate",
        serde_json::json!({ "action": "unarchive", "docs": [&page ]}),
    );

    assert!(
        why.contains("document that holds it") && why.contains(&book),
        "a page hangs from a document, and sending the person to a folder sends them nowhere: {why}"
    );
    assert!(!why.contains("  "), "{why}");
}

#[test]
fn what_a_document_takes_to_the_archive_is_what_it_brings_back() {
    let served = Served::new();
    let book = served.wrote("# Actas", None);
    let one = served.wrote("# Marzo", Some(&book));
    let two = served.wrote("# Abril", Some(&book));

    let went = served.said(
        "doc_annotate",
        serde_json::json!({ "action": "archive", "docs": [&book ]}),
    );
    assert!(
        went.contains("Its pages went with it") && went.contains(&one) && went.contains(&two),
        "{went}"
    );

    let back = served.said(
        "doc_annotate",
        serde_json::json!({ "action": "unarchive", "docs": [&book ]}),
    );
    assert!(
        back.contains("Its pages came back with it"),
        "coming back is not going away, and the answer has to read like what happened: {back}"
    );

    let again = served.said(
        "doc_annotate",
        serde_json::json!({ "action": "unarchive", "docs": [&book ]}),
    );
    assert!(
        again.contains("already out of the archive") && !again.contains("pages"),
        "asking twice changes nothing and takes no page anywhere: {again}"
    );
}

#[test]
fn a_page_in_the_archive_is_not_pulled_out_of_the_document_that_holds_it() {
    let served = Served::new();
    let book = served.wrote("# Actas", None);
    let page = served.wrote("# Marzo", Some(&book));
    served.call(
        "doc_annotate",
        serde_json::json!({ "action": "archive", "docs": [&book ]}),
    );

    let why = served.refused(
        "doc_organize",
        serde_json::json!({ "action": "remove_page", "docs": [&page ]}),
    );

    assert!(
        why.contains("in the archive"),
        "taking it out would leave it awake outside the archive with nobody's hand on it: {why}"
    );
    assert!(!why.contains("  "), "{why}");
    assert_eq!(served.pages_read(&book), vec![page]);
}

#[test]
fn a_count_of_pages_says_how_many_of_them_are_not_awake() {
    let served = Served::new();
    let book = served.wrote("# Actas", None);
    let one = served.wrote("# Marzo", Some(&book));
    served.wrote("# Abril", Some(&book));
    let old = served.wrote("# Enero", Some(&book));
    served.call(
        "doc_annotate",
        serde_json::json!({ "action": "archive", "docs": [&old ]}),
    );
    served.call(
        "doc_annotate",
        serde_json::json!({ "action": "flag", "docs": [&one], "reason": "obsolete", "body": "it has had its day" }),
    );

    let listed = served.call(
        "workspace_search",
        serde_json::json!({ "mode": "folder", "scope": "either" }),
    );
    let row = listed["result"]["structuredContent"]["docs"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["doc"] == serde_json::json!(book))
        .expect("the document that holds them is listed");
    assert_eq!(row["pages"], 3);
    assert_eq!(row["pages_archived"], 1, "three pages is not three to read");
    assert_eq!(row["pages_flagged"], 1);

    let read = served.call("workspace_read", serde_json::json!({ "doc": &book }));
    assert_eq!(
        read["result"]["structuredContent"]["pages_archived"],
        serde_json::json!([old]),
        "which one it is, not only how many"
    );
    assert_eq!(
        read["result"]["structuredContent"]["pages_flagged"],
        serde_json::json!([one])
    );

    let outline = served.call(
        "workspace_read",
        serde_json::json!({ "doc": &book , "view": "card"}),
    );
    let said = outline["result"]["content"][0]["text"].as_str().unwrap();
    assert!(
        said.contains("1 of them put away on their own")
            && said.contains("1 an agent gave up for old"),
        "the prose has to say what the rows say: {said}"
    );
    assert!(
        said.contains("in the archive on its own, read-only"),
        "{said}"
    );
}

#[test]
fn what_a_document_is_called_is_what_the_person_is_told() {
    let served = Served::new();
    let book = served.wrote("# Actas de enero\n\nlo que se dijo.", None);

    let said = served.said(
        "doc_annotate",
        serde_json::json!({ "action": "archive", "docs": [&book ]}),
    );

    assert!(
        said.contains("\"Actas de enero\""),
        "an id is not a name they can look up in the window: {said}"
    );
    assert!(
        said.contains(&book),
        "and the id still has to be there for the next call: {said}"
    );
}

#[test]
fn a_page_the_document_covers_is_not_woken_behind_its_back() {
    let served = Served::new();
    let book = served.wrote("# Actas", None);
    let page = served.wrote("# Marzo", Some(&book));
    served.call(
        "doc_annotate",
        serde_json::json!({ "action": "archive", "docs": [&page ]}),
    );
    served.call(
        "doc_annotate",
        serde_json::json!({ "action": "archive", "docs": [&book ]}),
    );

    let why = served.refused(
        "doc_annotate",
        serde_json::json!({ "action": "unarchive", "docs": [&page ]}),
    );
    assert!(
        why.contains("document that holds it"),
        "nothing here takes it out while the document holds it: {why}"
    );

    served.call(
        "doc_annotate",
        serde_json::json!({ "action": "unarchive", "docs": [&book ]}),
    );
    let read = served.call("workspace_read", serde_json::json!({ "doc": &page }));
    assert_eq!(
        read["result"]["structuredContent"]["archived"], true,
        "the page was apart before, and it stays apart: {read}"
    );
}

#[test]
fn a_page_put_away_on_its_own_can_still_become_a_document_of_its_own() {
    let served = Served::new();
    let book = served.wrote("# Actas", None);
    let page = served.wrote("# Marzo", Some(&book));
    served.call(
        "doc_annotate",
        serde_json::json!({ "action": "archive", "docs": [&page ]}),
    );

    let said = served.said(
        "doc_organize",
        serde_json::json!({ "action": "remove_page", "docs": [&page ]}),
    );

    assert!(said.contains("document of its own"), "{said}");
    let read = served.call("workspace_read", serde_json::json!({ "doc": &page }));
    assert_eq!(
        read["result"]["structuredContent"]["archived"], true,
        "reorganising is not taking it out of the archive: {read}"
    );
    let up = served.call("workspace_read", serde_json::json!({ "doc": &book }));
    assert!(
        up["result"]["structuredContent"]["pages"].is_null(),
        "and the book no longer holds it: {up}"
    );
}

#[test]
fn a_listing_says_which_pages_answer_for_themselves_and_which_are_only_covered() {
    let served = Served::new();
    let book = served.wrote("# Actas", None);
    let apart = served.wrote("# Marzo", Some(&book));
    served.wrote("# Abril", Some(&book));
    served.call(
        "doc_annotate",
        serde_json::json!({ "action": "archive", "docs": [&apart ]}),
    );
    served.call(
        "doc_annotate",
        serde_json::json!({ "action": "archive", "docs": [&book ]}),
    );

    let listed = served.call(
        "workspace_read",
        serde_json::json!({ "doc": &book , "view": "card"}),
    );
    let rows = listed["result"]["structuredContent"]["pages"]
        .as_array()
        .unwrap();
    let mine = rows
        .iter()
        .find(|row| row["doc"] == serde_json::json!(apart))
        .expect("the page is listed");
    let other = rows
        .iter()
        .find(|row| row["doc"] != serde_json::json!(apart))
        .unwrap();

    assert_eq!(mine["archived"], true);
    assert_eq!(
        mine["apart"], true,
        "an agent has to know which one archive_doc will refuse: {listed}"
    );
    assert_eq!(other["archived"], true);
    assert!(other["apart"].is_null(), "{listed}");
}

#[test]
fn asking_for_the_pages_of_nothing_is_not_asking_for_everything() {
    let served = Served::new();
    served.wrote("# Suelto", None);

    let why = served.refused("workspace_search", serde_json::json!({ "page_of": "" }));
    assert!(why.contains("`page_of`"), "{why}");

    let all = served.call(
        "workspace_search",
        serde_json::json!({ "mode": "folder", "folder": serde_json::Value::Null }),
    );
    assert!(
        all["result"]["isError"].as_bool() != Some(true),
        "a client that sends an absent option as null is not naming a folder: {all}"
    );
}

#[test]
fn twelve_pages_are_reorganised_in_one_call_and_not_twelve() {
    let served = Served::new();
    let book = served.wrote("# Actas", None);
    let loose: Vec<String> = (1..=3)
        .map(|n| served.wrote(&format!("# Capitulo {n}"), None))
        .collect();

    let said = served.said(
        "doc_organize",
        serde_json::json!({ "action": "add_page", "docs": loose.clone(), "parent": &book }),
    );

    assert!(said.contains("are now pages of"), "{said}");
    assert_eq!(
        served.pages_read(&book),
        loose,
        "all three, in the order asked"
    );

    let out = served.said(
        "doc_organize",
        serde_json::json!({ "action": "remove_page", "docs": loose.clone() }),
    );
    assert!(out.contains("documents of their own"), "{out}");
    let up = served.call("workspace_read", serde_json::json!({ "doc": &book }));
    assert!(up["result"]["structuredContent"]["pages"].is_null(), "{up}");
}

#[test]
fn a_list_that_one_name_spoils_moves_nobody() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    served.call(
        "doc_organize",
        serde_json::json!({ "action": "create_folder", "name": "Proyectos" }),
    );
    let one = served.wrote("# Uno", None);
    let two = served.wrote("# Dos", None);

    let why = served.refused(
        "doc_organize",
        serde_json::json!({ "action": "file", "docs": [&one, "no-existe", &two], "folder": "Proyectos" }),
    );

    assert!(why.contains("no-existe"), "{why}");
    for which in [&one, &two] {
        let read = served.call("workspace_read", serde_json::json!({ "doc": which }));
        assert!(
            read["result"]["structuredContent"]["folder"].is_null(),
            "one intention is one move or none: {read}"
        );
    }
}

#[test]
fn what_points_at_a_document_is_there_to_be_asked_before_putting_it_away() {
    let served = Served::new();
    let one = served.wrote("# Acta de enero", None);
    let two = served.wrote(
        &format!("# Resumen\n\nlo dejado en [enero](tisty:doc/{one})"),
        None,
    );

    let said = served.said(
        "workspace_read",
        serde_json::json!({ "doc": &one , "view": "card"}),
    );

    assert!(
        said.contains("Pointing at it") && said.contains(&two),
        "asking before archiving is the only moment it helps: {said}"
    );
    let told = served.call(
        "workspace_read",
        serde_json::json!({ "doc": &one , "view": "card"}),
    );
    assert_eq!(
        told["result"]["structuredContent"]["mentioned_by"][0]["id"],
        serde_json::json!(two)
    );
    assert!(
        told["result"]["structuredContent"]["pointed_at"].is_null(),
        "the card names who points at it once, with titles: {told}"
    );
}

#[test]
fn pages_taken_out_together_land_one_after_another_and_not_all_at_once() {
    let served = Served::new();
    let book = served.wrote("# Actas", None);
    let pages: Vec<String> = (1..=3)
        .map(|n| served.wrote(&format!("# Capitulo {n}"), Some(&book)))
        .collect();

    served.said(
        "doc_organize",
        serde_json::json!({ "action": "remove_page", "docs": pages.clone() }),
    );

    let listed = served.call(
        "workspace_search",
        serde_json::json!({ "mode": "folder", "scope": "either", "limit": 10 }),
    );
    let loose: Vec<String> = listed["result"]["structuredContent"]["docs"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|row| row["doc"] != serde_json::json!(book))
        .map(|row| row["title"].as_str().unwrap_or_default().to_string())
        .collect();

    assert!(
        loose.contains(&"Capitulo 1".to_string()) && loose.len() == 3,
        "{listed}"
    );
    let apart: Vec<String> = pages
        .iter()
        .map(|which| {
            served.call("workspace_read", serde_json::json!({ "doc": which }))["result"]["structuredContent"]
                ["page_of"]
                .as_str()
                .unwrap_or_default()
                .to_string()
        })
        .collect();
    assert_eq!(
        apart,
        vec!["", "", ""],
        "none of them hangs from anything now"
    );

    let again = served.said(
        "doc_organize",
        serde_json::json!({ "action": "add_page", "docs": pages.clone(), "parent": &book }),
    );
    assert!(again.contains("in that order"), "{again}");
    assert_eq!(
        served.pages_read(&book),
        pages,
        "and putting them back keeps the order they were named in"
    );
}

// ---------------------------------------------------------------------------
// ADVERSARIAL VERIFICATION TESTS (added by the verifier, not by the author).
// ---------------------------------------------------------------------------

fn told_of(said: &serde_json::Value) -> String {
    said["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default()
        .to_string()
}

/// ITEM 2 — `open_at_end` says a document ends inside a fence when it does not.
/// The outer fence is four backticks, so the three-backtick line inside it is content,
/// not a close. `docs::speaks` (the workspace's real fence tracker) gets this right.
#[test]
fn verify_item2_a_closed_fence_of_four_backticks_still_refuses_the_line() {
    let served = Served::new();
    let book = served.wrote("# Manual\n\nmira:\n\n````md\n```sh\n````", None);
    let page = served.wrote("# Cap\n\nx.", None);

    let said = served.call(
        "doc_organize",
        serde_json::json!({ "action": "add_page", "docs": [&page], "parent": &book }),
    );

    let body = served.body_of(&book);
    println!("SAID: {}", told_of(&said));
    println!("BODY: {body:?}");
    assert!(
        body.contains(&format!("tisty:doc/{page}")),
        "the fence is closed, so the line has to be written: {body}"
    );
}

/// ITEM 1 — `cards_in`/`card_any` keep their own idea of what a card line is, which is
/// narrower than the one the reading order uses. `at: "first"` reports it put the page
/// first while the reading order says otherwise.
#[test]
fn verify_item1_at_first_really_is_first_in_the_reading_order() {
    let served = Served::new();
    let book = served.wrote("# Libro\n\nintro", None);
    let a = served.wrote("# Uno", Some(&book));
    let b = served.wrote("# Dos", Some(&book));
    let c = served.wrote("# Tres", None);
    let print = served.print_of(&book);
    let mine =
        format!("# Libro\n\nintro\n\n![Uno](tisty:doc/{a}) y mas\n\n![Dos](tisty:doc/{b})\n");
    let set = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "rewrite", "doc": &book, "print": print, "content": &mine }),
    );
    assert_ne!(set["result"]["isError"].as_bool(), Some(true), "{set}");
    assert_eq!(served.pages_read(&book), vec![a.clone(), b.clone()]);

    let said = served.call(
        "doc_organize",
        serde_json::json!({ "action": "add_page", "docs": [&c], "parent": &book, "position": "first" }),
    );

    println!("SAID: {}", told_of(&said));
    println!("BODY: {:?}", served.body_of(&book));
    assert_ne!(said["result"]["isError"].as_bool(), Some(true), "{said}");
    assert_eq!(
        served.pages_read(&book),
        vec![c, a, b],
        "it said the line sits first, so it has to be read first"
    );
}

/// ITEM 4 — a plain mention of the id in prose is warned about as a second naming.
#[test]
fn verify_item4_a_mention_in_prose_is_not_a_second_naming() {
    let served = Served::new();
    let book = served.wrote("# Actas\n\nde este anio.", None);
    let page = served.wrote("# Enero\n\nx.", None);
    served.call(
        "doc_organize",
        serde_json::json!({ "action": "add_page", "docs": [&page], "parent": &book }),
    );

    let said = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "patch",
            "doc": &book,
            "old": "de este anio.",
            "content": format!("de este anio. El id de esa pagina es {page}, por si acaso."),
        }),
    );

    println!("SAID: {}", told_of(&said));
    println!("BODY: {:?}", served.body_of(&book));
    assert!(
        !told_of(&said).contains("stands in more than one place"),
        "nothing is named twice — the id is only mentioned: {}",
        told_of(&said)
    );
}

/// ITEM 4 — a fenced code example that shows the card is warned about too.
#[test]
fn verify_item4_a_card_shown_inside_a_fence_is_not_a_second_naming() {
    let served = Served::new();
    let book = served.wrote("# Actas\n\nde este anio.", None);
    let page = served.wrote("# Enero\n\nx.", None);
    served.call(
        "doc_organize",
        serde_json::json!({ "action": "add_page", "docs": [&page], "parent": &book }),
    );

    let said = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "patch",
            "doc": &book,
            "old": "de este anio.",
            "content": format!("de este anio.\n\n```md\n![Enero](tisty:doc/{page})\n```"),
        }),
    );

    println!("SAID: {}", told_of(&said));
    assert!(
        !told_of(&said).contains("stands in more than one place"),
        "a card inside a fence names nothing: {}",
        told_of(&said)
    );
}

/// ITEM 4 — two real namings on one line are not warned about at all.
#[test]
fn verify_item4_two_namings_on_one_line_are_warned_about() {
    let served = Served::new();
    let book = served.wrote("# Actas\n\nde este anio.", None);
    let page = served.wrote("# Enero\n\nx.", None);
    served.call(
        "doc_organize",
        serde_json::json!({ "action": "add_page", "docs": [&page], "parent": &book }),
    );

    let said = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "patch",
            "doc": &book,
            "old": format!("![Enero](tisty:doc/{page})"),
            "content": format!("![Enero](tisty:doc/{page}) ![Enero](tisty:doc/{page})"),
        }),
    );

    println!("SAID: {}", told_of(&said));
    println!("BODY: {:?}", served.body_of(&book));
    assert!(
        told_of(&said).contains("stands in more than one place"),
        "it is named twice and only the first is read: {}",
        told_of(&said)
    );
}

/// ITEM 4 — the other doors that can write the same duplicate say nothing.
#[test]
fn verify_item4_append_doc_warns_about_a_second_naming_too() {
    let served = Served::new();
    let book = served.wrote("# Actas\n\nde este anio.", None);
    let page = served.wrote("# Enero\n\nx.", None);
    served.call(
        "doc_organize",
        serde_json::json!({ "action": "add_page", "docs": [&page], "parent": &book }),
    );

    let said = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "append",
            "doc": &book,
            "content": format!("![Enero](tisty:doc/{page})"),
        }),
    );

    println!("SAID: {}", told_of(&said));
    println!("BODY: {:?}", served.body_of(&book));
    assert!(
        told_of(&said).contains("stands in more than one place"),
        "append_doc opened the same hole and said nothing: {}",
        told_of(&said)
    );
}

/// ITEM 6 — the refusal in `ordered` reads `state.shut(page.id)`, and a page is never locked
/// on its own: `State::bolt` drops a lock aimed at a document that already has a `page_of`.
#[test]
fn a_lock_on_a_page_is_dropped_and_its_book_is_what_says_where_it_is_read() {
    let served = Served::new();
    let book = served.wrote("# Libro\n\nintro", None);
    let one = served.wrote("# Uno", Some(&book));
    let two = served.wrote("# Dos", Some(&book));
    served.bolt(&one);

    let said = served.call(
        "doc_organize",
        serde_json::json!({ "action": "reorder_pages", "parent": &book, "order": [&two, &one] }),
    );

    assert_ne!(
        said["result"]["isError"].as_bool(),
        Some(true),
        "a page carries no lock of its own, so nothing here refuses: {said}"
    );
    assert_eq!(served.pages_read(&book), vec![two.clone(), one.clone()]);

    served.bolt(&book);
    let said = served.call(
        "doc_organize",
        serde_json::json!({ "action": "reorder_pages", "parent": &book, "order": [&one, &two] }),
    );
    assert_eq!(
        said["result"]["isError"].as_bool(),
        Some(true),
        "the book's lock is what shuts its order: {said}"
    );
    assert_eq!(served.pages_read(&book), vec![two, one]);
}

/// ITEM 3 — a document that reached the disk with crlf (imported, synced, or written by a
/// Windows editor) must not come back with mixed line endings after a page is hung from it.
#[test]
fn verify_item3_hanging_keeps_a_crlf_document_whole() {
    let served = Served::new();
    let book = served.wrote("# Actas\n\nlo que dije\n", None);
    let loose = served.wrote("# Enero\n\nx.", None);
    let at = served.data().join("docs").join(format!("{book}.md"));
    std::fs::write(&at, "# Actas\r\n\r\nlo que dije\r\n").unwrap();
    assert!(served.body_of(&book).contains("\r\n"), "set up with crlf");

    served.call(
        "doc_organize",
        serde_json::json!({ "action": "add_page", "docs": [&loose], "parent": &book }),
    );

    let body = served.body_of(&book);
    println!("BODY: {body:?}");
    assert!(
        body.contains(&format!("tisty:doc/{loose}")),
        "the line was written: {body:?}"
    );
    assert!(
        !body.replace("\r\n", "").contains('\n'),
        "hanging left the document with mixed line endings: {body:?}"
    );
}

/// ITEM 3 — hanging must not spend the one step back the person had.
#[test]
fn verify_item3_hanging_leaves_the_step_back_where_it_was() {
    let served = Served::new();
    let book = served.wrote("# Actas\n\nlo que dije", None);
    let loose = served.wrote("# Enero\n\nx.", None);
    served.call(
        "doc_edit",
        serde_json::json!({ "mode": "patch", "doc": &book, "old": "lo que dije", "content": "otra cosa" }),
    );
    served.call(
        "doc_organize",
        serde_json::json!({ "action": "add_page", "docs": [&loose], "parent": &book }),
    );

    let said = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "restore", "doc": &book, "even_if_more": true }),
    );

    println!("SAID: {}", told_of(&said));
    println!("BODY: {:?}", served.body_of(&book));
    assert!(
        served.body_of(&book).contains("lo que dije"),
        "the kept copy has to be the person's own last write: {}",
        served.body_of(&book)
    );
}

/// ITEM 1 — the same disagreement on the other side: `at: "last"` reports it wrote the line
/// last while a page named on a line `card_any` does not recognise is read after it.
#[test]
fn verify_item1_at_last_really_is_last_in_the_reading_order() {
    let served = Served::new();
    let book = served.wrote("# Libro\n\nintro", None);
    let a = served.wrote("# Uno", Some(&book));
    let b = served.wrote("# Dos", Some(&book));
    let c = served.wrote("# Tres", None);
    let print = served.print_of(&book);
    let mine =
        format!("# Libro\n\nintro\n\n![Uno](tisty:doc/{a})\n\n![Dos](tisty:doc/{b}) y mas\n");
    let set = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "rewrite", "doc": &book, "print": print, "content": &mine }),
    );
    assert_ne!(set["result"]["isError"].as_bool(), Some(true), "{set}");

    let said = served.call(
        "doc_organize",
        serde_json::json!({ "action": "add_page", "docs": [&c], "parent": &book, "position": "last" }),
    );

    println!("SAID: {}", told_of(&said));
    println!("BODY: {:?}", served.body_of(&book));
    assert_eq!(
        served.pages_read(&book),
        vec![a, b, c],
        "it said the line sits last, so it has to be read last"
    );
}

/// ITEM 2 — the same wrong fence reading reaches `write_doc`: a rewrite that names none of the
/// book's pages puts their lines back at the end, unless `open_at_end` says the body ends inside
/// a fence. A closed four-backtick fence makes it say so, and the pages are left adrift.
#[test]
fn verify_item2_a_closed_fence_does_not_strand_the_pages_of_a_rewrite() {
    let served = Served::new();
    let book = served.wrote("# Manual\n\nintro", None);
    let page = served.wrote("# Cap", Some(&book));
    let print = served.print_of(&book);

    let said = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "rewrite",
            "doc": &book,
            "print": print,
            "content": "# Manual\n\nmira:\n\n````md\n```sh\n````\n",
        }),
    );

    println!("SAID: {}", told_of(&said));
    println!("BODY: {:?}", served.body_of(&book));
    assert!(
        served.body_of(&book).contains(&format!("tisty:doc/{page}")),
        "the fence is closed, so the page's line goes back at the end: {}",
        served.body_of(&book)
    );
}

#[test]
fn the_same_page_named_twice_in_one_call_is_hung_once_and_written_once() {
    let served = Served::new();
    let book = served.wrote("# Libro\n\nintro", None);
    let page = served.wrote("# Uno\n\nx.", None);

    let said = served.call(
        "doc_organize",
        serde_json::json!({ "action": "add_page", "docs": [&page, &page], "parent": &book }),
    );

    assert_ne!(said["result"]["isError"].as_bool(), Some(true), "{said}");
    let body = served.body_of(&book);
    assert_eq!(
        body.matches(&format!("tisty:doc/{page}")).count(),
        1,
        "one page is named on one line: {body:?}"
    );
    assert_eq!(served.pages_read(&book), vec![page]);
}

#[test]
fn a_book_ending_in_an_open_fence_says_nothing_when_nothing_was_owed() {
    let served = Served::new();
    let book = served.wrote("# Libro\n\nintro", None);
    let page = served.wrote("# Uno\n\nx.", None);
    let at = served.data().join("docs").join(format!("{book}.md"));
    std::fs::write(
        &at,
        format!("# Libro\n\n![Uno](tisty:doc/{page})\n\nfinal:\n\n```sh\nabierta\n"),
    )
    .unwrap();

    let said = served.call(
        "doc_organize",
        serde_json::json!({ "action": "add_page", "docs": [&page], "parent": &book }),
    );

    let told = told_of(&said);
    assert!(
        !told.contains("ends inside a fence"),
        "it already had its line, so there was nothing to warn about: {told}"
    );
}

#[test]
fn an_order_naming_something_that_is_not_a_document_says_what_an_id_looks_like() {
    let served = Served::new();
    let book = served.wrote("# Libro\n\nintro", None);
    let one = served.wrote("# Uno", Some(&book));
    served.wrote("# Dos", Some(&book));

    let why = served.refused(
        "doc_organize",
        serde_json::json!({ "action": "reorder_pages", "parent": &book, "order": [&one, "Nada"] }),
    );

    assert!(why.contains("no document here is called"), "{why}");
    assert!(
        why.contains("opaque"),
        "it has to say what an id looks like: {why}"
    );
}

#[test]
fn an_order_for_a_book_that_is_not_a_document_is_turned_away_the_same_way() {
    let served = Served::new();
    let book = served.wrote("# Libro\n\nintro", None);
    let one = served.wrote("# Uno", Some(&book));
    let two = served.wrote("# Dos", Some(&book));

    let why = served.refused(
        "doc_organize",
        serde_json::json!({ "action": "reorder_pages", "parent": "Sin libro", "order": [&two, &one] }),
    );

    assert!(why.contains("no document here is called"), "{why}");
}

#[test]
fn an_order_for_a_book_put_away_says_it_is_not_written_in_any_more() {
    let served = Served::new();
    let book = served.wrote("# Libro\n\nintro", None);
    let one = served.wrote("# Uno", Some(&book));
    let two = served.wrote("# Dos", Some(&book));
    served.call(
        "doc_annotate",
        serde_json::json!({ "action": "archive", "docs": [&book ]}),
    );

    let why = served.refused(
        "doc_organize",
        serde_json::json!({ "action": "reorder_pages", "parent": &book, "order": [&two, &one] }),
    );

    assert!(why.contains("put away"), "{why}");
    assert!(
        why.contains("`doc_annotate` (`action: \"unarchive\"`)"),
        "a refusal says what to send instead: {why}"
    );
}

#[test]
fn an_order_naming_a_document_that_is_no_page_of_it_says_it_has_no_place_there() {
    let served = Served::new();
    let book = served.wrote("# Libro\n\nintro", None);
    let one = served.wrote("# Uno", Some(&book));
    served.wrote("# Dos", Some(&book));
    let apart = served.wrote("# Aparte", None);

    let why = served.refused(
        "doc_organize",
        serde_json::json!({ "action": "reorder_pages", "parent": &book, "order": [&apart, &one] }),
    );

    assert!(why.contains("no place in its order"), "{why}");
    assert!(
        why.contains("Hang it there first with `doc_organize` (`action: \"add_page\"`, `parent`)"),
        "a refusal says what to send instead: {why}"
    );
}

#[test]
fn an_order_over_a_line_that_says_more_than_a_name_moves_nothing_and_says_which_line() {
    let served = Served::new();
    let book = served.wrote("# Libro\n\nintro", None);
    let one = served.wrote("# Uno", Some(&book));
    let two = served.wrote("# Dos", Some(&book));
    let print = served.print_of(&book);
    let mine = format!(
        "# Libro\n\nintro\n\n![Uno](tisty:doc/{one}) y algo mas\n\n![Dos](tisty:doc/{two})\n"
    );
    served.call(
        "doc_edit",
        serde_json::json!({ "mode": "rewrite", "doc": &book, "print": print, "content": &mine }),
    );

    let why = served.refused(
        "doc_organize",
        serde_json::json!({ "action": "reorder_pages", "parent": &book, "order": [&two, &one] }),
    );

    assert!(why.contains("says other things besides"), "{why}");
    assert!(why.contains("Nothing was moved"), "{why}");
    assert_eq!(served.body_of(&book), mine, "and nothing was: {why}");
}

#[test]
fn an_order_that_would_take_the_title_from_another_page_is_refused() {
    let served = Served::new();
    let book = served.wrote("# Libro\n\nintro", None);
    let one = served.wrote("# Uno", Some(&book));
    let two = served.wrote("# Dos", Some(&book));
    let print = served.print_of(&book);
    let mine = format!("![Uno](tisty:doc/{one})\n\n![Dos](tisty:doc/{two})\n");
    served.call(
        "doc_edit",
        serde_json::json!({ "mode": "rewrite", "doc": &book, "print": print, "content": &mine }),
    );

    let why = served.refused(
        "doc_organize",
        serde_json::json!({ "action": "reorder_pages", "parent": &book, "order": [&two, &one] }),
    );

    assert!(why.contains("would be renamed"), "{why}");
    assert_eq!(served.body_of(&book), mine);
}

#[test]
fn a_book_that_says_nothing_yet_keeps_the_page_and_says_no_line_was_written() {
    let served = Served::new();
    let book = served.wrote("# Libro\n\nintro", None);
    let page = served.wrote("# Enero\n\nx.", None);
    let at = served.data().join("docs").join(format!("{book}.md"));
    std::fs::write(&at, "\n\n").unwrap();

    let said = served.call(
        "doc_organize",
        serde_json::json!({ "action": "add_page", "docs": [&page], "parent": &book }),
    );

    let told = told_of(&said);
    assert_ne!(
        said["result"]["isError"].as_bool(),
        Some(true),
        "the page is hung, so this cannot come back as a failure: {told}"
    );
    assert!(told.contains("No line was written"), "{told}");
    assert!(told.contains("would be renamed"), "{told}");
    assert_eq!(served.pages_read(&book), vec![page]);
}

#[test]
fn two_pages_named_twice_over_are_said_in_the_plural() {
    let served = Served::new();
    let book = served.wrote("# Actas\n\nde este anio.", None);
    let one = served.wrote("# Enero", None);
    let two = served.wrote("# Febrero", None);
    served.call(
        "doc_organize",
        serde_json::json!({ "action": "add_page", "docs": [&one, &two], "parent": &book }),
    );

    let said = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "patch",
            "doc": &book,
            "old": "de este anio.",
            "content": format!(
                "de este anio.\n\n![Enero](tisty:doc/{one})\n\n![Febrero](tisty:doc/{two})"
            ),
        }),
    );

    let told = told_of(&said);
    assert!(told.contains("the lines naming"), "{told}");
    assert!(
        told.contains("each is read where it is named first"),
        "{told}"
    );
}

#[test]
fn a_book_whose_pages_hang_from_nothing_reachable_is_said_plainly() {
    let served = Served::new();
    let book = served.wrote("# Libro\n\nintro", None);
    let one = served.wrote("# Uno", Some(&book));
    let two = served.wrote("# Dos", Some(&book));
    let print = served.print_of(&book);
    served.call(
        "doc_edit",
        serde_json::json!({ "mode": "rewrite", "doc": &book, "print": print, "content": "# Libro\n\nintro\n" }),
    );
    let at = served.data().join("docs").join(format!("{book}.md"));
    std::fs::write(&at, "# Libro\n\nintro\n").unwrap();

    let why = served.refused(
        "doc_organize",
        serde_json::json!({ "action": "reorder_pages", "parent": &book, "order": [&two, &one] }),
    );

    assert!(
        why.contains("no line") || why.contains("not all there"),
        "a page with no line cannot be put in an order: {why}"
    );
}

#[test]
fn write_doc_says_why_a_new_page_got_no_line_when_the_book_ends_in_code() {
    let served = Served::new();
    let book = served.wrote(
        "# Guia

mira:",
        None,
    );
    let at = served.data().join("docs").join(format!("{book}.md"));
    std::fs::write(
        &at,
        "# Guia

mira:

```sh
abierta
",
    )
    .unwrap();
    let was = served.body_of(&book);

    let said = served.call(
        "doc_create",
        serde_json::json!({ "body": "# Anexo

z.", "page_of": &book }),
    );

    let told = told_of(&said);
    assert_ne!(said["result"]["isError"].as_bool(), Some(true), "{told}");
    assert!(told.contains("no line naming it was written"), "{told}");
    assert!(told.contains("ends inside a fence"), "{told}");
    assert_eq!(served.body_of(&book), was, "a line in code is not a way in");
}

#[test]
fn every_refusal_the_order_of_pages_hands_back_says_what_to_send_instead() {
    let served = Served::new();
    let book = served.wrote("# Libro\n\nintro", None);
    let one = served.wrote("# Uno", Some(&book));
    let two = served.wrote("# Dos", Some(&book));

    for (args, remedy) in [
        (
            serde_json::json!({ "action": "reorder_pages", "parent": &book, "order": [&one, &one] }),
            "Send it once",
        ),
        (
            serde_json::json!({ "action": "reorder_pages", "parent": &book, "order": [&two, &one], "after": &one }),
            "takes `parent` and `order`, not `after`",
        ),
        (
            serde_json::json!({ "action": "reorder_pages", "parent": &book, "order": [&one] }),
            "Two or more, or nothing to do",
        ),
    ] {
        let why = served.refused("doc_organize", args);
        assert!(why.contains(remedy), "no remedy in: {why}");
    }
}

#[test]
fn a_page_taken_out_and_hung_again_is_read_where_the_text_still_names_it() {
    let served = Served::new();
    let book = served.wrote("# Libro\n\nintro", None);
    let one = served.wrote("# Uno", Some(&book));
    let two = served.wrote("# Dos", Some(&book));
    let three = served.wrote("# Tres", Some(&book));
    for page in [&one, &two, &three] {
        served.call(
            "doc_organize",
            serde_json::json!({ "action": "add_page", "docs": [page], "parent": &book }),
        );
    }
    let was = served.pages_read(&book);
    assert_eq!(was, vec![one.clone(), two.clone(), three.clone()]);

    served.call(
        "doc_organize",
        serde_json::json!({ "action": "remove_page", "docs": [&two ]}),
    );
    served.call(
        "doc_organize",
        serde_json::json!({ "action": "add_page", "docs": [&two], "parent": &book }),
    );

    let body = served.body_of(&book);
    assert_eq!(
        body.matches("tisty:doc/").count(),
        3,
        "the book names them once each: {body:?}"
    );
    assert_eq!(
        served.pages_read(&book),
        was,
        "and is read in the order it names them"
    );
}

#[test]
fn what_a_document_is_read_as_follows_its_text_before_the_log_has_caught_up() {
    let served = Served::new();
    let book = served.wrote("# Libro\n\nintro", None);
    let one = served.wrote("# Uno", Some(&book));
    let two = served.wrote("# Dos", Some(&book));
    for page in [&one, &two] {
        served.call(
            "doc_organize",
            serde_json::json!({ "action": "add_page", "docs": [page], "parent": &book }),
        );
    }
    assert_eq!(served.pages_read(&book), vec![one.clone(), two.clone()]);

    // Somebody swaps the two lines in the file itself, the way an editor outside Tisty would.
    let at = served.data().join("docs").join(format!("{book}.md"));
    let said = std::fs::read_to_string(&at).unwrap();
    std::fs::write(
        &at,
        format!("# Libro\n\nintro\n\n![Dos](tisty:doc/{two})\n\n![Uno](tisty:doc/{one})\n"),
    )
    .unwrap();
    assert_ne!(said, std::fs::read_to_string(&at).unwrap());

    assert_eq!(
        served.pages_read(&book),
        vec![two.clone(), one.clone()],
        "the text says so, and nothing has settled the log yet"
    );

    let told = told_of(&served.call(
        "workspace_read",
        serde_json::json!({ "doc": &book , "view": "card"}),
    ));
    assert!(
        told.find(&two).unwrap() < told.find(&one).unwrap(),
        "and the outline says the same: {told}"
    );
}

fn filed_with_steps(served: &Served) -> String {
    let said = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "migrate the reader",
            "steps": ["read the old format", "write the new one"],
        }),
    );
    said["result"]["structuredContent"]["id"]
        .as_str()
        .unwrap_or_else(|| panic!("{said}"))
        .to_string()
}

fn steps_of(served: &Served, task: &str) -> Vec<(String, bool)> {
    let said = served.call(
        "workspace_read",
        serde_json::json!({ "task": task, "fields": ["steps"] }),
    );
    said["result"]["structuredContent"]["steps"]
        .as_array()
        .unwrap_or_else(|| panic!("{said}"))
        .iter()
        .map(|one| {
            (
                one["text"].as_str().unwrap().to_string(),
                person::dual::ticked(one),
            )
        })
        .collect()
}

#[test]
fn an_agent_takes_back_a_tick_it_gave_by_mistake() {
    let served = Served::new();
    let task = filed_with_steps(&served);
    served.call(
        "task_edit_steps",
        serde_json::json!({ "action": "tick", "task": task, "step": "read the old format" }),
    );

    let said = served.call(
        "task_edit_steps",
        serde_json::json!({ "action": "untick", "task": task, "step": "Read the old format " }),
    );

    assert!(said["result"]["isError"].as_bool() != Some(true), "{said}");
    assert_eq!(said["result"]["structuredContent"]["unticked"], 1);
    assert_eq!(
        steps_of(&served, &task),
        vec![
            ("read the old format".to_string(), false),
            ("write the new one".to_string(), false),
        ]
    );
}

#[test]
fn a_tick_the_person_gave_is_not_the_agents_to_take_back() {
    let served = Served::new();
    let task = filed_with_steps(&served);
    served.person().ticks(person::task(&task), 1);
    assert!(steps_of(&served, &task)[0].1, "the person ticked it");

    let said = served.call(
        "task_edit_steps",
        serde_json::json!({ "action": "untick", "task": task, "step": "read the old format" }),
    );

    assert_eq!(said["result"]["isError"].as_bool(), Some(true), "{said}");
    assert!(steps_of(&served, &task)[0].1, "it stays ticked");
}

#[test]
fn unticking_a_step_nobody_ticked_changes_nothing() {
    let served = Served::new();
    let task = filed_with_steps(&served);

    let said = served.call(
        "task_edit_steps",
        serde_json::json!({ "action": "untick", "task": task, "step": "write the new one" }),
    );

    assert!(said["result"]["isError"].as_bool() != Some(true), "{said}");
    assert_eq!(said["result"]["structuredContent"]["unticked"], 0);
    assert_eq!(said["result"]["structuredContent"]["already"], 1);
}

#[test]
fn an_agent_says_a_task_should_not_be_done_and_leaves_it_to_the_person() {
    let served = Served::new();
    let task = filed_with_steps(&served);

    let said = served.call(
        "task_resolve",
        serde_json::json!({ "outcome": "not_doing", "task": task, "body": "the old reader was removed upstream" }),
    );

    assert!(said["result"]["isError"].as_bool() != Some(true), "{said}");
    let read = served.call("workspace_read", serde_json::json!({ "task": task }));
    let read = &read["result"]["structuredContent"];
    assert_eq!(read["status"], "open", "saying it drops nothing: {read}");
    assert!(read["said_not_doing"].is_string(), "{read}");
    assert!(read["said_done"].is_null(), "{read}");
}

#[test]
fn saying_it_should_not_be_done_twice_is_refused() {
    let served = Served::new();
    let task = filed_with_steps(&served);
    let why = serde_json::json!({ "outcome": "not_doing", "task": task, "body": "moot" });
    served.call("task_resolve", why.clone());

    let again = served.call("task_resolve", why);

    assert_eq!(again["result"]["isError"].as_bool(), Some(true), "{again}");
    assert!(
        again.to_string().contains("would not be done"),
        "the refusal names the word already said: {again}"
    );
}

#[test]
fn a_past_decision_is_found_in_the_archive_with_the_line_that_says_it() {
    let served = Served::new();
    let task = filed_with_steps(&served);
    served.call(
        "task_note",
        serde_json::json!({ "action": "add", "task": task, "body": "Compared both.\nWe chose sqlite for the cache." }),
    );
    served.person().closes(person::task(&task));

    let said = served.call(
        "workspace_search",
        serde_json::json!({ "query": "sqlite", "scope": "archive" }),
    );

    let hit = &said["result"]["structuredContent"]["matches"][0];
    assert_eq!(hit["id"], task.as_str(), "{said}");
    assert_eq!(hit["in"], "journal", "{said}");
    assert_eq!(hit["line"], "We chose sqlite for the cache.", "{said}");
}

#[test]
fn a_step_is_not_unticked_under_a_word_that_says_it_is_done() {
    let served = Served::new();
    let task = filed_with_steps(&served);
    served.call(
        "task_edit_steps",
        serde_json::json!({ "action": "tick", "task": task, "steps": ["read the old format", "write the new one"] }),
    );
    served.call(
        "task_resolve",
        serde_json::json!({ "outcome": "done", "task": task, "body": "both ran green" }),
    );

    let said = served.call(
        "task_edit_steps",
        serde_json::json!({ "action": "untick", "task": task, "step": "write the new one" }),
    );

    assert_eq!(said["result"]["isError"].as_bool(), Some(true), "{said}");
    assert!(steps_of(&served, &task).iter().all(|(_, done)| *done));
}

#[test]
fn a_step_is_not_ticked_under_a_word_that_it_should_not_be_done() {
    let served = Served::new();
    let task = filed_with_steps(&served);
    served.call(
        "task_resolve",
        serde_json::json!({ "outcome": "not_doing", "task": task, "body": "moot" }),
    );

    let said = served.call(
        "task_edit_steps",
        serde_json::json!({ "action": "tick", "task": task, "step": "write the new one" }),
    );

    assert_eq!(said["result"]["isError"].as_bool(), Some(true), "{said}");
}

#[test]
fn the_line_find_hands_back_keeps_a_path_on_the_disk_to_itself() {
    let served = Served::new();
    let task = filed_with_steps(&served);
    served.call(
        "task_note",
        serde_json::json!({ "action": "add", "task": task, "body": "kept from /Users/someone/private/taxes2026/statement.txt" }),
    );

    let said = served.call(
        "workspace_search",
        serde_json::json!({ "query": "taxes2026" }),
    );

    assert!(!said.to_string().contains("/Users/someone"), "{said}");
}

#[test]
fn read_leaves_out_an_entry_taken_out_and_says_which_ticks_are_an_agents() {
    let served = Served::new();
    let task = filed_with_steps(&served);
    served
        .person()
        .notes(person::task(&task), "a note to take back");
    served.person().takes_back_the_last();
    served.call(
        "task_edit_steps",
        serde_json::json!({ "action": "tick", "task": task, "step": "write the new one" }),
    );

    let read = served.call("workspace_read", serde_json::json!({ "task": task }));
    let read = &read["result"]["structuredContent"];

    assert!(read["journal"].is_null(), "{read}");
    assert_eq!(read["steps"][1]["by_agent"], true, "{read}");
}

#[test]
fn a_turn_of_a_routine_is_not_said_to_be_left_undone() {
    let served = Served::new();
    let task = filed_with_steps(&served);
    served.person().repeats(person::task(&task), "every 3 days");

    let said = served.call(
        "task_resolve",
        serde_json::json!({ "outcome": "not_doing", "task": task, "body": "moot" }),
    );

    assert_eq!(said["result"]["isError"].as_bool(), Some(true), "{said}");
}

#[test]
fn the_instructions_name_the_doors_for_taking_back_and_for_not_doing() {
    let served = Served::new();
    let said = served.talk(&[&serde_json::json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "initialize",
        "params": { "protocolVersion": "2025-06-18", "capabilities": {},
                    "clientInfo": { "name": "test", "version": "1" } },
    })
    .to_string()]);
    let rules = served.call(
        "workspace_help",
        serde_json::json!({ "kind": "rules", "topic": "tasks/whole" }),
    );
    let tidying = served.call(
        "workspace_help",
        serde_json::json!({ "kind": "rules", "topic": "tidying" }),
    );
    let told = format!(
        "{}\n{}\n{}",
        said[0]["result"]["instructions"]
            .as_str()
            .unwrap_or_default(),
        rules["result"]["content"][0]["text"]
            .as_str()
            .unwrap_or_default(),
        tidying["result"]["content"][0]["text"]
            .as_str()
            .unwrap_or_default()
    );

    assert!(told.contains("task_resolve"), "{told}");
    assert!(told.contains("untick"), "{told}");
}

#[test]
fn a_file_kept_in_a_document_leaves_the_log_answering_for_what_it_now_holds() {
    let served = Served::new();
    let doc = served.wrote("# Plano\n\nla obra", None);
    let at = served.home.path().join("plano.txt");
    std::fs::write(&at, b"la cota del terreno").unwrap();

    let said = served.call(
        "file_transfer",
        serde_json::json!({ "action": "attach", "doc": doc, "path": at.to_str().unwrap() }),
    );

    let body = served.body_of(&doc);
    assert!(body.contains("](plano-"), "{said}");
    let events = tisty_core::store::read_all(served.data().join("store")).unwrap();
    let state = tisty_core::State::replay(&events);
    let kept = state.docs.values().find(|one| one.file == doc).unwrap();
    assert_eq!(
        kept.print,
        tisty_core::event::Said::of(&body).print,
        "the log still answers for the body before the file went in, so another machine would \
         hold this one back"
    );
}

#[test]
fn a_call_that_fits_neither_way_of_proposing_or_paging_is_told_both_ways() {
    let served = Served::new();
    let text = |said: &serde_json::Value| {
        said["result"]["content"][0]["text"]
            .as_str()
            .unwrap_or_default()
            .to_string()
    };

    let paged = served.call("doc_organize", serde_json::json!({ "action": "add_page" }));
    assert_eq!(
        paged["result"]["isError"],
        serde_json::json!(true),
        "{paged}"
    );
    let told = text(&paged);
    assert!(
        told.contains("`docs`") && told.contains("`parent`"),
        "{told}"
    );
    assert!(!told.contains("  "), "{told}");

    let nothing = served.call("task_create", serde_json::json!({}));
    assert_eq!(
        nothing["result"]["isError"],
        serde_json::json!(true),
        "{nothing}"
    );
    let told = text(&nothing);
    assert!(
        told.contains("`title`") && told.contains("`tasks`"),
        "{told}"
    );

    let one = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "comprar pan", "tasks": null }),
    );
    assert!(one["result"]["isError"].as_bool() != Some(true), "{one}");

    let many = served.call(
        "task_create",
        serde_json::json!({ "tasks": [{ "for": "agent", "title": "una" }, { "for": "agent", "description": "sin titulo" }] }),
    );
    assert!(
        !text(&many).contains("several"),
        "an entry inside `tasks` was told to send `tasks`: {many}"
    );
}

#[test]
fn a_client_that_sends_null_for_every_field_it_leaves_out_is_read_as_leaving_them_out() {
    let served = Served::new();
    let book = served.wrote("# Actas", None);
    let loose = served.wrote("# Suelto", None);

    let paged = served.call(
        "doc_organize",
        serde_json::json!({ "action": "add_page",
            "docs": [loose], "parent": book,
            "after": null, "before": null, "position": null, "order": null
        }),
    );
    assert!(
        paged["result"]["isError"].as_bool() != Some(true),
        "{paged}"
    );
    assert_eq!(served.pages_read(&book), vec![loose]);

    let whole = served.call(
        "task_create",
        serde_json::json!({
            "for": "agent",
            "title": "mudanza",
            "tasks": null,
            "parts": [{ "title": "cajas", "tasks": null, "parts": null, "part_of": null, "again": null }]
        }),
    );
    assert!(
        whole["result"]["isError"].as_bool() != Some(true),
        "{whole}"
    );
}

#[test]
fn what_comes_beside_a_list_of_tasks_is_refused_instead_of_lost() {
    let served = Served::new();

    let said = served.call(
        "task_create",
        serde_json::json!({ "source": "sereno#9", "tasks": [{ "for": "agent", "title": "a" }, { "for": "agent", "title": "b" }] }),
    );

    assert_eq!(said["result"]["isError"], serde_json::json!(true), "{said}");
    assert!(
        said["result"]["content"][0]["text"]
            .as_str()
            .unwrap_or_default()
            .contains("`source`"),
        "{said}"
    );
}

// A file brought in is named by its stamped name alone, so the link says nothing of where it lies.
fn kept_in(body: &str, ending: &str) -> bool {
    tisty_core::refs::extract(body).iter().any(|one| {
        tisty_core::attach::names_an_attachment(&one.target) && one.target.ends_with(ending)
    })
}

#[test]
fn a_folder_that_holds_nothing_itself_names_the_folders_below_it_that_do() {
    let served = Served::new();
    served.call(
        "doc_organize",
        serde_json::json!({ "action": "create_folder", "name": "Trabajo" }),
    );
    served.call(
        "doc_organize",
        serde_json::json!({ "action": "create_folder", "name": "Cliente", "folder": "Trabajo" }),
    );
    served.call(
        "doc_create",
        serde_json::json!({ "body": "# Notas del cliente\n\nuna\n", "folder": "Trabajo / Cliente" }),
    );

    let listed = served.call(
        "workspace_search",
        serde_json::json!({ "mode": "folder", "folder": "Trabajo" }),
    )["result"]["structuredContent"]
        .clone();

    assert_eq!(listed["total"], 0, "{listed}");
    assert_eq!(
        listed["below"][0]["folder"], "Trabajo / Cliente",
        "{listed}"
    );
    assert_eq!(listed["below"][0]["docs"], 1, "{listed}");

    let below = served.call(
        "workspace_search",
        serde_json::json!({ "mode": "folder", "folder": "Trabajo / Cliente" }),
    )["result"]["structuredContent"]
        .clone();
    assert_eq!(below["total"], 1, "the folder below lists its own: {below}");
    assert!(below["below"].is_null(), "{below}");
}

#[test]
fn what_is_added_keeps_the_indent_of_its_first_line() {
    let served = Served::new();
    let doc = served.wrote("# Lista\n\n- uno\n", None);

    served.call(
        "doc_edit",
        serde_json::json!({ "mode": "append", "doc": &doc, "content": "\n  - uno y medio\n- dos\n" }),
    );

    let read =
        served.call("workspace_read", serde_json::json!({ "doc": &doc }))["result"]["structuredContent"]
            .clone();
    let body = read["body"].as_str().unwrap();
    assert!(
        body.contains("\n  - uno y medio\n- dos"),
        "the nested item lost its indent: {body:?}"
    );
}

#[test]
fn a_page_given_a_new_heading_takes_it_where_its_document_lists_it() {
    let served = Served::new();
    let book = served.wrote("# Libro\n\nintro\n", None);
    let page = served.wrote("# Capitulo viejo\n\ntexto\n", Some(&book));
    assert!(
        served.body_of(&book).contains("![Capitulo viejo]"),
        "{}",
        served.body_of(&book)
    );

    served.call(
        "doc_edit",
        serde_json::json!({ "mode": "patch", "doc": &page, "old": "# Capitulo viejo", "content": "# Capitulo nuevo" }),
    );

    let listed = served.body_of(&book);
    assert!(listed.contains("![Capitulo nuevo]"), "{listed}");
    assert!(!listed.contains("Capitulo viejo"), "{listed}");
}

#[test]
fn documents_found_by_their_title_come_first_and_a_folder_narrows_them() {
    let served = Served::new();
    served.call(
        "doc_organize",
        serde_json::json!({ "action": "create_folder", "name": "Trabajo" }),
    );
    served.call(
        "doc_organize",
        serde_json::json!({ "action": "create_folder", "name": "Casa" }),
    );
    served.call(
        "doc_create",
        serde_json::json!({ "body": "# Notas sueltas\n\nun ejemplo: CUSTMC-9999\n", "folder": "Casa" }),
    );
    served.call(
        "doc_create",
        serde_json::json!({ "body": "# CUSTMC-9999 consentimientos\n\nel ticket\n", "folder": "Trabajo" }),
    );

    let found = served.call(
        "workspace_search",
        serde_json::json!({ "query": "CUSTMC-9999" }),
    )["result"]["structuredContent"]
        .clone();
    assert_eq!(
        found["docs"][0]["title"], "CUSTMC-9999 consentimientos",
        "{found}"
    );

    let narrowed = served.call(
        "workspace_search",
        serde_json::json!({ "query": "CUSTMC-9999", "folder": "Casa" }),
    )["result"]["structuredContent"]
        .clone();
    assert_eq!(narrowed["docsTotal"], 1, "{narrowed}");
    assert_eq!(narrowed["docs"][0]["title"], "Notas sueltas", "{narrowed}");
}

const DRAWN: &str = "# Cómo funciona\n\n```mermaid\nflowchart LR\n  A[Inicio:<br/>uno] --> B[Fin]\n  B --> C[Archivo:<br/>la búsqueda]\n```\n\nTexto suelto.";

#[test]
fn a_passage_edited_inside_a_fence_goes_in_as_sent() {
    let served = Served::new();
    let doc = served.wrote(DRAWN, None);

    let said = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "patch",
            "doc": doc,
            "old": "  A[Inicio:<br/>uno] --> B[Fin]\n  B --> C[Archivo:<br/>la búsqueda]",
            "content": "  A[Inicio:<br/>dos] --> B[Fin:<br/>tres]\n  B --> C[Archivo:<br/>la búsqueda]",
        }),
    );

    assert!(said["result"]["isError"].as_bool() != Some(true), "{said}");
    assert!(
        said["result"]["structuredContent"]["turned"].is_null(),
        "code is not prose, so nothing was turned: {said}"
    );
    let body = served.body_of(&doc);
    assert!(
        body.contains("  A[Inicio:<br/>dos] --> B[Fin:<br/>tres]"),
        "a line break inside a diagram stays where it was written: {body}"
    );
}

#[test]
fn lines_named_inside_a_fence_go_in_as_sent() {
    let served = Served::new();
    let doc = served.wrote(DRAWN, None);
    let body = served.body_of(&doc);
    let at = body
        .lines()
        .position(|one| one.contains("A[Inicio"))
        .expect("the diagram is there")
        + 1;

    let said = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "patch",
            "doc": doc,
            "from": at,
            "to": at,
            "print": served.print_of(&doc),
            "content": "  A[Inicio:<br/>cuatro] --> B[Fin]",
        }),
    );

    assert!(said["result"]["isError"].as_bool() != Some(true), "{said}");
    let body = served.body_of(&doc);
    assert!(
        body.contains("  A[Inicio:<br/>cuatro] --> B[Fin]"),
        "{body}"
    );
}

#[test]
fn a_passage_outside_a_fence_is_still_tidied_as_prose() {
    let served = Served::new();
    let doc = served.wrote(DRAWN, None);

    let said = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "patch", "doc": doc, "old": "Texto suelto.", "content": "Uno<br/>dos." }),
    );

    assert!(said["result"]["isError"].as_bool() != Some(true), "{said}");
    let body = served.body_of(&doc);
    assert!(
        !body.contains("Uno<br/>dos."),
        "prose is still written in Tisty's own words: {body}"
    );
    assert!(
        body.contains("A[Inicio:<br/>uno]"),
        "the diagram it did not touch keeps its line breaks: {body}"
    );
}

#[test]
fn a_passage_that_brings_its_own_fence_mark_never_leaves_markup_in_prose() {
    let served = Served::new();
    let doc = served.wrote(DRAWN, None);

    served.call(
        "doc_edit",
        serde_json::json!({ "mode": "patch",
            "doc": doc,
            "old": "  B --> C[Archivo:<br/>la búsqueda]",
            "content": "  B --> C[Archivo]\n```\n\nUno<br/>dos.\n\n```mermaid\n  C --> D",
        }),
    );

    let body = served.body_of(&doc);
    assert!(
        !body.contains("Uno<br/>dos."),
        "what a closing mark lets out of the fence is prose, and never keeps a tag: {body}"
    );
}

#[test]
fn a_passage_edited_inside_an_indented_block_keeps_its_line_breaks() {
    let served = Served::new();
    let doc = served.wrote(
        "# Cómo funciona\n\nEl diagrama:\n\n    A[Inicio:<br/>uno] --> B[Fin]\n    B --> C\n\nTexto.",
        None,
    );

    let said = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "patch",
            "doc": doc,
            "old": "    A[Inicio:<br/>uno] --> B[Fin]",
            "content": "    A[Inicio:<br/>dos] --> B[Fin]",
        }),
    );

    assert!(said["result"]["isError"].as_bool() != Some(true), "{said}");
    let body = served.body_of(&doc);
    assert!(body.contains("    A[Inicio:<br/>dos] --> B[Fin]"), "{body}");
}

#[test]
fn a_translation_is_written_beside_its_document_and_both_name_their_languages() {
    let served = Served::new();
    let es = served.wrote("---\nlang: es\n---\n# Paseos\n\nCon Rina.", None);

    let said = served.call(
        "doc_create",
        serde_json::json!({ "body": "# Walks\n\nWith Rina.", "translation_of": es, "lang": "en" }),
    );
    assert!(said["result"]["isError"].as_bool() != Some(true), "{said}");
    let en = said["result"]["structuredContent"]["doc"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(
        served
            .body_of(&en)
            .starts_with("---\nlang: en\n---\n# Walks")
    );

    let read = served.call("workspace_read", serde_json::json!({ "doc": es }));
    let languages = &read["result"]["structuredContent"]["languages"];
    assert_eq!(languages[0]["lang"], "es", "{read}");
    assert_eq!(languages[1]["doc"], en.as_str(), "{read}");

    let again = served.call(
        "doc_create",
        serde_json::json!({ "body": "# Walks again", "translation_of": es, "lang": "en" }),
    );
    assert_eq!(
        again["result"]["isError"], true,
        "one document per language: {again}"
    );
}

#[test]
fn joining_and_parting_languages_goes_through_tongue_doc() {
    let served = Served::new();
    let es = served.wrote("---\nlang: es\n---\n# Red\n", None);
    let en = served.wrote("# Network\n", None);

    let refused = served.call(
        "doc_organize",
        serde_json::json!({ "action": "link_translation", "docs": [en], "parent": es }),
    );
    assert_eq!(
        refused["result"]["isError"], true,
        "it has to say its language: {refused}"
    );

    let joined = served.call(
        "doc_organize",
        serde_json::json!({ "action": "link_translation", "docs": [en], "parent": es, "lang": "en" }),
    );
    assert!(
        joined["result"]["isError"].as_bool() != Some(true),
        "{joined}"
    );
    assert!(served.body_of(&en).starts_with("---\nlang: en\n---\n"));
    let read = served.call("workspace_read", serde_json::json!({ "doc": en }));
    assert_eq!(
        read["result"]["structuredContent"]["languages"][0]["doc"],
        es.as_str()
    );

    let parted = served.call(
        "doc_organize",
        serde_json::json!({ "action": "unlink_translation", "docs": [en ]}),
    );
    assert!(
        parted["result"]["isError"].as_bool() != Some(true),
        "{parted}"
    );
    let read = served.call("workspace_read", serde_json::json!({ "doc": en }));
    assert!(
        read["result"]["structuredContent"]["languages"].is_null(),
        "{read}"
    );
}

#[test]
fn tongue_doc_says_what_it_needs_before_it_joins_anything() {
    let served = Served::new();
    let es = served.wrote("---\nlang: es\n---\n# Red\n\nde nodos.", None);
    let bare = served.wrote("# Sin idioma\n\nnada dicho.", None);
    let page = served.wrote("# Hoja", Some(&es));
    let en = served.wrote("# Network\n\nof nodes.", None);

    assert!(
        served
            .refused(
                "doc_organize",
                serde_json::json!({ "action": "unlink_translation",})
            )
            .contains("`docs`")
    );
    assert!(
        served
            .refused(
                "doc_organize",
                serde_json::json!({ "action": "link_translation", "docs": [en], "parent": es, "lang": "Inglés" })
            )
            .contains("not a language tag")
    );
    assert!(
        served
            .refused(
                "doc_organize",
                serde_json::json!({ "action": "link_translation", "docs": [page], "parent": es })
            )
            .contains("is a page")
    );
    assert!(
        served
            .refused(
                "doc_organize",
                serde_json::json!({ "action": "link_translation", "docs": [en], "parent": bare, "lang": "en" })
            )
            .contains("says no language yet")
    );
    assert!(
        served
            .refused(
                "doc_organize",
                serde_json::json!({ "action": "link_translation", "docs": [en], "parent": es, "lang": "es" })
            )
            .contains("already has a document in es")
    );
    assert!(
        served
            .refused(
                "doc_organize",
                serde_json::json!({ "action": "link_translation", "docs": ["nada-0001"], "parent": es })
            )
            .contains("no document here")
    );
    served.bolt(&en);
    assert!(
        served
            .refused(
                "doc_organize",
                serde_json::json!({ "action": "link_translation", "docs": [en], "parent": es, "lang": "en" })
            )
            .contains("locked")
    );
    assert_eq!(
        served.body_of(&en),
        "# Network\n\nof nodes.\n",
        "nothing written on a refusal"
    );
}

#[test]
fn someone_else_s_document_is_not_translated_into_the_person_s_own() {
    let served = Served::new();
    let made = served.theirs(
        "---
lang: es
---
# De Ana

lo suyo.",
    );

    let said = served.refused(
        "doc_create",
        serde_json::json!({ "body": "# Ana's

hers.", "translation_of": made, "lang": "en" }),
    );
    assert!(said.contains("someone else's writing"), "{said}");
}

#[test]
fn a_translation_needs_a_language_on_both_sides() {
    let served = Served::new();
    let es = served.wrote("---\nlang: es\n---\n# Paseos\n\nCon Rina.", None);
    let bare = served.wrote("# Sin idioma\n\nnada dicho.", None);

    assert!(
        served
            .refused(
                "doc_create",
                serde_json::json!({ "body": "# Walks", "translation_of": es })
            )
            .contains("say which language")
    );
    assert!(
        served
            .refused(
                "doc_create",
                serde_json::json!({ "body": "# Walks", "translation_of": bare, "lang": "en" })
            )
            .contains("says no language yet")
    );
    assert!(
        served
            .refused(
                "doc_create",
                serde_json::json!({ "body": "# Walks", "translation_of": es, "lang": "x1" })
            )
            .contains("not a language tag")
    );
}

#[test]
fn a_translation_is_never_a_page_and_the_listing_names_the_languages() {
    let served = Served::new();
    let es = served.wrote("---\nlang: es\n---\n# Paseos\n\nCon Rina.", None);

    assert!(
        served
            .refused(
                "doc_create",
                serde_json::json!({ "body": "# Walks", "translation_of": es, "lang": "en", "page_of": es })
            )
            .contains("never a page")
    );
    served.said(
        "doc_create",
        serde_json::json!({ "body": "# Walks", "translation_of": es, "lang": "en" }),
    );
    let listed = served.call(
        "workspace_search",
        serde_json::json!({ "mode": "folder", "scope": "either" }),
    );
    let docs = listed["result"]["structuredContent"]["docs"]
        .as_array()
        .unwrap();
    let paseos = docs.iter().find(|one| one["doc"] == es.as_str()).unwrap();
    let languages = paseos
        .get("languages")
        .unwrap_or(&listed["result"]["structuredContent"]["each"]["docs"]["languages"]);
    assert_eq!(languages.as_array().unwrap().len(), 2, "{listed}");
}

#[test]
fn a_step_that_is_not_there_is_answered_with_the_steps_that_could_be_ticked() {
    let served = Served::new();
    let task = filed_with_steps(&served);

    let why = served.refused(
        "task_edit_steps",
        serde_json::json!({ "action": "tick", "task": task, "step": "read the old formats" }),
    );

    assert!(
        why.contains("\"read the old format\", \"write the new one\""),
        "{why}"
    );
}

#[test]
fn a_tick_names_the_step_that_comes_next() {
    let served = Served::new();
    let task = filed_with_steps(&served);

    let said = served.call(
        "task_edit_steps",
        serde_json::json!({ "action": "tick", "task": task, "step": "read the old format" }),
    );

    assert_eq!(
        said["result"]["structuredContent"]["up_next"], "write the new one",
        "{said}"
    );
}

#[test]
fn a_tick_names_the_next_open_step_and_a_marked_later_one_wins() {
    let served = Served::new();
    let made = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "migrate the reader",
            "steps": ["read", "write", "test", "ship"],
        }),
    );
    let task = made["result"]["structuredContent"]["id"]
        .as_str()
        .unwrap()
        .to_string();

    let first = served.call(
        "task_edit_steps",
        serde_json::json!({ "action": "tick", "task": task, "step": "read" }),
    );
    let kept = &first["result"]["structuredContent"];
    assert_eq!(kept["up_next"], "write", "{first}");
    assert_eq!(kept["left"], 3, "{first}");

    served.call(
        "task_edit_steps",
        serde_json::json!({ "action": "important", "task": task, "steps": ["ship"] }),
    );
    let second = served.call(
        "task_edit_steps",
        serde_json::json!({ "action": "tick", "task": task, "step": "write" }),
    );
    let kept = &second["result"]["structuredContent"];
    assert_eq!(kept["up_next"], "ship", "{second}");
    let told = kept["said"].as_str().unwrap();
    assert!(
        told.contains("2 still unticked; up next: \"ship\"."),
        "{told}"
    );
}

#[test]
fn a_documents_id_sent_to_read_is_said_to_be_a_document() {
    let served = Served::new();
    let doc = served.wrote("# Recetas\n\narroz", None);

    let why = served.refused("workspace_read", serde_json::json!({ "task": doc }));

    assert!(why.contains("the document \"Recetas\""), "{why}");
    assert!(why.contains("`workspace_read` with `doc`"), "{why}");
}

#[test]
fn a_tasks_id_sent_to_read_as_a_doc_is_said_to_be_a_task() {
    let served = Served::new();
    let task = filed_with_steps(&served);

    let why = served.refused("workspace_read", serde_json::json!({ "doc": task }));

    assert!(why.contains("the task \"migrate the reader\""), "{why}");
    assert!(why.contains("`workspace_read` shows it"), "{why}");
}

#[test]
fn a_step_untick_does_not_find_is_answered_with_the_ticks_an_agent_gave() {
    let served = Served::new();
    let task = filed_with_steps(&served);
    served.said(
        "task_edit_steps",
        serde_json::json!({ "action": "tick", "task": task, "step": "write the new one" }),
    );

    let why = served.refused(
        "task_edit_steps",
        serde_json::json!({ "action": "untick", "task": task, "step": "write the old one" }),
    );

    assert!(
        why.contains("These could be unticked: \"write the new one\"."),
        "{why}"
    );
}

#[test]
fn a_missed_step_names_twelve_of_the_steps_and_counts_the_rest() {
    let served = Served::new();
    let steps: Vec<String> = (1..=14).map(|n| format!("step {n}")).collect();
    let filed = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "a long checklist", "steps": steps }),
    );
    let task = filed["result"]["structuredContent"]["id"].as_str().unwrap();

    let why = served.refused(
        "task_edit_steps",
        serde_json::json!({ "action": "tick", "task": task, "step": "step 15" }),
    );

    assert!(why.contains("\"step 12\", and 2 more"), "{why}");
    assert!(!why.contains("\"step 13\""), "{why}");
}

#[test]
fn a_documents_id_sent_to_note_says_how_a_document_is_written() {
    let served = Served::new();
    let doc = served.wrote("# Recetas\n\narroz", None);

    let why = served.refused(
        "task_note",
        serde_json::json!({ "action": "add", "task": doc, "body": "probé" }),
    );

    assert!(why.contains("the document \"Recetas\""), "{why}");
    assert!(why.contains("`doc_edit` writes in it"), "{why}");
}

#[test]
fn attach_told_the_wrong_kind_of_id_says_which_field_takes_it() {
    let served = Served::new();
    let doc = served.wrote("# Recetas\n\narroz", None);
    let task = filed_with_steps(&served);

    let under_task = served.refused(
        "file_transfer",
        serde_json::json!({ "action": "attach", "task": doc, "path": "photo.png" }),
    );
    let under_doc = served.refused(
        "file_transfer",
        serde_json::json!({ "action": "attach", "doc": task, "path": "photo.png" }),
    );

    assert!(under_task.contains("send it as `doc`"), "{under_task}");
    assert!(under_doc.contains("send it as `task`"), "{under_doc}");
}

#[test]
fn flagging_a_task_says_closing_it_is_the_persons() {
    let served = Served::new();
    let task = filed_with_steps(&served);

    let why = served.refused(
        "doc_annotate",
        serde_json::json!({ "action": "flag", "docs": [task], "reason": "obsolete", "body": "nobody needs it" }),
    );

    assert!(why.contains("the task \"migrate the reader\""), "{why}");
    assert!(
        why.contains("`task_resolve` (`outcome: \"not_doing\"`)"),
        "{why}"
    );
}

#[test]
fn a_tasks_page_sent_where_a_task_goes_names_the_task() {
    let served = Served::new();
    let task = filed_with_steps(&served);
    served.said(
        "doc_edit",
        serde_json::json!({ "mode": "append", "doc": task, "content": "what I found" }),
    );
    let state = served.person().state();
    let page = tisty_core::task_docs::of(&state, person::task(&task))
        .expect("the note made the task a page")
        .file
        .clone();

    let why = served.refused("workspace_read", serde_json::json!({ "task": page }));

    assert!(
        why.contains("is the page of the task \"migrate the reader\""),
        "{why}"
    );
    assert!(why.contains(&task), "{why}");
}

#[test]
fn flagging_a_closed_task_says_the_archive_keeps_it() {
    let served = Served::new();
    let task = filed_with_steps(&served);
    served.person().closes(person::task(&task));

    let why = served.refused(
        "doc_annotate",
        serde_json::json!({ "action": "flag", "docs": [task], "reason": "obsolete", "body": "nobody needs it" }),
    );

    assert!(why.contains("closed already"), "{why}");
    assert!(!why.contains("`say_not_doing`"), "{why}");
}

#[test]
fn a_closed_task_named_as_the_doc_to_attach_to_is_history() {
    let served = Served::new();
    let task = filed_with_steps(&served);
    served.person().closes(person::task(&task));

    let why = served.refused(
        "file_transfer",
        serde_json::json!({ "action": "attach", "doc": task, "path": "photo.png" }),
    );

    assert!(why.contains("was closed"), "{why}");
    assert!(!why.contains("send it as `task`"), "{why}");
}

#[test]
fn the_page_of_a_task_the_person_hid_takes_no_summary() {
    let served = Served::new();
    let task = filed_with_steps(&served);
    served.said(
        "doc_edit",
        serde_json::json!({ "mode": "append", "doc": task, "content": "what I found" }),
    );
    let state = served.person().state();
    let page = tisty_core::task_docs::of(&state, person::task(&task))
        .expect("the note made the task a page")
        .file
        .clone();
    served.person().hides(person::task(&task));

    let why = served.refused(
        "doc_annotate",
        serde_json::json!({ "action": "summarize", "docs": [page], "summary": "how the reader moved" }),
    );

    assert!(why.contains("is a task's page"), "{why}");
}

#[test]
fn a_document_is_read_by_the_address_the_window_copies() {
    let served = Served::new();
    let doc = served.wrote("# Validación de datos\n\nlo que se valida.", None);
    let address = format!("tisty://doc/personal/proyectos/validacion-de-datos?id={doc}");

    let read = served.call("workspace_read", serde_json::json!({ "doc": address }));

    let told = &read["result"]["structuredContent"];
    assert_eq!(told["doc"], doc.as_str(), "{read}");
    assert!(
        told["body"].as_str().unwrap().contains("lo que se valida."),
        "{read}"
    );
}

#[test]
fn a_document_is_read_by_the_link_with_its_id() {
    let served = Served::new();
    let doc = served.wrote(
        "# Hoteles

los de la costa.",
        None,
    );

    let read = served.call(
        "workspace_read",
        serde_json::json!({ "doc": format!("tisty:doc/{doc}") }),
    );

    let told = &read["result"]["structuredContent"];
    assert_eq!(told["doc"], doc.as_str(), "{read}");
    assert!(
        told["body"].as_str().unwrap().contains("los de la costa."),
        "{read}"
    );
}

#[test]
fn a_document_is_read_by_the_link_with_its_id_and_a_heading() {
    let served = Served::new();
    let doc = served.wrote(
        "# Hoteles

los de la costa.",
        None,
    );

    let read = served.call(
        "workspace_read",
        serde_json::json!({ "doc": format!("TISTY:DOC/{doc}#some-heading") }),
    );

    let told = &read["result"]["structuredContent"];
    assert_eq!(told["doc"], doc.as_str(), "{read}");
    assert!(
        told["body"].as_str().unwrap().contains("los de la costa."),
        "{read}"
    );
}

#[test]
fn an_address_goes_on_naming_its_document_after_a_rename_and_a_move() {
    let served = Served::new();
    let doc = served.wrote("# Actas\n\nlas de este año.", None);
    let address = format!("tisty://doc/actas?id={doc}");

    served.said(
        "doc_edit",
        serde_json::json!({ "mode": "patch", "doc": address, "old": "# Actas", "content": "# Minutas" }),
    );
    served.said(
        "doc_organize",
        serde_json::json!({ "action": "create_folder", "name": "Trabajo" }),
    );
    served.said(
        "doc_organize",
        serde_json::json!({ "action": "file", "docs": [address], "folder": "Trabajo" }),
    );

    let read = served.call("workspace_read", serde_json::json!({ "doc": address }));
    let told = &read["result"]["structuredContent"];
    assert_eq!(told["doc"], doc.as_str(), "{read}");
    assert_eq!(told["title"], "Minutas", "{read}");
    assert_eq!(told["folder"], "Trabajo", "{read}");
}

#[test]
fn a_document_s_address_handed_to_the_task_reader_is_sent_to_read_with_doc() {
    let served = Served::new();
    let doc = served.wrote("# Actas\n\nlas de este año.", None);

    let why = served.refused(
        "workspace_read",
        serde_json::json!({ "task": format!("tisty://doc/actas?id={doc}") }),
    );

    assert!(why.contains("the document \"Actas\""), "{why}");
    assert!(why.contains("`workspace_read` with `doc`"), "{why}");
}

#[test]
fn an_address_of_no_document_here_is_refused_as_any_unknown_id() {
    let served = Served::new();

    let why = served.refused(
        "workspace_read",
        serde_json::json!({ "doc": "tisty://doc/de-otro-equipo?id=zzzzzzzz-0001" }),
    );

    assert!(
        why.contains("no document here is called \"zzzzzzzz-0001\""),
        "{why}"
    );
}

#[test]
fn nothing_is_exported_into_an_assistants_own_folder() {
    let served = Served::new();
    let doc = served.wrote(
        "# Notas

Palabras sueltas.",
        None,
    );
    let out = tempfile::Builder::new()
        .tempdir_in(std::env::temp_dir())
        .unwrap();
    let claude = out.path().join("claude-config");
    std::fs::create_dir_all(claude.join("rules")).unwrap();
    served
        .told
        .borrow_mut()
        .push(("CLAUDE_CONFIG_DIR", claude.clone()));

    for into in [claude.clone(), claude.join("rules")] {
        let said = served.call(
            "file_transfer",
            serde_json::json!({ "action": "export_doc", "doc": &doc, "path": into.to_str().unwrap() }),
        );
        assert_eq!(said["result"]["isError"].as_bool(), Some(true), "{said}");
    }
    let left: Vec<_> = std::fs::read_dir(&claude).unwrap().flatten().collect();
    assert_eq!(left.len(), 1, "only the assistant's own `rules` is there");

    let beside = served.call(
        "file_transfer",
        serde_json::json!({ "action": "export_doc", "doc": &doc, "path": out.path().to_str().unwrap() }),
    );
    assert_ne!(
        beside["result"]["isError"].as_bool(),
        Some(true),
        "{beside}"
    );
}
