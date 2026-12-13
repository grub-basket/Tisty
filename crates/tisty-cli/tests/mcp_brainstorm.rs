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
        self.ask("tools/call", json!({ "name": name, "arguments": args }))
    }

    fn ask(&self, method: &str, params: Value) -> Value {
        let root = self.home.path();
        let asked =
            json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params }).to_string();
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

    fn sheet(&self) -> String {
        self.person().writes_doc(SHEET)
    }

    fn body(&self, file: &str) -> String {
        let root = self.home.path();
        let paths = tisty_core::Paths::new(root.join("data"), root.join("config"));
        tisty_core::docs::read(&paths.docs(), file).unwrap()
    }

    fn marks(&self, file: &str) -> Vec<tisty_core::model::FlaggedIdea> {
        let state = self.person().state();
        state
            .docs
            .values()
            .find(|one| one.file == file)
            .unwrap()
            .ideas_flagged
            .clone()
    }
}

fn said(result: &Value) -> &str {
    result["content"][0]["text"].as_str().unwrap()
}

fn refused(result: &Value) -> bool {
    result["isError"] == json!(true)
}

const SHEET: &str = "---\nview: notes\nbrainstorm: on\n---\n\n# Lluvia de ideas\n\n> [!IDEA] 2026-06-14 08:12 · pink\n> Comprar entradas del concierto de julio\n\n> [!IDEA] 2026-09-03 18:05 · teal\n> Pedir presupuesto para arreglar el techo\n\n> [!IDEA] 2026-11-12 09:40 · yellow\n> Probar pan con masa madre\n";

const CONCERT: &str = "2026-06-14 08:12 · pink";
const ROOF: &str = "2026-09-03 18:05 · teal";

#[test]
fn catch_up_names_brainstorm_and_how_many_ideas_wait_on_it() {
    let served = Served::new();
    let sheet = served.sheet();

    let caught = served.call("workspace_resume", json!({}));

    let glance = &caught["structuredContent"]["ideas"];
    assert_eq!(glance["doc"], json!(sheet), "{caught}");
    assert_eq!(glance["ideas"], json!(3));
    assert_eq!(glance["marked"], json!(0));
    assert!(
        said(&caught).contains("`workspace_help` (`kind: \"rules\"`, `topic: \"ideas\"`)"),
        "{}",
        said(&caught)
    );
}

#[test]
fn ideas_sent_to_brainstorm_land_each_on_its_own_dated_note() {
    let served = Served::new();
    let sheet = served.sheet();

    let jotted = served.call(
        "doc_edit",
        json!({ "doc": sheet, "mode": "append", "content": "- Llamar al vet\n- Revisar la bici\n\nUna idea\nen dos líneas" }),
    );

    assert!(!refused(&jotted), "{jotted}");
    assert_eq!(jotted["structuredContent"]["jotted"], json!(3));
    let body = served.body(&sheet);
    let ideas = tisty_core::brainstorm::ideas_on(&body);
    assert_eq!(ideas.len(), 6);
    assert_eq!(ideas[3].text, "Llamar al vet");
    assert_eq!(ideas[5].text, "Una idea\nen dos líneas");
    for pair in ideas.windows(2) {
        assert_ne!(
            pair[0].heading.rsplit_once(" · ").map(|(_, colour)| colour),
            pair[1].heading.rsplit_once(" · ").map(|(_, colour)| colour),
            "two notes side by side share a colour"
        );
    }
    assert!(body.starts_with(SHEET.trim_end()), "what was there changed");
}

#[test]
fn an_idea_past_the_window_s_limit_or_a_heading_writes_nothing() {
    let served = Served::new();
    let sheet = served.sheet();
    let long = "una idea ".repeat(20);

    let too_long = served.call(
        "doc_edit",
        json!({ "doc": sheet, "mode": "append", "content": format!("- corta\n- {long}") }),
    );
    let headed = served.call(
        "doc_edit",
        json!({ "doc": sheet, "mode": "append", "content": "> [!IDEA] 2026-11-12 10:00 · blue\n> idea" }),
    );
    let placed = served.call(
        "doc_edit",
        json!({ "doc": sheet, "mode": "append", "content": "idea", "under": ROOF }),
    );

    assert!(refused(&too_long), "{too_long}");
    assert!(said(&too_long).contains("140"), "{}", said(&too_long));
    assert!(refused(&headed), "{headed}");
    assert!(refused(&placed), "{placed}");
    assert_eq!(served.body(&sheet), SHEET);
}

#[test]
fn a_long_sheet_is_read_in_parts_and_never_as_its_outline_of_minutes() {
    let served = Served::new();
    let mut body = SHEET.to_string();
    for at in 0..200 {
        body.push_str(&format!(
            "\n> [!IDEA] 2026-10-{:02} 10:{:02} · blue\n> Una idea bastante larga para llenar la hoja, la número {at}\n",
            1 + at % 28,
            at % 60
        ));
    }
    let sheet = served.person().writes_doc(&body);

    let read = served.call("workspace_read", json!({ "doc": sheet }));

    let kept = &read["structuredContent"];
    assert_eq!(kept["brainstorm"], json!(true), "{read}");
    assert!(
        kept.get("outline").is_none(),
        "the sheet came as its outline"
    );
    assert!(kept["body"].as_str().unwrap().contains("Comprar entradas"));
    assert!(kept["next"].as_u64().is_some());
    assert!(
        said(&read).contains("More ideas from line"),
        "{}",
        said(&read)
    );
}

#[test]
fn filing_an_idea_in_a_document_takes_it_off_the_sheet_as_the_window_does() {
    let served = Served::new();
    let sheet = served.sheet();
    let house = served
        .person()
        .writes_doc("# Casa\n\nArreglos pendientes.\n");

    let filed = served.call(
        "doc_edit",
        json!({
            "doc": house,
            "mode": "append",
            "content": "> [!IDEA] 2026-09-03 18:05 · teal · right\n> Pedir presupuesto para arreglar el techo",
        }),
    );

    assert!(!refused(&filed), "{filed}");
    assert_eq!(filed["structuredContent"]["idea_filed"], json!(true));
    assert!(
        served
            .body(&house)
            .contains("> Pedir presupuesto para arreglar el techo")
    );
    let left = tisty_core::brainstorm::ideas_on(&served.body(&sheet));
    assert_eq!(left.len(), 2);
    assert!(left.iter().all(|one| one.heading != ROOF));
}

#[test]
fn a_task_proposed_from_an_idea_takes_it_off_the_sheet_and_only_once() {
    let served = Served::new();
    let sheet = served.sheet();
    let source = format!("{sheet}#{ROOF}");

    let made = served.call(
        "task_create",
        json!({ "for": "agent", "title": "Pedir presupuesto para el techo", "source": source }),
    );
    let again = served.call(
        "task_create",
        json!({ "for": "agent", "title": "Presupuesto del techo", "source": source }),
    );

    assert!(!refused(&made), "{made}");
    assert!(made["structuredContent"]["from_idea"].is_string(), "{made}");
    let left = tisty_core::brainstorm::ideas_on(&served.body(&sheet));
    assert!(left.iter().all(|one| one.heading != ROOF));
    assert_eq!(
        again["structuredContent"]["proposed"],
        json!(false),
        "{again}"
    );
}

#[test]
fn an_idea_marked_without_a_reason_is_refused_and_nothing_is_marked() {
    let served = Served::new();
    let sheet = served.sheet();

    let bare = served.call(
        "doc_annotate",
        json!({ "action": "flag", "docs": [format!("{sheet}#{CONCERT}")], "body": "ya pasó" }),
    );

    assert!(refused(&bare), "{bare}");
    let said = said(&bare);
    assert!(said.contains("needs a `reason`"), "{bare}");
    assert!(said.contains("superseded"), "{bare}");
    assert!(served.marks(&sheet).is_empty(), "nothing was marked");
}

#[test]
fn an_idea_is_marked_for_the_person_and_stays_on_the_sheet() {
    let served = Served::new();
    let sheet = served.sheet();

    let marked = served.call(
        "doc_annotate",
        json!({
            "action": "flag",
            "docs": [format!("{sheet}#{CONCERT}")],
            "reason": "obsolete",
            "body": "El concierto fue el 20 de julio.",
        }),
    );
    let twice = served.call(
        "doc_annotate",
        json!({ "action": "flag", "docs": [format!("{sheet}#{CONCERT}")], "reason": "obsolete", "body": "otra vez" }),
    );

    assert!(!refused(&marked), "{marked}");
    assert!(said(&marked).contains("Comprar entradas del concierto de julio"));
    assert_eq!(served.body(&sheet), SHEET, "marking changed the sheet");
    let marks = served.marks(&sheet);
    assert_eq!(marks.len(), 1);
    assert_eq!(marks[0].idea.heading, CONCERT);
    assert_eq!(marks[0].mark.reason.as_deref(), Some("obsolete"));
    assert!(!refused(&twice), "{twice}");
    assert_eq!(
        twice["structuredContent"]["flagged"],
        json!(false),
        "{twice}"
    );
    assert_eq!(
        twice["structuredContent"]["skipped"],
        json!([CONCERT]),
        "{twice}"
    );
    assert!(
        served
            .person()
            .state()
            .docs
            .values()
            .all(|one| one.flagged.is_none())
    );

    let read = served.call("workspace_read", json!({ "doc": sheet }));
    assert_eq!(
        read["structuredContent"]["marked"][0]["idea"],
        json!(CONCERT),
        "{read}"
    );
}

#[test]
fn a_copy_of_an_idea_points_at_the_idea_that_stays() {
    let served = Served::new();
    let sheet = served.sheet();

    let marked = served.call(
        "doc_annotate",
        json!({
            "action": "flag",
            "docs": [format!("{sheet}#{CONCERT}")],
            "reason": "duplicate_of",
            "instead": format!("{sheet}#{ROOF}"),
            "body": "Dice lo mismo.",
        }),
    );
    let pointless = served.call(
        "doc_annotate",
        json!({ "action": "flag", "docs": [format!("{sheet}#{ROOF}")], "reason": "duplicate_of", "body": "sin destino" }),
    );

    assert!(!refused(&marked), "{marked}");
    assert!(
        said(&marked).contains("a duplicate of the idea «Pedir presupuesto"),
        "{}",
        said(&marked)
    );
    assert_eq!(
        served.marks(&sheet)[0].mark.instead,
        Some(format!("{sheet}#{ROOF}"))
    );
    assert!(refused(&pointless), "{pointless}");
}

#[test]
fn the_whole_sheet_is_never_marked_and_an_unknown_heading_marks_nothing() {
    let served = Served::new();
    let sheet = served.sheet();

    let whole = served.call(
        "doc_annotate",
        json!({ "action": "flag", "docs": [sheet], "reason": "scratch", "body": "viejo" }),
    );
    let unknown = served.call(
        "doc_annotate",
        json!({ "action": "flag", "docs": [format!("{sheet}#2026-01-01 00:00 · blue")], "reason": "scratch", "body": "x" }),
    );

    assert!(refused(&whole), "{whole}");
    assert!(said(&whole).contains("Mark the ideas"), "{}", said(&whole));
    assert!(refused(&unknown), "{unknown}");
    assert!(served.marks(&sheet).is_empty());
    assert!(
        served
            .person()
            .state()
            .docs
            .values()
            .all(|one| one.flagged.is_none())
    );
}

#[test]
fn a_write_that_would_take_an_idea_off_the_sheet_is_refused() {
    let served = Served::new();
    let sheet = served.sheet();

    let cut = served.call(
        "doc_edit",
        json!({
            "doc": sheet,
            "mode": "patch",
            "old": "> [!IDEA] 2026-06-14 08:12 · pink\n> Comprar entradas del concierto de julio\n\n",
            "content": "",
        }),
    );
    let print = tisty_core::attach::printed(SHEET.as_bytes());
    let rewritten = served.call(
        "doc_edit",
        json!({ "doc": sheet, "mode": "rewrite", "print": print, "content": SHEET.replace("> [!IDEA] 2026-11-12 09:40 · yellow\n> Probar pan con masa madre\n", "") }),
    );
    let reworded = served.call(
        "doc_edit",
        json!({ "doc": sheet, "mode": "patch", "old": "Probar pan con masa madre", "content": "Probar pan con masa madre el domingo" }),
    );

    assert!(refused(&cut), "{cut}");
    assert!(said(&cut).contains("doc_annotate"), "{}", said(&cut));
    assert!(refused(&rewritten), "{rewritten}");
    assert!(!refused(&reworded), "{reworded}");
    assert_eq!(
        tisty_core::brainstorm::ideas_on(&served.body(&sheet)).len(),
        3
    );
}

#[test]
fn a_write_that_leaves_an_idea_without_its_words_is_refused() {
    let served = Served::new();
    let sheet = served.sheet();

    let emptied = served.call(
        "doc_edit",
        json!({ "doc": sheet, "mode": "patch", "old": "> Comprar entradas del concierto de julio\n", "content": "" }),
    );

    assert!(refused(&emptied), "{emptied}");
    assert!(
        said(&emptied).contains("without their words"),
        "{}",
        said(&emptied)
    );
    assert_eq!(served.body(&sheet), SHEET);
}

#[test]
fn many_ideas_jotted_at_once_are_each_named_apart_and_proposed_one_by_one() {
    let served = Served::new();
    let sheet = served.sheet();
    let many: String = (1..=14).map(|n| format!("- Idea número {n}\n")).collect();

    let jotted = served.call(
        "doc_edit",
        json!({ "doc": sheet, "mode": "append", "content": many }),
    );

    assert!(!refused(&jotted), "{jotted}");
    let ideas = tisty_core::brainstorm::ideas_on(&served.body(&sheet));
    assert_eq!(ideas.len(), 17);
    for (at, one) in ideas.iter().enumerate() {
        assert!(
            ideas[at + 1..]
                .iter()
                .all(|other| other.heading != one.heading),
            "{} heads two ideas",
            one.heading
        );
    }
    let made = served.call(
        "task_create",
        json!({ "for": "agent", "title": "La última idea", "source": format!("{sheet}#{}", ideas[16].heading) }),
    );
    assert!(made["structuredContent"]["from_idea"].is_string(), "{made}");
    assert_eq!(
        tisty_core::brainstorm::ideas_on(&served.body(&sheet)).len(),
        16
    );
}

#[test]
fn sorting_ideas_names_the_sheet_and_changes_nothing_until_the_person_says() {
    let served = Served::new();
    let sheet = served.sheet();
    let said = served.ask(
        "prompts/get",
        json!({ "name": "sort_ideas", "arguments": {} }),
    );
    let text = said["messages"][0]["content"]["text"].as_str().unwrap();

    assert!(
        text.contains(&format!("\"Lluvia de ideas\" [{sheet}]")),
        "{text}"
    );
    assert!(text.contains("Change nothing until I say which"), "{text}");
    assert_eq!(served.body(&sheet), SHEET);
}

#[test]
fn a_sheet_written_on_windows_still_keeps_every_idea() {
    let served = Served::new();
    let sheet = served.person().writes_doc(&SHEET.replace('\n', "\r\n"));

    let cut = served.call(
        "doc_edit",
        json!({
            "doc": sheet,
            "mode": "patch",
            "old": "> [!IDEA] 2026-06-14 08:12 · pink\n> Comprar entradas del concierto de julio\n\n",
            "content": "",
        }),
    );

    assert!(refused(&cut), "{cut}");
    assert_eq!(served.body(&sheet), SHEET.replace('\n', "\r\n"));
}

#[test]
fn nothing_but_ideas_is_added_to_the_sheet_and_it_never_holds_a_page() {
    let served = Served::new();
    let sheet = served.sheet();
    let loose = served.home.path().join("plano.png");
    std::fs::write(&loose, b"\x89PNG\r\n\x1a\nthe drawing").unwrap();
    let other = served
        .person()
        .writes_doc("# Casa\n\nArreglos pendientes.\n");

    let attached = served.call(
        "file_transfer",
        json!({ "action": "attach", "doc": sheet, "path": loose.to_string_lossy() }),
    );
    let hung = served.call(
        "doc_organize",
        json!({ "action": "add_page", "docs": [other], "parent": sheet }),
    );
    let hanging = served.call(
        "doc_organize",
        json!({ "action": "add_page", "docs": [sheet], "parent": other }),
    );
    let written = served.call(
        "doc_create",
        json!({ "body": "# Un anexo\n\nAlgo largo.\n", "page_of": sheet }),
    );

    for one in [&attached, &hung, &hanging, &written] {
        assert!(refused(one), "{one}");
        assert!(said(one).contains("Ideas"), "{}", said(one));
    }
    assert_eq!(served.body(&sheet), SHEET);
}

#[test]
fn going_back_over_the_persons_new_ideas_is_refused() {
    let served = Served::new();
    let sheet = served.sheet();
    let reworded = served.call(
        "doc_edit",
        json!({ "doc": sheet, "mode": "patch", "old": "Probar pan con masa madre", "content": "Probar pan de masa madre" }),
    );
    let now = served.body(&sheet);
    served.person().saves_doc(
        &sheet,
        &format!("{now}\n> [!IDEA] 2026-11-12 11:00 · blue\n> Llamar al vet\n"),
    );

    let back = served.call(
        "doc_edit",
        json!({ "doc": sheet, "mode": "restore", "even_if_more": true }),
    );

    assert!(!refused(&reworded), "{reworded}");
    assert!(refused(&back), "{back}");
    assert!(served.body(&sheet).contains("Llamar al vet"));
}

#[test]
fn an_idea_may_open_with_a_tag() {
    let served = Served::new();
    let sheet = served.sheet();

    let jotted = served.call(
        "doc_edit",
        json!({ "doc": sheet, "mode": "append", "content": "#casa pintar la reja" }),
    );

    assert!(!refused(&jotted), "{jotted}");
    let ideas = tisty_core::brainstorm::ideas_on(&served.body(&sheet));
    assert_eq!(ideas.last().unwrap().text, "#casa pintar la reja");
}

#[test]
fn a_second_sheet_is_guarded_and_its_ideas_are_marked_like_the_first() {
    let served = Served::new();
    served.sheet();
    let second = served.person().writes_doc(
        "---\nbrainstorm: on\n---\n\n# Ideas del trabajo\n\n> [!IDEA] 2026-11-10 10:00 · lime\n> Revisar la factura\n",
    );

    let whole = served.call(
        "doc_annotate",
        json!({ "action": "flag", "docs": [second], "reason": "scratch", "body": "viejo" }),
    );
    let one = served.call(
        "doc_annotate",
        json!({
            "action": "flag",
            "docs": [format!("{second}#2026-11-10 10:00 · lime")],
            "reason": "obsolete",
            "body": "Ya se pagó.",
        }),
    );

    assert!(refused(&whole), "{whole}");
    assert!(!refused(&one), "{one}");
    assert_eq!(served.marks(&second).len(), 1);
}

#[test]
fn an_idea_quoted_on_a_tasks_page_leaves_the_sheet_too() {
    let served = Served::new();
    let sheet = served.sheet();
    let task = served.call(
        "task_create",
        json!({ "for": "agent", "title": "Arreglar la casa" }),
    )["structuredContent"]["id"]
        .as_str()
        .unwrap()
        .to_string();

    let filed = served.call(
        "doc_edit",
        json!({
            "doc": task,
            "mode": "append",
            "content": "> [!IDEA] 2026-09-03 18:05 · teal · right\n> Pedir presupuesto para arreglar el techo",
        }),
    );

    assert!(!refused(&filed), "{filed}");
    assert_eq!(
        filed["structuredContent"]["idea_filed"],
        json!(true),
        "{filed}"
    );
    let left = tisty_core::brainstorm::ideas_on(&served.body(&sheet));
    assert!(left.iter().all(|one| one.heading != ROOF));
}

#[test]
fn a_dated_sticky_note_that_names_no_idea_is_added_as_it_is() {
    let served = Served::new();
    let sheet = served.sheet();
    let house = served
        .person()
        .writes_doc("# Casa\n\nArreglos pendientes.\n");

    let stuck = served.call(
        "doc_edit",
        json!({
            "doc": house,
            "mode": "append",
            "content": "> [!IDEA] 2026-11-20 · green\n> Pintar la reja antes del invierno",
        }),
    );

    assert!(!refused(&stuck), "{stuck}");
    assert_ne!(
        stuck["structuredContent"]["idea_filed"],
        json!(true),
        "{stuck}"
    );
    assert!(!said(&stuck).contains("still holds"), "{stuck}");
    assert!(
        served
            .body(&house)
            .contains("> Pintar la reja antes del invierno")
    );
    assert_eq!(served.body(&sheet), SHEET);
}

#[test]
fn an_idea_named_with_its_callout_marker_is_still_found() {
    let served = Served::new();
    let sheet = served.sheet();

    let marked = served.call(
        "doc_annotate",
        json!({
            "action": "flag",
            "docs": [format!("{sheet}#> [!IDEA] {CONCERT}")],
            "reason": "obsolete",
            "body": "El concierto ya pasó.",
        }),
    );

    assert!(!refused(&marked), "{marked}");
    assert_eq!(served.marks(&sheet).len(), 1);
}

#[test]
fn a_filing_note_that_quotes_no_idea_says_the_sheet_still_holds_it() {
    let served = Served::new();
    let sheet = served.sheet();
    let house = served
        .person()
        .writes_doc("# Casa\n\nArreglos pendientes.\n");

    let reworded = served.call(
        "doc_edit",
        json!({
            "doc": house,
            "mode": "append",
            "content": "> [!IDEA] 2026-09-03 18:05 · teal · right\n> Pedir presupuesto del techo",
        }),
    );
    let with_more = served.call(
        "doc_edit",
        json!({
            "doc": house,
            "mode": "append",
            "content": "> [!IDEA] 2026-11-12 09:40 · yellow · right\n> Probar pan con masa madre\n\nEl sábado.",
        }),
    );

    for one in [&reworded, &with_more] {
        assert!(!refused(one), "{one}");
        assert_eq!(
            one["structuredContent"]["idea_filed"],
            json!(false),
            "{one}"
        );
        assert!(said(one).contains("still holds it"), "{one}");
    }
    assert_eq!(served.body(&sheet), SHEET);
}

#[test]
fn a_filing_note_split_over_other_lines_still_takes_its_idea_off() {
    let served = Served::new();
    let sheet = served.sheet();
    let house = served
        .person()
        .writes_doc("# Casa\n\nArreglos pendientes.\n");

    let filed = served.call(
        "doc_edit",
        json!({
            "doc": house,
            "mode": "append",
            "content": "> [!IDEA] 2026-09-03 18:05 · teal · right\n> Pedir presupuesto\n> para arreglar el techo",
        }),
    );

    assert_eq!(
        filed["structuredContent"]["idea_filed"],
        json!(true),
        "{filed}"
    );
    let left = tisty_core::brainstorm::ideas_on(&served.body(&sheet));
    assert!(left.iter().all(|one| one.heading != ROOF));
}

#[test]
fn a_task_from_a_heading_no_idea_carries_says_the_idea_still_waits() {
    let served = Served::new();
    let sheet = served.sheet();

    let made = served.call(
        "task_create",
        json!({ "for": "agent", "title": "Pedir presupuesto para el techo",
            "source": format!("{sheet}#2026-09-03 18:06 · teal"),
        }),
    );

    assert!(!refused(&made), "{made}");
    assert!(
        made["structuredContent"].get("from_idea").is_none(),
        "{made}"
    );
    assert!(said(&made).contains("still waits there"), "{made}");
    assert_eq!(served.body(&sheet), SHEET);
}

#[test]
fn brainstorm_goes_in_no_folder_no_languages_and_is_never_archived() {
    let served = Served::new();
    let sheet = served.sheet();
    served.call(
        "doc_organize",
        json!({ "action": "create_folder", "name": "Casa" }),
    );
    let notes = served
        .person()
        .writes_doc("---\nlang: es\n---\n\n# Notas\n\nAlgo.\n");

    let away = served.call(
        "doc_annotate",
        json!({ "action": "archive", "docs": [sheet] }),
    );
    let filed = served.call(
        "doc_organize",
        json!({ "action": "file", "docs": [sheet], "folder": "Casa" }),
    );
    let joined = served.call(
        "doc_organize",
        json!({ "action": "link_translation", "docs": [sheet], "parent": notes, "lang": "en" }),
    );

    for one in [&away, &filed, &joined] {
        assert!(refused(one), "{one}");
        assert!(said(one).contains("is Ideas"), "{one}");
    }
    let state = served.person().state();
    let kept = state.docs.values().find(|one| one.file == sheet).unwrap();
    assert!(!kept.archived && kept.folder.is_none());
}

#[test]
fn a_source_with_a_hash_that_is_no_idea_files_as_ever() {
    let served = Served::new();
    let sheet = served.sheet();

    let made = served.call(
        "task_create",
        json!({ "for": "agent", "title": "Contestar a la vecina", "source": "sereno#1" }),
    );

    assert!(!refused(&made), "{made}");
    assert!(
        made["structuredContent"].get("from_idea").is_none(),
        "{made}"
    );
    assert_eq!(served.body(&sheet), SHEET);
}

#[test]
fn an_empty_sheet_is_still_named_and_a_new_one_is_not_sent_to_a_folder() {
    let served = Served::new();
    let made = served.call(
        "doc_create",
        json!({ "body": "---\nview: notes\nbrainstorm: on\n---\n\n# Lluvia de ideas\n" }),
    );
    assert!(!refused(&made), "{made}");
    assert!(!said(&made).contains("folder"), "{}", said(&made));

    let caught = served.call("workspace_resume", json!({}));

    let glance = &caught["structuredContent"]["ideas"];
    assert_eq!(glance["ideas"], json!(0), "{caught}");
    assert!(
        said(&caught).contains("holds no idea now"),
        "{}",
        said(&caught)
    );

    let second = served.call(
        "doc_create",
        json!({ "body": "---\nview: notes\nbrainstorm: on\n---\n\n# Otra lluvia\n" }),
    );
    assert!(refused(&second), "{second}");
    assert!(said(&second).contains("already"), "{}", said(&second));
}

#[test]
fn a_document_is_never_turned_into_a_sheet_by_a_write() {
    let served = Served::new();
    let doc = served
        .person()
        .writes_doc("---\nview: notes\n---\n\n# Notas sueltas\n\nUna línea.\n");

    let turned = served.call(
        "doc_edit",
        json!({ "doc": doc, "mode": "patch", "old": "view: notes", "content": "view: notes\nbrainstorm: on" }),
    );

    assert!(refused(&turned), "{turned}");
    assert!(said(&turned).contains("made new"), "{}", said(&turned));
    assert!(!served.body(&doc).contains("brainstorm"));
}

#[test]
fn a_marked_idea_keeps_its_words_until_the_person_takes_the_mark() {
    let served = Served::new();
    let sheet = served.sheet();
    served.call(
        "doc_annotate",
        json!({ "action": "flag", "docs": [format!("{sheet}#{CONCERT}")], "reason": "obsolete", "body": "Ya pasó." }),
    );

    let reworded = served.call(
        "doc_edit",
        json!({ "doc": sheet, "mode": "patch", "old": "Comprar entradas del concierto de julio", "content": "Comprar entradas" }),
    );

    assert!(refused(&reworded), "{reworded}");
    assert!(said(&reworded).contains("mark"), "{}", said(&reworded));
    assert_eq!(served.body(&sheet), SHEET);
}

#[test]
fn an_idea_turned_into_a_part_leaves_the_sheet_too() {
    let served = Served::new();
    let sheet = served.sheet();

    let made = served.call(
        "task_create",
        json!({ "for": "agent", "title": "Arreglar la casa",
            "parts": [{ "title": "Presupuesto del techo", "source": format!("{sheet}#{ROOF}") }]
        }),
    );

    assert!(!refused(&made), "{made}");
    assert_eq!(
        made["structuredContent"]["parts_from_ideas"],
        json!(1),
        "{made}"
    );
    assert!(
        said(&made).contains("For its part \"Presupuesto del techo\""),
        "{}",
        said(&made)
    );
    let left = tisty_core::brainstorm::ideas_on(&served.body(&sheet));
    assert!(left.iter().all(|one| one.heading != ROOF));
}

#[test]
fn a_new_idea_never_takes_the_heading_of_one_already_made_a_task() {
    let served = Served::new();
    let sheet = served.sheet();
    let jotted = served.call(
        "doc_edit",
        json!({ "doc": sheet, "mode": "append", "content": "Primera" }),
    );
    assert!(!refused(&jotted), "{jotted}");
    let first = tisty_core::brainstorm::ideas_on(&served.body(&sheet))
        .pop()
        .unwrap();
    served.call(
        "task_create",
        json!({ "for": "agent", "title": "Primera", "source": format!("{sheet}#{}", first.heading) }),
    );

    let many: String = (1..=12).map(|n| format!("- Otra {n}\n")).collect();
    served.call(
        "doc_edit",
        json!({ "doc": sheet, "mode": "append", "content": many }),
    );

    let heads: Vec<String> = tisty_core::brainstorm::ideas_on(&served.body(&sheet))
        .into_iter()
        .map(|one| one.heading)
        .collect();
    assert!(!heads.contains(&first.heading), "{heads:?}");
}

#[test]
fn a_line_that_introduces_a_list_is_no_idea() {
    let served = Served::new();
    let sheet = served.sheet();

    let jotted = served.call(
        "doc_edit",
        json!({ "doc": sheet, "mode": "append", "content": "Ideas para el finde:\n- Ir al cerro\n- Hacer pan\n\nOtra más:\n\n- Llamar a Ana" }),
    );

    assert!(!refused(&jotted), "{jotted}");
    let ideas = tisty_core::brainstorm::ideas_on(&served.body(&sheet));
    let texts: Vec<&str> = ideas[3..].iter().map(|one| one.text.as_str()).collect();
    assert_eq!(texts, ["Ir al cerro", "Hacer pan", "Llamar a Ana"]);
}

#[test]
fn a_long_sheet_is_read_one_whole_idea_at_a_time() {
    let served = Served::new();
    let sheet = served.sheet();
    for round in 0..4 {
        let many: String = (1..=50)
            .map(|n| format!("- Idea {round}-{n} con algunas palabras más para que pese algo\n"))
            .collect();
        served.call(
            "doc_edit",
            json!({ "doc": sheet, "mode": "append", "content": many }),
        );
    }

    let read = served.call("workspace_read", json!({ "doc": sheet }));

    let next = read["structuredContent"]["next"].as_u64().unwrap() as usize;
    let body = served.body(&sheet);
    let after = body.lines().nth(next - 1).unwrap_or_default();
    assert!(
        after.trim().is_empty(),
        "the part stops inside an idea, before {after:?}"
    );
}

#[test]
fn going_back_on_the_sheet_never_brings_back_an_idea_made_a_task() {
    let served = Served::new();
    let sheet = served.sheet();
    served.call(
        "task_create",
        json!({ "for": "agent", "title": "Presupuesto del techo", "source": format!("{sheet}#{ROOF}") }),
    );

    let back = served.call(
        "doc_edit",
        json!({ "doc": sheet, "mode": "restore", "even_if_more": true }),
    );

    assert!(refused(&back), "{back}");
    assert!(said(&back).contains("left for a task"), "{}", said(&back));
}

#[test]
fn an_idea_named_with_its_marker_is_marked_all_the_same() {
    let served = Served::new();
    let sheet = served.sheet();

    let marked = served.call(
        "doc_annotate",
        json!({ "action": "flag", "docs": [format!("{sheet}#[!IDEA] {CONCERT}")], "reason": "obsolete", "body": "Ya pasó." }),
    );

    assert!(!refused(&marked), "{marked}");
    assert_eq!(served.marks(&sheet).len(), 1);
}

#[test]
fn an_idea_that_ends_in_a_colon_is_still_an_idea() {
    let served = Served::new();
    let sheet = served.sheet();

    let jotted = served.call(
        "doc_edit",
        json!({ "doc": sheet, "mode": "append", "content": "Nombres para el perro:\n\n- Revisar el auto:\n  frenos y aceite\n- Llamar al taller" }),
    );

    assert!(!refused(&jotted), "{jotted}");
    let ideas = tisty_core::brainstorm::ideas_on(&served.body(&sheet));
    let texts: Vec<&str> = ideas[3..].iter().map(|one| one.text.as_str()).collect();
    assert_eq!(
        texts,
        [
            "Nombres para el perro:",
            "- Revisar el auto:\nfrenos y aceite\n- Llamar al taller"
        ]
    );
}

#[test]
fn several_filings_say_which_one_the_person_put_out_of_sight() {
    let served = Served::new();
    let filed = served.call(
        "task_create",
        json!({ "for": "agent", "title": "Regalo sorpresa", "source": "mail:7" }),
    );
    let id = filed["structuredContent"]["id"]
        .as_str()
        .unwrap()
        .to_string();
    served.person().hides(id.parse().unwrap());

    let batch = served.call(
        "task_create",
        json!({ "tasks": [{ "for": "agent", "title": "Otra vez", "source": "mail:7" }, { "for": "agent", "title": "Nueva" }] }),
    );

    assert!(
        said(&batch).contains("put out of sight"),
        "{}",
        said(&batch)
    );
    assert!(!batch.to_string().contains("Regalo sorpresa"), "{batch}");
}

#[test]
fn ideas_keep_their_words_whatever_marks_they_came_with() {
    let served = Served::new();
    let sheet = served.sheet();

    served.call(
        "doc_edit",
        json!({ "doc": sheet, "mode": "append", "content": "1984. Releerlo este año\n\n- [x] Llamar al vet\n- > Un pensamiento" }),
    );

    let ideas = tisty_core::brainstorm::ideas_on(&served.body(&sheet));
    let texts: Vec<&str> = ideas[3..].iter().map(|one| one.text.as_str()).collect();
    assert_eq!(
        texts,
        ["1984. Releerlo este año", "Llamar al vet", "Un pensamiento"]
    );
}

#[test]
fn an_idea_is_never_a_duplicate_of_itself_however_it_is_named() {
    let served = Served::new();
    let sheet = served.sheet();

    let marked = served.call(
        "doc_annotate",
        json!({
            "action": "flag",
            "docs": [format!("{sheet}#{CONCERT}")],
            "reason": "duplicate_of",
            "instead": format!("{sheet}#[!IDEA] {CONCERT}"),
            "body": "x"
        }),
    );

    assert!(refused(&marked), "{marked}");
    assert!(
        said(&marked).contains("the one that stays"),
        "{}",
        said(&marked)
    );
}

#[test]
fn going_back_on_the_sheet_never_brings_back_an_idea_filed_in_a_document() {
    let served = Served::new();
    let sheet = served.sheet();
    let garden = served.person().writes_doc("# Jardín\n\nPlantas.\n");
    served.call(
        "doc_edit",
        json!({ "doc": garden, "mode": "append", "content": format!("> [!IDEA] {ROOF} · right\n> Pedir presupuesto para arreglar el techo") }),
    );

    let back = served.call(
        "doc_edit",
        json!({ "doc": sheet, "mode": "restore", "even_if_more": true }),
    );

    assert!(refused(&back), "{back}");
    assert!(
        said(&back).contains("left for a task, a document"),
        "{}",
        said(&back)
    );
}

#[test]
fn rules_travel_once() {
    let served = Served::new();

    let rules = served.call(
        "workspace_help",
        json!({ "kind": "rules", "topic": "tasks/whole" }),
    );

    assert!(rules.get("structuredContent").is_none(), "{rules}");
    assert!(said(&rules).contains("## Write it to be read"));
}

#[test]
fn the_ideas_guide_names_the_route_that_makes_a_sheet_catch_up_names() {
    let served = Served::new();
    let rules = served.call(
        "workspace_help",
        json!({ "kind": "rules", "topic": "ideas" }),
    );
    let guide = said(&rules);
    assert!(guide.contains("`doc: \"Ideas\"`"), "{guide}");
    assert!(guide.contains("`doc_create`"), "{guide}");

    let made = append_idea(&served, "Ideas", "una idea");

    assert!(!refused(&made), "{made}");
    let caught = served.call("workspace_resume", json!({}));
    let glance = &caught["structuredContent"]["ideas"];
    assert_eq!(glance["title"], json!("Ideas"), "{caught}");
    assert_eq!(glance["ideas"], json!(1), "{caught}");
}

impl Served {
    fn sheets(&self) -> Vec<String> {
        let state = self.person().state();
        let mut files: Vec<String> = state
            .docs
            .values()
            .filter(|one| self.body(&one.file).contains("brainstorm: on"))
            .map(|one| one.file.clone())
            .collect();
        files.sort();
        files
    }

    fn docs_made(&self) -> usize {
        self.person().state().docs.len()
    }

    fn folder_of(&self, file: &str) -> Option<tisty_core::model::FolderId> {
        let state = self.person().state();
        state
            .docs
            .values()
            .find(|one| one.file == file)
            .unwrap()
            .folder
    }
}

fn append_idea(served: &Served, to: &str, content: &str) -> Value {
    served.call(
        "doc_edit",
        json!({ "doc": to, "mode": "append", "content": content }),
    )
}

#[test]
fn the_first_idea_to_ideas_makes_the_sheet_and_the_next_lands_on_it() {
    let served = Served::new();
    assert_eq!(served.docs_made(), 0);

    let first = append_idea(&served, "Ideas", "una idea");

    assert!(!refused(&first), "{first}");
    assert!(
        said(&first).starts_with("Made the person's Ideas sheet"),
        "{}",
        said(&first)
    );
    assert_eq!(first["structuredContent"]["made"], json!(true), "{first}");
    assert_eq!(served.docs_made(), 1);
    let sheets = served.sheets();
    assert_eq!(sheets.len(), 1);
    assert_eq!(served.folder_of(&sheets[0]), None);
    let ideas = tisty_core::brainstorm::ideas_on(&served.body(&sheets[0]));
    assert_eq!(ideas.len(), 1);
    assert_eq!(ideas[0].text, "una idea");

    let second = append_idea(&served, "Ideas", "otra idea");

    assert!(!refused(&second), "{second}");
    assert!(!said(&second).contains("Made"), "{}", said(&second));
    assert_eq!(served.docs_made(), 1);
    assert_eq!(served.sheets(), sheets);
    assert_eq!(
        tisty_core::brainstorm::ideas_on(&served.body(&sheets[0])).len(),
        2
    );
}

#[test]
fn jotting_on_ideas_hands_back_the_sheet_s_title_and_a_link_for_the_person() {
    let served = Served::new();

    let first = append_idea(&served, "Ideas", "una idea");

    assert!(!refused(&first), "{first}");
    let shown = &first["structuredContent"];
    assert_eq!(shown["made"], json!(true), "{first}");
    let doc = shown["doc"].as_str().unwrap();
    let link = shown["link_for_the_person"].as_str().unwrap();
    assert!(!shown["title"].as_str().unwrap().is_empty(), "{first}");
    assert!(link.starts_with('['), "{link}");
    assert!(link.contains("tisty://doc"), "{link}");
    assert!(link.ends_with(&format!("?id={doc})")), "{link}");
    assert!(
        said(&first).contains(&format!("To show the person: {link}")),
        "{}",
        said(&first)
    );

    let second = append_idea(&served, "Ideas", "otra idea");

    assert!(!refused(&second), "{second}");
    let shown = &second["structuredContent"];
    assert_eq!(shown["doc"].as_str().unwrap(), doc, "{second}");
    assert!(shown.get("made").is_none(), "{second}");
    let link = shown["link_for_the_person"].as_str().unwrap();
    assert!(!shown["title"].as_str().unwrap().is_empty(), "{second}");
    assert!(link.starts_with('['), "{link}");
    assert!(link.contains("tisty://doc"), "{link}");
    assert!(link.ends_with(&format!("?id={doc})")), "{link}");
    assert!(
        said(&second).contains(&format!("To show the person: {link}")),
        "{}",
        said(&second)
    );
}

#[test]
fn ideas_reaches_a_sheet_whatever_its_title() {
    let served = Served::new();
    let made = served.call(
        "doc_create",
        json!({ "body": "---\nview: notes\nbrainstorm: on\n---\n\n# Lluvia de ideas\n" }),
    );
    assert!(!refused(&made), "{made}");
    let sheet = served.sheets().remove(0);

    let read = served.call("workspace_read", json!({ "doc": "Ideas" }));
    let jotted = append_idea(&served, "ideas", "desde el nombre reservado");

    assert!(!refused(&read), "{read}");
    assert_eq!(
        read["structuredContent"]["brainstorm"],
        json!(true),
        "{read}"
    );
    assert!(
        said(&read).contains("as the person's Ideas sheet"),
        "{}",
        said(&read)
    );
    assert!(!refused(&jotted), "{jotted}");
    assert!(
        said(&jotted).contains("as the person's Ideas sheet"),
        "{}",
        said(&jotted)
    );
    assert!(!said(&jotted).contains("Made"), "{}", said(&jotted));
    assert_eq!(served.docs_made(), 1);
    let ideas = tisty_core::brainstorm::ideas_on(&served.body(&sheet));
    assert_eq!(ideas.len(), 1);
    assert_eq!(ideas[0].text, "desde el nombre reservado");
}

#[test]
fn with_no_sheet_nothing_makes_one_but_a_valid_append() {
    let served = Served::new();
    let long = "una idea ".repeat(20);

    let too_long = append_idea(&served, "Ideas", &long);
    let under = served.call(
        "doc_edit",
        json!({ "doc": "Ideas", "mode": "append", "content": "idea", "under": "algo" }),
    );
    let read = served.call("workspace_read", json!({ "doc": "Ideas" }));
    let patched = served.call(
        "doc_edit",
        json!({ "doc": "Ideas", "mode": "patch", "old": "a", "content": "b" }),
    );

    assert!(refused(&too_long), "{too_long}");
    assert!(said(&too_long).contains("140"), "{}", said(&too_long));
    assert!(refused(&under), "{under}");
    assert!(refused(&read), "{read}");
    assert!(
        said(&read).contains("no Ideas sheet yet"),
        "{}",
        said(&read)
    );
    assert!(refused(&patched), "{patched}");
    assert_eq!(served.docs_made(), 0);
}

#[test]
fn a_second_sheet_is_refused_even_when_the_first_was_made_by_an_idea() {
    let served = Served::new();
    append_idea(&served, "Ideas", "una idea");

    let second = served.call(
        "doc_create",
        json!({ "body": "---\nview: notes\nbrainstorm: on\n---\n\n# Otra\n" }),
    );

    assert!(refused(&second), "{second}");
    assert!(said(&second).contains("already"), "{}", said(&second));
    assert_eq!(served.sheets().len(), 1);
}

#[test]
fn catch_up_says_there_is_no_sheet_yet_and_then_the_usual_line() {
    let served = Served::new();

    let before = served.call("workspace_resume", json!({}));

    assert!(
        said(&before).contains("no Ideas sheet yet"),
        "{}",
        said(&before)
    );
    let glance = &before["structuredContent"]["ideas"];
    assert_eq!(glance["doc"], Value::Null, "{before}");
    assert_eq!(glance["ideas"], json!(0));
    assert_eq!(glance["marked"], json!(0));

    append_idea(&served, "Ideas", "una idea");
    let after = served.call("workspace_resume", json!({}));

    assert!(
        !said(&after).contains("no Ideas sheet yet"),
        "{}",
        said(&after)
    );
    assert_eq!(
        after["structuredContent"]["ideas"]["ideas"],
        json!(1),
        "{after}"
    );
    assert!(
        said(&after).contains("`workspace_help` (`kind: \"rules\"`, `topic: \"ideas\"`)"),
        "{}",
        said(&after)
    );
}

#[test]
fn a_regular_document_titled_ideas_is_never_the_sheet() {
    let served = Served::new();
    let regular = served
        .person()
        .writes_doc("# Ideas\n\nCosas que anoté en una reunión.\n");
    let kept = served.body(&regular);

    let read = served.call("workspace_read", json!({ "doc": "Ideas" }));

    assert!(refused(&read), "{read}");
    assert!(said(&read).contains(&regular), "{}", said(&read));
    assert!(
        said(&read).contains("no Ideas sheet yet"),
        "{}",
        said(&read)
    );

    let jotted = append_idea(&served, "Ideas", "una idea");

    assert!(!refused(&jotted), "{jotted}");
    assert!(
        said(&jotted).starts_with("Made the person's Ideas sheet"),
        "{}",
        said(&jotted)
    );
    assert_eq!(served.docs_made(), 2);
    assert_eq!(served.body(&regular), kept);
    let sheets = served.sheets();
    assert_eq!(sheets.len(), 1);
    assert_ne!(sheets[0], regular);

    let again = append_idea(&served, "Ideas", "otra");

    assert!(!refused(&again), "{again}");
    assert_eq!(served.body(&regular), kept);
    assert_eq!(
        tisty_core::brainstorm::ideas_on(&served.body(&sheets[0])).len(),
        2
    );
    let reached = served.call("workspace_read", json!({ "doc": "Ideas" }));
    assert_eq!(
        reached["structuredContent"]["brainstorm"],
        json!(true),
        "{reached}"
    );
}
