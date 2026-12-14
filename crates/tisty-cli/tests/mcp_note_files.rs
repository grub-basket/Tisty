use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use serde_json::{Value, json};
use tempfile::TempDir;

mod person;

struct Served {
    home: TempDir,
    drop: TempDir,
}

impl Served {
    fn new() -> Self {
        let served = Self {
            home: tempfile::tempdir().unwrap(),
            drop: tempfile::Builder::new()
                .tempdir_in(std::env::temp_dir())
                .unwrap(),
        };
        let person = person::Person::at(served.home.path());
        person.begins("algo mio");
        person.lets_the_agent_in();
        served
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

    fn file(&self, name: &str, bytes: &[u8]) -> String {
        let at = self.drop.path().join(name);
        std::fs::write(&at, bytes).unwrap();
        at.to_string_lossy().into_owned()
    }

    fn store_ops(&self) -> usize {
        person::Person::at(self.home.path()).ops().len()
    }
}

struct Connection {
    child: Child,
    into: ChildStdin,
    from: BufReader<ChildStdout>,
    next: u64,
}

impl Connection {
    fn raw(&mut self, name: &str, args: Value) -> Value {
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
        said["result"].clone()
    }

    fn call(&mut self, name: &str, args: Value) -> Value {
        let said = self.raw(name, args);
        assert_ne!(said["isError"], true, "{name}: {said}");
        said
    }

    fn refused(&mut self, name: &str, args: Value) -> String {
        let said = self.raw(name, args);
        assert_eq!(said["isError"], true, "{name} went through: {said}");
        text(&said).to_string()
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

struct Noted {
    task: String,
    note: String,
}

fn a_task_with(served: &Served, talk: &mut Connection, name: &str, bytes: &[u8]) -> Noted {
    let made = talk.call(
        "task_create",
        json!({ "for": "agent", "title": "Quarterly numbers", "steps": ["Read the sheet"] }),
    );
    let task = shown(&made)["id"].as_str().unwrap().to_string();
    let at = served.file(name, bytes);
    let attached = talk.call(
        "file_transfer",
        json!({ "action": "attach", "task": task, "path": at, "label": "The sheet" }),
    );
    let note = shown(&attached)["note"].as_str().unwrap().to_string();
    Noted { task, note }
}

fn long_text() -> String {
    (0..50)
        .map(|n| format!("line {n:02} of the attached notes\n"))
        .collect()
}

#[test]
fn a_note_with_a_markdown_file_reads_its_text_by_ref() {
    let served = Served::new();
    let mut talk = served.connect();
    let noted = a_task_with(
        &served,
        &mut talk,
        "numbers.md",
        b"# Numbers\n\nRevenue grew.\n",
    );

    let said = talk.call(
        "workspace_read",
        json!({ "task": noted.task, "ref": noted.note }),
    );

    let files = &shown(&said)["files"];
    assert_eq!(
        files[0]["file"].as_str().map(|f| f.ends_with(".md")),
        Some(true)
    );
    assert_eq!(files[0]["type"], json!("md"));
    assert_eq!(files[0]["read"], json!("text"));
    assert_eq!(files[0]["label"], json!("The sheet"));
    assert_eq!(files[0]["text"], json!("# Numbers\n\nRevenue grew.\n"));
    assert!(text(&said).contains("Revenue grew."), "{}", text(&said));
    assert_eq!(shown(&said).get("next"), None);
}

#[test]
fn a_small_chars_returns_next_and_the_cursor_reads_the_rest() {
    let served = Served::new();
    let mut talk = served.connect();
    let whole = long_text();
    let noted = a_task_with(&served, &mut talk, "notes.txt", whole.as_bytes());

    let first = talk.call(
        "workspace_read",
        json!({ "task": noted.task, "ref": noted.note, "chars": 100 }),
    );

    let head = shown(&first)["files"][0]["text"]
        .as_str()
        .unwrap()
        .to_string();
    assert_eq!(head.chars().count(), 100);
    assert!(whole.starts_with(&head));
    let next = shown(&first)["next"].as_u64().unwrap();
    assert_eq!(next, 100);

    let rest = talk.call(
        "workspace_read",
        json!({ "task": noted.task, "ref": noted.note, "cursor": next }),
    );

    let tail = shown(&rest)["files"][0]["text"].as_str().unwrap();
    assert_eq!(format!("{head}{tail}"), whole);
    assert_eq!(shown(&rest)["files"][0]["from"], json!(100));
    assert_eq!(shown(&rest).get("next"), None);
}

#[test]
fn a_pdf_is_named_and_never_read() {
    let served = Served::new();
    let mut talk = served.connect();
    let noted = a_task_with(
        &served,
        &mut talk,
        "report.pdf",
        b"%PDF-1.4\n1 0 obj\n<<>>\nendobj\n",
    );

    let said = talk.call(
        "workspace_read",
        json!({ "task": noted.task, "ref": noted.note }),
    );

    let one = &shown(&said)["files"][0];
    assert_eq!(one["read"], json!("named"));
    assert_eq!(one["type"], json!("pdf"));
    assert_eq!(one.get("text"), None);
    assert!(one["bytes"].as_u64().unwrap() > 0);
}

#[test]
fn a_text_file_that_is_not_utf8_is_said_so() {
    let served = Served::new();
    let mut talk = served.connect();
    let noted = a_task_with(
        &served,
        &mut talk,
        "latin.txt",
        &[0xe9, 0xe8, 0xff, 0xfe, 0xfd],
    );

    let said = talk.call(
        "workspace_read",
        json!({ "task": noted.task, "ref": noted.note }),
    );

    let one = &shown(&said)["files"][0];
    assert_eq!(one["read"], json!("not_utf8"));
    assert_eq!(one.get("text"), None);
}

#[test]
fn chars_and_cursor_with_a_step_ref_are_refused() {
    let served = Served::new();
    let mut talk = served.connect();
    let made = talk.call(
        "task_create",
        json!({ "for": "agent", "title": "With steps", "steps": ["First step"] }),
    );
    let task = shown(&made)["id"].as_str().unwrap().to_string();
    let index = talk.call("workspace_read", json!({ "task": task }));
    let step = shown(&index)["steps"][0]["ref"]
        .as_str()
        .unwrap_or_else(|| panic!("{index}"))
        .to_string();

    for extra in [json!({ "chars": 100 }), json!({ "cursor": 10 })] {
        let mut args = json!({ "task": task, "ref": step });
        args.as_object_mut()
            .unwrap()
            .extend(extra.as_object().unwrap().clone());
        let why = talk.refused("workspace_read", args);
        assert!(why.contains("chars") || why.contains("cursor"), "{why}");
    }
}

#[test]
fn exporting_a_task_writes_its_page_and_the_notes_files_and_changes_nothing() {
    let served = Served::new();
    let mut talk = served.connect();
    let noted = a_task_with(
        &served,
        &mut talk,
        "numbers.md",
        b"# Numbers\n\nRevenue grew.\n",
    );
    talk.call(
        "doc_edit",
        json!({ "mode": "append", "doc": noted.task, "content": "Page words." }),
    );
    let out = tempfile::Builder::new()
        .tempdir_in(std::env::temp_dir())
        .unwrap();
    let before = served.store_ops();

    let said = talk.call(
        "file_transfer",
        json!({ "action": "export_doc", "task": noted.task, "path": out.path().to_string_lossy() }),
    );

    let folder = out.path().join("Quarterly-numbers");
    assert!(folder.is_dir(), "{said}");
    let kept = shown(&said)["note_files"][0]["at"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(kept.starts_with("attachments/"), "{kept}");
    assert_eq!(
        std::fs::read_to_string(folder.join(&kept)).unwrap(),
        "# Numbers\n\nRevenue grew.\n"
    );
    let page = std::fs::read_dir(&folder)
        .unwrap()
        .filter_map(Result::ok)
        .find(|one| one.path().extension().is_some_and(|e| e == "md"))
        .unwrap_or_else(|| panic!("no page in {folder:?}"));
    assert!(
        std::fs::read_to_string(page.path())
            .unwrap()
            .contains("Page words.")
    );
    assert_eq!(served.store_ops(), before);
}

#[test]
fn exporting_with_a_task_and_a_doc_is_refused() {
    let served = Served::new();
    let mut talk = served.connect();
    let noted = a_task_with(&served, &mut talk, "numbers.md", b"words");
    let doc = person::Person::at(served.home.path()).writes_doc("# A doc\n\nWords.\n");
    let out = tempfile::Builder::new()
        .tempdir_in(std::env::temp_dir())
        .unwrap();

    let why = talk.refused(
        "file_transfer",
        json!({ "action": "export_doc", "task": noted.task, "doc": doc, "path": out.path().to_string_lossy() }),
    );

    assert!(why.contains("not both"), "{why}");
    assert_eq!(std::fs::read_dir(out.path()).unwrap().count(), 0);
}

#[test]
fn exporting_a_task_over_an_existing_subfolder_is_refused() {
    let served = Served::new();
    let mut talk = served.connect();
    let noted = a_task_with(&served, &mut talk, "numbers.md", b"words");
    let out = tempfile::Builder::new()
        .tempdir_in(std::env::temp_dir())
        .unwrap();
    std::fs::create_dir(out.path().join("Quarterly-numbers")).unwrap();

    let why = talk.refused(
        "file_transfer",
        json!({ "action": "export_doc", "task": noted.task, "path": out.path().to_string_lossy() }),
    );

    assert!(why.contains("Quarterly-numbers"), "{why}");
    assert_eq!(
        std::fs::read_dir(out.path().join("Quarterly-numbers"))
            .unwrap()
            .count(),
        0
    );
}

#[test]
fn exporting_a_task_s_page_file_as_a_doc_names_the_task_option() {
    let served = Served::new();
    let mut talk = served.connect();
    let noted = a_task_with(&served, &mut talk, "numbers.md", b"words");
    talk.call(
        "doc_edit",
        json!({ "mode": "append", "doc": noted.task, "content": "Page words." }),
    );
    let index = talk.call(
        "workspace_read",
        json!({ "task": noted.task, "fields": ["document"] }),
    );
    let file = shown(&index)["document"]["file"]
        .as_str()
        .unwrap_or_else(|| panic!("{index}"))
        .to_string();
    let out = tempfile::Builder::new()
        .tempdir_in(std::env::temp_dir())
        .unwrap();

    let why = talk.refused(
        "file_transfer",
        json!({ "action": "export_doc", "doc": file, "path": out.path().to_string_lossy() }),
    );

    assert!(why.contains("`task`"), "{why}");
}

#[test]
fn chars_zero_reads_one_character_and_next_moves_past_the_cursor() {
    let served = Served::new();
    let mut talk = served.connect();
    let whole = long_text();
    let noted = a_task_with(&served, &mut talk, "notes.txt", whole.as_bytes());

    let said = talk.call(
        "workspace_read",
        json!({ "task": noted.task, "ref": noted.note, "chars": 0, "cursor": 5 }),
    );

    let one = &shown(&said)["files"][0];
    assert_eq!(one["text"].as_str().unwrap().chars().count(), 1);
    assert_eq!(shown(&said)["next"], json!(6));
}

#[test]
fn exporting_a_task_with_its_own_page_as_doc_is_refused_as_both() {
    let served = Served::new();
    let mut talk = served.connect();
    let noted = a_task_with(&served, &mut talk, "numbers.md", b"words");
    talk.call(
        "doc_edit",
        json!({ "mode": "append", "doc": noted.task, "content": "Page words." }),
    );
    let index = talk.call(
        "workspace_read",
        json!({ "task": noted.task, "fields": ["document"] }),
    );
    let file = shown(&index)["document"]["file"]
        .as_str()
        .unwrap_or_else(|| panic!("{index}"))
        .to_string();
    let out = tempfile::Builder::new()
        .tempdir_in(std::env::temp_dir())
        .unwrap();

    let why = talk.refused(
        "file_transfer",
        json!({ "action": "export_doc", "task": noted.task, "doc": file, "path": out.path().to_string_lossy() }),
    );

    assert!(why.contains("not both"), "{why}");
    assert_eq!(std::fs::read_dir(out.path()).unwrap().count(), 0);
}

#[test]
fn a_note_pointing_outside_the_store_reads_and_exports_nothing() {
    let served = Served::new();
    let mut talk = served.connect();
    let made = talk.call(
        "task_create",
        json!({ "for": "agent", "title": "Quarterly numbers" }),
    );
    let task = shown(&made)["id"].as_str().unwrap().to_string();
    let secret = served.file("outside.txt", b"TOP SECRET");
    let body = format!(
        "![x](../../outside.txt) and ![y]({})",
        secret.replace('\\', "/")
    );
    let said = talk.call(
        "task_note",
        json!({ "action": "add", "task": task, "body": body }),
    );
    let note = shown(&said)["note"].as_str().unwrap().to_string();

    let read = talk.call("workspace_read", json!({ "task": task, "ref": note }));

    assert!(!read.to_string().contains("TOP SECRET"), "{read}");
    for one in shown(&read)["files"].as_array().into_iter().flatten() {
        assert_eq!(one["read"], json!("missing"), "{one}");
    }
    let out = tempfile::Builder::new()
        .tempdir_in(std::env::temp_dir())
        .unwrap();
    talk.call(
        "file_transfer",
        json!({ "action": "export_doc", "task": task, "path": out.path().to_string_lossy() }),
    );
    for one in walk(out.path()) {
        assert_ne!(
            std::fs::read_to_string(&one).unwrap_or_default(),
            "TOP SECRET",
            "{one:?}"
        );
    }
}

fn walk(at: &std::path::Path) -> Vec<std::path::PathBuf> {
    let mut all = Vec::new();
    for one in std::fs::read_dir(at).unwrap().filter_map(Result::ok) {
        if one.path().is_dir() {
            all.extend(walk(&one.path()));
        } else {
            all.push(one.path());
        }
    }
    all
}
