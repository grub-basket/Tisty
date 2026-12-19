use std::io::Write;
use std::process::{Command, Stdio};

use serde_json::{Value, json};
use tempfile::TempDir;
use tisty_core::policy::asks::{Asking, Reach, Step};
use tisty_core::{Op, policy};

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
        let said: Value =
            serde_json::from_str(String::from_utf8_lossy(&out.stdout).trim()).unwrap();
        said["result"].clone()
    }

    fn body(&self, file: &str) -> String {
        let root = self.home.path();
        let paths = tisty_core::Paths::new(root.join("data"), root.join("config"));
        tisty_core::docs::read(&paths.docs(), file).unwrap()
    }

    fn diary_that_asks(&self) -> (String, String) {
        let made = self.person().writes_in_the_diary(
            "2026-11-15".parse().unwrap(),
            "Paseo con Rina por el cerro.",
        );
        self.person()
            .sets_the_policy(policy::DIARY, json!({ "agents": "ask" }));
        made
    }

    fn reads(&self, file: &str) -> Value {
        self.call("workspace_read", json!({ "doc": file }))
    }

    fn asks_written(&self) -> usize {
        self.person()
            .ops()
            .iter()
            .filter(|op| {
                matches!(
                    op,
                    Op::DocAsk(Asking {
                        d: Step::Ask { .. },
                        ..
                    })
                )
            })
            .count()
    }
}

const MISSING: &str = "zzzzzzzz-0001";

fn refused(result: &Value) -> bool {
    result["isError"] == json!(true)
}

fn untold(answer: &Value) {
    let said = answer.to_string();
    for word in ["Rina", "Diario", "Noviembre", "diary", "ask", "permission"] {
        assert!(!said.contains(word), "{word} reached the agent: {said}");
    }
}

fn as_missing(served: &Served, file: &str) {
    let hidden = served.reads(file);
    untold(&hidden);
    assert_eq!(
        hidden.to_string().replace(file, MISSING),
        served.reads(MISSING).to_string(),
        "an asked document read otherwise than one that is not there"
    );
}

#[test]
fn a_document_that_only_asks_reads_as_missing_and_leaves_one_ask_for_the_person() {
    let served = Served::new();
    let (book, page) = served.diary_that_asks();

    as_missing(&served, &page);
    as_missing(&served, &book);
    untold(&served.call(
        "workspace_search",
        json!({ "mode": "folder", "scope": "either" }),
    ));

    let asks = served.person().the_asks();
    assert_eq!(
        asks.len(),
        1,
        "one ask for the book and its pages: {asks:?}"
    );
    let asked = &asks[0].1;
    assert_eq!(asked.answer, None);
    assert_eq!(
        asked.doc.to_string(),
        served
            .person()
            .state()
            .docs
            .values()
            .find(|one| one.file == book)
            .unwrap()
            .id
            .to_string()
    );
    assert_eq!(served.asks_written(), 1, "asking again writes nothing more");
}

#[test]
fn a_yes_for_always_lets_this_agent_read_the_diary_but_never_rewrite_it() {
    let served = Served::new();
    let (_, page) = served.diary_that_asks();
    as_missing(&served, &page);
    let (id, _) = served.person().the_asks()[0].clone();
    served.person().answers_the_ask(id, true, Reach::Always);

    for _ in 0..2 {
        let read = served.reads(&page);
        assert!(read.to_string().contains("Paseo con Rina"), "{read}");
    }
    let edited = served.call(
        "doc_edit",
        json!({ "doc": page, "mode": "patch", "old": "Paseo", "content": "Vuelta" }),
    );
    assert!(refused(&edited), "{edited}");
    assert!(
        edited.to_string().contains("nothing in it is rewritten"),
        "{edited}"
    );
    assert!(served.body(&page).contains("Paseo con Rina"));
    assert_eq!(served.asks_written(), 1);
}

#[test]
fn a_yes_for_once_is_spent_in_the_log_by_the_call_that_reads() {
    let served = Served::new();
    let (_, page) = served.diary_that_asks();
    as_missing(&served, &page);
    let (id, _) = served.person().the_asks()[0].clone();
    served.person().answers_the_ask(id, true, Reach::Once);

    let read = served.reads(&page);
    assert!(read.to_string().contains("Paseo con Rina"), "{read}");
    let spent = served.person().the_asks();
    assert!(
        spent.iter().any(|(one, asked)| *one == id && asked.spent),
        "{spent:?}"
    );

    as_missing(&served, &page);
    assert_eq!(
        served.person().the_asks().len(),
        2,
        "a spent yes may be asked for again"
    );
}

#[test]
fn a_no_is_never_asked_again() {
    let served = Served::new();
    let (_, page) = served.diary_that_asks();
    as_missing(&served, &page);
    let (id, _) = served.person().the_asks()[0].clone();
    served.person().answers_the_ask(id, false, Reach::Always);

    as_missing(&served, &page);
    as_missing(&served, &page);
    assert_eq!(served.asks_written(), 1);
}

#[test]
fn an_agent_keeps_only_a_few_asks_open_at_once() {
    let served = Served::new();
    let person = served.person();
    let folder = person.makes_folder("Notas", None, None);
    let files: Vec<String> = (0..policy::asks::ASKS_AT_MOST + 2)
        .map(|n| person.writes_doc_in(&format!("# Nota {n}\nalgo\n"), folder))
        .collect();
    person.sets_the_policy(policy::DOC, json!({ "agents": "ask" }));

    for file in &files {
        let read = served.reads(file);
        assert!(!read.to_string().contains("algo"), "{read}");
    }
    assert_eq!(served.person().the_asks().len(), policy::asks::ASKS_AT_MOST);
}

#[test]
fn a_shut_class_writes_no_ask() {
    let served = Served::new();
    let (_, page) = served.person().writes_in_the_diary(
        "2026-11-15".parse().unwrap(),
        "Paseo con Rina por el cerro.",
    );
    served
        .person()
        .sets_the_policy(policy::DIARY, json!({ "agents": "closed" }));
    as_missing(&served, &page);
    assert_eq!(served.asks_written(), 0);
}

#[test]
fn a_yes_for_always_lets_an_agent_add_to_today_as_an_open_diary_would() {
    let served = Served::new();
    let today = jiff::ZonedDateTime::now()
        .in_tz("America/Santiago")
        .unwrap()
        .date();
    let (book, page) = served
        .person()
        .writes_in_the_diary(today, "Paseo con Rina por el cerro.");
    served
        .person()
        .sets_the_policy(policy::DIARY, json!({ "agents": "ask" }));
    let adds = || {
        served.call(
            "doc_edit",
            json!({ "doc": book, "mode": "append", "content": "Jaime called about the trip." }),
        )
    };

    untold(&adds());
    assert!(!served.body(&page).contains("Jaime"));
    let (id, _) = served.person().the_asks()[0].clone();
    served.person().answers_the_ask(id, true, Reach::Always);

    let added = adds();
    assert!(!refused(&added), "{added}");
    assert!(
        served
            .body(&page)
            .trim_end()
            .ends_with("Jaime called about the trip."),
        "{}",
        served.body(&page)
    );
}

#[test]
fn a_yes_for_once_reaches_no_call_that_does_not_spend_it() {
    let served = Served::new();
    let (book, page) = served.diary_that_asks();
    as_missing(&served, &page);
    let (id, _) = served.person().the_asks()[0].clone();
    served.person().answers_the_ask(id, true, Reach::Once);

    let listed = served.call(
        "workspace_search",
        json!({ "mode": "folder", "scope": "either" }),
    );
    assert!(!listed.to_string().contains(&book), "{listed}");
    let rewrite = served.call(
        "doc_edit",
        json!({ "doc": page, "mode": "patch", "old": "Paseo", "content": "Vuelta" }),
    );
    untold(&rewrite);
    assert!(
        served
            .person()
            .the_asks()
            .iter()
            .all(|(_, asked)| !asked.spent),
        "a refused rewrite spent the yes"
    );
    let read = served.reads(&page);
    assert!(read.to_string().contains("Paseo con Rina"), "{read}");
}

#[test]
fn a_word_that_only_matches_a_title_in_another_field_files_no_ask() {
    let served = Served::new();
    let (book, _) = served.diary_that_asks();
    let title = served
        .person()
        .state()
        .docs
        .values()
        .find(|one| one.file == book)
        .and_then(|one| one.title.clone())
        .unwrap();
    served.call("task_create", json!({ "title": title }));
    assert_eq!(served.asks_written(), 0);
}

fn title_of(served: &Served, file: &str) -> String {
    served
        .person()
        .state()
        .docs
        .values()
        .find(|one| one.file == file)
        .and_then(|one| one.title.clone())
        .unwrap()
}

#[test]
fn an_agent_naming_the_book_by_its_title_asks_and_is_answered_as_by_a_title_that_is_not_there() {
    let served = Served::new();
    let (book, page) = served.diary_that_asks();
    let (book_title, page_title) = (title_of(&served, &book), title_of(&served, &page));

    let hidden = served.reads(&book_title);
    assert_eq!(
        hidden.to_string().replace(&book_title, "Nada de esto"),
        served.reads("Nada de esto").to_string()
    );
    assert_eq!(served.asks_written(), 1);

    let (id, _) = served.person().the_asks()[0].clone();
    served.person().answers_the_ask(id, true, Reach::Once);
    let read = served.reads(&page_title);
    assert!(read.to_string().contains("Paseo con Rina"), "{read}");
    as_missing(&served, &page);
}

#[test]
fn an_agent_let_out_files_no_ask() {
    let served = Served::new();
    let (_, page) = served.diary_that_asks();
    served.person().shuts_the_agent_out();
    served.reads(&page);
    assert_eq!(served.asks_written(), 0);
}
