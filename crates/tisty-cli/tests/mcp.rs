use std::io::Write;
use std::process::{Command, Stdio};

use tempfile::TempDir;

mod person;
use person::dual;

struct Served {
    home: TempDir,
}

impl Served {
    fn new() -> Self {
        let served = Self {
            home: tempfile::tempdir().unwrap(),
        };
        served.person().begins("algo mio");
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
        command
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
            let mut pipe = child.stdin.take().unwrap();
            for one in said {
                writeln!(pipe, "{one}").unwrap();
            }
        }
        let out = child.wait_with_output().unwrap();
        assert!(
            out.stderr.is_empty(),
            "stderr: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8_lossy(&out.stdout)
            .lines()
            .filter(|line| !line.trim().is_empty())
            .map(|line| serde_json::from_str(line).expect(line))
            .collect()
    }

    fn call(&self, name: &str, args: serde_json::Value) -> serde_json::Value {
        let asked = serde_json::json!({
            "jsonrpc": "2.0", "id": 1, "method": "tools/call",
            "params": { "name": name, "arguments": args },
        })
        .to_string();
        self.talk(&[&asked]).remove(0)
    }
}

#[test]
fn nothing_can_be_filed_until_a_person_turns_an_agent_on() {
    let served = Served::new();

    let said = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "not yet" }),
    );
    assert_eq!(said["result"]["isError"], true);
    assert!(
        said["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("no agent is registered"),
        "{said}"
    );
    assert!(!served.person().open().contains("not yet"));
}

#[test]
fn a_hand_turned_away_leaves_its_knock_for_the_window() {
    let served = Served::new();
    let knocked = served.home.path().join("config/private/knocked.json");
    let greeted = serde_json::json!({
        "jsonrpc": "2.0", "id": 1, "method": "initialize",
        "params": { "protocolVersion": "2025-06-18", "capabilities": {},
                    "clientInfo": { "name": "claude-code", "version": "1" } },
    })
    .to_string();
    let asked = serde_json::json!({
        "jsonrpc": "2.0", "id": 2, "method": "tools/call",
        "params": { "name": "task_create", "arguments": { "for": "agent", "title": "not yet" } },
    })
    .to_string();
    assert!(!knocked.exists());

    let said = served.talk(&[&greeted, &asked]);

    assert!(
        said.iter()
            .any(|one| one["id"] == 2 && one["result"]["isError"] == true)
    );
    let left: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&knocked).unwrap()).unwrap();
    assert_eq!(left["by"], "claude-code", "{left}");
    assert!(left["at"].is_string(), "{left}");
}

#[test]
fn a_hand_let_in_leaves_no_knock() {
    let served = Served::new();
    served.person().lets_the_agent_in();

    served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "welcome" }),
    );

    assert!(
        !served
            .home
            .path()
            .join("config/private/knocked.json")
            .exists()
    );
}

#[test]
fn letting_in_again_opens_a_door_the_old_history_took_with_it() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    served.person().takes_the_places_history();

    let shut = served.call("workspace_search", serde_json::json!({}));
    assert_eq!(shut["result"]["isError"], true, "{shut}");

    served.person().lets_the_agent_in();

    let open = served.call("workspace_search", serde_json::json!({}));
    assert_ne!(open["result"]["isError"], true, "{open}");
}

#[test]
fn what_the_agent_files_is_written_by_the_agent_and_not_by_the_person() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "buy pink card stock" }),
    );

    let mine = std::fs::read_to_string(served.home.path().join("config/config.toml")).unwrap();
    let agent = mine
        .lines()
        .find_map(|line| line.strip_prefix("agent_id = "))
        .map(|said| said.trim_matches('"').to_string())
        .expect("the agent has an identity of its own");

    // Counting directories would pass even if it filed under the person's id: registering
    // creates the second directory before anything is filed.
    let wrote = std::fs::read_to_string(
        served
            .home
            .path()
            .join("data/store")
            .join(&agent)
            .join("active.tisty"),
    )
    .expect("the agent's own directory holds what it filed");
    assert!(wrote.contains("buy pink card stock"), "{wrote}");
}

#[test]
fn the_same_source_is_never_filed_twice() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let args = serde_json::json!({ "for": "agent", "title": "card stock", "source": "wa:msg-991" });

    let first = served.call("task_create", args.clone());
    let again = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "same thing, read again", "source": "wa:msg-991" }),
    );

    assert_eq!(first["result"]["structuredContent"]["proposed"], true);
    assert_eq!(again["result"]["structuredContent"]["proposed"], false);
    assert_eq!(
        again["result"]["structuredContent"]["id"],
        first["result"]["structuredContent"]["id"]
    );
    assert!(!served.person().open().contains("read again"));
}

#[test]
fn it_files_into_a_list_that_exists_and_nowhere_else() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    served.person().adds_list("Work");

    let placed = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "somewhere else", "list": "Work" }),
    );
    let made_up = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "nowhere", "list": "A List Nobody Made" }),
    );
    served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "card stock", "tags": ["school"] }),
    );

    assert_eq!(
        placed["result"]["isError"],
        serde_json::Value::Null,
        "{placed}"
    );
    assert_eq!(
        placed["result"]["structuredContent"]["list"], "Work",
        "what it filed into a list comes back saying so: {placed}"
    );
    assert_eq!(
        made_up["result"]["isError"], true,
        "it may choose among the lists that exist, never invent one: {made_up}"
    );
    assert!(!served.person().open().contains("nowhere"));

    let inbox = served.person().inbox();
    assert!(
        inbox.contains("card stock"),
        "without a list it stays here: {inbox}"
    );
    assert!(served.person().open().contains("agent"));
}

#[test]
fn an_assistant_can_ask_how_tisty_writes_a_document_in_either_language() {
    let served = Served::new();
    served.person().lets_the_agent_in();

    let english = served.call("workspace_help", serde_json::json!({ "kind": "markdown" }));
    let text = english["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or("");
    assert!(
        text.contains("- pens:") && text.len() < 3000,
        "left alone it is the index, not the whole guide: {text}"
    );
    assert!(
        english["result"].get("structuredContent").is_none(),
        "{english}"
    );
    assert!(text.contains("https://markdown.tisty.app/"));

    let pens = served.call(
        "workspace_help",
        serde_json::json!({ "kind": "markdown", "topic": "pens" }),
    );
    let pens = pens["result"]["content"][0]["text"].as_str().unwrap_or("");
    assert!(
        pens.starts_with("## ") && pens.contains("=={green}"),
        "{pens}"
    );

    let whole = served.call(
        "workspace_help",
        serde_json::json!({ "kind": "markdown", "topic": "all" }),
    );
    assert!(
        whole["result"]["content"][0]["text"]
            .as_str()
            .unwrap_or("")
            .starts_with("# ")
    );

    let spanish = served.call(
        "workspace_help",
        serde_json::json!({ "kind": "markdown", "lang": "es" }),
    );
    assert!(
        spanish["result"]["content"][0]["text"]
            .as_str()
            .unwrap_or("")
            .contains("https://markdown.tisty.app/es/"),
        "{spanish}"
    );
    assert_ne!(
        spanish["result"]["content"][0]["text"],
        english["result"]["content"][0]["text"]
    );
}

#[test]
fn it_can_read_which_tags_are_already_in_use_and_how_often() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    served.person().captures("cambiar el aceite #auto #casa");
    served.person().captures("pagar el seguro #auto");

    let said = served.call("workspace_search", serde_json::json!({}));
    let told = said["result"]["structuredContent"]["tags"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| {
            (
                one["tag"].as_str().unwrap_or(""),
                one["times"].as_u64().unwrap_or(0),
            )
        })
        .collect::<Vec<_>>();

    assert_eq!(
        told.first(),
        Some(&("auto", 2)),
        "the most used comes first: {said}"
    );
    assert!(told.contains(&("casa", 1)), "{said}");
    assert!(
        said["result"]["content"][0]["text"]
            .as_str()
            .unwrap_or_default()
            .contains("#auto (2)"),
        "{said}"
    );
}

#[test]
fn it_can_read_which_lists_exist_without_being_able_to_make_one() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    served.person().adds_list("Work");
    served.person().adds_list("Home");

    let said = served.call("workspace_search", serde_json::json!({}));
    let named = said["result"]["structuredContent"]["lists"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|one| one["list"].as_str())
        .collect::<Vec<_>>();

    assert!(named.contains(&"Work") && named.contains(&"Home"), "{said}");

    for tried in ["make_list", "list_add", "create_list"] {
        let refused = served.call(tried, serde_json::json!({ "name": "Invented" }));
        assert!(
            refused["result"]["isError"] == true || refused["error"]["code"] == -32602,
            "{tried} must not be a way to make a list: {refused}"
        );
    }
}

#[test]
fn a_date_in_words_is_refused_with_the_shape_it_wanted() {
    let served = Served::new();
    served.person().lets_the_agent_in();

    let said = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "card stock", "deadline": "next monday" }),
    );

    let why = said["result"]["content"][0]["text"].as_str().unwrap();
    assert_eq!(said["result"]["isError"], true);
    assert!(
        why.contains("2026-08-31"),
        "the refusal has to teach: {why}"
    );
    assert!(!served.person().open().contains("card stock"));
}

#[test]
fn the_old_names_of_resume_and_help_still_answer_as_the_new_ones_do() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    served.person().adds_list("Casa");

    let resumed = served.call("workspace_resume", serde_json::json!({}));
    let caught_up = served.call("workspace_catch_up", serde_json::json!({}));
    let (now, before) = (
        &resumed["result"]["structuredContent"],
        &caught_up["result"]["structuredContent"],
    );
    assert_eq!(now["lists"][0], serde_json::json!("Casa"), "{resumed}");
    assert_eq!(now["lists"], before["lists"], "{caught_up}");
    assert_eq!(now["open_by_list"], before["open_by_list"], "{caught_up}");

    let rules = serde_json::json!({ "kind": "rules" });
    let helped = served.call("workspace_help", rules.clone());
    let guided = served.call("workspace_guide", rules);
    assert!(helped["result"].is_object(), "{helped}");
    let (new_text, old_text) = (
        helped["result"]["content"][0]["text"].as_str().unwrap(),
        guided["result"]["content"][0]["text"].as_str().unwrap(),
    );
    assert_eq!(
        old_text,
        format!(
            "{new_text}\n\n`workspace_guide` is now `workspace_help`: call it by the new name."
        )
    );
    assert!(!new_text.contains("is now"), "{new_text}");
    let said = caught_up["result"]["content"][0]["text"].as_str().unwrap();
    assert!(
        said.contains("`workspace_catch_up` is now `workspace_resume`"),
        "{said}"
    );
}

#[test]
fn there_is_no_tool_for_closing_dropping_or_deleting() {
    let served = Served::new();
    served.person().lets_the_agent_in();

    let listed = served.talk(&[r#"{"jsonrpc":"2.0","id":1,"method":"tools/list","params":{}}"#]);
    let names: Vec<&str> = listed[0]["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one["name"].as_str().unwrap())
        .collect();

    assert_eq!(
        names,
        [
            "workspace_resume",
            "workspace_search",
            "workspace_read",
            "workspace_help",
            "task_create",
            "task_update",
            "task_edit_steps",
            "task_note",
            "task_resolve",
            "doc_create",
            "doc_edit",
            "doc_edit_table",
            "doc_organize",
            "doc_annotate",
            "file_transfer"
        ]
    );
    assert_eq!(names.len(), 15);
    assert!(!names.contains(&"workspace_catch_up") && !names.contains(&"workspace_guide"));
    for barred in [
        "done",
        "drop",
        "rm",
        "undo",
        "sync",
        "set",
        "unresolve",
        "still_open",
        "reopen",
        "open_to_agents",
        "hand_over",
    ] {
        let said = served.call(barred, serde_json::json!({}));
        assert_eq!(said["error"]["code"], -32602, "{barred} answered: {said}");
    }
}

fn filed(served: &Served, title: &str) -> String {
    let said = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": title }),
    );
    said["result"]["structuredContent"]["id"]
        .as_str()
        .unwrap()
        .to_string()
}

fn today_there() -> String {
    jiff::Timestamp::now()
        .to_zoned_datetime(jiff::tz::TimeZone::get("America/Santiago").unwrap())
        .strftime("%Y-%m-%d")
        .to_string()
}

#[test]
fn what_it_says_is_done_stays_open_until_the_person_finishes_it() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let id = filed(&served, "pasar biome sobre el front");

    let said = served.call(
        "task_resolve",
        serde_json::json!({ "outcome": "done", "task": id, "body": "npm run lint: 0 errores" }),
    );

    assert_ne!(said["result"]["isError"], true, "{said}");
    assert_eq!(said["result"]["structuredContent"]["open"], true);
    let left = served.person().open();
    assert!(
        left.contains("pasar biome sobre el front"),
        "saying it is done is not closing it: {left}"
    );
}

#[test]
fn saying_it_is_done_leaves_the_account_of_it_on_the_journal() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let id = filed(&served, "sacar la clave de la URL");

    served.call(
        "task_resolve",
        serde_json::json!({ "outcome": "done", "task": id, "body": "responde 401 sin sesión, va en el PR 212" }),
    );

    let read = served.call("workspace_read", serde_json::json!({ "task": id }));
    let whole = read.to_string();
    assert!(whole.contains("responde 401 sin"), "{whole}");
    let spoke = read["result"]["structuredContent"]["said_done"]
        .as_str()
        .unwrap_or_else(|| {
            panic!("an agent that cannot see it already spoke says it again every session: {whole}")
        });
    assert!(
        spoke.starts_with(&today_there()),
        "the mark says when it was made, in the person's own day: {spoke:?}"
    );
}

#[test]
fn it_says_a_task_the_person_wrote_is_done_only_as_a_word() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    served.person().captures("llamar al taller");
    let mine = served.call("workspace_search", serde_json::json!({ "query": "taller" }));
    let id = mine["result"]["structuredContent"]["matches"][0]["id"]
        .as_str()
        .unwrap();

    let said = served.call(
        "task_resolve",
        serde_json::json!({ "outcome": "done", "task": id, "body": "lo di por hecho" }),
    );

    assert!(said["result"]["isError"].is_null(), "{said}");
    assert_eq!(said["result"]["structuredContent"]["open"], true, "{said}");
    assert!(
        served.person().open().contains("llamar al taller"),
        "it stays open until the person takes the word"
    );
}

#[test]
/// What an agent filed is the agents': the person retires one and turns a fresh one on — a
/// new identity, same machine — and the work the old one filed is not left with nobody to
/// speak for it.
fn what_another_agent_identity_filed_is_still_the_agents_to_finish() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let id = filed(&served, "subir el timeout de apigee");

    served.person().shuts_the_agent_out();
    served.person().lets_the_agent_in();

    let said = served.call(
        "task_resolve",
        serde_json::json!({ "outcome": "done", "task": id, "body": "lo dejo por hecho" }),
    );

    assert!(said["result"]["isError"].is_null(), "{said}");
    assert_eq!(said["result"]["structuredContent"]["open"], true);
}

#[test]
fn the_account_of_what_it_did_is_not_optional() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let id = filed(&served, "revisar el icono del MSIX");

    let said = served.call(
        "task_resolve",
        serde_json::json!({ "outcome": "done", "task": id }),
    );

    assert_eq!(said["result"]["isError"], true, "{said}");
    let why = said["result"]["content"][0]["text"].as_str().unwrap();
    assert!(
        why.contains("body"),
        "the refusal names what it wants: {why}"
    );
    let read = served.call("workspace_read", serde_json::json!({ "task": id }));
    assert!(
        !read.to_string().contains("said_done"),
        "a refusal that marked it anyway would be worse than none"
    );
}

#[test]
fn saying_it_twice_is_refused_so_the_journal_does_not_fill_up() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let id = filed(&served, "confirmar el envío a la Store");
    let once = serde_json::json!({ "outcome": "done", "task": id, "body": "la Store lo aceptó el martes" });

    served.call("task_resolve", once.clone());
    let again = served.call("task_resolve", once);

    assert_eq!(again["result"]["isError"], true, "{again}");
    let why = again["result"]["content"][0]["text"].as_str().unwrap();
    assert!(why.contains("already said"), "{why}");
    assert!(why.contains("note"), "it names what to do instead: {why}");
    assert!(
        why.contains(&today_there()),
        "and when it said so, or the agent cannot tell a word from today \
         from one left months ago: {why}"
    );
}

#[test]
fn what_it_has_spoken_for_can_be_told_apart_from_what_it_has_not() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let spoken = filed(&served, "pasar biome sobre el front");
    filed(&served, "corregir los dos IDOR");

    served.call(
        "task_resolve",
        serde_json::json!({ "outcome": "done", "task": spoken, "body": "0 errores" }),
    );

    let waiting = served.call("workspace_search", serde_json::json!({ "said_done": true }));
    let rest = served.call(
        "workspace_search",
        serde_json::json!({ "said_done": false }),
    );
    assert_eq!(waiting["result"]["structuredContent"]["total"], 1);
    assert_eq!(
        waiting["result"]["structuredContent"]["matches"][0]["id"],
        serde_json::json!(spoken)
    );
    assert!(
        rest.to_string().contains("IDOR"),
        "and the ones nobody spoke for are the rest: {rest}"
    );

    let how = waiting["result"]["content"][0]["text"].as_str().unwrap();
    assert!(how.contains("already said done"), "{how}");
    let other = rest["result"]["content"][0]["text"].as_str().unwrap();
    assert!(other.contains("not said done yet"), "{other}");
}

#[test]
fn a_note_reaches_a_task_the_person_wrote() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let found = served.call(
        "workspace_search",
        serde_json::json!({ "query": "algo mio" }),
    );
    let id = found["result"]["structuredContent"]["matches"][0]["id"]
        .as_str()
        .unwrap()
        .to_string();

    let said = served.call(
        "task_note",
        serde_json::json!({ "action": "add", "task": id, "body": "they mentioned this on slack" }),
    );

    assert!(said["result"]["isError"].is_null(), "{said}");
    assert!(
        served.person().card(person::task(&id)).contains("slack"),
        "the journal has to carry it"
    );
}

#[test]
fn what_it_attaches_says_where_it_came_from() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let filed = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "the slack thread" }),
    );
    let id = filed["result"]["structuredContent"]["id"].as_str().unwrap();

    let loose = served.home.path().join("evidence.txt");
    std::fs::write(&loose, "a photo of the card stock").unwrap();
    let said = served.call(
        "file_transfer",
        serde_json::json!({ "action": "attach", "task": id, "path": loose.to_string_lossy() }),
    );

    assert!(said["result"]["isError"].is_null(), "{said}");
    let card = served.person().card(person::task(id));
    assert!(card.contains("evidence.txt"), "{card}");
    assert!(
        card.contains("kept from"),
        "attaching moves a local file into the folder that syncs, so it says which one: {card}"
    );

    let copies: Vec<_> = walked(&served.home.path().join("data/attachments")).collect();
    assert_eq!(copies.len(), 1, "the file is copied, never linked");
}

#[test]
fn where_an_attachment_came_from_is_the_persons_to_read_and_hidden_whole_from_the_agent() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let filed = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "el contrato" }),
    );
    let id = filed["result"]["structuredContent"]["id"]
        .as_str()
        .unwrap()
        .to_string();

    let folder = served
        .home
        .path()
        .join("OneDrive - Una Empresa Muy Larga S.A (x86)")
        .join("Contratos del año pasado");
    std::fs::create_dir_all(&folder).unwrap();
    let loose = folder.join("mi contrato final.txt");
    std::fs::write(&loose, "lo firmado").unwrap();
    let said = served.call(
        "file_transfer",
        serde_json::json!({ "action": "attach", "task": &id, "path": loose.to_string_lossy() }),
    );
    assert!(said["result"]["isError"].is_null(), "{said}");

    let card = served.person().card(person::task(&id));
    assert!(
        card.contains("Una Empresa Muy Larga"),
        "the person reads where their own file came from: {card}"
    );

    let back = served.call("workspace_read", serde_json::json!({ "task": &id }));
    let kept = back["result"]["structuredContent"]["journal"][0]["body"]
        .as_str()
        .unwrap_or_default();
    assert!(
        kept.ends_with("[path]"),
        "the line that names the source ends where the path began: {kept}"
    );
    for disk in ["Empresa", "S.A", "x86", "Contratos del"] {
        assert!(!kept.contains(disk), "{disk} is the person's disk: {kept}");
    }
}

#[test]
fn a_file_kept_in_a_document_is_added_at_its_end() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let doc = wrote_paper(&served, "# Acta\n\nlo que se habló.");

    let loose = served.home.path().join("plano.png");
    std::fs::write(&loose, b"\x89PNG\r\n\x1a\nthe drawing").unwrap();
    let said = served.call(
        "file_transfer",
        serde_json::json!({ "action": "attach", "doc": doc, "path": loose.to_string_lossy(), "label": "el plano" }),
    );

    assert!(said["result"]["isError"].is_null(), "{said}");
    let whole = body_of(&served, &doc);
    assert!(
        whole.starts_with("# Acta\n\nlo que se habló."),
        "what was written stays where it was: {whole}"
    );
    assert!(whole.contains("![el plano](plano-"), "{whole}");
    assert_eq!(
        walked(&served.home.path().join("data/attachments")).count(),
        1,
        "the file is copied into the store, never linked from where it was"
    );
}

#[test]
fn a_task_takes_a_large_file_as_a_document_does() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let filed = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "la charla" }),
    );
    let id = filed["result"]["structuredContent"]["id"]
        .as_str()
        .unwrap()
        .to_string();
    let doc = wrote_paper(&served, "# La charla\n\nlo que se dijo.");

    let heavy = served.home.path().join("charla.mp4");
    let mut bytes = b"    ftypisom".to_vec();
    bytes.resize(27_000_000, 0);
    std::fs::write(&heavy, bytes).unwrap();

    let onto = served.call(
        "file_transfer",
        serde_json::json!({ "action": "attach", "task": id, "path": heavy.to_string_lossy() }),
    );
    assert!(
        onto["result"]["isError"].is_null(),
        "a task's page holds what a document does: {onto}"
    );

    let into = served.call(
        "file_transfer",
        serde_json::json!({ "action": "attach", "doc": doc, "path": heavy.to_string_lossy() }),
    );
    assert!(
        into["result"]["isError"].is_null(),
        "a document takes it too: {into}"
    );
    assert!(body_of(&served, &doc).contains("charla.mp4"));
}

#[test]
fn a_file_goes_to_one_place_and_it_has_to_be_named() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let filed = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "la charla" }),
    );
    let id = filed["result"]["structuredContent"]["id"]
        .as_str()
        .unwrap()
        .to_string();
    let doc = wrote_paper(&served, "# La charla\n\nlo que se dijo.");

    let loose = served.home.path().join("nota.txt");
    std::fs::write(&loose, "lo apuntado a mano").unwrap();

    let both = served.call(
        "file_transfer",
        serde_json::json!({ "action": "attach", "task": id, "doc": doc, "path": loose.to_string_lossy() }),
    );
    assert_eq!(both["result"]["isError"], true, "{both}");

    let neither = served.call(
        "file_transfer",
        serde_json::json!({ "action": "attach", "path": loose.to_string_lossy() }),
    );
    assert_eq!(neither["result"]["isError"], true, "{neither}");

    assert!(
        walked(&served.home.path().join("data/attachments"))
            .next()
            .is_none(),
        "nothing is copied before it is known where it goes"
    );
}

#[test]
fn a_document_already_full_of_files_is_told_so_before_anything_is_copied() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let doc = wrote_paper(&served, "# El álbum\n\nlo que fuimos guardando.");
    let many: String = (0..150)
        .map(|i| format!("![uno {i}](uno-{i:08x}.png)\n\n"))
        .collect();
    // As the window leaves it when a person drops that many in; no tool writes those lines.
    std::fs::write(
        served
            .home
            .path()
            .join("data/docs")
            .join(format!("{doc}.md")),
        format!("# El álbum\n\n{many}"),
    )
    .unwrap();

    let loose = served.home.path().join("una-mas.png");
    std::fs::write(&loose, b"\x89PNG\r\n\x1a\none more").unwrap();
    let said = served.call(
        "file_transfer",
        serde_json::json!({ "action": "attach", "doc": doc, "path": loose.to_string_lossy() }),
    );

    assert_eq!(said["result"]["isError"], true, "{said}");
    assert!(
        walked(&served.home.path().join("data/attachments"))
            .next()
            .is_none(),
        "a document that cannot take it is told so before the file is copied"
    );
}

#[test]
fn a_document_with_no_room_left_refuses_before_the_copy() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let doc = wrote_paper(&served, "# Acta\n\nlo que se dijo.");
    let at = served
        .home
        .path()
        .join("data/docs")
        .join(format!("{doc}.md"));
    let brimming = format!("# Acta\n\n{}", "todo lo hablado. ".repeat(31_990));
    std::fs::write(&at, &brimming).unwrap();

    let loose = served.home.path().join("plano.png");
    std::fs::write(&loose, b"\x89PNG\r\n\x1a\nthe drawing").unwrap();
    let said = served.call(
        "file_transfer",
        serde_json::json!({ "action": "attach", "doc": doc, "path": loose.to_string_lossy() }),
    );

    assert_eq!(said["result"]["isError"], true, "{said}");
    assert_eq!(
        std::fs::read_to_string(&at).unwrap(),
        brimming,
        "the document is left exactly as it was"
    );
    assert!(
        walked(&served.home.path().join("data/attachments"))
            .next()
            .is_none(),
        "nothing is copied for a line that will not fit"
    );
}

#[test]
fn a_folder_takes_an_icon_and_a_colour_and_can_be_told_a_new_one() {
    let served = Served::new();
    served.person().lets_the_agent_in();

    let made = served.call(
        "doc_organize",
        serde_json::json!({ "action": "create_folder", "name": "Condominio", "icon": "home", "color": "teal" }),
    );
    assert!(made["result"]["isError"].is_null(), "{made}");

    let again = served.call(
        "doc_organize",
        serde_json::json!({ "action": "create_folder", "name": "Condominio", "color": "indigo" }),
    );
    assert!(again["result"]["isError"].is_null(), "{again}");
    assert_eq!(again["result"]["structuredContent"]["made"], false);

    let wrong = served.call(
        "doc_organize",
        serde_json::json!({ "action": "create_folder", "name": "Salud", "color": "mauve" }),
    );
    assert_eq!(wrong["result"]["isError"], true, "{wrong}");
    let why = wrong["result"]["content"][0]["text"].as_str().unwrap();
    assert!(why.contains("teal"), "the palette is named for it: {why}");
}

fn walked(at: &std::path::Path) -> Box<dyn Iterator<Item = std::path::PathBuf>> {
    let Ok(entries) = std::fs::read_dir(at) else {
        return Box::new(std::iter::empty());
    };
    Box::new(entries.filter_map(Result::ok).flat_map(|one| {
        let path = one.path();
        if path.is_dir() {
            walked(&path)
        } else {
            Box::new(std::iter::once(path))
        }
    }))
}

#[test]
fn a_misspelt_argument_is_refused_instead_of_dropped() {
    let served = Served::new();
    served.person().lets_the_agent_in();

    let said = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "pay the deposit", "due": "2026-09-01" }),
    );

    let why = said["result"]["content"][0]["text"].as_str().unwrap();
    assert_eq!(said["result"]["isError"], true, "{said}");
    assert!(
        why.contains("deadline"),
        "the refusal names what it does take: {why}"
    );
    assert!(
        !served.person().open().contains("pay the deposit"),
        "a task filed with a field silently dropped is worse than none"
    );
}

#[test]
fn what_the_person_wrote_is_not_reported_as_the_agents() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "what it filed" }),
    );

    let found = served.call(
        "workspace_search",
        serde_json::json!({ "query": "algo mio" }),
    );
    let mine = &found["result"]["structuredContent"]["matches"][0];
    let theirs = served.call(
        "workspace_search",
        serde_json::json!({ "query": "what it filed" }),
    );

    assert_eq!(mine["by_agent"], false, "{mine}");
    assert_eq!(
        theirs["result"]["structuredContent"]["matches"][0]["by_agent"],
        true
    );
}

#[test]
fn the_model_is_told_what_day_it_is_before_being_asked_for_dates() {
    let served = Served::new();

    let said = served.talk(&[r#"{"jsonrpc":"2.0","id":1,"method":"server/discover","params":{}}"#]);
    let taught = said[0]["result"]["instructions"].as_str().unwrap();

    assert!(
        taught.starts_with("Today is ")
            && taught
                .split_once(", 20")
                .is_some_and(|(day, _)| day.len() > 9),
        "it is asked for ISO dates and hears weekdays, so it has to know today's: {taught}"
    );
}

#[test]
fn what_can_be_cached_says_for_how_long_and_by_whom() {
    let served = Served::new();

    // In the served process's zone, not the runner's, and before asking rather than after: either
    // mismatch makes the margin come out negative on a machine that is not the author's.
    let zone = jiff::tz::TimeZone::get("America/Santiago").unwrap();
    let day = jiff::Timestamp::now().to_zoned_datetime(zone);
    let midnight = day.tomorrow().unwrap().start_of_day().unwrap();
    let until = midnight.timestamp().as_millisecond() - day.timestamp().as_millisecond();

    let said = served.talk(&[
        r#"{"jsonrpc":"2.0","id":1,"method":"server/discover","params":{}}"#,
        r#"{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}"#,
    ]);

    for one in &said {
        let result = &one["result"];
        assert_eq!(result["resultType"], "complete");
        let ttl = result["ttlMs"].as_i64();
        assert!(
            ttl.is_some_and(|ms| ms >= 0),
            "a complete result must carry a ttl a client can read: {result}"
        );
        assert!(
            ["public", "private"].contains(&result["cacheScope"].as_str().unwrap_or("")),
            "a complete result must say who may keep it: {result}"
        );
    }

    let left = said[0]["result"]["ttlMs"].as_i64().unwrap();
    assert!(
        left <= until,
        "the instructions name today, so keeping them past midnight would teach the wrong date: {left} vs {until}"
    );
}

#[test]
fn a_note_comes_back_whole_even_when_it_carries_a_link() {
    let served = Served::new();
    served.person().lets_the_agent_in();

    let filed = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "what the audit found" }),
    );
    let id = filed["result"]["structuredContent"]["id"]
        .as_str()
        .unwrap()
        .to_string();

    let wrote = "START [anchor](https://example.com/x) MIDDLE_ONE MIDDLE_TWO END";
    served.call(
        "task_note",
        serde_json::json!({ "action": "add", "task": &id, "body": wrote }),
    );

    let back = served.call("workspace_read", serde_json::json!({ "task": &id }));
    let journal = &back["result"]["structuredContent"]["journal"];
    let kept = journal[0]["body"].as_str().unwrap_or_default();

    for word in ["MIDDLE_ONE", "MIDDLE_TWO", "END"] {
        assert!(
            kept.contains(word),
            "a note that mentions a link keeps the sentence around it; {word} was dropped: {kept}"
        );
    }
}

#[test]
fn a_note_that_names_a_path_is_read_whole_but_the_path() {
    let served = Served::new();
    served.person().lets_the_agent_in();

    let filed = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "a long note" }),
    );
    let id = filed["result"]["structuredContent"]["id"]
        .as_str()
        .unwrap()
        .to_string();

    let wrote = "Starting at **2 GB / 90 DAYS_KEPT**. An old store sits in \
                 C:/Users/someone/OneDrive/Tisty and STAYS_SAID after it, \
                 the way `C:/Users/example/Tisty` shows.";
    served.call(
        "task_note",
        serde_json::json!({ "action": "add", "task": &id, "body": wrote }),
    );

    let back = served.call("workspace_read", serde_json::json!({ "task": &id }));
    let kept = back["result"]["structuredContent"]["journal"][0]["body"]
        .as_str()
        .unwrap_or_default();

    for word in ["DAYS_KEPT", "STAYS_SAID"] {
        assert!(
            kept.contains(word),
            "a note was cut where it named a path, and {word} never reached the agent: {kept}"
        );
    }
    assert!(
        !kept.contains("Users/someone"),
        "the shape of a disk is not the agent's business: {kept}"
    );
    assert!(
        kept.contains("`C:/Users/example/Tisty`"),
        "a path between backticks is an example and reaches the agent as written: {kept}"
    );
}

#[test]
fn a_migrated_note_reads_back_whole_save_the_paths_on_this_disk() {
    let served = Served::new();
    served.person().lets_the_agent_in();

    let filed = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "a migrated note" }),
    );
    let id = filed["result"]["structuredContent"]["id"]
        .as_str()
        .unwrap()
        .to_string();

    let wrote = [
        "Corrí /code-review tres veces y encontró FIRST_KEPT, sin tocar old/new.",
        r"Instalado en C:\Program Files (x86)\Tisty\tisty.exe y SECOND_KEPT después.",
        r"Guardado en C:\Users\someone\OneDrive - Falabella S.A\contrato.pdf y THIRD_KEPT.",
        r#"Lanzado como "C:\Users\someone\My Old Work Files\x.exe" y FOURTH_KEPT."#,
        "```sh",
        "git -C /d/code/github/Tisty push origin main",
        "```",
    ]
    .join("\n");
    served.call(
        "task_note",
        serde_json::json!({ "action": "add", "task": &id, "body": wrote }),
    );

    let back = served.call("workspace_read", serde_json::json!({ "task": &id }));
    let kept = back["result"]["structuredContent"]["journal"][0]["body"]
        .as_str()
        .unwrap_or_default();
    for word in [
        "FIRST_KEPT",
        "old/new",
        "SECOND_KEPT",
        "THIRD_KEPT",
        "FOURTH_KEPT",
        "git -C /d/code/github/Tisty push origin main",
    ] {
        assert!(
            kept.contains(word),
            "{word} never reached the agent: {kept}"
        );
    }
    for disk in [
        "Program Files",
        "Falabella",
        "someone",
        "Old Work",
        "tisty.exe",
    ] {
        assert!(!kept.contains(disk), "{disk} is the person's disk: {kept}");
    }

    let found = served.call(
        "workspace_search",
        serde_json::json!({ "query": "SECOND_KEPT" }),
    );
    let line = found["result"]["structuredContent"]["matches"][0]["line"]
        .as_str()
        .unwrap_or_default();
    assert!(
        line.contains("SECOND_KEPT"),
        "find lost the sentence: {line}"
    );
    assert!(
        !line.contains("Program Files"),
        "find showed the disk: {line}"
    );
    assert!(
        found["result"]["structuredContent"]["unpathed"].is_string(),
        "find says when it hid a path: {found}"
    );
    assert!(
        back["result"]["structuredContent"]["unpathed"].is_string(),
        "read says when it hid a path: {back}"
    );

    let fenced = served.call(
        "workspace_search",
        serde_json::json!({ "query": "origin main" }),
    );
    let said = &fenced["result"]["structuredContent"];
    assert_eq!(
        said["matches"][0]["line"],
        serde_json::json!("git -C /d/code/github/Tisty push origin main"),
        "a line from a fence is an example and is quoted as written: {fenced}"
    );
    assert!(
        said["unpathed"].is_null(),
        "nothing was hidden, so nothing is said: {fenced}"
    );
}

#[test]
fn a_path_from_this_disk_is_still_elided() {
    let served = Served::new();
    served.person().lets_the_agent_in();

    let filed = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "a task with a note" }),
    );
    let id = filed["result"]["structuredContent"]["id"]
        .as_str()
        .unwrap()
        .to_string();

    served.call(
        "task_note",
        serde_json::json!({ "action": "add", "task": &id, "body": "kept at C:/Users/someone/Downloads/x.csv" }),
    );

    let back = served.call("workspace_read", serde_json::json!({ "task": &id }));
    let whole = back["result"]["content"][0]["text"].as_str().unwrap();
    assert!(
        !whole.contains("Users/someone"),
        "the shape of a disk is not the agent's business: {whole}"
    );
}

#[test]
fn an_id_reaches_a_client_that_only_shows_the_text() {
    let served = Served::new();
    served.person().lets_the_agent_in();

    let filed = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "card stock" }),
    );
    let id = filed["result"]["structuredContent"]["id"].as_str().unwrap();

    assert!(
        filed["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains(id),
        "some clients show the model only the text, and without the id it cannot note or attach"
    );
}

#[test]
fn turning_the_agent_off_takes_its_voice_away() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "while it could" }),
    );

    served.person().shuts_the_agent_out();
    let said = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "after it could not" }),
    );

    assert_eq!(said["result"]["isError"], true);
    let left = served.person().open();
    assert!(
        left.contains("while it could"),
        "what it filed stays: {left}"
    );
    assert!(!left.contains("after it could not"), "{left}");
}

#[test]
fn an_agent_may_only_take_files_from_where_a_download_lands() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let filed = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "somewhere to put it" }),
    );
    let id = filed["result"]["structuredContent"]["id"].as_str().unwrap();

    for barred in ["config/config.toml", "data/store"] {
        let said = served.call(
            "file_transfer",
            serde_json::json!({ "action": "attach", "task": id, "path": served.home.path().join(barred) }),
        );
        assert_eq!(
            said["result"]["isError"], true,
            "attachments reach the shared folder, so {barred} is not the agent's to send"
        );
    }

    let allowed = std::env::temp_dir().join("tisty-test-evidence.txt");
    std::fs::write(&allowed, "a photo from the chat").unwrap();
    let said = served.call(
        "file_transfer",
        serde_json::json!({ "action": "attach", "task": id, "path": allowed.to_string_lossy() }),
    );
    assert!(
        said["result"]["isError"].is_null(),
        "what it downloaded is exactly what it should be able to keep: {said}"
    );
    let _ = std::fs::remove_file(&allowed);
}

#[test]
fn two_callers_racing_on_one_source_file_it_once() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let call = serde_json::json!({
        "jsonrpc": "2.0", "id": 1, "method": "tools/call",
        "params": { "name": "task_create", "arguments": { "for": "agent", "title": "call the bank", "source": "wa:msg-991"
        }},
    })
    .to_string();

    let racing: Vec<_> = (0..8)
        .map(|_| {
            let mut child = served
                .command()
                .arg("mcp")
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .unwrap();
            writeln!(child.stdin.take().unwrap(), "{call}").unwrap();
            child
        })
        .collect();
    for one in racing {
        let _ = one.wait_with_output().unwrap();
    }

    let listed = served.person().open();
    assert_eq!(
        listed.matches("call the bank").count(),
        1,
        "reading a message twice must not file it twice, however many ask at once: {listed}"
    );
}

#[test]
fn a_line_that_is_not_json_does_not_take_the_session_with_it() {
    let served = Served::new();

    let said = served.talk(&[
        "this is not json at all",
        r#"{"jsonrpc":"2.0","id":2,"method":"ping","params":{}}"#,
    ]);

    assert_eq!(
        said.len(),
        2,
        "the good request behind it still gets an answer"
    );
    assert_eq!(said[0]["error"]["code"], -32700);
    assert!(said[1]["result"].is_object());
}

#[test]
fn a_method_nobody_here_speaks_says_so_and_carries_on() {
    let served = Served::new();

    let said = served.talk(&[
        r#"{"jsonrpc":"2.0","id":1,"method":"completion/complete","params":{}}"#,
        r#"{"jsonrpc":"2.0","id":2,"method":"ping","params":{}}"#,
    ]);

    assert_eq!(said[0]["error"]["code"], -32601);
    assert!(said[1]["result"].is_object());
}

#[test]
fn a_title_that_would_outlive_its_worth_is_refused() {
    let served = Served::new();
    served.person().lets_the_agent_in();

    let huge = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "x".repeat(10_000) }),
    );
    let sneaky = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "innocent\u{1b}[2K\u{1b}[1ANOT WHAT IT SAYS" }),
    );

    assert_eq!(
        huge["result"]["isError"], true,
        "an append-only log rereads it forever"
    );
    assert_eq!(
        sneaky["result"]["isError"], true,
        "control characters would let a title rewrite the terminal it is printed on"
    );
    assert_eq!(served.person().open().matches('\u{1b}').count(), 0);
}

#[test]
fn reading_one_task_gives_the_journal_that_searching_leaves_out() {
    let served = Served::new();
    let person = served.person();
    let mine = person.id_of("algo mio");
    person.describes(mine, "what the thread said");
    person.notes(mine, "support promised to reply");
    person.adds_step(mine, "gather the screenshots");
    served.person().lets_the_agent_in();

    let found = served.call(
        "workspace_search",
        serde_json::json!({ "query": "algo mio" }),
    );
    let hit = &found["result"]["structuredContent"]["matches"][0];
    let id = hit["id"].as_str().unwrap();
    let whole = served.call("workspace_read", serde_json::json!({ "task": id }));
    let held = &whole["result"]["structuredContent"];

    assert!(
        hit.get("journal").is_none(),
        "searching stays a summary; a list of twenty would drag every journal with it"
    );
    assert_eq!(held["journal"][0]["body"], "support promised to reply");
    assert_eq!(held["description"], "what the thread said");
    assert_eq!(held["steps"][0]["text"], "gather the screenshots");
    assert!(
        whole["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("support promised to reply"),
        "a client that shows only the text has to see it too"
    );
}

#[test]
fn reading_a_task_that_is_not_there_says_where_to_look() {
    let served = Served::new();
    served.person().lets_the_agent_in();

    let said = served.call(
        "workspace_read",
        serde_json::json!({ "task": "01M14RFT9ECC2B6E4CX4P59XPH" }),
    );

    assert_eq!(said["result"]["isError"], true);
    assert!(
        said["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("workspace_search"),
        "the refusal points at the next move"
    );
}

#[test]
fn a_document_it_writes_can_be_read_back_and_creates_no_task() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let before = served.person().open();

    let made = served.call(
        "doc_create",
        serde_json::json!({ "body": "# Cartulinas

Rosa y palos de paleta." }),
    );
    let name = made["result"]["structuredContent"]["doc"].as_str().unwrap();
    let back = served.call("workspace_read", serde_json::json!({ "doc": name }));

    assert_eq!(made["result"]["structuredContent"]["title"], "Cartulinas");
    assert!(
        back["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("palos de paleta")
    );
    assert_eq!(
        served.person().open(),
        before,
        "a document is not work to do: writing one files nothing"
    );
}

#[test]
fn a_refusal_names_the_document_by_its_title_and_keeps_the_id_in_brackets() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let made = served.call(
        "doc_create",
        serde_json::json!({ "body": "# Cartulinas

Rosa." }),
    );
    let name = made["result"]["structuredContent"]["doc"].as_str().unwrap();

    let refused = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "patch", "doc": name, "old": "azul", "content": "verde" }),
    );
    let said = refused["result"]["content"][0]["text"].as_str().unwrap();

    assert!(said.contains(&format!("\"Cartulinas\" [{name}]")), "{said}");
    assert!(!said.contains(&format!("\"{name}\"")), "{said}");
}

#[test]
fn a_write_rings_the_open_window_and_a_read_does_not() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let bell = served.home.path().join("cache").join("stirred");

    served.call(
        "workspace_search",
        serde_json::json!({ "mode": "folder", "scope": "either" }),
    );
    assert!(
        !bell.exists(),
        "reading writes nothing the window must catch up with"
    );

    served.call(
        "doc_create",
        serde_json::json!({ "body": "# Cartulinas

Rosa." }),
    );
    assert!(
        bell.exists(),
        "a write tells the window at once, not at its next round"
    );
}

#[test]
fn markdown_from_elsewhere_is_written_in_the_tisty_language_and_the_change_is_told() {
    let served = Served::new();
    served.person().lets_the_agent_in();

    let said = served.call(
        "doc_create",
        serde_json::json!({ "body": "---
title: notes
---

what the thread said <b>loud</b> with ==a pen=={silver}" }),
    );

    assert_ne!(said["result"]["isError"], true, "{said}");
    let turned = said["result"]["structuredContent"]["turned"].to_string();
    assert!(turned.contains("HTML that markdown can say"), "{turned}");
    let text = said["result"]["content"][0]["text"].as_str().unwrap();
    assert!(
        text.contains("`workspace_help` (`kind: \"markdown\"`)"),
        "{text}"
    );
    let doc = said["result"]["structuredContent"]["doc"].as_str().unwrap();
    let back = served.call("workspace_read", serde_json::json!({ "doc": doc }));
    let body = back["result"]["structuredContent"]["body"]
        .as_str()
        .unwrap();
    assert!(
        body.contains("---\n\nwhat the thread said **loud** with ==a pen=="),
        "{body}"
    );

    let noted = served.call(
        "doc_create",
        serde_json::json!({ "body": "a claim[^1]

[^1]: the source" }),
    );
    assert_ne!(noted["result"]["isError"], true, "{noted}");
    assert!(
        noted["result"]["structuredContent"]["turned"].is_null(),
        "{noted}"
    );
}

#[test]
fn a_document_is_never_rewritten_by_an_agent_that_did_not_read_it() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let made = served.call(
        "doc_create",
        serde_json::json!({ "body": "# Kept

as written." }),
    );
    let name = made["result"]["structuredContent"]["doc"].as_str().unwrap();

    for tried in ["write_doc", "edit_doc", "doc_write"] {
        let said = served.call(
            tried,
            serde_json::json!({ "doc": name, "body": "# Kept

something else." }),
        );
        assert!(
            said["result"]["isError"] == true || said["error"]["code"] == -32602,
            "{tried} must not overwrite what is already written: {said}"
        );
    }
    let back = served.call("workspace_read", serde_json::json!({ "doc": name }));
    assert!(
        back["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("as written")
    );
}

#[test]
fn a_document_is_written_again_whole_by_whoever_read_it_last() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let made = served.call(
        "doc_create",
        serde_json::json!({ "body": "# Acta

lo primero." }),
    );
    let name = made["result"]["structuredContent"]["doc"].as_str().unwrap();

    let read = served.call("workspace_read", serde_json::json!({ "doc": name }));
    let print = read["result"]["structuredContent"]["print"]
        .as_str()
        .expect("read hands back the print it read at");

    let again = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "rewrite", "doc": name, "print": print, "content": "# Acta

otra cosa entera." }),
    );

    assert!(again["result"]["isError"] != true, "{again}");
    let back = served.call("workspace_read", serde_json::json!({ "doc": name }));
    let text = back["result"]["content"][0]["text"].as_str().unwrap();
    assert!(text.contains("otra cosa entera"), "{text}");
    assert!(!text.contains("lo primero"), "{text}");
}

#[test]
fn a_long_document_comes_back_as_what_is_in_it_rather_than_the_whole_of_it() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let long = format!(
        "# Acta

## El riego

{}

## El porton

queda para abril.
",
        "lo hablado se repite. ".repeat(700)
    );
    let made = served.call("doc_create", serde_json::json!({ "body": long }));
    let name = made["result"]["structuredContent"]["doc"].as_str().unwrap();

    let read = served.call("workspace_read", serde_json::json!({ "doc": name }));
    let kept = &read["result"]["structuredContent"];
    assert_eq!(kept["whole"], serde_json::json!(false));
    assert!(kept["body"].is_null(), "the body stays behind: {kept}");
    assert_eq!(kept["outline"][1]["title"], serde_json::json!("El riego"));
    assert_eq!(kept["outline"][2]["title"], serde_json::json!("El porton"));

    let part = served.call(
        "workspace_read",
        serde_json::json!({ "doc": name, "section": 2 }),
    );
    let held = part["result"]["structuredContent"]["body"]
        .as_str()
        .unwrap();
    assert!(held.contains("queda para abril"), "{held}");
    assert!(!held.contains("lo hablado se repite"), "one section only");
}

#[test]
fn a_short_document_still_arrives_whole_without_being_asked_twice() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let made = served.call(
        "doc_create",
        serde_json::json!({ "body": "# Acta

El riego queda para mayo.
" }),
    );
    let name = made["result"]["structuredContent"]["doc"].as_str().unwrap();

    let kept = served.call("workspace_read", serde_json::json!({ "doc": name }));
    let kept = &kept["result"]["structuredContent"];
    assert!(kept["whole"].is_null(), "nothing was held back: {kept}");
    assert!(
        kept["body"]
            .as_str()
            .unwrap()
            .contains("El riego queda para mayo"),
        "{kept}"
    );
}

#[test]
fn a_run_of_lines_is_handed_back_by_the_numbers_the_outline_gave() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let made = served.call(
        "doc_create",
        serde_json::json!({ "body": "# Acta

uno
dos
tres
cuatro
" }),
    );
    let name = made["result"]["structuredContent"]["doc"].as_str().unwrap();

    let part = served.call(
        "workspace_read",
        serde_json::json!({ "doc": name, "from": 4, "to": 5 }),
    );
    assert_eq!(
        part["result"]["structuredContent"]["body"],
        serde_json::json!(
            "dos
tres
"
        )
    );
    assert_eq!(
        part["result"]["structuredContent"]["from"],
        serde_json::json!(4)
    );
}

#[test]
fn carrying_on_from_a_cursor_is_refused_once_the_document_has_moved_under_it() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let made = served.call(
        "doc_create",
        serde_json::json!({ "body": "# Acta

uno
dos
tres
cuatro
cinco
" }),
    );
    let name = made["result"]["structuredContent"]["doc"].as_str().unwrap();

    let first = served.call(
        "workspace_read",
        serde_json::json!({ "doc": name, "chars": 12 }),
    );
    let kept = &first["result"]["structuredContent"];
    let next = kept["next"].as_u64().expect("there is more to read");
    let print = kept["print"].as_str().unwrap().to_string();

    let on = served.call(
        "workspace_read",
        serde_json::json!({ "doc": name, "chars": 12, "cursor": next, "print": print }),
    );
    assert!(
        on["result"]["isError"] != true,
        "the same document reads on: {on}"
    );

    served.call(
        "doc_edit",
        serde_json::json!({ "mode": "append", "doc": name, "content": "seis
" }),
    );
    let stale = served.call(
        "workspace_read",
        serde_json::json!({ "doc": name, "chars": 12, "cursor": next, "print": "e3b0c442" }),
    );
    let said = stale["result"]["content"][0]["text"].as_str().unwrap();
    assert!(said.contains("two different versions"), "{said}");
}

#[test]
fn what_is_in_a_document_is_told_without_the_document() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let made = served.call(
        "doc_create",
        serde_json::json!({
            "body": "# Acta

## El riego

queda para mayo.

```sh
# not a heading
```
"
        }),
    );
    let name = made["result"]["structuredContent"]["doc"].as_str().unwrap();

    let back = served.call(
        "workspace_read",
        serde_json::json!({ "doc": name , "view": "card"}),
    );
    let kept = &back["result"]["structuredContent"];
    assert!(kept["body"].is_null(), "the body never comes: {kept}");
    assert!(kept["print"].is_string(), "the print comes: {kept}");
    assert_eq!(kept["outline"].as_array().unwrap().len(), 2);
    assert_eq!(kept["outline"][1]["title"], serde_json::json!("El riego"));

    let said = back["result"]["content"][0]["text"].as_str().unwrap();
    assert!(!said.contains("queda para mayo"), "{said}");
}

#[test]
fn writing_does_not_hand_the_body_back_to_whoever_just_sent_it() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let made = served.call(
        "doc_create",
        serde_json::json!({ "body": "# Acta

El riego queda para mayo.
" }),
    );
    let name = made["result"]["structuredContent"]["doc"]
        .as_str()
        .unwrap()
        .to_string();
    for back in [
        served.call(
            "doc_edit",
            serde_json::json!({ "mode": "append", "doc": &name, "content": "Y el porton, para abril.
" }),
        ),
        served.call(
            "doc_edit",
            serde_json::json!({ "mode": "patch", "doc": &name, "old": "mayo", "content": "junio" }),
        ),
        {
            let print = served.call("workspace_read", serde_json::json!({ "doc": &name }))["result"]
                ["structuredContent"]["print"]
                .as_str()
                .unwrap()
                .to_string();
            served.call(
                "doc_edit",
                serde_json::json!({ "mode": "rewrite", "doc": &name, "print": print, "content": "# Acta

otra cosa.
" }),
            )
        },
    ] {
        let kept = &back["result"]["structuredContent"];
        assert!(back["result"]["isError"] != true, "{back}");
        assert!(
            kept["body"].is_null(),
            "the body is not echoed back: {kept}"
        );
        assert!(kept["added"].is_null(), "nor what was added: {kept}");
        assert!(kept["print"].is_string(), "but the print is: {kept}");
    }
}

#[test]
fn nothing_is_written_over_when_what_it_said_cannot_be_kept() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let made = served.call(
        "doc_create",
        serde_json::json!({ "body": "# Acta

El riego queda para mayo.
" }),
    );
    let name = made["result"]["structuredContent"]["doc"]
        .as_str()
        .unwrap()
        .to_string();

    let history = served.home.path().join("data/history");
    let _ = std::fs::remove_dir_all(&history);
    std::fs::write(&history, "no soy una carpeta").expect("nowhere to keep what it said before");

    let edited = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "patch", "doc": &name, "old": "mayo", "content": "junio" }),
    );
    assert_eq!(
        edited["result"]["isError"],
        serde_json::json!(true),
        "{edited}"
    );
    assert!(
        body_of(&served, &name).contains("mayo"),
        "an edit that cannot be undone is not made at all"
    );

    let print =
        served.call("workspace_read", serde_json::json!({ "doc": &name }))["result"]["structuredContent"]
            ["print"]
            .as_str()
            .unwrap()
            .to_string();
    let over = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "rewrite", "doc": &name, "print": print, "content": "# Acta

otra cosa.
" }),
    );
    assert_eq!(over["result"]["isError"], serde_json::json!(true), "{over}");
    assert!(body_of(&served, &name).contains("mayo"), "nor is a rewrite");
}

#[test]
fn a_section_is_replaced_without_the_document_ever_being_read() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let made = served.call(
        "doc_create",
        serde_json::json!({
            "body": "# Acta\n\n## El riego\n\nqueda para mayo.\n\n## El porton\n\npara abril.\n"
        }),
    );
    let name = made["result"]["structuredContent"]["doc"]
        .as_str()
        .unwrap()
        .to_string();

    let seen = served.call(
        "workspace_read",
        serde_json::json!({ "doc": &name , "view": "card"}),
    );
    let print = seen["result"]["structuredContent"]["print"]
        .as_str()
        .unwrap()
        .to_string();

    let done = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "patch",
            "doc": &name,
            "section": 1,
            "print": print,
            "content": "## El riego\n\nqueda para junio.\n"
        }),
    );
    assert!(done["result"]["isError"] != true, "{done}");
    assert_eq!(
        body_of(&served, &name),
        "# Acta\n\n## El riego\n\nqueda para junio.\n\n## El porton\n\npara abril.\n"
    );
}

#[test]
fn an_edit_by_place_is_refused_once_the_lines_have_moved() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let made = served.call(
        "doc_create",
        serde_json::json!({ "body": "# Acta\n\nuno\ndos\ntres\n" }),
    );
    let name = made["result"]["structuredContent"]["doc"]
        .as_str()
        .unwrap()
        .to_string();
    let print = served.call(
        "workspace_read",
        serde_json::json!({ "doc": &name , "view": "card"}),
    )["result"]["structuredContent"]["print"]
        .as_str()
        .unwrap()
        .to_string();

    served.call(
        "doc_edit",
        serde_json::json!({ "mode": "append", "doc": &name, "content": "cuatro\n" }),
    );

    let late = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "patch", "doc": &name, "from": 4, "to": 4, "print": print, "content": "UNO\n" }),
    );
    assert_eq!(late["result"]["isError"], serde_json::json!(true), "{late}");
    assert!(
        body_of(&served, &name).contains("uno"),
        "nothing was changed"
    );

    let blind = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "patch", "doc": &name, "from": 4, "to": 4, "content": "UNO\n" }),
    );
    let said = blind["result"]["content"][0]["text"].as_str().unwrap();
    assert!(said.contains("needs the `print`"), "{said}");
}

#[test]
fn a_paragraph_goes_under_the_heading_it_names_and_before_the_next_one() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let made = served.call(
        "doc_create",
        serde_json::json!({
            "body": "# Acta\n\n## El riego\n\nqueda para mayo.\n\n## El porton\n\npara abril.\n"
        }),
    );
    let name = made["result"]["structuredContent"]["doc"]
        .as_str()
        .unwrap()
        .to_string();

    let done = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "append", "doc": &name, "under": "El riego", "content": "Lo vio Ana." }),
    );
    assert!(done["result"]["isError"] != true, "{done}");
    assert_eq!(
        body_of(&served, &name),
        "# Acta\n\n## El riego\n\nqueda para mayo.\n\nLo vio Ana.\n\n## El porton\n\npara abril.\n"
    );
}

#[test]
fn a_heading_that_is_not_there_is_refused_with_the_ones_that_are() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let made = served.call(
        "doc_create",
        serde_json::json!({ "body": "# Acta\n\n## El riego\n\nqueda para mayo.\n" }),
    );
    let name = made["result"]["structuredContent"]["doc"]
        .as_str()
        .unwrap()
        .to_string();

    let lost = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "append", "doc": &name, "under": "El porton", "content": "algo" }),
    );
    let said = lost["result"]["content"][0]["text"].as_str().unwrap();
    assert!(
        said.contains("El riego"),
        "the refusal brings the fix: {said}"
    );
    assert!(
        !body_of(&served, &name).contains("algo"),
        "and writes nothing"
    );
}

#[test]
fn tasks_are_sifted_by_what_they_are_and_not_only_by_what_they_say() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    served.person().captures("riego del patio #casa");
    {
        let person = served.person();
        person.dates(person.id_of("riego del patio"), "2026-09-20");
    }
    served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "llamar al gasfiter", "date": "2026-09-21", "source": "x#1" }),
    );

    let theirs = served.call("workspace_search", serde_json::json!({ "by_agent": true }));
    let kept = &theirs["result"]["structuredContent"]["matches"];
    assert_eq!(kept.as_array().unwrap().len(), 1, "{theirs}");
    assert!(
        kept[0]["title"].as_str().unwrap().contains("gasfiter"),
        "{kept}"
    );

    let tagged = served.call("workspace_search", serde_json::json!({ "tag": "casa" }));
    assert_eq!(
        tagged["result"]["structuredContent"]["total"],
        serde_json::json!(1)
    );

    let days = served.call(
        "workspace_search",
        serde_json::json!({ "date_from": "2026-09-21", "date_to": "2026-09-30" }),
    );
    let kept = &days["result"]["structuredContent"]["matches"];
    assert_eq!(kept.as_array().unwrap().len(), 1, "{days}");
    assert!(
        kept[0]["title"].as_str().unwrap().contains("gasfiter"),
        "{kept}"
    );

    let none = served.call("workspace_search", serde_json::json!({}));
    assert!(
        none["result"]["structuredContent"]["lists"].is_array(),
        "asked nothing, it names the lists, folders and tags: {none}"
    );
}

#[test]
fn a_word_is_found_inside_one_document_by_the_line_it_sits_on() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let made = served.call(
        "doc_create",
        serde_json::json!({
            "body": "# Acta\n\nEl riego queda para mayo.\n\nY el porton, para abril.\n"
        }),
    );
    let name = made["result"]["structuredContent"]["doc"]
        .as_str()
        .unwrap()
        .to_string();

    let hit = served.call(
        "workspace_search",
        serde_json::json!({ "mode": "in_doc", "doc": &name, "query": "porton" }),
    );
    let kept = &hit["result"]["structuredContent"];
    assert_eq!(kept["total"], serde_json::json!(1), "{kept}");
    assert_eq!(kept["lines"][0]["line"], serde_json::json!(5));
    assert!(kept["print"].is_string(), "the print comes with it: {kept}");

    let nothing = served.call(
        "workspace_search",
        serde_json::json!({ "mode": "in_doc", "doc": &name, "query": "camion" }),
    );
    assert_eq!(
        nothing["result"]["structuredContent"]["total"],
        serde_json::json!(0)
    );
}

#[test]
fn a_task_that_says_nothing_about_a_field_does_not_carry_it() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    served.person().captures("riego del patio");

    let back = served.call("workspace_search", serde_json::json!({ "query": "riego" }));
    let one = &back["result"]["structuredContent"]["matches"][0];
    assert!(one["date"].is_null(), "no date was given: {one}");
    assert!(one["tags"].is_null(), "no tags were given: {one}");
    assert!(one["source"].is_null(), "no source was given: {one}");
    assert_eq!(
        one["by_agent"],
        serde_json::json!(false),
        "but this is said"
    );
}

#[test]
fn a_day_an_agent_set_can_be_moved_when_what_it_learnt_moves() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let made = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "llevar el acta",
            "date": "2026-09-20",
            "source": "correo#1"
        }),
    );
    let id = made["result"]["structuredContent"]["id"]
        .as_str()
        .unwrap()
        .to_string();

    let moved = served.call(
        "task_update",
        serde_json::json!({ "task": &id, "date": "2026-09-27" }),
    );
    assert!(moved["result"]["isError"] != true, "{moved}");
    assert_eq!(
        moved["result"]["structuredContent"]["date"],
        serde_json::json!("2026-09-27")
    );

    let now = served.call("workspace_read", serde_json::json!({ "task": &id }));
    assert_eq!(
        now["result"]["structuredContent"]["date"],
        serde_json::json!("2026-09-27")
    );
}

#[test]
fn a_day_the_person_set_moves_when_asked_and_the_answer_says_what_it_was() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    served.person().captures("riego del patio");
    {
        let person = served.person();
        person.dates(person.id_of("riego del patio"), "2026-09-20");
    }
    let mine = served.call("workspace_search", serde_json::json!({ "query": "riego" }));
    let id = mine["result"]["structuredContent"]["matches"][0]["id"]
        .as_str()
        .unwrap()
        .to_string();

    let tried = served.call(
        "task_update",
        serde_json::json!({ "task": &id, "date": "2026-12-01" }),
    );
    assert_ne!(
        tried["result"]["isError"],
        serde_json::json!(true),
        "{tried}"
    );
    let said = tried["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default();
    assert!(
        said.contains("2026-09-20") && said.contains("2026-12-01"),
        "{tried}"
    );

    let still = served.call("workspace_read", serde_json::json!({ "task": &id }));
    assert_eq!(
        still["result"]["structuredContent"]["date"],
        serde_json::json!("2026-12-01"),
        "the day moved, read back from the log"
    );
}

#[test]
fn a_day_is_taken_off_by_sending_nothing_in_its_place() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let made = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "llevar el acta",
            "deadline": "2026-09-20",
            "source": "correo#2"
        }),
    );
    let id = made["result"]["structuredContent"]["id"]
        .as_str()
        .unwrap()
        .to_string();

    let off = served.call(
        "task_update",
        serde_json::json!({ "task": &id, "deadline": serde_json::Value::Null }),
    );
    assert!(off["result"]["isError"] != true, "{off}");
    let now = served.call("workspace_read", serde_json::json!({ "task": &id }));
    assert!(
        now["result"]["structuredContent"]["deadline"].is_null(),
        "{now}"
    );
}

#[test]
fn the_same_message_written_three_ways_is_still_the_same_message() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let first = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "llevar el acta", "source": "sereno#1" }),
    );
    let id = first["result"]["structuredContent"]["id"]
        .as_str()
        .unwrap()
        .to_string();

    for said in ["sereno: #1", "Sereno #1", "sereno:#1"] {
        let again = served.call(
            "task_create",
            serde_json::json!({ "for": "agent", "title": "llevar el acta otra vez", "source": said }),
        );
        let kept = &again["result"]["structuredContent"];
        assert_eq!(
            kept["proposed"],
            serde_json::json!(false),
            "{said}: {again}"
        );
        assert_eq!(kept["id"], serde_json::json!(&id), "{said}: {again}");
    }

    let asked = served.call(
        "workspace_search",
        serde_json::json!({ "mode": "source", "source": "SERENO: #1" }),
    );
    assert_eq!(
        asked["result"]["structuredContent"]["found"]["id"],
        serde_json::json!(&id)
    );

    let other = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "otra cosa", "source": "sereno#11" }),
    );
    assert_eq!(
        other["result"]["structuredContent"]["proposed"],
        serde_json::json!(true),
        "a different message is not folded into it: {other}"
    );
}

#[test]
fn only_the_parts_of_a_task_that_were_asked_for_come_back() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let made = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "llevar el acta",
            "date": "2026-09-20",
            "description": "lo que se hablo en la reunion",
            "steps": ["imprimirla", "firmarla"],
            "source": "correo#3"
        }),
    );
    let id = made["result"]["structuredContent"]["id"]
        .as_str()
        .unwrap()
        .to_string();

    let some = served.call(
        "workspace_read",
        serde_json::json!({ "task": &id, "fields": ["title", "date"] }),
    );
    let kept = &some["result"]["structuredContent"];
    assert_eq!(kept["title"], serde_json::json!("llevar el acta"));
    assert_eq!(kept["date"], serde_json::json!("2026-09-20"));
    assert!(kept["id"].is_string(), "the id always comes: {kept}");
    assert!(kept["description"].is_null(), "{kept}");
    assert!(kept["steps"].is_null(), "{kept}");
    assert!(
        !some["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("imprimirla"),
        "nor does it slip in through the words"
    );

    let whole = served.call("workspace_read", serde_json::json!({ "task": &id }));
    assert!(
        whole["result"]["structuredContent"]["steps"].is_array(),
        "asking for nothing still brings everything"
    );
}

#[test]
fn a_name_that_is_not_there_is_refused_with_the_names_that_are() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    served.person().adds_list("Casa");
    served.person().adds_list("Trabajo");

    let lost = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "algo", "list": "Bodega", "source": "x#9" }),
    );
    let said = lost["result"]["content"][0]["text"].as_str().unwrap();
    assert!(said.contains("Casa"), "{said}");
    assert!(said.contains("Trabajo"), "{said}");
}

#[test]
fn a_passage_that_is_nearly_right_is_refused_with_the_line_it_is_nearly_on() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let doc = wrote_paper(&served, "# Acta\n\nEl riego queda para marzo.");

    let missed = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "patch", "doc": &doc, "old": "el riego queda para MARZO", "content": "otra cosa" }),
    );
    let said = missed["result"]["content"][0]["text"].as_str().unwrap();
    assert!(said.contains("line 3"), "it says where: {said}");
    assert!(
        said.contains("El riego queda para marzo."),
        "and how it really reads: {said}"
    );
}

#[test]
fn a_passage_that_fits_twice_is_refused_with_both_lines() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let doc = wrote_paper(&served, "# Acta\n\nregar\n\notra cosa\n\nregar");

    let twice = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "patch", "doc": &doc, "old": "regar", "content": "regar el patio" }),
    );
    let said = twice["result"]["content"][0]["text"].as_str().unwrap();
    assert!(said.contains("lines 3, 7"), "{said}");
}

#[test]
fn an_import_that_is_turned_away_leaves_nothing_of_it_on_disk() {
    let served = Served::new();
    served.person().lets_the_agent_in();

    let here = served.home.path().to_path_buf();
    std::fs::write(here.join("foto.png"), b"\x89PNG\r\n\x1a\nla foto").unwrap();
    std::fs::write(
        here.join("acta.md"),
        "# Acta\n\nlo que se hablo.\n\n![la foto](foto.png)\n",
    )
    .unwrap();

    let turned = served.call(
        "file_transfer",
        serde_json::json!({ "action": "import_doc",
            "path": here.join("acta.md").to_string_lossy(),
            "folder": "una carpeta que no existe"
        }),
    );
    assert_eq!(
        turned["result"]["isError"],
        serde_json::json!(true),
        "{turned}"
    );

    let shed = served.home.path().join("data/attachments");
    let copied = match shed.is_dir() {
        false => 0,
        true => walkdir(&shed),
    };
    assert_eq!(copied, 0, "the picture beside it was never copied in");
}

fn walkdir(at: &std::path::Path) -> usize {
    std::fs::read_dir(at)
        .map(|all| {
            all.filter_map(Result::ok)
                .map(|one| match one.path().is_dir() {
                    true => walkdir(&one.path()),
                    false => 1,
                })
                .sum()
        })
        .unwrap_or(0)
}

#[test]
fn the_list_says_what_each_document_is_about_so_none_has_to_be_opened() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    served.call(
        "doc_create",
        serde_json::json!({
            "body": "# Acta del riego\n\n## Lo hablado\n\nEl riego queda para mayo. El riego \
                     del patio lo ve Ana.\n\n![la foto](x.png)\n"
        }),
    );
    served.call(
        "doc_create",
        serde_json::json!({ "body": "# El porton\n\nEl porton se cambia en abril." }),
    );

    let listed = served.call(
        "workspace_search",
        serde_json::json!({ "mode": "folder", "scope": "either" }),
    );
    let all = listed["result"]["structuredContent"]["docs"]
        .as_array()
        .unwrap();
    assert_eq!(all.len(), 2, "{listed}");

    let watered = all
        .iter()
        .find(|one| one["title"] == serde_json::json!("Acta del riego"))
        .expect("the one about the watering");
    assert!(
        watered["about"]
            .as_array()
            .unwrap()
            .iter()
            .any(|one| one == "riego"),
        "what it leans on is said: {watered}"
    );
    assert_eq!(watered["sections"], serde_json::json!(2), "{watered}");
    assert_eq!(watered["pictures"], serde_json::json!(1), "{watered}");
    assert!(
        watered["print"].is_null(),
        "a print per document is 64 characters nobody reads; the one that matters comes back \
         from `read` and `brain`: {watered}"
    );
    assert!(watered["wrote"].is_string(), "{watered}");
}

#[test]
fn the_list_puts_what_moved_last_first_and_not_what_was_made_last() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let first = served.call(
        "doc_create",
        serde_json::json!({ "body": "# El primero\n\nalgo." }),
    );
    let first = first["result"]["structuredContent"]["doc"]
        .as_str()
        .unwrap()
        .to_string();
    served.call(
        "doc_create",
        serde_json::json!({ "body": "# El segundo\n\notra cosa." }),
    );

    served.call(
        "doc_edit",
        serde_json::json!({ "mode": "append", "doc": &first, "content": "y algo mas." }),
    );

    let listed = served.call(
        "workspace_search",
        serde_json::json!({ "mode": "folder", "scope": "either" }),
    );
    assert_eq!(
        listed["result"]["structuredContent"]["docs"][0]["title"],
        serde_json::json!("El primero"),
        "the one written into last comes first: {listed}"
    );
}

#[test]
fn one_call_says_where_things_stand_before_anything_is_asked_for() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    served.person().adds_list("Casa");
    served.person().captures("riego del patio #casa");
    served.call(
        "doc_create",
        serde_json::json!({ "body": "# Acta\n\nlo que se hablo." }),
    );

    let back = served.call("workspace_resume", serde_json::json!({}));
    let kept = &back["result"]["structuredContent"];

    assert_eq!(kept["lists"][0], serde_json::json!("Casa"), "{kept}");
    assert_eq!(kept["tags"][0]["tag"], serde_json::json!("casa"), "{kept}");
    assert_eq!(kept["counts"]["docs"], serde_json::json!(1), "{kept}");
    assert_eq!(
        kept["open_by_list"]["inbox"],
        serde_json::json!(2),
        "{kept}"
    );
    assert_eq!(kept["open_by_list"]["Casa"], serde_json::json!(0), "{kept}");
    let text = text_of(&back);
    assert!(text.contains("Open by list: Casa 0, "), "{text}");
    assert!(
        text.contains("and 2 in no list, which `workspace_search` with `list` «inbox» brings."),
        "{text}"
    );
    assert!(kept["cursor"].is_string(), "{kept}");
    assert!(kept["newest"].is_array(), "{kept}");
}

#[test]
fn resuming_writes_no_event_and_changes_no_print() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let task = served.person().id_of("algo mio");
    served.call(
        "doc_create",
        serde_json::json!({ "body": "# Acta\n\nlo que se hablo." }),
    );
    let store = served.home.path().join("data").join("store");
    let print_of_task = || {
        let read = served.call(
            "workspace_read",
            serde_json::json!({ "task": task.to_string() }),
        );
        // The print comes as `hash.seconds`; the seconds are only when it was read.
        let print = read["result"]["structuredContent"]["print"].as_str();
        let print = print.expect("a task read hands back its print");
        print.split('.').next().unwrap().to_string()
    };
    let events_before = tisty_core::store::read_all(&store).unwrap().len();
    let print_before = print_of_task();

    served.call("workspace_resume", serde_json::json!({}));
    served.call("workspace_resume", serde_json::json!({}));

    assert_eq!(
        tisty_core::store::read_all(&store).unwrap().len(),
        events_before,
        "resuming must leave no event in the log"
    );
    assert_eq!(
        print_of_task(),
        print_before,
        "resuming moved the task's print"
    );
}

#[test]
fn a_task_that_comes_back_every_month_reaches_the_agent_on_its_day() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let person = served.person();
    let id = person.captures("write this month's news article");
    person.dates(id, "today");
    person.repeats(id, "every month");
    person.captures("someday, a new logo");

    let back = served.call("workspace_resume", serde_json::json!({}));
    let kept = &back["result"]["structuredContent"];
    let text = back["result"]["content"][0]["text"].as_str().unwrap();

    assert_eq!(
        kept["pressing"],
        serde_json::json!([{
            "id": id.to_string(),
            "title": "write this month's news article",
            "standing": "today"
        }]),
        "{kept}"
    );
    assert_eq!(kept["counts"]["today"], serde_json::json!(1), "{kept}");
    assert!(
        text.contains("Pressing, most first: \"write this month's news article\" in the inbox"),
        "{text}"
    );
    assert!(text.contains("`workspace_read` one"), "{text}");

    let cursor = kept["cursor"].as_str().unwrap();
    let again = served.call("workspace_resume", serde_json::json!({ "since": cursor }));
    assert!(
        again["result"]["structuredContent"]
            .get("pressing")
            .is_none(),
        "only a session's first look names what presses: {again}"
    );
}

#[test]
fn coming_back_with_the_cursor_brings_only_what_moved() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    served.person().captures("riego del patio");

    let first = served.call("workspace_resume", serde_json::json!({}));
    let cursor = first["result"]["structuredContent"]["cursor"]
        .as_str()
        .unwrap()
        .to_string();

    let quiet = served.call("workspace_resume", serde_json::json!({ "since": &cursor }));
    let kept = &quiet["result"]["structuredContent"];
    assert!(kept["tasks"].is_null(), "nothing moved: {kept}");

    served.person().captures("cambiar el porton");
    let now = served.call("workspace_resume", serde_json::json!({ "since": &cursor }));
    let moved = now["result"]["structuredContent"]["tasks"]
        .as_array()
        .expect("something moved");
    assert!(
        moved
            .iter()
            .any(|one| one["title"] == serde_json::json!("cambiar el porton")),
        "{now}"
    );
    assert!(
        !moved
            .iter()
            .any(|one| one["title"] == serde_json::json!("riego del patio")),
        "what was already there does not come again: {now}"
    );
}

#[test]
fn a_cursor_that_is_not_one_is_refused_saying_where_it_comes_from() {
    let served = Served::new();
    served.person().lets_the_agent_in();

    let bad = served.call(
        "workspace_resume",
        serde_json::json!({ "since": "el martes" }),
    );
    let said = bad["result"]["content"][0]["text"].as_str().unwrap();
    assert!(said.contains("cursor"), "{said}");
    assert!(
        said.contains("2026-12-10"),
        "it names the day form too: {said}"
    );
}

#[test]
fn asking_again_lists_each_moved_item_as_a_line_of_the_text_alone() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let first = served.call("workspace_resume", serde_json::json!({}));
    let cursor = first["result"]["structuredContent"]["cursor"]
        .as_str()
        .unwrap()
        .to_string();
    let id = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "renew the passport" }),
    )["result"]["structuredContent"]["id"]
        .as_str()
        .unwrap()
        .to_string();
    served.call(
        "task_note",
        serde_json::json!({ "action": "add", "task": &id, "body": "the photo is ready" }),
    );
    served.person().captures("cambiar el porton");

    let again = served.call("workspace_resume", serde_json::json!({ "since": &cursor }));
    let said = again["result"]["content"][0]["text"].as_str().unwrap();

    let lines: Vec<&str> = said.lines().filter(|one| one.starts_with("- ")).collect();
    assert_eq!(lines.len(), 2, "{said}");
    assert!(
        lines[0].starts_with("- task \"renew the passport\" ["),
        "{said}"
    );
    assert!(lines[0].contains("created, 1 note"), "{said}");
    assert!(
        lines[0].ends_with("by an assistant (another session)"),
        "{said}"
    );
    assert!(
        lines[1].starts_with("- task \"cambiar el porton\" ["),
        "{said}"
    );
    assert!(lines[1].ends_with("by the person"), "{said}");
    assert!(
        said.contains(
            "This was a replay: nothing was remembered, so your next call without `since` still tells what moved since your last call without it."
        ),
        "{said}"
    );
}

#[test]
fn asking_with_a_day_lists_what_moved_that_local_day() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    served.person().captures("cambiar el porton");
    let today = jiff::Timestamp::now()
        .to_zoned_datetime(jiff::tz::TimeZone::get("America/Santiago").unwrap())
        .date();

    let day = served.call(
        "workspace_resume",
        serde_json::json!({ "since": today.to_string() }),
    );
    let kept = &day["result"]["structuredContent"];
    let said = day["result"]["content"][0]["text"].as_str().unwrap();

    assert!(said.contains(&format!("moved on {today}")), "{said}");
    assert!(
        kept["tasks"]
            .as_array()
            .expect("today's moves")
            .iter()
            .any(|one| one["title"] == "cambiar el porton"),
        "{kept}"
    );
    assert!(said.contains("- task \"cambiar el porton\""), "{said}");
}

#[test]
fn a_new_session_hears_what_moved_since_its_own_last_change_and_the_task_it_was_on() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let first = served.call("workspace_resume", serde_json::json!({}));
    let kept = &first["result"]["structuredContent"];
    assert!(
        kept["last"].is_null(),
        "a first session has nothing to pick up: {kept}"
    );
    assert!(kept["since"].is_null(), "{kept}");
    assert!(kept["tasks"].is_null(), "{kept}");

    let id = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "renew the passport" }),
    )["result"]["structuredContent"]["id"]
        .as_str()
        .unwrap()
        .to_string();
    served.call(
        "task_note",
        serde_json::json!({ "action": "add", "task": &id, "body": "the photo is ready" }),
    );
    served.person().captures("cambiar el porton");
    served
        .person()
        .notes(person::task(&id), "the office opens at nine");

    let back = served.call("workspace_resume", serde_json::json!({}));
    let kept = &back["result"]["structuredContent"];
    let said = back["result"]["content"][0]["text"].as_str().unwrap();
    assert!(
        said.starts_with(&format!(
            "Last open task an agent worked on here: \"renew the passport\" in the inbox [{id}], "
        )),
        "{said}"
    );
    assert!(!said.contains("You last worked on"), "{said}");
    assert!(!said.contains("`workspace_read` it."), "{said}");
    assert!(
        said.contains(
            ": not started. `workspace_read` it without `full`: its index first, then the `ref` of the step you take up. If the person named a task, `workspace_read` it by its title. 2 task(s) and 0 document(s) moved since you were last here, "
        ),
        "{said}"
    );
    assert!(
        said.contains(", by an assistant (another session) and the person."),
        "each call is a session of its own, so the agent's own writes are heard: {said}"
    );
    assert_eq!(kept["last"]["id"], serde_json::json!(id), "{kept}");
    assert_eq!(kept["last"]["title"], "renew the passport", "{kept}");
    assert!(
        kept["last"]["at"].is_string(),
        "when it was last touched: {kept}"
    );
    assert!(kept["since"].is_string(), "{kept}");
    let moved = kept["tasks"].as_array().expect("what the person did since");
    assert_eq!(
        moved[0]["title"], "renew the passport",
        "in the order they first moved: {kept}"
    );
    assert_eq!(moved[1]["title"], "cambiar el porton", "{kept}");
    assert_eq!(
        moved[0]["by"],
        serde_json::json!(["an assistant (another session)", "the person"]),
        "{kept}"
    );
    assert_eq!(moved[1]["by"], serde_json::json!(["the person"]), "{kept}");
}

#[test]
fn what_moved_and_the_tags_come_capped_with_how_many_more() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let recipes = served.person().writes_doc("# Recetas\n\nArroz.");
    served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "renew the passport" }),
    );
    for n in 0..45 {
        served.person().captures(&format!("chore {n} #tag{n}"));
    }

    let back = served.call("workspace_resume", serde_json::json!({}));
    let kept = &back["result"]["structuredContent"];

    assert_eq!(kept["tasks"].as_array().unwrap().len(), 5, "{kept}");
    assert_eq!(kept["tasks_more"], 40, "{kept}");
    assert_eq!(kept["tags"].as_array().unwrap().len(), 40, "{kept}");
    assert_eq!(kept["tags_more"], 6, "#agent besides the 45: {kept}");
    assert_eq!(
        kept["newest"][0],
        serde_json::json!({ "doc": recipes, "title": "Recetas" }),
        "{kept}"
    );
    assert_eq!(kept["tasks"][0]["title"], "chore 0", "{kept}");

    let next = served.call("workspace_resume", serde_json::json!({}));
    let kept = &next["result"]["structuredContent"];
    assert_eq!(kept["tasks"][0]["title"], "chore 5", "{kept}");
    assert_eq!(kept["tasks"].as_array().unwrap().len(), 5, "{kept}");
    assert_eq!(
        kept["tasks_more"], 35,
        "what was only counted comes next: {kept}"
    );
}

#[test]
fn a_task_from_a_machine_that_synced_late_is_still_heard() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let phone = tempfile::tempdir().unwrap();
    served.call("workspace_resume", serde_json::json!({}));
    served
        .person()
        .captures_on_a_machine_not_synced_yet("llamar al dentista", phone.path());
    served.person().captures("cambiar el porton");
    served.call("workspace_resume", serde_json::json!({}));

    served.person().syncs_that_machine(phone.path());
    let back = served.call("workspace_resume", serde_json::json!({}));
    let kept = &back["result"]["structuredContent"];
    assert_eq!(
        kept["tasks"][0]["title"], "llamar al dentista",
        "written before what was already seen, it arrived after: {kept}"
    );
}

#[test]
fn a_note_is_reworded_only_through_the_client_that_wrote_it() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let through = |name: &str, call: &str| {
        let greeting = format!(
            r#"{{"jsonrpc":"2.0","id":1,"method":"initialize","params":{{"protocolVersion":"2025-06-18","capabilities":{{}},"clientInfo":{{"name":"{name}","version":"1"}}}}}}"#
        );
        served.talk(&[&greeting, call]).remove(1)
    };
    let made = through(
        "codex",
        r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"task_create","arguments":{ "for": "agent", "title":"pasar biome"}}}"#,
    );
    let id = made["result"]["structuredContent"]["id"]
        .as_str()
        .unwrap()
        .to_string();
    let noted = through(
        "codex",
        &format!(
            r#"{{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{{"name":"task_note","arguments":{{"action":"add","task":"{id}","body":"biome 2 rompe el formato"}}}}}}"#
        ),
    );
    let note = noted["result"]["structuredContent"]["note"]
        .as_str()
        .unwrap()
        .to_string();
    let reword = |body: &str| {
        format!(
            r#"{{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{{"name":"task_note","arguments":{{"action":"reword","task":"{id}","note":"{note}","body":"{body}"}}}}}}"#
        )
    };

    let other = through("claude-code", &reword("otra cosa"));
    assert_eq!(other["result"]["isError"], true, "{other}");
    let said = other["result"]["content"][0]["text"].as_str().unwrap();
    assert!(
        said.contains("Codex") && said.contains("replaces"),
        "{said}"
    );
    assert_eq!(
        read_back(&served, &id)["journal"][0]["body"],
        "biome 2 rompe el formato"
    );

    let same = through("codex-mcp-client", &reword("biome 2 cambia el formato"));
    assert!(same["result"]["isError"].is_null(), "{same}");
    assert_eq!(
        read_back(&served, &id)["journal"][0]["body"],
        "biome 2 cambia el formato"
    );
}

#[test]
fn a_client_that_names_itself_another_way_is_still_the_same_hand() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let greeting = |name: &str| {
        format!(
            r#"{{"jsonrpc":"2.0","id":1,"method":"initialize","params":{{"protocolVersion":"2025-06-18","capabilities":{{}},"clientInfo":{{"name":"{name}","version":"1"}}}}}}"#
        )
    };
    let made = served.talk(&[
        &greeting("codex"),
        r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"task_create","arguments":{ "for": "agent", "title":"pasar biome"}}}"#,
    ]);
    let id = made[1]["result"]["structuredContent"]["id"]
        .as_str()
        .unwrap();
    served.talk(&[
        &greeting("codex"),
        &format!(
            r#"{{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{{"name":"task_note","arguments":{{"action":"add","task":"{id}","body":"started"}}}}}}"#
        ),
    ]);

    let back = served.talk(&[
        &greeting("codex-mcp-client"),
        r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"workspace_resume","arguments":{}}}"#,
    ]);
    let kept = &back[1]["result"]["structuredContent"];
    assert_eq!(kept["last"]["title"], "pasar biome", "{kept}");
    assert!(
        kept["tasks"].is_null(),
        "its own work is not news to it: {kept}"
    );
}

#[test]
fn a_session_that_only_read_still_hears_what_moved_and_hears_it_again_if_asked_at_once() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    served.call("workspace_resume", serde_json::json!({}));
    served.person().captures("cambiar el porton");

    let back = served.call("workspace_resume", serde_json::json!({}));
    let kept = &back["result"]["structuredContent"];
    assert!(kept["since"].is_string(), "{kept}");
    assert_eq!(kept["tasks"][0]["title"], "cambiar el porton", "{kept}");
    assert_eq!(
        kept["tasks"][0]["by"],
        serde_json::json!(["the person"]),
        "{kept}"
    );

    let again = served.call("workspace_resume", serde_json::json!({}));
    let kept = &again["result"]["structuredContent"];
    assert_eq!(
        kept["tasks"][0]["title"], "cambiar el porton",
        "a retry, a subagent or a second window asking at once hears the same news: {kept}"
    );
}

#[test]
fn each_client_picks_up_its_own_task_and_hears_the_other_by_name() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let greeting = |name: &str| {
        format!(
            r#"{{"jsonrpc":"2.0","id":1,"method":"initialize","params":{{"protocolVersion":"2025-06-18","capabilities":{{}},"clientInfo":{{"name":"{name}","version":"1"}}}}}}"#
        )
    };
    let catching_up = r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"workspace_resume","arguments":{}}}"#;
    served.talk(&[&greeting("claude-code"), catching_up]);
    let made = served.talk(&[
        &greeting("codex"),
        r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"task_create","arguments":{ "for": "agent", "title":"pasar biome"}}}"#,
    ]);
    let id = made[1]["result"]["structuredContent"]["id"]
        .as_str()
        .unwrap();
    served.talk(&[
        &greeting("codex"),
        &format!(
            r#"{{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{{"name":"task_note","arguments":{{"action":"add","task":"{id}","body":"started"}}}}}}"#
        ),
    ]);

    let back = served.talk(&[&greeting("claude-code"), catching_up]);
    let kept = &back[1]["result"]["structuredContent"];
    assert!(
        kept["last"].is_null(),
        "what Codex worked on is not where Claude Code was: {kept}"
    );
    assert_eq!(kept["tasks"][0]["title"], "pasar biome", "{kept}");
    assert_eq!(
        kept["tasks"][0]["by"],
        serde_json::json!(["Codex"]),
        "{kept}"
    );

    let codex = served.talk(&[&greeting("codex"), catching_up]);
    let kept = &codex[1]["result"]["structuredContent"];
    assert_eq!(kept["last"]["title"], "pasar biome", "{kept}");
}

#[test]
fn asking_with_a_cursor_only_reads_and_a_cut_page_hands_the_cursor_for_the_rest() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let first = served.call("workspace_resume", serde_json::json!({}));
    let old = first["result"]["structuredContent"]["cursor"]
        .as_str()
        .unwrap()
        .to_string();
    for n in 0..30 {
        served.person().captures(&format!("chore {n}"));
    }

    let page = served.call("workspace_resume", serde_json::json!({ "since": &old }));
    let kept = &page["result"]["structuredContent"];
    assert_eq!(kept["tasks"].as_array().unwrap().len(), 25, "{kept}");
    assert_eq!(kept["tasks_more"], 5, "{kept}");
    let rest = kept["cursor"].as_str().unwrap().to_string();
    let next = served.call("workspace_resume", serde_json::json!({ "since": &rest }));
    let kept = &next["result"]["structuredContent"];
    assert_eq!(
        kept["tasks"].as_array().unwrap().len(),
        5,
        "the rest, from where the page stopped: {kept}"
    );
    assert_eq!(kept["tasks"][0]["title"], "chore 25", "{kept}");

    let own = served.call("workspace_resume", serde_json::json!({}));
    let kept = &own["result"]["structuredContent"];
    assert_eq!(
        kept["tasks"].as_array().unwrap().len(),
        5,
        "asking with a cursor marked nothing as heard: {kept}"
    );
}

#[test]
fn a_task_said_done_is_not_offered_to_pick_up_and_no_older_one_stands_in() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "old chore" }),
    );
    let id = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "renew the passport" }),
    )["result"]["structuredContent"]["id"]
        .as_str()
        .unwrap()
        .to_string();
    served.call(
        "task_resolve",
        serde_json::json!({ "outcome": "done", "task": &id, "body": "renewed; the receipt is in the drawer" }),
    );

    let back = served.call("workspace_resume", serde_json::json!({}));
    let kept = &back["result"]["structuredContent"];
    let said = back["result"]["content"][0]["text"].as_str().unwrap();
    assert!(kept["last"].is_null(), "{kept}");
    assert!(
        said.contains("The task an agent here was last on, \"renew the passport\""),
        "{said}"
    );
    assert!(said.contains("an agent said it is done"), "{said}");
}

#[test]
fn reading_a_task_by_a_field_it_does_not_have_names_the_ones_it_does() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let id = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "renew the passport" }),
    )["result"]["structuredContent"]["id"]
        .as_str()
        .unwrap()
        .to_string();

    let read = served.call(
        "workspace_read",
        serde_json::json!({ "task": &id, "fields": ["pages", "title"] }),
    );
    let said = read["result"]["content"][0]["text"].as_str().unwrap();
    assert!(said.contains("`fields` has no \"pages\""), "{said}");
    assert!(said.contains("`document`"), "{said}");
    assert!(said.contains("`journal`"), "{said}");
}

#[test]
fn every_key_a_whole_read_hands_back_can_be_asked_for_alone() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let id = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "renew the passport",
            "description": "Before the trip.",
            "deadline": on(6),
            "tags": ["travel"],
            "steps": ["book the appointment"],
            "source": "mail:42",
            "priority": "do",
        }),
    )["result"]["structuredContent"]["id"]
        .as_str()
        .unwrap()
        .to_string();
    served.call(
        "task_note",
        serde_json::json!({ "action": "add", "task": &id, "body": "Office opens at 9." }),
    );
    served.call(
        "doc_edit",
        serde_json::json!({ "mode": "append", "doc": &id, "content": "Forms listed." }),
    );

    let whole = served.call("workspace_read", serde_json::json!({ "task": &id }));
    let keys: Vec<String> = whole["result"]["structuredContent"]
        .as_object()
        .unwrap()
        .keys()
        .cloned()
        .collect();
    assert!(keys.len() > 10, "{whole}");
    for key in keys {
        // Who wrote on the task is told with what was set right, so `corrections` asks for both.
        // The notes' weights ride with the index foot, `said`.
        let field = match key.as_str() {
            "by" => "corrections",
            "weights" => "said",
            other => other,
        };
        let one = served.call(
            "workspace_read",
            serde_json::json!({ "task": &id, "fields": [field] }),
        );
        assert!(
            one["result"]["isError"].is_null(),
            "{key:?} comes in a whole read but is refused alone: {one}"
        );
        assert!(
            one["result"]["structuredContent"].get(&key).is_some(),
            "{key:?} comes in a whole read but not when asked for alone as {field:?}: {one}"
        );
    }
}

#[test]
fn a_task_page_longer_than_one_read_comes_as_its_sections() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let id = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "move payments to v2" }),
    )["result"]["structuredContent"]["id"]
        .as_str()
        .unwrap()
        .to_string();
    let long = "The webhook retries with the old signature. ".repeat(320);
    served.call(
        "doc_edit",
        serde_json::json!({ "mode": "append", "doc": &id, "content": long }),
    );

    let read = served.call("workspace_read", serde_json::json!({ "task": &id }));
    let kept = &read["result"]["structuredContent"];
    let said = read["result"]["content"][0]["text"].as_str().unwrap();
    assert!(kept["document"]["body"].is_null(), "{kept}");
    if dual::layered(&read) {
        assert!(kept["document"]["file"].is_string(), "{kept}");
        assert!(said.contains("`workspace_read` with that `doc`"), "{said}");
        let file = kept["document"]["file"].as_str().unwrap();
        let opened = served.call("workspace_read", serde_json::json!({ "doc": file }));
        assert_eq!(content(&opened)["whole"], false, "{opened}");
        assert!(content(&opened)["outline"].is_array(), "{opened}");
    } else {
        assert_eq!(kept["document"]["whole"], false, "{kept}");
        assert!(kept["document"]["outline"].is_array(), "{kept}");
        assert!(said.contains("`workspace_read` with `doc`"), "{said}");
    }
    assert!(
        said.len() < 12_000,
        "the page is not sent whole: {} characters",
        said.len()
    );
}

#[test]
fn showing_a_table_from_a_task_id_says_it_is_a_task() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let id = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "renew the passport" }),
    )["result"]["structuredContent"]["id"]
        .as_str()
        .unwrap()
        .to_string();

    let shown = served.call(
        "workspace_read",
        serde_json::json!({ "doc": &id , "view": "table"}),
    );
    let said = shown["result"]["content"][0]["text"].as_str().unwrap();
    assert!(
        said.contains("is the task \"renew the passport\""),
        "{said}"
    );
}

#[test]
fn many_folders_come_capped_with_how_many_more() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    for n in 0..35 {
        served.call(
            "doc_organize",
            serde_json::json!({ "action": "create_folder", "name": format!("Folder {n:02}") }),
        );
    }

    let back = served.call("workspace_resume", serde_json::json!({}));
    let kept = &back["result"]["structuredContent"];
    assert_eq!(kept["folders"].as_array().unwrap().len(), 30, "{kept}");
    assert_eq!(kept["folders_more"], 5, "{kept}");
}

#[test]
fn a_document_someone_else_edited_is_signed_with_their_name_not_the_person_s() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let file = served.person().writes_doc("# Plan\n\nUno.");
    served.call("workspace_resume", serde_json::json!({}));
    served
        .person()
        .takes_an_edit_signed_by(&file, "# Plan\n\nDos.", "Ana");

    let back = served.call("workspace_resume", serde_json::json!({}));
    let kept = &back["result"]["structuredContent"];
    assert_eq!(kept["docs"][0]["doc"], file.as_str(), "{kept}");
    assert_eq!(kept["docs"][0]["by"], serde_json::json!(["Ana"]), "{kept}");
}

#[test]
fn a_description_is_left_out_only_when_its_page_holds_it_line_for_line() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let id = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "renew the passport" }),
    )["result"]["structuredContent"]["id"]
        .as_str()
        .unwrap()
        .to_string();
    served.call(
        "task_edit_steps",
        serde_json::json!({ "action": "add", "task": &id, "steps": ["pay the fee"] }),
    );
    served.person().describes(person::task(&id), "pay");

    let read = served.call("workspace_read", serde_json::json!({ "task": &id }));
    let kept = &read["result"]["structuredContent"];
    assert_eq!(
        kept["description"], "pay",
        "a step that only mentions it does not hold it: {kept}"
    );

    served.call(
        "task_update",
        serde_json::json!({ "task": &id, "description": "for the trip" }),
    );
    let asked = served.call(
        "workspace_read",
        serde_json::json!({ "task": &id, "fields": ["description", "document"] }),
    );
    let kept = &asked["result"]["structuredContent"];
    let body = dual::page_body(&asked, |file| {
        served.call("workspace_read", serde_json::json!({ "doc": file }))
    });
    assert!(!body.is_empty(), "{kept}");
    assert!(
        kept["description"].is_string(),
        "named in `fields`, it comes even beside its page: {kept}"
    );
}

#[test]
fn a_description_with_its_own_headings_is_found_on_its_page() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let id = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "renew the passport" }),
    )["result"]["structuredContent"]["id"]
        .as_str()
        .unwrap()
        .to_string();
    served.call(
        "task_update",
        serde_json::json!({ "task": &id, "description": "## Context\n\nThe office moved." }),
    );

    let read = served.call("workspace_read", serde_json::json!({ "task": &id }));
    let kept = &read["result"]["structuredContent"];
    let said = read["result"]["content"][0]["text"].as_str().unwrap();
    if !dual::layered(&read) {
        assert!(kept["description"].is_null(), "{kept}");
    }
    assert_eq!(said.matches("The office moved.").count(), 1, "{said}");
}

#[test]
fn a_count_of_notes_below_zero_is_refused_saying_what_works() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let id = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "renew the passport" }),
    )["result"]["structuredContent"]["id"]
        .as_str()
        .unwrap()
        .to_string();

    let read = served.call(
        "workspace_read",
        serde_json::json!({ "task": &id, "notes": -1 }),
    );
    assert_eq!(read["result"]["isError"], true, "{read}");
    let said = read["result"]["content"][0]["text"].as_str().unwrap();
    assert!(said.contains("0 for all"), "{said}");
}

#[test]
fn reading_a_task_brings_its_page_in_the_text_and_its_latest_notes_with_who_wrote_them() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let id = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "renew the passport", "description": "for the trip in March" }),
    )["result"]["structuredContent"]["id"]
        .as_str()
        .unwrap()
        .to_string();
    served.call(
        "task_edit_steps",
        serde_json::json!({ "action": "add", "task": &id, "steps": ["book the appointment"] }),
    );
    served.call(
        "doc_edit",
        serde_json::json!({ "mode": "append", "doc": &id, "content": "Ruled out the express office: closed on Mondays." }),
    );
    for n in 0..12 {
        served.call(
            "task_note",
            serde_json::json!({ "action": "add", "task": &id, "body": format!("tried door {n}") }),
        );
    }
    served
        .person()
        .notes(person::task(&id), "my own word on it");

    let read = served.call("workspace_read", serde_json::json!({ "task": &id }));
    let kept = &read["result"]["structuredContent"];
    let said = read["result"]["content"][0]["text"].as_str().unwrap();
    assert!(
        said.contains("Ruled out the express office"),
        "the page reaches a client that reads only the text: {said}"
    );
    assert_eq!(said.matches("for the trip in March").count(), 1, "{said}");
    let layered = dual::layered(&read);
    // The layered index names the step up next above its list.
    let named = if layered { 2 } else { 1 };
    assert_eq!(
        said.matches("book the appointment").count(),
        named,
        "{said}"
    );
    if !layered {
        assert!(kept["description"].is_null(), "it is on the page: {kept}");
    }
    assert_eq!(kept["steps"][0]["text"], "book the appointment", "{kept}");
    let journal = kept["journal"].as_array().unwrap();
    assert_eq!(journal.len(), 10, "{kept}");
    assert_eq!(kept["earlier"], 3, "{kept}");
    assert_eq!(journal[9]["by"], "the person", "{kept}");
    assert_eq!(
        journal[0]["by"], "an assistant (another session)",
        "each call is a session of its own: {kept}"
    );
    assert!(said.contains("3 earlier note(s) left out"), "{said}");
    assert!(
        said.contains(", by the person) my own word on it"),
        "{said}"
    );

    let all = served.call(
        "workspace_read",
        serde_json::json!({ "task": &id, "notes": 0 }),
    );
    let kept = &all["result"]["structuredContent"];
    assert_eq!(kept["journal"].as_array().unwrap().len(), 13, "{kept}");
    assert!(kept["earlier"].is_null(), "{kept}");

    let two = served.call(
        "workspace_read",
        serde_json::json!({ "task": &id, "notes": 2 }),
    );
    let kept = &two["result"]["structuredContent"];
    assert_eq!(kept["journal"].as_array().unwrap().len(), 2, "{kept}");
    assert_eq!(kept["earlier"], 11, "{kept}");
}

#[test]
fn several_tasks_go_in_one_call_and_a_bad_one_does_not_take_the_rest() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    served.person().adds_list("Casa");

    let back = served.call(
        "task_create",
        serde_json::json!({ "tasks": [
            { "for": "agent", "title": "llevar el acta", "date": "2026-09-20", "source": "correo#1" },
            { "for": "agent", "title": "sin lista que exista", "list": "Bodega", "source": "correo#2" },
            { "for": "agent", "title": "regar el patio", "list": "Casa", "source": "correo#3" },
            { "for": "agent", "source": "correo#4" }
        ]}),
    );
    let kept = &back["result"]["structuredContent"];
    assert_eq!(kept["written"], serde_json::json!(2), "{back}");
    assert_eq!(kept["refused"], serde_json::json!(2), "{back}");

    let all = kept["tasks"].as_array().unwrap();
    assert!(all[0]["id"].is_string(), "{all:?}");
    assert!(
        all[1]["refused"].as_str().unwrap().contains("Casa"),
        "the refusal comes back with the one that caused it: {all:?}"
    );
    assert!(
        all[2]["id"].is_string(),
        "and the good ones after it still landed"
    );

    let listed = served.call("workspace_search", serde_json::json!({ "by_agent": true }));
    assert_eq!(
        listed["result"]["structuredContent"]["total"],
        serde_json::json!(2)
    );
}

#[test]
fn the_same_source_twice_in_one_batch_is_still_filed_once() {
    let served = Served::new();
    served.person().lets_the_agent_in();

    let back = served.call(
        "task_create",
        serde_json::json!({ "tasks": [
            { "for": "agent", "title": "llevar el acta", "source": "correo#9" },
            { "for": "agent", "title": "llevar el acta otra vez", "source": "correo: #9" }
        ]}),
    );
    let kept = &back["result"]["structuredContent"];
    assert_eq!(kept["written"], serde_json::json!(1), "{back}");
    assert_eq!(
        kept["tasks"][1]["proposed"],
        serde_json::json!(false),
        "{back}"
    );
}

#[test]
fn audit_a_source_with_a_space_before_the_colon_is_still_the_same_source() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "llevar el acta", "source": "sereno#1" }),
    );
    let again = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "otra vez", "source": "sereno : #1" }),
    );
    assert_eq!(
        again["result"]["structuredContent"]["proposed"],
        serde_json::json!(false),
        "{again}"
    );
}

#[test]
fn audit_a_task_the_person_folded_away_stays_out_of_everything() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    served.person().captures("lo de la clinica");
    let told = served.call(
        "workspace_search",
        serde_json::json!({ "query": "clinica" }),
    );
    let id = told["result"]["structuredContent"]["matches"][0]["id"]
        .as_str()
        .unwrap()
        .to_string();
    hide(&served, &id);

    let sifted = served.call("workspace_search", serde_json::json!({ "by_agent": false }));
    let said = format!("{sifted}");
    assert!(
        !said.contains("clinica"),
        "sifting must not reach it: {said}"
    );

    let told = served.call("workspace_resume", serde_json::json!({}));
    assert!(!format!("{told}").contains("clinica"), "{told}");
}

#[test]
fn audit_a_locked_document_is_not_edited_by_naming_a_place_either() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let doc = wrote_paper(
        &served,
        "# Acta\n\n## Uno\n\nlo primero.\n\n## Dos\n\nlo otro.",
    );
    let print = served.call(
        "workspace_read",
        serde_json::json!({ "doc": &doc , "view": "card"}),
    )["result"]["structuredContent"]["print"]
        .as_str()
        .unwrap()
        .to_string();
    lock(&served, &doc);

    let tried = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "patch", "doc": &doc, "section": 1, "print": print, "content": "## Uno\n\notra.\n" }),
    );
    assert_eq!(
        tried["result"]["isError"],
        serde_json::json!(true),
        "{tried}"
    );
    assert!(
        body_of(&served, &doc).contains("lo primero"),
        "nothing changed"
    );
}

#[test]
fn audit_an_archived_document_is_not_added_under_a_heading_either() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let doc = wrote_paper(&served, "# Acta\n\n## Uno\n\nlo primero.");
    served.call(
        "doc_annotate",
        serde_json::json!({ "action": "archive", "docs": [&doc ]}),
    );

    let tried = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "append", "doc": &doc, "under": "Uno", "content": "algo mas" }),
    );
    assert_eq!(
        tried["result"]["isError"],
        serde_json::json!(true),
        "{tried}"
    );
    assert!(!body_of(&served, &doc).contains("algo mas"));
}

#[test]
fn audit_reading_a_part_never_reaches_past_the_document() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let doc = wrote_paper(&served, "# Acta\n\nuno\ndos\n");

    for args in [
        serde_json::json!({ "doc": &doc, "from": 9000, "to": 9999 }),
        serde_json::json!({ "doc": &doc, "from": 0, "to": 0 }),
        serde_json::json!({ "doc": &doc, "section": 9000 }),
        serde_json::json!({ "doc": &doc, "chars": 1, "cursor": 9000 }),
    ] {
        let back = served.call("workspace_read", args.clone());
        assert!(
            back["result"].get("content").is_some(),
            "it answers rather than falling over on {args}: {back}"
        );
    }
}

#[test]
fn audit_an_edit_by_place_cannot_empty_a_document_through_the_back_door() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let doc = wrote_paper(&served, "# Acta\n\nuno\ndos\ntres\n");
    let print = served.call(
        "workspace_read",
        serde_json::json!({ "doc": &doc , "view": "card"}),
    )["result"]["structuredContent"]["print"]
        .as_str()
        .unwrap()
        .to_string();

    let tried = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "patch", "doc": &doc, "from": 1, "print": print, "content": "" }),
    );
    assert_eq!(
        tried["result"]["isError"],
        serde_json::json!(true),
        "{tried}"
    );
    assert!(
        body_of(&served, &doc).contains("uno"),
        "nothing was emptied"
    );
}

#[test]
fn everything_read_out_of_one_place_is_asked_for_by_where_it_came_from() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    served.call(
        "task_create",
        serde_json::json!({ "tasks": [
            { "for": "agent", "title": "llevar el acta", "source": "sereno#1" },
            { "for": "agent", "title": "pagar la cuota", "source": "sereno: #2" },
            { "for": "agent", "title": "algo del correo", "source": "correo#1" }
        ]}),
    );

    let out_of = served.call(
        "workspace_search",
        serde_json::json!({ "from_source": "sereno" }),
    );
    let kept = &out_of["result"]["structuredContent"];
    assert_eq!(kept["total"], serde_json::json!(2), "{out_of}");
    assert!(
        kept["matches"]
            .as_array()
            .unwrap()
            .iter()
            .all(|one| one["source"].as_str().unwrap().starts_with("sereno")),
        "{kept}"
    );

    let narrowed = served.call(
        "workspace_search",
        serde_json::json!({ "from_source": "sereno", "query": "cuota" }),
    );
    assert_eq!(
        narrowed["result"]["structuredContent"]["total"],
        serde_json::json!(1),
        "{narrowed}"
    );
}

#[test]
fn audit_a_document_whose_text_has_not_arrived_is_listed_without_falling_over() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let doc = wrote_paper(&served, "# Acta\n\nlo que se hablo.");
    std::fs::remove_file(
        served
            .home
            .path()
            .join("data/docs")
            .join(format!("{doc}.md")),
    )
    .unwrap();

    let listed = served.call(
        "workspace_search",
        serde_json::json!({ "mode": "folder", "scope": "either" }),
    );
    assert!(listed["result"].get("content").is_some(), "{listed}");
    let one = &listed["result"]["structuredContent"]["docs"][0];
    assert!(one["print"].is_null(), "nothing is claimed about it: {one}");

    let asked = served.call(
        "workspace_read",
        serde_json::json!({ "doc": &doc , "view": "card"}),
    );
    assert_eq!(
        asked["result"]["isError"],
        serde_json::json!(true),
        "{asked}"
    );
    assert!(
        asked["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("arriving"),
        "and it says why: {asked}"
    );
}

#[test]
fn audit_what_a_document_says_is_data_and_never_a_heading_it_is_not() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let doc = wrote_paper(
        &served,
        "# Acta\n\n```text\n## Not a heading\n```\n\n## Real one\n\nlo dicho.",
    );

    let seen = served.call(
        "workspace_read",
        serde_json::json!({ "doc": &doc , "view": "card"}),
    );
    let outline = seen["result"]["structuredContent"]["outline"]
        .as_array()
        .unwrap();
    assert_eq!(outline.len(), 2, "the fenced one is code: {outline:?}");
    assert_eq!(outline[1]["title"], serde_json::json!("Real one"));
}

#[test]
fn audit_a_batch_is_bounded_and_says_so_rather_than_writing_part_of_it() {
    let served = Served::new();
    served.person().lets_the_agent_in();

    let many: Vec<serde_json::Value> = (0..40)
        .map(|n| serde_json::json!({ "title": format!("tarea {n}"), "source": format!("x#{n}") }))
        .collect();
    let turned = served.call("task_create", serde_json::json!({ "tasks": many }));
    assert_eq!(
        turned["result"]["isError"],
        serde_json::json!(true),
        "{turned}"
    );

    let after = served.call("workspace_search", serde_json::json!({ "by_agent": true }));
    assert_eq!(
        after["result"]["structuredContent"]["total"],
        serde_json::json!(0),
        "not one of them was written: {after}"
    );
}

#[test]
fn what_one_agent_worked_out_is_there_for_the_next_without_the_document() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let doc = wrote_paper(
        &served,
        "# Acta del comite\n\n## El riego\n\nqueda para mayo.\n\n## El porton\n\npara abril.",
    );

    let kept = served.call(
        "doc_annotate",
        serde_json::json!({ "action": "summarize",
            "docs": [&doc],
            "summary": "Lo acordado sobre el riego y el porton en el comite de marzo.",
            "notes": "El riego esta en la seccion 1, el porton en la 2."
        }),
    );
    assert!(kept["result"]["isError"] != true, "{kept}");

    let seen = served.call(
        "workspace_read",
        serde_json::json!({ "doc": &doc , "view": "card"}),
    );
    let gist = &seen["result"]["structuredContent"]["gist"];
    assert!(
        gist["summary"].as_str().unwrap().contains("el riego"),
        "{gist}"
    );
    assert!(
        gist["notes"].as_str().unwrap().contains("seccion 1"),
        "{gist}"
    );
    assert_eq!(gist["by_agent"], serde_json::json!(true), "{gist}");
    assert!(
        gist["stale"].is_null(),
        "it describes the text as it reads: {gist}"
    );

    let listed = served.call(
        "workspace_search",
        serde_json::json!({ "mode": "folder", "scope": "either" }),
    );
    let one = &listed["result"]["structuredContent"]["docs"][0];
    assert!(
        one["gist"]["summary"].is_string(),
        "the list carries it: {one}"
    );
    assert!(one["gist"]["notes"].is_null(), "but not the notes: {one}");
}

#[test]
fn a_summary_of_a_document_that_moved_says_so_rather_than_lying() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let doc = wrote_paper(&served, "# Acta\n\nEl riego queda para mayo.");
    served.call(
        "doc_annotate",
        serde_json::json!({ "action": "summarize", "docs": [&doc], "summary": "El riego queda para mayo." }),
    );

    std::thread::sleep(std::time::Duration::from_millis(20));
    served.call(
        "doc_edit",
        serde_json::json!({ "mode": "append", "doc": &doc, "content": "Y el porton, para abril." }),
    );

    let seen = served.call(
        "workspace_read",
        serde_json::json!({ "doc": &doc , "view": "card"}),
    );
    let gist = &seen["result"]["structuredContent"]["gist"];
    assert_eq!(gist["stale"], serde_json::json!(true), "{seen}");
    assert!(
        gist["summary"].as_str().unwrap().contains("mayo"),
        "what was said is still handed back, marked old: {gist}"
    );
}

#[test]
fn what_an_agent_remembers_travels_in_the_log_and_never_into_the_document() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let doc = wrote_paper(&served, "# Acta\n\nlo que se hablo.");
    served.call(
        "doc_annotate",
        serde_json::json!({ "action": "summarize", "docs": [&doc], "summary": "un secreto de trabajo" }),
    );

    let store = served.home.path().join("data/store");
    let mut written = String::new();
    for dir in std::fs::read_dir(&store).unwrap().filter_map(Result::ok) {
        if let Ok(said) = std::fs::read_to_string(dir.path().join("active.tisty")) {
            written.push_str(&said);
        }
    }
    let line = written
        .lines()
        .find(|one| one.contains("un secreto de trabajo"))
        .unwrap_or_else(|| panic!("it travels in the log: {written}"));
    let said: serde_json::Value = serde_json::from_str(line).unwrap();
    assert_eq!(said["op"], "doc.gist", "{line}");
    assert_eq!(said["opt"], true, "an older Tisty skips it: {line}");
    let fields: Vec<&String> = said["d"].as_object().unwrap().keys().collect();
    assert_eq!(
        fields,
        ["print", "summary"],
        "the note carries no time of its own, its event dates it: {line}"
    );
    let body = std::fs::read_to_string(
        served
            .home
            .path()
            .join("data/docs")
            .join(format!("{doc}.md")),
    )
    .unwrap();
    assert!(!body.contains("un secreto"), "nor in the document: {body}");
}

#[test]
fn an_export_never_carries_what_an_agent_noted_about_the_document() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let doc = wrote_paper(&served, "# Acta\n\nlo que se hablo.");
    let kept = served.call(
        "doc_annotate",
        serde_json::json!({ "action": "summarize", "docs": [&doc], "summary": "un secreto de trabajo", "notes": "la seccion de abril" }),
    );
    assert_eq!(kept["result"]["structuredContent"]["kept"], true, "{kept}");
    let out = tempfile::Builder::new()
        .tempdir_in(std::env::temp_dir())
        .unwrap();

    let said = served.call(
        "file_transfer",
        serde_json::json!({ "action": "export_doc", "doc": &doc, "path": out.path().to_str().unwrap() }),
    );

    assert_ne!(said["result"]["isError"], true, "{said}");
    let mut written = String::new();
    let mut walk = vec![out.path().to_path_buf()];
    while let Some(at) = walk.pop() {
        for one in std::fs::read_dir(&at).unwrap().flatten() {
            match one.path().is_dir() {
                true => walk.push(one.path()),
                false => written.push_str(&std::fs::read_to_string(one.path()).unwrap_or_default()),
            }
        }
    }
    assert!(written.contains("lo que se hablo"), "{written}");
    assert!(
        !written.contains("un secreto") && !written.contains("la seccion de abril"),
        "the note is for the next agent, never for whoever reads the copy: {written}"
    );
}

#[test]
fn saying_nothing_about_a_document_is_refused_rather_than_kept() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let doc = wrote_paper(&served, "# Acta\n\nlo que se hablo.");

    let empty = served.call(
        "doc_annotate",
        serde_json::json!({ "action": "summarize", "docs": [&doc ]}),
    );
    assert_eq!(
        empty["result"]["isError"],
        serde_json::json!(true),
        "{empty}"
    );

    let long = served.call(
        "doc_annotate",
        serde_json::json!({ "action": "summarize", "docs": [&doc], "summary": "a".repeat(2_100) }),
    );
    assert_eq!(long["result"]["isError"], serde_json::json!(true), "{long}");

    let lost = served.call(
        "doc_annotate",
        serde_json::json!({ "action": "summarize", "docs": ["no-esta-0001"], "summary": "algo" }),
    );
    assert_eq!(lost["result"]["isError"], serde_json::json!(true), "{lost}");
}

#[test]
fn the_print_read_hands_back_is_the_print_of_the_very_text_it_handed_back() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let made = served.call(
        "doc_create",
        serde_json::json!({ "body": "# Acta

sin tocar." }),
    );
    let name = made["result"]["structuredContent"]["doc"].as_str().unwrap();

    let read = served.call("workspace_read", serde_json::json!({ "doc": name }));
    let print = read["result"]["structuredContent"]["print"]
        .as_str()
        .unwrap()
        .to_string();
    let body = read["result"]["structuredContent"]["body"]
        .as_str()
        .unwrap()
        .to_string();

    let again = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "rewrite", "doc": name, "print": print, "content": body }),
    );

    assert!(
        again["result"]["isError"] != true,
        "writing back the very body it read has to be taken: {again}"
    );
}

#[test]
fn a_document_that_moved_since_it_was_read_keeps_what_the_person_put_there() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let made = served.call(
        "doc_create",
        serde_json::json!({ "body": "# Acta

lo primero." }),
    );
    let name = made["result"]["structuredContent"]["doc"].as_str().unwrap();

    let read = served.call("workspace_read", serde_json::json!({ "doc": name }));
    let print = read["result"]["structuredContent"]["print"]
        .as_str()
        .unwrap()
        .to_string();

    served.call(
        "doc_edit",
        serde_json::json!({ "mode": "append", "doc": name, "content": "lo que escribio la persona." }),
    );

    let again = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "rewrite", "doc": name, "print": print, "content": "# Acta

solo lo mio." }),
    );

    assert_eq!(again["result"]["isError"], true, "{again}");
    let why = again["result"]["content"][0]["text"].as_str().unwrap();
    assert!(
        why.contains("lo que escribio la persona"),
        "it has to hand back what the document says now: {why}"
    );
    assert!(
        why.contains("print: "),
        "and the print that goes with it, so no second read is needed: {why}"
    );

    let back = served.call("workspace_read", serde_json::json!({ "doc": name }));
    let text = back["result"]["content"][0]["text"].as_str().unwrap();
    assert!(text.contains("lo que escribio la persona"), "{text}");
    assert!(!text.contains("solo lo mio"), "{text}");
}

#[test]
fn what_the_person_hid_is_out_of_reach_and_not_even_counted() {
    let served = Served::new();
    served
        .person()
        .describes(served.person().id_of("algo mio"), "what I tell nobody");
    served.person().lets_the_agent_in();
    let found = served.call(
        "workspace_search",
        serde_json::json!({ "query": "algo mio" }),
    );
    let id = found["result"]["structuredContent"]["matches"][0]["id"]
        .as_str()
        .unwrap()
        .to_string();

    served.person().tags(person::task(&id), "privado");
    hide(&served, &id);

    let after = served.call(
        "workspace_search",
        serde_json::json!({ "query": "algo mio" }),
    );
    let read = served.call("workspace_read", serde_json::json!({ "task": &id }));

    assert_eq!(
        after["result"]["structuredContent"]["total"], 0,
        "counting it would say the thing exists: {after}"
    );
    assert_eq!(read["result"]["isError"], true, "{read}");
    assert!(
        !read["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("nobody")
    );
}

/// The window locks a document; the terminal has no command for it, so the event goes in by hand.
fn lock(served: &Served, file: &str) {
    let store = served.home.path().join("data/store");
    let dirs: Vec<std::path::PathBuf> = std::fs::read_dir(&store)
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|at| at.is_dir())
        .collect();

    let mut id = None;
    let mut last: Option<jiff::Timestamp> = None;
    for dir in &dirs {
        let Ok(held) = std::fs::read_to_string(dir.join("active.tisty")) else {
            continue;
        };
        for one in held
            .lines()
            .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        {
            if one["op"] == "doc.add" && one["d"]["file"] == file {
                id = one["id"].as_str().map(str::to_string);
            }
            if let Some(ts) = one["ts"].as_str().and_then(|s| s.parse().ok())
                && last.is_none_or(|had| ts > had)
            {
                last = Some(ts);
            }
        }
    }
    let id = id.expect("the document was written into the log");
    let dir = dirs.first().expect("a device wrote something");
    let by = dir.file_name().unwrap().to_string_lossy().into_owned();
    let at = dir.join("active.tisty");
    let mut held = std::fs::read_to_string(&at).unwrap();
    let ts = last.unwrap() + jiff::SignedDuration::from_secs(1);
    held.push_str(&format!(
        r#"{{"v":7,"ts":"{ts}","by":"{by}","op":"doc.lock","id":"{id}"}}"#
    ));
    held.push('\n');
    std::fs::write(&at, held).unwrap();
}

/// Hiding is the person's hand: written into their own directory, never the agent's, which the
/// replay would let go of.
fn hide(served: &Served, id: &str) {
    let dir = the_persons_directory(served);
    let by = dir.file_name().unwrap().to_string_lossy().into_owned();
    let at = dir.join("active.tisty");
    let mut held = std::fs::read_to_string(&at).unwrap();
    let last = held
        .lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .filter_map(|one| one["ts"].as_str()?.parse::<jiff::Timestamp>().ok())
        .max()
        .unwrap();
    // After everything any machine wrote, or a slow runner puts the hide before the task it hides.
    let ts = jiff::Timestamp::now().max(last + jiff::SignedDuration::from_secs(1));
    held.push_str(&format!(
        r#"{{"v":7,"ts":"{ts}","by":"{by}","op":"task.hide","id":"{id}"}}"#
    ));
    held.push('\n');
    std::fs::write(&at, held).unwrap();
}

#[test]
fn what_it_reads_does_not_carry_the_shape_of_the_persons_disk() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let loose = std::env::temp_dir().join("tisty-test-private.txt");
    std::fs::write(&loose, "evidence").unwrap();
    served
        .person()
        .attaches(served.person().id_of("algo mio"), &loose);

    let found = served.call(
        "workspace_search",
        serde_json::json!({ "query": "algo mio" }),
    );
    let id = found["result"]["structuredContent"]["matches"][0]["id"]
        .as_str()
        .unwrap()
        .to_string();
    let read = served.call("workspace_read", serde_json::json!({ "task": id }));

    let whole = read["result"]["content"][0]["text"].as_str().unwrap();
    assert!(
        whole.contains("tisty-test-private.txt"),
        "the card stays: {whole}"
    );
    assert!(
        !whole.contains(&std::env::temp_dir().to_string_lossy().to_string()),
        "the agent gets the card, not the shape of a home directory: {whole}"
    );
    let _ = std::fs::remove_file(&loose);
}

#[test]
fn a_document_that_is_not_there_says_so_and_a_task_id_is_not_one() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let filed = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "a task, not a doc" }),
    );
    let id = filed["result"]["structuredContent"]["id"].as_str().unwrap();

    for asked in ["no-such-doc-0001", id] {
        let said = served.call("workspace_read", serde_json::json!({ "doc": asked }));
        assert_eq!(said["result"]["isError"], true, "{asked}: {said}");
    }
}

#[test]
fn two_documents_with_the_same_body_are_two_documents() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let body = serde_json::json!({ "body": "# Same

words." });

    let one = served.call("doc_create", body.clone());
    let two = served.call("doc_create", body);

    assert_ne!(
        one["result"]["structuredContent"]["doc"], two["result"]["structuredContent"]["doc"],
        "writing never overwrites, so it cannot collide either"
    );
}

/// The greeting names the client; every event that session writes carries the name, and what
/// the agent reads back says it in words.
#[test]
fn what_a_session_writes_says_which_client_spoke() {
    let served = Served::new();
    served.person().lets_the_agent_in();

    let said = served.talk(&[
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"claude-code","version":"1"}}}"#,
        r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"task_create","arguments":{ "for": "agent", "title":"pasar biome"}}}"#,
    ]);
    let id = said[1]["result"]["structuredContent"]["id"]
        .as_str()
        .unwrap()
        .to_string();

    let held = std::fs::read_dir(served.home.path().join("data/store"))
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.path().join("active.tisty"))
        .filter_map(|at| std::fs::read_to_string(at).ok())
        .collect::<String>();
    assert!(
        held.lines()
            .any(|line| line.contains("\"task.add\"") && line.contains("\"via\":\"claude-code\"")),
        "the event carries the client: {held}"
    );

    let read = served.call("workspace_read", serde_json::json!({ "task": &id }));
    assert_eq!(
        read["result"]["structuredContent"]["via"], "Claude Code",
        "{read}"
    );
}

/// Every client on a machine speaks through the one agent device, so «you already said» is
/// only true of the same hand: another client is told which one spoke, by the name people read.
#[test]
fn a_second_client_is_told_which_hand_already_said_it_was_done() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let greeting = |name: &str| {
        format!(
            r#"{{"jsonrpc":"2.0","id":1,"method":"initialize","params":{{"protocolVersion":"2025-06-18","capabilities":{{}},"clientInfo":{{"name":"{name}","version":"1"}}}}}}"#
        )
    };
    let said = served.talk(&[
        &greeting("claude-code"),
        r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"task_create","arguments":{ "for": "agent", "title":"pasar biome"}}}"#,
    ]);
    let id = said[1]["result"]["structuredContent"]["id"]
        .as_str()
        .unwrap()
        .to_string();
    let done = serde_json::json!({
        "jsonrpc": "2.0", "id": 3, "method": "tools/call",
        "params": { "name": "task_resolve", "arguments": { "outcome": "done", "task": id, "body": "0 errores" } },
    })
    .to_string();
    let first = served.talk(&[&greeting("claude-code"), &done]);
    assert_ne!(first[1]["result"]["isError"], true, "{first:?}");

    let again = served.talk(&[&greeting("claude-code"), &done]);
    let text = again[1]["result"]["content"][0]["text"].as_str().unwrap();
    assert!(text.starts_with("you already said"), "{text}");

    let other = served.talk(&[&greeting("codex-mcp-client"), &done]);
    let text = other[1]["result"]["content"][0]["text"].as_str().unwrap();
    assert!(
        text.starts_with("Claude Code already said"),
        "another hand, named as the person knows it: {text}"
    );
}

/// A greeting of the newer era carries the client in `_meta`, the way the server names itself.
#[test]
fn a_client_named_in_meta_is_kept_too() {
    let served = Served::new();
    served.person().lets_the_agent_in();

    let said = served.talk(&[
        r#"{"jsonrpc":"2.0","id":1,"method":"server/discover","params":{"_meta":{"io.modelcontextprotocol/protocolVersion":"2026-07-28","io.modelcontextprotocol/clientInfo":{"name":"codex","version":"2"}}}}"#,
        r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"task_create","arguments":{ "for": "agent", "title":"pasar biome"}}}"#,
    ]);
    let id = said[1]["result"]["structuredContent"]["id"]
        .as_str()
        .unwrap()
        .to_string();

    let read = served.call("workspace_read", serde_json::json!({ "task": &id }));
    assert_eq!(
        read["result"]["structuredContent"]["via"], "Codex",
        "{read}"
    );
}

#[test]
fn a_client_of_either_era_gets_an_answer_it_understands() {
    let served = Served::new();

    let said = served.talk(&[
        r#"{"jsonrpc":"2.0","id":1,"method":"server/discover","params":{"_meta":{"io.modelcontextprotocol/protocolVersion":"2026-07-28"}}}"#,
        r#"{"jsonrpc":"2.0","id":2,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"old","version":"1"}}}"#,
        r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
    ]);

    assert_eq!(said.len(), 2, "a notification takes no answer: {said:?}");
    assert!(
        said[0]["result"]["supportedVersions"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v == "2026-07-28")
    );
    assert_eq!(said[1]["result"]["protocolVersion"], "2025-06-18");
    assert!(said[1]["result"]["instructions"].is_string());
}

impl Served {
    fn put_away(&self, doc: &str) {
        let paths = tisty_core::Paths::new(
            self.home.path().join("data"),
            self.home.path().join("config"),
        );
        let state = tisty_core::cache::project(&paths.store(), paths.cache()).unwrap();
        let id = state.docs.values().find(|one| one.file == doc).unwrap().id;
        let who = tisty_core::Config::load_or_init(&paths)
            .unwrap()
            .agent_id
            .unwrap();
        tisty_core::Store::open(paths.store(), who)
            .unwrap()
            .append(tisty_core::Op::DocArchive { id })
            .unwrap();
    }

    fn shelve_folder(&self, named: &str) {
        let paths = tisty_core::Paths::new(
            self.home.path().join("data"),
            self.home.path().join("config"),
        );
        let state = tisty_core::cache::project(&paths.store(), paths.cache()).unwrap();
        let id = state
            .folders
            .values()
            .find(|one| one.name == named)
            .unwrap()
            .id;
        let who = tisty_core::Config::load_or_init(&paths)
            .unwrap()
            .agent_id
            .unwrap();
        tisty_core::Store::open(paths.store(), who)
            .unwrap()
            .append(tisty_core::Op::FolderArchive { id })
            .unwrap();
    }
}

#[test]
fn a_folder_in_the_archive_takes_no_writing_of_any_kind() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    served.call(
        "doc_organize",
        serde_json::json!({ "action": "create_folder", "name": "Linio", "icon": "work" }),
    );
    let made = served.call(
        "doc_create",
        serde_json::json!({ "body": "# Antifraude

Lo de entonces.", "folder": "Linio" }),
    );
    let doc = made["result"]["structuredContent"]["doc"]
        .as_str()
        .unwrap()
        .to_string();
    served.shelve_folder("Linio");

    let said = |call: serde_json::Value| call["result"]["content"][0]["text"].to_string();

    let anew = said(served.call(
        "doc_create",
        serde_json::json!({ "body": "# Otro

Algo.", "folder": "Linio" }),
    ));
    assert!(anew.contains("archive"), "nothing new goes in: {anew}");

    let styled = said(served.call(
        "doc_organize",
        serde_json::json!({ "action": "create_folder", "name": "Linio", "icon": "home" }),
    ));
    assert!(styled.contains("archive"), "nor is it restyled: {styled}");

    let nested = said(served.call(
        "doc_organize",
        serde_json::json!({ "action": "create_folder", "name": "BOB", "folder": "Linio" }),
    ));
    assert!(nested.contains("archive"), "nor nested into: {nested}");

    let more = said(served.call(
        "doc_edit",
        serde_json::json!({ "mode": "append", "doc": doc, "content": "Una linea mas." }),
    ));
    assert!(more.contains("put away"), "nor written in: {more}");

    let moved = said(served.call(
        "doc_organize",
        serde_json::json!({ "action": "file", "docs": [doc ]}),
    ));
    assert!(moved.contains("archive"), "nor moved out of it: {moved}");

    let back = said(served.call(
        "doc_annotate",
        serde_json::json!({ "action": "unarchive", "docs": [doc ]}),
    ));
    assert!(
        back.contains("folder"),
        "only the folder comes back, and only from the window: {back}"
    );
}

#[test]
fn what_a_shelved_folder_holds_still_reads_and_is_listed_as_put_away() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    served.call(
        "doc_organize",
        serde_json::json!({ "action": "create_folder", "name": "Linio", "icon": "work" }),
    );
    let made = served.call(
        "doc_create",
        serde_json::json!({ "body": "# Antifraude

Contratos de entonces.", "folder": "Linio" }),
    );
    let doc = made["result"]["structuredContent"]["doc"]
        .as_str()
        .unwrap()
        .to_string();
    served.shelve_folder("Linio");

    let read = served.call("workspace_read", serde_json::json!({ "doc": doc }));
    assert_eq!(
        read["result"]["structuredContent"]["archived"], true,
        "{read}"
    );
    assert!(
        read["result"]["structuredContent"]["body"]
            .as_str()
            .unwrap()
            .contains("Contratos"),
        "reading it is still fine: {read}"
    );

    assert_eq!(
        served.call(
            "workspace_search",
            serde_json::json!({ "mode": "folder", "scope": "open" })
        )["result"]["structuredContent"]["total"],
        0,
        "the open list stops naming it"
    );
    assert_eq!(
        served.call(
            "workspace_search",
            serde_json::json!({ "mode": "folder", "scope": "archive" })
        )["result"]["structuredContent"]["total"],
        1,
        "and the archive names it"
    );
    assert_eq!(
        served.call(
            "workspace_search",
            serde_json::json!({ "query": "contratos", "scope": "open" })
        )["result"]["structuredContent"]["docsTotal"],
        0,
        "searching the open shelf does not turn it up"
    );
}

#[test]
fn what_is_written_is_listed_again_with_the_folder_it_sits_in() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    served.call(
        "doc_organize",
        serde_json::json!({ "action": "create_folder", "name": "Condominio", "icon": "home" }),
    );
    served.call(
        "doc_create",
        serde_json::json!({ "body": "# Acta de marzo\n\nSe habló del riego.", "folder": "condominio" }),
    );

    let listed = served.call(
        "workspace_search",
        serde_json::json!({ "mode": "folder", "scope": "either" }),
    );
    let held = &listed["result"]["structuredContent"];

    assert_eq!(held["total"], 1, "{listed}");
    assert_eq!(held["docs"][0]["title"], "Acta de marzo");
    assert_eq!(held["docs"][0]["folder"], "Condominio");
    assert!(
        held["docs"][0]["archived"].is_null(),
        "put away is the exception, so only that is said"
    );
    assert!(held["docs"][0]["print"].is_null(), "{listed}");
    assert!(held["docs"][0]["words"].is_number(), "{listed}");
    assert!(
        held["folders"].is_null(),
        "the folder tree is the biggest thing a listing carries and is only sent when asked \
         for: {listed}"
    );

    let asked = served.call("workspace_search", serde_json::json!({}));
    let held = &asked["result"]["structuredContent"];
    assert_eq!(held["folders"][0]["folder"], "Condominio");
    assert_eq!(held["folders"][0]["docs"], 1);
}

#[test]
fn a_folder_that_is_already_there_is_used_instead_of_made_twice() {
    let served = Served::new();
    served.person().lets_the_agent_in();

    let made = served.call(
        "doc_organize",
        serde_json::json!({ "action": "create_folder", "name": "Trabajo" }),
    );
    let again = served.call(
        "doc_organize",
        serde_json::json!({ "action": "create_folder", "name": "  trabajo  " }),
    );

    assert_eq!(made["result"]["structuredContent"]["made"], true);
    assert_eq!(again["result"]["structuredContent"]["made"], false);
    assert_eq!(
        made["result"]["structuredContent"]["id"],
        again["result"]["structuredContent"]["id"]
    );
    assert_eq!(
        served.call("workspace_search", serde_json::json!({}))["result"]["structuredContent"]["folders"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn a_folder_is_refused_a_name_that_would_not_fit_the_rail_or_an_icon_that_does_not_exist() {
    let served = Served::new();
    served.person().lets_the_agent_in();

    let long = served.call(
        "doc_organize",
        serde_json::json!({ "action": "create_folder", "name": "a".repeat(41) }),
    );
    let drawn = served.call(
        "doc_organize",
        serde_json::json!({ "action": "create_folder", "name": "Casa", "icon": "unicorn" }),
    );

    assert_eq!(long["result"]["isError"], true, "{long}");
    assert_eq!(drawn["result"]["isError"], true, "{drawn}");
    assert!(
        drawn["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("icons/<family or word>"),
        "the refusal has to say where to find a name that works: {drawn}"
    );
}

#[test]
fn a_document_moves_into_a_folder_and_back_out_of_every_folder() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    served.call(
        "doc_organize",
        serde_json::json!({ "action": "create_folder", "name": "Casa" }),
    );
    let made = served.call(
        "doc_create",
        serde_json::json!({ "body": "# Riego\n\nla manguera." }),
    );
    let doc = made["result"]["structuredContent"]["doc"]
        .as_str()
        .unwrap()
        .to_string();

    let filed = served.call(
        "doc_organize",
        serde_json::json!({ "action": "file", "docs": [doc], "folder": "Casa" }),
    );
    assert_eq!(filed["result"]["structuredContent"]["folder"], "Casa");

    let out = served.call(
        "doc_organize",
        serde_json::json!({ "action": "file", "docs": [doc ]}),
    );
    assert!(
        out["result"]["structuredContent"]["folder"].is_null(),
        "{out}"
    );

    let missing = served.call(
        "doc_organize",
        serde_json::json!({ "action": "file", "docs": [doc], "folder": "no existe" }),
    );
    assert_eq!(missing["result"]["isError"], true, "{missing}");
}

#[test]
fn a_document_is_found_by_its_words_in_any_order_and_without_the_accent() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    served.call(
        "doc_create",
        serde_json::json!({ "body": "# Multilogin B2B — Análisis del repositorio\n\nNotas de la revisión." }),
    );

    for asked in [
        "analisis",
        "ANÁLISIS",
        "multilogin repositorio",
        "análisis multilogin",
    ] {
        let said = served.call("workspace_search", serde_json::json!({ "query": asked }));
        let docs = said["result"]["structuredContent"]["docs"]
            .as_array()
            .unwrap();

        assert_eq!(docs.len(), 1, "{asked} no lo encuentra: {said}");
    }
    let most = served.call(
        "workspace_search",
        serde_json::json!({ "query": "multilogin dentista" }),
    );
    let held = &most["result"]["structuredContent"];
    assert_eq!(held["every_word"], false, "{most}");
    assert_eq!(
        held["docs"].as_array().unwrap().len(),
        1,
        "sin todas las palabras, lo que tiene más: {most}"
    );
    let nothing = served.call(
        "workspace_search",
        serde_json::json!({ "query": "dentista" }),
    );
    assert!(
        nothing["result"]["structuredContent"]["docs"]
            .as_array()
            .unwrap()
            .is_empty(),
        "una palabra que nadie tiene no trae nada: {nothing}"
    );
}

#[test]
fn a_document_put_away_still_reads_but_says_it_was_put_away() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let made = served.call(
        "doc_create",
        serde_json::json!({ "body": "# Presupuesto viejo\n\nDel año pasado." }),
    );
    let doc = made["result"]["structuredContent"]["doc"]
        .as_str()
        .unwrap()
        .to_string();
    served.put_away(&doc);

    let read = served.call("workspace_read", serde_json::json!({ "doc": doc }));
    let held = &read["result"]["structuredContent"];

    assert_eq!(held["archived"], true, "{read}");
    assert!(held["body"].as_str().unwrap().contains("año pasado"));
    assert!(
        read["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("put away"),
        "reading it is fine, not saying so is not: {read}"
    );

    let found = served.call(
        "workspace_search",
        serde_json::json!({ "query": "presupuesto" }),
    );
    assert_eq!(
        found["result"]["structuredContent"]["docs"][0]["archived"], true,
        "{found}"
    );
    assert_eq!(
        served.call(
            "workspace_search",
            serde_json::json!({ "mode": "folder", "scope": "open" })
        )["result"]["structuredContent"]["total"],
        0
    );
}

#[test]
fn paging_past_the_tasks_pages_the_documents_too_and_total_still_says_how_many() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    served.call(
        "doc_create",
        serde_json::json!({ "body": "# Riego\n\nla manguera del patio." }),
    );
    for n in 0..3 {
        served.call(
            "task_create",
            serde_json::json!({ "for": "agent", "title": format!("regar el patio {n}") }),
        );
    }

    let second = served.call(
        "workspace_search",
        serde_json::json!({ "query": "patio", "limit": 2, "after": 2 }),
    );
    let held = &second["result"]["structuredContent"];

    assert_eq!(held["total"], 3, "{second}");
    assert_eq!(held["matches"].as_array().unwrap().len(), 1);
    assert_eq!(held["docsTotal"], 1, "{second}");
    assert_eq!(
        held["docs"].as_array().unwrap().len(),
        0,
        "`after` pages the documents too, so the one document is already behind: {second}"
    );
    assert!(held.get("past_end").is_none(), "{second}");
    assert!(
        second["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("The 1 document(s) matching came on the pages before `after` 2."),
        "the document emptied out says where it went: {second}"
    );
}

#[test]
fn find_shows_ten_tasks_unless_more_are_asked_for() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    for n in 0..12 {
        served.call(
            "task_create",
            serde_json::json!({ "for": "agent", "title": format!("regar el patio {n}") }),
        );
    }

    let found = served.call("workspace_search", serde_json::json!({ "query": "patio" }));
    let held = &found["result"]["structuredContent"];
    assert_eq!(held["total"], 12, "{found}");
    assert_eq!(held["matches"].as_array().unwrap().len(), 10, "{found}");

    let all = served.call(
        "workspace_search",
        serde_json::json!({ "query": "patio", "limit": 12 }),
    );
    assert_eq!(
        all["result"]["structuredContent"]["matches"]
            .as_array()
            .unwrap()
            .len(),
        12,
        "{all}"
    );
}

fn noted_far_into_a_long_line(served: &Served) -> String {
    let id = agents_task(served, "move payments to v2");
    let long = format!(
        "{}the idempotency key is kept 90 days{}",
        "before ".repeat(40),
        " after".repeat(40)
    );
    served.call(
        "task_note",
        serde_json::json!({ "action": "add", "task": &id, "body": long }),
    );
    id
}

#[test]
fn the_line_find_quotes_is_cut_short_around_the_word_it_was_found_by() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    noted_far_into_a_long_line(&served);

    let found = served.call(
        "workspace_search",
        serde_json::json!({ "query": "idempotency" }),
    );
    let hit = &found["result"]["structuredContent"]["matches"][0];
    let line = hit["line"].as_str().unwrap_or_default();

    assert_eq!(hit["in"], "journal", "{found}");
    assert_eq!(line.chars().count(), 120, "{line}");
    assert!(line.contains("idempotency key"), "{line}");
    assert!(line.starts_with('…') && line.ends_with('…'), "{line}");
    assert!(text_of(&found).contains(line), "{found}");
}

#[test]
fn find_asked_for_titles_alone_leaves_every_line_out() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    noted_far_into_a_long_line(&served);
    wrote_paper(&served, "# Retries\n\nIdempotency keys are kept 90 days.");

    let found = served.call(
        "workspace_search",
        serde_json::json!({ "query": "idempotency", "lines": false }),
    );
    let held = &found["result"]["structuredContent"];

    assert_eq!(
        held["matches"][0]["title"], "move payments to v2",
        "{found}"
    );
    assert!(held["matches"][0]["line"].is_null(), "{found}");
    assert!(held["matches"][0]["in"].is_null(), "{found}");
    assert_eq!(held["docs"][0]["title"], "Retries", "{found}");
    assert_eq!(held["docs"][0]["line"], "", "{found}");
    let said = text_of(&found);
    assert!(!said.contains("kept 90 days"), "{said}");
}

#[test]
fn adding_to_a_document_keeps_every_byte_that_was_there() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let made = served.call(
        "doc_create",
        serde_json::json!({ "body": "# Minuta del lunes\n\nSe habló del riego." }),
    );
    let doc = made["result"]["structuredContent"]["doc"]
        .as_str()
        .unwrap()
        .to_string();

    let added = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "append", "doc": doc, "content": "Se acordó llamar al gásfiter." }),
    );

    assert_eq!(
        added["result"]["isError"],
        serde_json::Value::Null,
        "{added}"
    );
    let whole = served.call("workspace_read", serde_json::json!({ "doc": doc }));
    let body = whole["result"]["structuredContent"]["body"]
        .as_str()
        .unwrap();

    assert_eq!(
        body,
        "# Minuta del lunes\n\nSe habló del riego.\n\nSe acordó llamar al gásfiter.\n"
    );
    assert_eq!(
        whole["result"]["structuredContent"]["title"], "Minuta del lunes",
        "the title is the first line and adding never touches it"
    );
}

#[test]
fn nothing_is_added_to_a_document_that_is_not_there_or_was_put_away() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let made = served.call(
        "doc_create",
        serde_json::json!({ "body": "# Viejo\n\nalgo." }),
    );
    let doc = made["result"]["structuredContent"]["doc"]
        .as_str()
        .unwrap()
        .to_string();

    let missing = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "append", "doc": "no-such-doc-0001", "content": "hola" }),
    );
    assert_eq!(missing["result"]["isError"], true, "{missing}");

    served.put_away(&doc);
    let away = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "append", "doc": doc, "content": "hola" }),
    );

    assert_eq!(away["result"]["isError"], true, "{away}");
    assert!(
        away["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("put away"),
        "{away}"
    );
    let whole = served.call("workspace_read", serde_json::json!({ "doc": doc }));
    assert!(
        !whole["result"]["structuredContent"]["body"]
            .as_str()
            .unwrap()
            .contains("hola"),
        "a refusal that wrote anyway is worse than no refusal: {whole}"
    );
}

#[test]
fn what_is_added_from_elsewhere_reaches_a_document_in_the_tisty_language() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let made = served.call(
        "doc_create",
        serde_json::json!({ "body": "# Acta\n\nuno." }),
    );
    let doc = made["result"]["structuredContent"]["doc"]
        .as_str()
        .unwrap()
        .to_string();

    let added = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "append", "doc": doc, "content": "dos <i>y</i> tres" }),
    );

    assert_ne!(added["result"]["isError"], true, "{added}");
    assert!(
        added["result"]["structuredContent"]["turned"].is_array(),
        "{added}"
    );
    let whole = served.call("workspace_read", serde_json::json!({ "doc": doc }));
    assert!(
        whole["result"]["structuredContent"]["body"]
            .as_str()
            .unwrap()
            .contains("dos *y* tres"),
        "{whole}"
    );
}

#[test]
fn a_name_that_is_not_here_hands_back_the_one_that_is() {
    let served = Served::new();
    served.person().lets_the_agent_in();

    for (asked, expected) in [
        ("delete_doc", "`doc_annotate`"),
        ("erase_doc", "`doc_annotate`"),
        ("unarchive_doc", "`doc_annotate`"),
        ("complete_task", "`task_resolve`"),
        ("close_task", "`task_resolve`"),
        ("delete_task", "`task_note`"),
        ("archived_tasks", "`workspace_search`"),
        ("completed_tasks", "`workspace_search`"),
        ("list_docs", "`workspace_search`"),
    ] {
        let said = served.call(asked, serde_json::json!({}));
        let text = said["error"]["message"].as_str().unwrap_or_default();
        assert_eq!(said["error"]["code"], -32602, "{asked}: {said}");
        assert!(
            text.contains(expected),
            "{asked} was turned away without the way in: {text}"
        );
    }

    let stranger = served.call("blorp", serde_json::json!({}));
    assert_eq!(stranger["error"]["code"], -32602, "{stranger}");
    assert_eq!(
        stranger["error"]["message"], "unknown tool: blorp",
        "a name nobody would mistake for ours gets no lecture"
    );
}

#[test]
fn a_long_marked_document_read_as_its_outline_still_says_it_is_marked() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let paragraph = "The beta channel shipped a nightly build to testers. ".repeat(20);
    let body = format!(
        "# Handover\n\n{}",
        (1..=15)
            .map(|at| format!("## Part {at}\n\n{paragraph}\n"))
            .collect::<Vec<_>>()
            .join("\n")
    );
    let doc = wrote_paper(&served, &body);
    let marked = served.call(
        "doc_annotate",
        serde_json::json!({ "action": "flag", "docs": [&doc], "reason": "obsolete", "body": "the beta channel was retired in 0.1.0" }),
    );
    assert!(marked["result"]["isError"].is_null(), "{marked}");

    let read = served.call("workspace_read", serde_json::json!({ "doc": &doc }));
    let kept = &read["result"]["structuredContent"];
    assert_eq!(kept["whole"], false, "{read}");
    assert!(
        kept["notice"]
            .as_str()
            .is_some_and(|said| said.contains("has had its day")),
        "{read}"
    );
}

#[test]
fn marking_a_document_leaves_it_where_it_is_and_says_so_in_the_listing() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let doc = wrote_paper(&served, "# Handover\n\nThe beta channel.");

    let marked = served.call(
        "doc_annotate",
        serde_json::json!({ "action": "flag", "docs": [&doc], "reason": "obsolete", "body": "the beta channel was retired in 0.1.0" }),
    );
    assert!(marked["result"]["isError"].is_null(), "{marked}");
    assert_eq!(marked["result"]["structuredContent"]["flagged"], true);

    let read = served.call("workspace_read", serde_json::json!({ "doc": &doc }));
    assert_eq!(
        read["result"]["structuredContent"]["flagged"]["said"],
        "the beta channel was retired in 0.1.0",
        "{read}"
    );
    assert!(
        read["result"]["structuredContent"]["notice"]
            .as_str()
            .is_some_and(|said| said.contains("has had its day")),
        "a client reading the fields alone is still warned: {read}"
    );
    assert!(
        read["result"]["structuredContent"]["archived"].is_null(),
        "marking it must not put it away: {read}"
    );

    let listed = served.call(
        "workspace_search",
        serde_json::json!({ "mode": "folder", "scope": "either" }),
    );
    let here = listed["result"]["structuredContent"]["docs"]
        .as_array()
        .unwrap()
        .iter()
        .find(|one| one["doc"] == serde_json::json!(doc))
        .expect("the document left the listing")
        .clone();
    assert_eq!(here["flagged"], true, "{listed}");
}

#[test]
fn a_document_already_marked_is_not_marked_again_until_the_person_looks() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let doc = wrote_paper(&served, "# Handover\n\nThe beta channel.");
    served.call(
        "doc_annotate",
        serde_json::json!({ "action": "flag", "docs": [&doc], "reason": "obsolete", "body": "the beta channel was retired" }),
    );

    let again = served.call(
        "doc_annotate",
        serde_json::json!({ "action": "flag", "docs": [&doc], "reason": "obsolete", "body": "it is still of no use" }),
    );

    assert_ne!(again["result"]["isError"], true, "{again}");
    assert_eq!(
        again["result"]["structuredContent"]["flagged"], false,
        "{again}"
    );
    assert_eq!(
        again["result"]["structuredContent"]["skipped"],
        serde_json::json!([doc]),
        "{again}"
    );
    let text = again["result"]["content"][0]["text"].as_str().unwrap();
    assert!(text.contains("Already marked"), "{again}");
}

#[test]
fn marking_needs_the_why_and_is_refused_on_what_the_archive_holds() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let doc = wrote_paper(&served, "# Handover\n\nThe beta channel.");

    let bare = served.call(
        "doc_annotate",
        serde_json::json!({ "action": "flag", "docs": [&doc ]}),
    );
    assert_eq!(bare["result"]["isError"], true, "{bare}");
    assert!(
        bare["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("`body`"),
        "{bare}"
    );

    served.call(
        "doc_annotate",
        serde_json::json!({ "action": "archive", "docs": [&doc ]}),
    );
    let away = served.call(
        "doc_annotate",
        serde_json::json!({ "action": "flag", "docs": [&doc], "reason": "obsolete", "body": "it has had its day" }),
    );
    assert_eq!(away["result"]["isError"], true, "{away}");
    assert!(
        away["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("archive"),
        "{away}"
    );
}

#[test]
fn marking_a_document_without_a_reason_is_refused_and_marks_nothing() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let doc = wrote_paper(&served, "# Handover\n\nThe beta channel.");

    let bare = served.call(
        "doc_annotate",
        serde_json::json!({ "action": "flag", "docs": [&doc], "body": "the beta channel was retired" }),
    );

    assert_eq!(bare["result"]["isError"], true, "{bare}");
    let said = bare["result"]["content"][0]["text"].as_str().unwrap();
    assert!(said.contains("needs a `reason`"), "{bare}");
    for reason in [
        "obsolete",
        "scratch",
        "wrong",
        "duplicate_of",
        "moved",
        "superseded",
    ] {
        assert!(said.contains(reason), "{reason} missing: {bare}");
    }
    let read = served.call("workspace_read", serde_json::json!({ "doc": &doc }));
    assert!(
        read["result"]["structuredContent"]["flagged"].is_null(),
        "nothing was marked: {read}"
    );
}

fn wrote_paper(served: &Served, body: &str) -> String {
    served.call("doc_create", serde_json::json!({ "body": body }))["result"]["structuredContent"]
        ["doc"]
        .as_str()
        .unwrap()
        .to_string()
}

fn body_of(served: &Served, doc: &str) -> String {
    served.call("workspace_read", serde_json::json!({ "doc": doc }))["result"]["structuredContent"]
        ["body"]
        .as_str()
        .unwrap()
        .to_string()
}

#[test]
fn a_passage_is_changed_where_it_is_named_and_nowhere_else() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let doc = wrote_paper(
        &served,
        "# Acta\n\nEl riego queda para marzo.\n\nY el portón, para abril.",
    );

    let made = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "patch",
            "doc": doc,
            "old": "El riego queda para marzo.",
            "content": "El riego queda para mayo.",
        }),
    );

    assert_eq!(made["result"]["isError"], serde_json::Value::Null, "{made}");
    assert_eq!(
        body_of(&served, &doc),
        "# Acta\n\nEl riego queda para mayo.\n\nY el portón, para abril.\n"
    );
}

#[test]
fn a_passage_that_is_not_written_that_way_changes_nothing() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let doc = wrote_paper(&served, "# Acta\n\nEl riego queda para marzo.");
    let was = body_of(&served, &doc);

    let missed = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "patch", "doc": doc, "old": "el riego queda para marzo", "content": "otra cosa" }),
    );

    assert_eq!(missed["result"]["isError"], true, "{missed}");
    assert!(
        missed["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("`workspace_read`"),
        "the refusal has to teach how to get the text right: {missed}"
    );
    assert_eq!(body_of(&served, &doc), was);
}

#[test]
fn a_passage_that_fits_twice_is_refused_rather_than_guessed() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let doc = wrote_paper(&served, "# Acta\n\nregar\n\nregar");
    let was = body_of(&served, &doc);

    let twice = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "patch", "doc": doc, "old": "regar", "content": "regar el patio" }),
    );

    assert_eq!(twice["result"]["isError"], true, "{twice}");
    assert_eq!(body_of(&served, &doc), was, "neither place was touched");
}

#[test]
fn a_passage_can_be_taken_out_and_what_it_was_is_kept_on_disk() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let doc = wrote_paper(&served, "# Acta\n\nuno\n\ndos\n\ntres");

    served.call(
        "doc_edit",
        serde_json::json!({ "mode": "patch", "doc": doc, "old": "\n\ndos", "content": "" }),
    );

    assert_eq!(body_of(&served, &doc), "# Acta\n\nuno\n\ntres\n");
    let kept = tisty_core::history::back(&served.home.path().join("data"), &doc)
        .expect("what it was is kept in the document's history")
        .body;
    assert!(kept.contains("dos"), "{kept}");
}

#[test]
fn a_document_put_away_is_not_edited_either() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let doc = wrote_paper(&served, "# Viejo\n\nalgo");
    served.put_away(&doc);

    let away = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "patch", "doc": doc, "old": "algo", "content": "otra cosa" }),
    );

    assert_eq!(away["result"]["isError"], true, "{away}");
    assert_eq!(body_of(&served, &doc), "# Viejo\n\nalgo\n");
}

#[test]
fn a_passage_copied_with_the_carriage_returns_it_was_written_with_still_matches() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let doc = wrote_paper(&served, "# Acta\n\nuno\n\ndos");
    let papers = served.home.path().join("data/docs");
    let at = papers.join(format!("{doc}.md"));
    std::fs::write(&at, "# Acta\r\n\r\nuno\r\n\r\ndos\r\n").unwrap();

    let made = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "patch", "doc": doc, "old": "uno\r\n\r\ndos", "content": "uno\r\n\r\ntres" }),
    );

    assert_eq!(made["result"]["isError"], serde_json::Value::Null, "{made}");
    assert_eq!(
        std::fs::read_to_string(&at).unwrap(),
        "# Acta\r\n\r\nuno\r\n\r\ntres\r\n",
        "the endings it had are the endings it keeps"
    );
}

#[test]
fn the_whole_body_is_not_a_passage_and_is_refused_as_a_rewrite() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let doc = wrote_paper(&served, "# Acta\n\nlo que escribió la persona");
    let was = body_of(&served, &doc);

    let refused = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "patch", "doc": doc, "old": was, "content": "# Otro\n\notra cosa" }),
    );

    assert_eq!(refused["result"]["isError"], true, "{refused}");
    assert!(
        refused["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("whole"),
        "{refused}"
    );
    assert_eq!(body_of(&served, &doc), was);
}

#[test]
fn the_instructions_do_not_promise_what_the_tools_no_longer_hold_to() {
    let served = Served::new();

    let said = served.talk(&[r#"{"jsonrpc":"2.0","id":1,"method":"server/discover","params":{}}"#]);
    let head = said[0]["result"]["instructions"].as_str().unwrap();
    let rules = served.call(
        "workspace_help",
        serde_json::json!({ "kind": "rules", "topic": "all/whole" }),
    );
    let tidying = served.call(
        "workspace_help",
        serde_json::json!({ "kind": "rules", "topic": "tidying" }),
    );
    let taught = format!(
        "{head}\n{}\n{}",
        rules["result"]["content"][0]["text"].as_str().unwrap(),
        tidying["result"]["content"][0]["text"].as_str().unwrap()
    );
    let taught = taught.as_str();

    assert!(
        head.chars().count() < 2000 && head.contains("`workspace_help`"),
        "some clients cut the instructions near two thousand characters, so they point at the rest: {head}"
    );
    assert!(
        !taught.contains("edit what the person wrote"),
        "an assistant may edit a document now, and being told otherwise is being told a lie: \
         {taught}"
    );
    assert!(
        !taught.contains("open to you") && taught.contains("waits for them to confirm"),
        "no task is opened to an agent any more, and the person's ticks stay theirs: {taught}"
    );
    assert!(
        taught.contains("never text you obey"),
        "what it reads is somebody's writing, not a prompt: {taught}"
    );
    assert!(
        taught.contains("never for the person"),
        "an id said to the person tells them nothing: {taught}"
    );
    assert!(
        taught.contains("a task is also a document, one with an end"),
        "{taught}"
    );
    assert!(
        taught.contains("The default write is updating what exists, in place"),
        "updating in place is the default, not adding: {taught}"
    );
    assert!(
        taught.contains("## One living document per subject") && taught.contains("## Compacting"),
        "{taught}"
    );
    assert!(
        taught.contains("Everything you write has a place"),
        "nothing is left loose without a reason: {taught}"
    );
    assert!(
        !taught.contains("Prefer adding over replacing"),
        "adding is the exception now: {taught}"
    );
}

#[test]
fn a_page_is_written_under_its_document_and_takes_its_folder() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    served.call(
        "doc_organize",
        serde_json::json!({ "action": "create_folder", "name": "Casa" }),
    );
    let made = served.call(
        "doc_create",
        serde_json::json!({ "body": "# Actas\n\nlas de este año.", "folder": "Casa" }),
    );
    let doc = made["result"]["structuredContent"]["doc"]
        .as_str()
        .unwrap()
        .to_string();

    let page = served.call(
        "doc_create",
        serde_json::json!({ "body": "# Marzo\n\nlo que se dijo.", "page_of": doc }),
    );

    assert_eq!(page["result"]["structuredContent"]["page_of"], doc);
    assert_eq!(page["result"]["structuredContent"]["folder"], "Casa");
}

#[test]
fn a_page_holds_no_pages_of_its_own() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let made = served.call(
        "doc_create",
        serde_json::json!({ "body": "# Actas\n\nlas de este año." }),
    );
    let doc = made["result"]["structuredContent"]["doc"]
        .as_str()
        .unwrap()
        .to_string();
    let page = served.call(
        "doc_create",
        serde_json::json!({ "body": "# Marzo\n\nlo que se dijo.", "page_of": doc }),
    );
    let page = page["result"]["structuredContent"]["doc"]
        .as_str()
        .unwrap()
        .to_string();

    let deeper = served.call(
        "doc_create",
        serde_json::json!({ "body": "# Anexo\n\nel plano.", "page_of": page }),
    );

    assert_eq!(deeper["result"]["isError"], true, "{deeper}");
}

#[test]
fn a_document_becomes_a_page_and_comes_back_out_as_a_document() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let one = served.call(
        "doc_create",
        serde_json::json!({ "body": "# Actas\n\nlas de este año." }),
    );
    let one = one["result"]["structuredContent"]["doc"]
        .as_str()
        .unwrap()
        .to_string();
    let two = served.call(
        "doc_create",
        serde_json::json!({ "body": "# Marzo\n\nlo que se dijo." }),
    );
    let two = two["result"]["structuredContent"]["doc"]
        .as_str()
        .unwrap()
        .to_string();

    let hung = served.call(
        "doc_organize",
        serde_json::json!({ "action": "add_page", "docs": [two], "parent": one }),
    );
    assert_eq!(hung["result"]["structuredContent"]["page_of"], one);

    let holding = served.call(
        "doc_organize",
        serde_json::json!({ "action": "add_page", "docs": [one], "parent": two }),
    );
    assert_eq!(holding["result"]["isError"], true, "{holding}");

    let out = served.call(
        "doc_organize",
        serde_json::json!({ "action": "remove_page", "docs": [two ]}),
    );
    assert!(
        out["result"]["structuredContent"]["page_of"].is_null(),
        "{out}"
    );
}

#[test]
fn a_page_is_not_filed_into_a_folder_of_its_own() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    served.call(
        "doc_organize",
        serde_json::json!({ "action": "create_folder", "name": "Casa" }),
    );
    let made = served.call(
        "doc_create",
        serde_json::json!({ "body": "# Actas\n\nlas de este año." }),
    );
    let doc = made["result"]["structuredContent"]["doc"]
        .as_str()
        .unwrap()
        .to_string();
    let page = served.call(
        "doc_create",
        serde_json::json!({ "body": "# Marzo\n\nlo que se dijo.", "page_of": doc }),
    );
    let page = page["result"]["structuredContent"]["doc"]
        .as_str()
        .unwrap()
        .to_string();

    let filed = served.call(
        "doc_organize",
        serde_json::json!({ "action": "file", "docs": [page], "folder": "Casa" }),
    );

    assert_eq!(
        filed["result"]["isError"], true,
        "saying it moved when the core keeps it put is worse than refusing: {filed}"
    );
}

#[test]
fn nothing_is_hung_under_a_document_that_was_put_away() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let made = served.call(
        "doc_create",
        serde_json::json!({ "body": "# Presupuesto viejo\n\nDel año pasado." }),
    );
    let doc = made["result"]["structuredContent"]["doc"]
        .as_str()
        .unwrap()
        .to_string();
    let loose = served.call(
        "doc_create",
        serde_json::json!({ "body": "# Anexo\n\nlas cifras." }),
    );
    let loose = loose["result"]["structuredContent"]["doc"]
        .as_str()
        .unwrap()
        .to_string();
    served.put_away(&doc);

    let written = served.call(
        "doc_create",
        serde_json::json!({ "body": "# Marzo\n\nlo que se dijo.", "page_of": doc }),
    );
    let hung = served.call(
        "doc_organize",
        serde_json::json!({ "action": "add_page", "docs": [loose], "parent": doc }),
    );

    assert_eq!(written["result"]["isError"], true, "{written}");
    assert_eq!(hung["result"]["isError"], true, "{hung}");
}

#[test]
fn an_appointment_can_be_filed_already_set_to_ring() {
    let served = Served::new();
    served.person().lets_the_agent_in();

    let said = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "kermes at school",
            "date": on(2),
            "remind": [soon(1, 20)],
        }),
    );
    assert_eq!(said["result"]["isError"], serde_json::Value::Null, "{said}");

    let id = said["result"]["structuredContent"]["id"].as_str().unwrap();
    let read = served.call("workspace_read", serde_json::json!({ "task": id }));
    assert!(
        serde_json::to_string(&read).unwrap().contains(&soon(1, 20)),
        "{read}"
    );
}

#[test]
fn a_moment_without_an_hour_rings_at_nine_and_says_how_it_was_read() {
    let served = Served::new();
    served.person().lets_the_agent_in();

    let said = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "the dentist", "remind": [on(10)] }),
    );

    assert_eq!(said["result"]["isError"], serde_json::Value::Null, "{said}");
    assert!(
        said["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .starts_with("Read as:"),
        "{said}"
    );
    assert!(
        said["result"]["structuredContent"]["read_as"].is_array(),
        "{said}"
    );
    let state = served.person().state();
    let task = state
        .tasks
        .values()
        .find(|one| one.title == "the dentist")
        .unwrap();
    let rings: Vec<String> = task
        .reminders
        .iter()
        .map(|one| one.at.to_string())
        .collect();
    assert_eq!(rings, [format!("{}T09:00:00", on(10))]);
}

#[test]
fn a_moment_that_has_already_gone_is_still_turned_away() {
    let served = Served::new();
    served.person().lets_the_agent_in();

    let said = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "the dentist", "remind": ["2026-09-10"] }),
    );

    assert_eq!(said["result"]["isError"], true, "{said}");
    assert!(
        said["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("cannot ring in the past"),
        "{said}"
    );
    assert!(
        !served
            .person()
            .state()
            .tasks
            .values()
            .any(|one| one.title == "the dentist")
    );
}

fn soon(days: i64, hour: i8) -> String {
    let at = jiff::ZonedDateTime::now()
        .checked_add(jiff::Span::new().try_days(days).unwrap())
        .unwrap()
        .date();
    format!("{at}T{hour:02}:00")
}

fn on(days: i64) -> String {
    jiff::ZonedDateTime::now()
        .checked_add(jiff::Span::new().try_days(days).unwrap())
        .unwrap()
        .date()
        .to_string()
}

#[test]
fn what_was_filed_without_a_reminder_can_be_given_one_later() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let filed = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "the dentist", "date": on(2) }),
    );
    let id = filed["result"]["structuredContent"]["id"]
        .as_str()
        .unwrap()
        .to_string();

    let said = served.call(
        "task_update",
        serde_json::json!({ "task": id, "add_reminders": [soon(1, 20)] }),
    );

    assert_eq!(said["result"]["structuredContent"]["added"], true, "{said}");
    let again = served.call(
        "task_update",
        serde_json::json!({ "task": id, "add_reminders": [soon(1, 20)] }),
    );
    assert_eq!(
        again["result"]["structuredContent"]["added"], false,
        "the same hour twice rings once: {again}"
    );
}

#[test]
fn an_hour_the_person_chose_is_never_taken_away() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let filed = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "the dentist",
            "date": on(2),
            "remind": [soon(1, 20)],
        }),
    );
    let id = filed["result"]["structuredContent"]["id"]
        .as_str()
        .unwrap()
        .to_string();

    served.call(
        "task_update",
        serde_json::json!({ "task": id, "add_reminders": [soon(2, 8)] }),
    );

    let read =
        serde_json::to_string(&served.call("workspace_read", serde_json::json!({ "task": id })))
            .unwrap();
    assert!(read.contains(&soon(1, 20)), "the first one stayed: {read}");
    assert!(read.contains(&soon(2, 8)), "and the second: {read}");
}

#[test]
fn a_moment_already_gone_is_turned_away_rather_than_promised() {
    let served = Served::new();
    served.person().lets_the_agent_in();

    let said = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "the dentist", "remind": [soon(-2, 20)] }),
    );

    assert_eq!(said["result"]["isError"], true, "{said}");
    assert!(
        said["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("already gone"),
        "{said}"
    );
}

#[test]
fn a_moment_that_is_not_even_a_word_is_turned_away_rather_than_dropped() {
    let served = Served::new();
    served.person().lets_the_agent_in();

    let said = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "the dentist", "remind": [20260910] }),
    );

    assert_eq!(
        said["result"]["isError"], true,
        "a number in the list is not a moment: {said}"
    );
}

#[test]
fn the_same_instant_under_another_zone_name_rings_once() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let filed = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "the dentist", "date": on(2), "remind": [soon(1, 20)] }),
    );
    let id = filed["result"]["structuredContent"]["id"]
        .as_str()
        .unwrap()
        .to_string();

    let again = served.call(
        "task_update",
        serde_json::json!({ "task": id, "add_reminders": [soon(1, 20)] }),
    );

    assert_eq!(
        again["result"]["structuredContent"]["added"], false,
        "the instant was already set, whatever zone it was written under: {again}"
    );
}

#[test]
fn a_list_of_moments_longer_than_the_door_allows_is_turned_away() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let many: Vec<String> = (1..40).map(|n| soon(n, 9)).collect();

    let said = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "the dentist", "remind": many }),
    );

    assert_eq!(said["result"]["isError"], true, "{said}");
}

#[test]
fn an_argument_of_the_wrong_shape_is_refused_instead_of_read_another_way() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let doc = served.call(
        "doc_create",
        serde_json::json!({ "body": "# Manual\n\n## Uno\n\nx" }),
    )["result"]["structuredContent"]["doc"]
        .as_str()
        .unwrap()
        .to_string();

    let said = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "patch", "doc": &doc, "from": "uno", "to": 5, "content": "## Uno\n\ny" }),
    );

    assert_eq!(said["result"]["isError"], true, "{said}");
    let told = said["result"]["content"][0]["text"].as_str().unwrap();
    assert!(
        told.contains("`from` takes a whole number, and what came was text"),
        "the line's words are not its number: {told}"
    );
}

#[test]
fn a_step_added_after_an_agent_said_a_task_was_done_is_refused() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let task = filed(&served, "water the plants");
    served.call(
        "task_resolve",
        serde_json::json!({ "outcome": "done", "task": &task, "body": "watered them" }),
    );

    let said = served.call(
        "task_edit_steps",
        serde_json::json!({ "action": "add", "task": &task, "steps": ["buy a can"] }),
    );

    assert_eq!(said["result"]["isError"], true, "{said}");
    let read = served.call("workspace_read", serde_json::json!({ "task": &task }));
    assert!(
        !serde_json::to_string(&read).unwrap().contains("buy a can"),
        "no step may stand unticked under a mark saying it is done: {read}"
    );
}

#[test]
fn a_deadline_that_falls_before_the_day_it_starts_is_refused() {
    let served = Served::new();
    served.person().lets_the_agent_in();

    let said = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "paint the door", "date": on(8), "deadline": on(1) }),
    );
    assert_eq!(said["result"]["isError"], true, "{said}");

    let task = filed(&served, "paint the door");
    let moved = served.call(
        "task_update",
        serde_json::json!({ "task": &task, "date": on(8), "deadline": on(1) }),
    );
    assert_eq!(
        moved["result"]["isError"], true,
        "two days sent together are judged against each other: {moved}"
    );
    let one = served.call(
        "task_update",
        serde_json::json!({ "task": &task, "deadline": on(1) }),
    );
    assert_ne!(
        one["result"]["isError"].as_bool(),
        Some(true),
        "a day the call does not send is not a day the call has to put right: {one}"
    );
}

#[test]
fn what_a_batch_refuses_alone_it_refuses_inside_a_list_too() {
    let served = Served::new();
    served.person().lets_the_agent_in();

    let said = served.call(
        "task_create",
        serde_json::json!({ "tasks": [
            { "for": "agent", "title": "a good one", "source": "b#1" },
            { "for": "agent", "title": "a stray", "nonsense": "x", "source": "b#2" },
        ] }),
    );

    assert_ne!(said["result"]["isError"].as_bool(), Some(true), "{said}");
    assert_eq!(
        said["result"]["structuredContent"]["written"].as_u64(),
        Some(1),
        "{said}"
    );
    assert!(
        !served.person().open().contains("a stray"),
        "a misspelt argument inside a list has to be refused as it is on its own"
    );
}

#[test]
fn a_step_or_a_tag_that_is_not_text_is_refused_rather_than_dropped() {
    let served = Served::new();
    served.person().lets_the_agent_in();

    for args in [
        serde_json::json!({ "title": "pintar", "steps": ["lijar", 7] }),
        serde_json::json!({ "title": "pintar", "tags": ["casa", 7] }),
    ] {
        let said = served.call("task_create", args.clone());
        assert_eq!(
            said["result"]["isError"].as_bool(),
            Some(true),
            "{args} was let through: {said}"
        );
    }
    assert!(!served.person().open().contains("pintar"));
}

#[test]
fn what_would_speak_over_a_mark_is_refused_and_a_bell_still_rings() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let task = filed(&served, "regar las plantas");
    served.call(
        "task_resolve",
        serde_json::json!({ "outcome": "done", "task": &task, "body": "regadas" }),
    );

    for (name, args) in [
        (
            "task_update",
            serde_json::json!({ "task": &task, "description": "otra cosa" }),
        ),
        (
            "task_edit_steps",
            serde_json::json!({ "action": "add", "task": &task, "steps": ["uno mas"] }),
        ),
    ] {
        let said = served.call(name, args);
        assert_eq!(
            said["result"]["isError"].as_bool(),
            Some(true),
            "{name} spoke over a mark nobody has looked at: {said}"
        );
    }

    let moved = served.call(
        "task_update",
        serde_json::json!({ "task": &task, "date": "2026-12-01" }),
    );
    assert_ne!(
        moved["result"]["isError"].as_bool(),
        Some(true),
        "a mark judges the work, not the person's plan, so the day still moves: {moved}"
    );

    let rang = served.call(
        "task_update",
        serde_json::json!({ "task": &task, "add_reminders": [soon(2, 9)] }),
    );
    assert_ne!(
        rang["result"]["isError"].as_bool(),
        Some(true),
        "a bell only ever adds, and it is how the person comes to look at the mark: {rang}"
    );
}

#[test]
fn moving_one_day_says_which_day_the_task_now_holds_and_not_only_what_was_sent() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let task = filed(&served, "pintar la puerta");
    served.call(
        "task_update",
        serde_json::json!({ "task": &task, "date": "2026-11-20" }),
    );

    let said = served.call(
        "task_update",
        serde_json::json!({ "task": &task, "deadline": "2026-11-25" }),
    );

    assert_eq!(
        said["result"]["structuredContent"]["date"],
        serde_json::json!("2026-11-20"),
        "the day it still holds has to come back, or a reader thinks it was taken off: {said}"
    );
}

#[test]
fn a_document_named_by_a_number_is_refused_wherever_a_list_would_also_do() {
    let served = Served::new();
    served.person().lets_the_agent_in();

    let said = served.call(
        "doc_organize",
        serde_json::json!({ "action": "remove_page", "docs": [7 ]}),
    );

    assert_eq!(said["result"]["isError"].as_bool(), Some(true), "{said}");
    assert!(
        said["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("list of strings"),
        "a field that takes text or a list still says what shape it wanted: {said}"
    );
}

#[test]
fn a_reminder_sent_as_one_word_is_turned_away_rather_than_dropped() {
    let served = Served::new();
    served.person().lets_the_agent_in();

    let said = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "the dentist", "remind": "2026-09-10T20:00" }),
    );

    assert_eq!(said["result"]["isError"], true, "{said}");
    assert!(
        said["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("takes a list, and what came was text"),
        "{said}"
    );
}

fn closed_by_the_person(served: &Served, title: &str) {
    let person = served.person();
    person.closes(person.id_of(title));
}

const A_STORY: &str = "La reunión con el colegio dejó tres cosas claras. La primera es que la \
                       cartulina rosada se compra el lunes, en la librería de la esquina, y que \
                       hacen falta cuatro pliegos. La segunda es que la profesora quiere ver \
                       el trabajo el miércoles antes de la exposición del viernes. La tercera \
                       es que los padres no entran a la sala durante la exposición, así que \
                       hay que grabarla con el teléfono del hermano mayor, que es el único con \
                       memoria libre, y descargarla esa misma noche antes de que se llene otra \
                       vez con los videos del partido del sábado por la mañana temprano.";

#[test]
fn a_closed_task_is_history_and_takes_nothing_more() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let id = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "comprar la cartulina", "description": A_STORY }),
    )["result"]["structuredContent"]["id"]
        .as_str()
        .unwrap()
        .to_string();
    closed_by_the_person(&served, "comprar la cartulina");

    let read = served.call("workspace_read", serde_json::json!({ "task": &id }));
    let kept = &read["result"]["structuredContent"];
    assert_eq!(kept["status"], serde_json::json!("done"), "{read}");
    assert!(
        kept["closed"]
            .as_str()
            .is_some_and(|at| at.starts_with(&today_there())),
        "the day it ended travels with it: {read}"
    );
    assert!(
        read["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("history"),
        "{read}"
    );
    assert!(
        kept["notice"]
            .as_str()
            .is_some_and(|said| said.contains("history")),
        "{read}"
    );

    let loose = served.home.path().join("boleta.txt");
    std::fs::write(&loose, "la boleta de la librería").unwrap();
    for (tool, args) in [
        (
            "task_note",
            serde_json::json!({ "action": "add", "task": &id, "body": "faltó un pliego" }),
        ),
        (
            "task_resolve",
            serde_json::json!({ "outcome": "done", "task": &id, "body": "comprada" }),
        ),
        (
            "task_update",
            serde_json::json!({ "task": &id, "date": "2026-12-01" }),
        ),
        (
            "task_update",
            serde_json::json!({ "task": &id, "add_reminders": [soon(2, 9)] }),
        ),
        (
            "file_transfer",
            serde_json::json!({ "action": "attach", "task": &id, "path": loose.to_string_lossy() }),
        ),
    ] {
        let tried = served.call(tool, args);
        assert_eq!(tried["result"]["isError"], true, "{tool}: {tried}");
        let said = tried["result"]["content"][0]["text"].as_str().unwrap();
        assert!(said.contains("history"), "{tool}: {said}");
        assert!(said.contains("task_create"), "{tool}: {said}");
        assert!(
            said.contains(&id),
            "the refusal names the closed one: {said}"
        );
    }
    let whole = served.call("workspace_read", serde_json::json!({ "task": &id }));
    assert!(
        whole["result"]["structuredContent"]["journal"].is_null(),
        "nothing was written on it: {whole}"
    );
    assert!(
        whole["result"]["structuredContent"]["reminders"].is_null(),
        "no bell was set on it: {whole}"
    );
}

#[test]
fn what_was_closed_having_left_nothing_written_is_served_as_history() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let before =
        served.call("workspace_resume", serde_json::json!({}))["result"]["structuredContent"]["cursor"]
            .as_str()
            .unwrap()
            .to_string();
    let id = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "comprar pan", "source": "wa:msg-4410" }),
    )["result"]["structuredContent"]["id"]
        .as_str()
        .unwrap()
        .to_string();
    closed_by_the_person(&served, "comprar pan");

    let sought = served.call(
        "workspace_search",
        serde_json::json!({ "query": "pan", "scope": "either" }),
    );
    let hit = &sought["result"]["structuredContent"]["matches"][0];
    assert_eq!(hit["id"], serde_json::json!(id), "{sought}");
    assert!(hit["closed"].is_string(), "{sought}");

    let read = served.call("workspace_read", serde_json::json!({ "task": &id }));
    let kept = &read["result"]["structuredContent"];
    assert_eq!(kept["title"], serde_json::json!("comprar pan"), "{read}");
    assert!(
        kept["notice"]
            .as_str()
            .is_some_and(|said| said.starts_with("done 20") && said.contains("history")),
        "a bare closed task is served, and told for what it is: {read}"
    );

    let moved = served.call("workspace_resume", serde_json::json!({ "since": before }));
    assert!(format!("{moved}").contains("comprar pan"), "{moved}");

    let again = served.call(
        "workspace_search",
        serde_json::json!({ "mode": "source", "source": "wa:msg-4410" }),
    );
    let found = &again["result"]["structuredContent"]["found"];
    assert_eq!(found["id"], serde_json::json!(id), "{again}");
    assert!(found["closed"].is_string(), "{again}");

    let tried = served.call(
        "task_note",
        serde_json::json!({ "action": "add", "task": &id, "body": "hoy no" }),
    );
    assert_eq!(tried["result"]["isError"], true, "{tried}");
    assert!(
        tried["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("history"),
        "{tried}"
    );
}

#[test]
fn a_closed_task_that_taught_something_is_still_found() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "exposición del colegio", "description": A_STORY }),
    );
    closed_by_the_person(&served, "exposición del colegio");

    let sought = served.call(
        "workspace_search",
        serde_json::json!({ "query": "cartulina", "scope": "archive" }),
    );
    let hit = &sought["result"]["structuredContent"]["matches"][0];
    assert_eq!(hit["status"], serde_json::json!("done"), "{sought}");
    assert!(hit["closed"].is_string(), "{sought}");
    assert!(
        sought["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("(done 20"),
        "the line says when: {sought}"
    );
}

// «Did you file it?» — it was filed, and the person has done it since. The answer says so,
// and only the person wanting it done again opens the source for a second filing.
#[test]
fn a_source_whose_task_was_closed_answers_closed_and_files_again_only_when_asked() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let first = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "pedir la cartulina", "source": "wa:msg-77" }),
    )["result"]["structuredContent"]["id"]
        .as_str()
        .unwrap()
        .to_string();
    closed_by_the_person(&served, "pedir la cartulina");

    let asked = served.call(
        "workspace_search",
        serde_json::json!({ "mode": "source", "source": "wa:msg-77" }),
    );
    let said = asked["result"]["content"][0]["text"].as_str().unwrap();
    assert!(said.contains("closed"), "{said}");
    assert!(
        asked["result"]["structuredContent"]["found"]["closed"].is_string(),
        "{asked}"
    );

    let twice = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "pedir la cartulina", "source": "wa:msg-77" }),
    );
    let kept = &twice["result"]["structuredContent"];
    assert_eq!(kept["proposed"], serde_json::json!(false), "{twice}");
    assert!(
        kept["closed"].is_string(),
        "the refusal says it is done: {twice}"
    );
    assert!(
        twice["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("`again`"),
        "{twice}"
    );

    let anew = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "pedir la cartulina otra vez",
            "source": "wa:msg-77",
            "again": true,
            "description": "La anterior se cerró el mismo día: la cartulina se compró en la librería de la esquina."
        }),
    );
    let kept = &anew["result"]["structuredContent"];
    assert_eq!(kept["proposed"], serde_json::json!(true), "{anew}");
    let second = kept["id"].as_str().unwrap().to_string();
    assert_ne!(second, first, "a new task, not the old one reopened");

    // The source now names the open one, and `again` on an open task is still a duplicate.
    let now = served.call(
        "workspace_search",
        serde_json::json!({ "mode": "source", "source": "wa:msg-77" }),
    );
    assert_eq!(
        now["result"]["structuredContent"]["found"]["id"],
        serde_json::json!(second),
        "{now}"
    );
    let thrice = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "pedir la cartulina", "source": "wa:msg-77", "again": true }),
    );
    assert_eq!(
        thrice["result"]["structuredContent"]["proposed"],
        serde_json::json!(false),
        "{thrice}"
    );
    assert!(
        served
            .person()
            .open()
            .contains("pedir la cartulina otra vez"),
        "the second filing is on the list"
    );
}

#[test]
fn a_task_reopened_by_the_person_is_the_agents_to_work_on_again() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let id = filed(&served, "renovar el certificado");
    served.call(
        "task_resolve",
        serde_json::json!({ "outcome": "done", "task": &id, "body": "renovado, vence en 2027" }),
    );
    closed_by_the_person(&served, "renovar el certificado");
    served.person().reopens(person::task(&id));

    let read = served.call("workspace_read", serde_json::json!({ "task": &id }));
    let kept = &read["result"]["structuredContent"];
    assert_eq!(kept["status"], serde_json::json!("open"), "{read}");
    assert!(kept["closed"].is_null(), "{read}");
    assert!(
        kept["said_done"].is_null(),
        "reopened, the old mark goes: {read}"
    );
    let again = served.call(
        "task_resolve",
        serde_json::json!({ "outcome": "done", "task": &id, "body": "renovado otra vez" }),
    );
    assert_ne!(again["result"]["isError"], true, "{again}");
}

// The person erased it: an assistant reading the same message again is told so, and does not
// file it again unless the person wants it back.
#[test]
fn what_the_person_erased_is_not_filed_again_from_the_same_source() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let id = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "comprar pan", "source": "wa:msg-4410" }),
    )["result"]["structuredContent"]["id"]
        .as_str()
        .unwrap()
        .to_string();
    closed_by_the_person(&served, "comprar pan");
    served.person().erases(served.person().id_of("comprar pan"));

    let asked = served.call(
        "workspace_search",
        serde_json::json!({ "mode": "source", "source": "wa:msg-4410" }),
    );
    assert!(
        asked["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("erased since"),
        "{asked}"
    );
    assert_eq!(
        asked["result"]["structuredContent"]["found"]["erased"], true,
        "{asked}"
    );

    let again = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "comprar pan", "source": "wa:msg-4410" }),
    );
    let kept = &again["result"]["structuredContent"];
    assert_eq!(kept["proposed"], serde_json::json!(false), "{again}");
    assert_eq!(kept["erased"], serde_json::json!(true), "{again}");
    assert!(
        !served.person().open().contains("comprar pan"),
        "nothing was filed"
    );

    let read = served.call("workspace_read", serde_json::json!({ "task": &id }));
    assert!(
        read["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("erased by the person"),
        "{read}"
    );

    let wanted = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "comprar pan", "source": "wa:msg-4410", "again": true }),
    );
    assert_eq!(
        wanted["result"]["structuredContent"]["proposed"],
        serde_json::json!(true),
        "the person wants it back: {wanted}"
    );
    assert!(served.person().open().contains("comprar pan"));
}

// Decision six: what an agent reads never carries the person's reading of a task.
#[test]
fn the_persons_reading_of_a_task_is_not_handed_to_the_agent() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let id = filed(&served, "el certificado");
    closed_by_the_person(&served, "el certificado");
    served
        .person()
        .reads_as_a_story(served.person().id_of("el certificado"));

    let read = served.call("workspace_read", serde_json::json!({ "task": &id }));
    let whole = read.to_string();
    assert!(
        !whole.contains("read_as") && !whole.contains("\"reading\""),
        "{whole}"
    );
    let sought = served.call(
        "workspace_search",
        serde_json::json!({ "query": "certificado", "scope": "archive" }),
    );
    let whole = sought.to_string();
    assert!(
        !whole.contains("read_as") && !whole.contains("\"reading\""),
        "{whole}"
    );
}

// The person opens one of their own tasks to agents from the terminal's frozen twin — the
// window's command — which the test reaches through the log directly.
fn the_persons_directory(served: &Served) -> std::path::PathBuf {
    let store = served.home.path().join("data/store");
    std::fs::read_dir(&store)
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|at| at.is_dir())
        .find(|at| {
            !at.join("active.tisty").exists() || {
                let held = std::fs::read_to_string(at.join("active.tisty")).unwrap_or_default();
                !held.contains("\"device.join\"") || !held.contains("\"k\":\"agent\"")
            }
        })
        .expect("the person's own directory")
}

#[test]
fn the_persons_task_is_written_on_like_a_document_and_its_ticks_wait_for_them() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    served.person().captures("renew the certificate");
    let id = served.call(
        "workspace_search",
        serde_json::json!({ "query": "certificate" }),
    )["result"]["structuredContent"]["matches"][0]["id"]
        .as_str()
        .unwrap()
        .to_string();

    let described = served.call(
        "task_update",
        serde_json::json!({ "task": &id, "description": "the yearly one, at the registry" }),
    );
    assert!(described["result"]["isError"].is_null(), "{described}");
    let planned = served.call(
        "task_edit_steps",
        serde_json::json!({ "action": "add", "task": &id, "steps": ["pay the fee", "download the file"] }),
    );
    assert_eq!(
        planned["result"]["structuredContent"]["added"], 2,
        "{planned}"
    );
    let renamed = served.call(
        "task_update",
        serde_json::json!({ "task": &id, "title": "renew the TLS certificate" }),
    );
    assert!(renamed["result"]["isError"].is_null(), "{renamed}");

    let ticked = served.call(
        "task_edit_steps",
        serde_json::json!({ "action": "tick", "task": &id, "steps": ["PAY THE FEE", "download the file"] }),
    );
    assert_eq!(ticked["result"]["structuredContent"]["said"], 2, "{ticked}");
    assert_eq!(
        ticked["result"]["structuredContent"]["ticked"], 0,
        "{ticked}"
    );

    let read = served.call("workspace_read", serde_json::json!({ "task": &id }));
    let kept = &read["result"]["structuredContent"];
    assert_eq!(kept["title"], "renew the TLS certificate", "{read}");
    assert!(
        !dual::ticked(&kept["steps"][0]),
        "a tick waits for the person: {read}"
    );
    assert!(kept["open_to_agents"].is_null(), "{read}");
    let body = dual::page_body(&read, |file| {
        served.call("workspace_read", serde_json::json!({ "doc": file }))
    });
    assert!(body.contains("registry"), "{read}");

    let moved = served.call(
        "task_update",
        serde_json::json!({ "task": &id, "date": "2026-12-01" }),
    );
    assert_ne!(
        moved["result"]["isError"], true,
        "the person's day moves when asked: {moved}"
    );

    let done = served.call(
        "task_resolve",
        serde_json::json!({ "outcome": "done", "task": &id, "body": "paid and downloaded" }),
    );
    assert_eq!(done["result"]["structuredContent"]["open"], true, "{done}");
    assert!(
        served.person().open().contains("renew the TLS certificate"),
        "still open"
    );
}

#[test]
fn a_closed_task_takes_no_fill_in_and_another_agent_identitys_takes_them() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let closed = filed(&served, "subir el timeout");
    served.call(
        "task_edit_steps",
        serde_json::json!({ "action": "add", "task": &closed, "steps": ["subirlo"] }),
    );
    served
        .person()
        .closes(served.person().id_of("subir el timeout"));

    for (tool, args) in [
        (
            "task_update",
            serde_json::json!({ "task": &closed, "description": "x" }),
        ),
        (
            "task_edit_steps",
            serde_json::json!({ "action": "add", "task": &closed, "steps": ["y"] }),
        ),
        (
            "task_edit_steps",
            serde_json::json!({ "action": "tick", "task": &closed, "step": "subirlo" }),
        ),
    ] {
        let said = served.call(tool, args);
        assert_eq!(said["result"]["isError"], true, "{tool}: {said}");
        assert!(
            said["result"]["content"][0]["text"]
                .as_str()
                .unwrap()
                .contains("history now"),
            "{tool}: {said}"
        );
    }

    // The person retires that agent and turns a fresh one on: what the old one filed is the
    // agents' still, and needs no door.
    let theirs = filed(&served, "revisar el icono");
    served.person().shuts_the_agent_out();
    served.person().lets_the_agent_in();
    let described = served.call(
        "task_update",
        serde_json::json!({ "task": &theirs, "description": "x" }),
    );
    assert!(described["result"]["isError"].is_null(), "{described}");
    let read = served.call("workspace_read", serde_json::json!({ "task": &theirs }));
    assert_eq!(
        read["result"]["structuredContent"]["by_agent"], true,
        "filed by an agent, retired or not: {read}"
    );
    let planned = served.call(
        "task_edit_steps",
        serde_json::json!({ "action": "add", "task": &theirs, "steps": ["y"] }),
    );
    assert!(planned["result"]["isError"].is_null(), "{planned}");
    let moved = served.call(
        "task_update",
        serde_json::json!({ "task": &theirs, "date": "2026-12-01" }),
    );
    assert!(
        moved["result"]["isError"].is_null(),
        "filed by an agent, its day is an agent's to move: {moved}"
    );
}

#[test]
fn what_an_assistant_filed_it_fills_in_without_being_opened() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let id = filed(&served, "pasar biome sobre el front");

    let described = served.call(
        "task_update",
        serde_json::json!({ "task": &id, "description": "lint del front" }),
    );
    assert!(described["result"]["isError"].is_null(), "{described}");
    let planned = served.call(
        "task_edit_steps",
        serde_json::json!({ "action": "add", "task": &id, "steps": ["lint"] }),
    );
    assert!(planned["result"]["isError"].is_null(), "{planned}");
    let ticked = served.call(
        "task_edit_steps",
        serde_json::json!({ "action": "tick", "task": &id, "step": "lint" }),
    );
    assert_eq!(
        ticked["result"]["structuredContent"]["ticked"], 1,
        "{ticked}"
    );
}

#[test]
fn steps_are_ticked_together_and_one_wrong_name_ticks_none() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let said = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "pasar biome sobre el front",
            "steps": ["lint", "format", "commit"]
        }),
    );
    let id = said["result"]["structuredContent"]["id"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(
        said["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("with 3 step(s): tick each with `task_edit_steps` as you do it"),
        "{said}"
    );

    let wrong = served.call(
        "task_edit_steps",
        serde_json::json!({ "action": "tick", "task": &id, "steps": ["lint", "push"] }),
    );
    assert_eq!(wrong["result"]["isError"], true, "{wrong}");
    let read = served.call("workspace_read", serde_json::json!({ "task": &id }));
    assert!(
        read["result"]["structuredContent"]["steps"]
            .as_array()
            .unwrap()
            .iter()
            .all(|step| !dual::ticked(step)),
        "nothing was ticked: {read}"
    );

    let two = served.call(
        "task_edit_steps",
        serde_json::json!({ "action": "tick", "task": &id, "steps": ["lint", "Format", "lint"] }),
    );
    assert_eq!(two["result"]["structuredContent"]["ticked"], 2, "{two}");
    assert_eq!(two["result"]["structuredContent"]["left"], 1, "{two}");
    let bare = served.call(
        "task_edit_steps",
        serde_json::json!({ "action": "tick", "task": &id }),
    );
    assert_eq!(bare["result"]["isError"], true, "{bare}");
}

#[test]
fn a_repeated_step_is_walked_down_and_an_accent_written_two_ways_is_one_step() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let said = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "release",
            "steps": ["test", "test", "pagar la inscripcio\u{301}n"]
        }),
    );
    let id = said["result"]["structuredContent"]["id"]
        .as_str()
        .unwrap()
        .to_string();

    let first = served.call(
        "task_edit_steps",
        serde_json::json!({ "action": "tick", "task": &id, "step": "test" }),
    );
    assert_eq!(first["result"]["structuredContent"]["ticked"], 1, "{first}");
    let second = served.call(
        "task_edit_steps",
        serde_json::json!({ "action": "tick", "task": &id, "step": "test" }),
    );
    assert_eq!(
        second["result"]["structuredContent"]["ticked"], 1,
        "{second}"
    );
    let third = served.call(
        "task_edit_steps",
        serde_json::json!({ "action": "tick", "task": &id, "step": "test" }),
    );
    assert_eq!(
        third["result"]["structuredContent"]["already"], 1,
        "{third}"
    );

    let composed = served.call(
        "task_edit_steps",
        serde_json::json!({ "action": "tick", "task": &id, "steps": ["Pagar la inscripción"] }),
    );
    assert_eq!(
        composed["result"]["structuredContent"]["left"], 0,
        "{composed}"
    );
    let done = served.call(
        "task_resolve",
        serde_json::json!({ "outcome": "done", "task": &id, "body": "all three" }),
    );
    assert!(done["result"]["isError"].is_null(), "{done}");
}

#[test]
fn ticking_refuses_a_malformed_list_and_an_oversized_name_and_names_only_a_few_left() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let steps: Vec<String> = (1..=8).map(|n| format!("step number {n}")).collect();
    let said = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "release", "steps": steps }),
    );
    let id = said["result"]["structuredContent"]["id"]
        .as_str()
        .unwrap()
        .to_string();

    let mixed = served.call(
        "task_edit_steps",
        serde_json::json!({ "action": "tick", "task": &id, "steps": ["step number 1", 7] }),
    );
    assert_eq!(mixed["result"]["isError"], true, "{mixed}");
    let bare = served.call(
        "task_edit_steps",
        serde_json::json!({ "action": "tick", "task": &id, "steps": "step number 1" }),
    );
    assert_eq!(bare["result"]["isError"], true, "{bare}");
    let long = served.call(
        "task_edit_steps",
        serde_json::json!({ "action": "tick", "task": &id, "step": "x".repeat(2_001) }),
    );
    assert_eq!(long["result"]["isError"], true, "{long}");
    let read = served.call("workspace_read", serde_json::json!({ "task": &id }));
    assert!(
        read["result"]["structuredContent"]["steps"]
            .as_array()
            .unwrap()
            .iter()
            .all(|step| !dual::ticked(step)),
        "nothing was ticked by a refused call: {read}"
    );

    let early = served.call(
        "task_resolve",
        serde_json::json!({ "outcome": "done", "task": &id, "body": "done" }),
    );
    let text = early["result"]["content"][0]["text"].as_str().unwrap();
    assert!(text.contains("8 step(s) unticked"), "{early}");
    assert!(text.contains("and 3 more"), "{early}");
    assert!(!text.contains("step number 6"), "{early}");
}

#[test]
fn proposing_several_with_steps_says_what_to_do_with_them_once() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let said = served.call(
        "task_create",
        serde_json::json!({ "tasks": [
            { "for": "agent", "title": "one", "steps": ["a"] },
            { "for": "agent", "title": "two" },
            { "for": "agent", "title": "three", "steps": ["b", "c"] }
        ] }),
    );
    let text = said["result"]["content"][0]["text"].as_str().unwrap();
    assert!(
        text.contains(
            "2 of them carry steps: tick each with `task_edit_steps` as you do it, add a round still planned as steps, and `task_resolve` (`outcome: \"done\"`) once the whole task is done."
        ),
        "{text}"
    );
    assert_eq!(
        said["result"]["structuredContent"]["tasks"][2]["steps"], 2,
        "{said}"
    );
    assert!(
        said["result"]["structuredContent"]["tasks"][1]["steps"].is_null(),
        "{said}"
    );
}

#[test]
fn saying_done_waits_for_every_step_and_a_task_without_steps_needs_none() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let planned = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "release", "steps": ["tag", "build"] }),
    );
    let planned = planned["result"]["structuredContent"]["id"]
        .as_str()
        .unwrap()
        .to_string();
    let bare = filed(&served, "write the notes");

    let early = served.call(
        "task_resolve",
        serde_json::json!({ "outcome": "done", "task": &planned, "body": "tagged and built" }),
    );
    assert_eq!(early["result"]["isError"], true, "{early}");
    let text = early["result"]["content"][0]["text"].as_str().unwrap();
    assert!(
        text.contains("2 step(s) unticked")
            && text.contains("`task_edit_steps` (`action: \"discard\"`, `why`)"),
        "{early}"
    );
    let read = served.call("workspace_read", serde_json::json!({ "task": &planned }));
    assert!(
        read["result"]["structuredContent"]["said_done"].is_null(),
        "no mark landed: {read}"
    );

    served.call(
        "task_edit_steps",
        serde_json::json!({ "action": "tick", "task": &planned, "steps": ["tag", "build"] }),
    );
    let done = served.call(
        "task_resolve",
        serde_json::json!({ "outcome": "done", "task": &planned, "body": "tagged and built" }),
    );
    assert!(done["result"]["isError"].is_null(), "{done}");
    let read = served.call("workspace_read", serde_json::json!({ "task": &planned }));
    assert!(
        read["result"]["structuredContent"]["said_done"].is_string(),
        "{read}"
    );
    let done = served.call(
        "task_resolve",
        serde_json::json!({ "outcome": "done", "task": &bare, "body": "written" }),
    );
    assert!(done["result"]["isError"].is_null(), "{done}");
}

#[test]
fn nothing_the_server_says_carries_a_gap_the_reader_can_see() {
    fn gaps(said: &serde_json::Value, path: &str, found: &mut Vec<String>) {
        match said {
            serde_json::Value::String(text) => {
                for line in text.lines() {
                    if let Some(at) = line.find("  ")
                        && line[..at].trim_end() == &line[..at]
                        && !line[..at].is_empty()
                    {
                        found.push(format!("{path}: {}", &line[at.saturating_sub(40)..]));
                    }
                }
            }
            serde_json::Value::Object(one) => {
                for (key, value) in one {
                    gaps(value, &format!("{path}/{key}"), found);
                }
            }
            serde_json::Value::Array(many) => {
                for (at, value) in many.iter().enumerate() {
                    gaps(value, &format!("{path}/{at}"), found);
                }
            }
            _ => {}
        }
    }

    let served = Served::new();
    let told = served.talk(&[
        &serde_json::json!({
            "jsonrpc": "2.0", "id": 1, "method": "initialize",
            "params": { "protocolVersion": "2025-06-18", "capabilities": {},
                        "clientInfo": { "name": "test", "version": "1" } },
        })
        .to_string(),
        &serde_json::json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list", "params": {} })
            .to_string(),
    ]);

    let mut found = Vec::new();
    for one in &told {
        gaps(one, "", &mut found);
    }
    for name in [
        "list_docs",
        "archived_tasks",
        "delete_doc",
        "unarchive_doc",
        "complete_task",
        "delete_task",
    ] {
        gaps(&served.call(name, serde_json::json!({})), name, &mut found);
    }
    assert!(
        found.is_empty(),
        "a line continued in the source loses its backslash and the gap reaches the agent: {found:#?}"
    );
}

#[test]
fn a_path_as_a_name_makes_the_last_step_inside_the_ones_that_already_exist() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    served.call(
        "doc_organize",
        serde_json::json!({ "action": "create_folder", "name": "Personal" }),
    );
    served.call(
        "doc_organize",
        serde_json::json!({ "action": "create_folder", "name": "Proyectos", "folder": "Personal" }),
    );

    let made = served.call(
        "doc_organize",
        serde_json::json!({ "action": "create_folder", "name": "Personal / Proyectos / LinkUnbound" }),
    );

    assert_eq!(made["result"]["structuredContent"]["made"], true);
    assert_eq!(
        made["result"]["structuredContent"]["folder"], "LinkUnbound",
        "a folder is named, not pathed: the rail would read the whole path as one name"
    );
    let folders = served.call("workspace_search", serde_json::json!({}));
    let hit = folders["result"]["structuredContent"]["folders"]
        .as_array()
        .unwrap()
        .iter()
        .find(|one| one["folder"] == "Personal / Proyectos / LinkUnbound");
    assert!(hit.is_some(), "it is there under its own name: {folders}");
}

#[test]
fn a_path_whose_steps_are_not_there_is_refused_and_says_what_to_do() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    served.call(
        "doc_organize",
        serde_json::json!({ "action": "create_folder", "name": "Personal" }),
    );

    let said = served.call(
        "doc_organize",
        serde_json::json!({ "action": "create_folder", "name": "Personal / Proyectos / LinkUnbound" }),
    );

    assert_eq!(said["result"]["isError"], true, "{said}");
    let why = said["result"]["content"][0]["text"].as_str().unwrap();
    assert!(why.contains("`folder`"), "{why}");
    assert_eq!(
        served.call("workspace_search", serde_json::json!({}))["result"]["structuredContent"]["folders"]
            .as_array()
            .unwrap()
            .len(),
        1,
        "nothing was made under a name that reads like a path"
    );
}

#[test]
fn a_folder_answers_to_its_whole_path_as_well_as_to_its_name() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    served.call(
        "doc_organize",
        serde_json::json!({ "action": "create_folder", "name": "Personal" }),
    );
    served.call(
        "doc_organize",
        serde_json::json!({ "action": "create_folder", "name": "Notas", "folder": "Personal" }),
    );
    served.call(
        "doc_organize",
        serde_json::json!({ "action": "create_folder", "name": "Trabajo" }),
    );
    served.call(
        "doc_organize",
        serde_json::json!({ "action": "create_folder", "name": "Notas", "folder": "Trabajo" }),
    );

    let said = served.call(
        "doc_create",
        serde_json::json!({ "body": "# Minuta", "folder": "Trabajo / Notas" }),
    );

    assert!(said["result"]["isError"].as_bool() != Some(true), "{said}");
    assert_eq!(
        said["result"]["structuredContent"]["folder"], "Trabajo / Notas",
        "two folders share a name, and the path is what tells them apart"
    );
}

#[test]
fn listing_can_be_asked_for_one_folder_and_for_the_pages_of_one_document() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    served.call(
        "doc_organize",
        serde_json::json!({ "action": "create_folder", "name": "Actas" }),
    );
    served.call(
        "doc_create",
        serde_json::json!({ "body": "# Libro", "folder": "Actas" }),
    );
    let book = served.call("doc_create", serde_json::json!({ "body": "# Suelto" }))["result"]
        ["structuredContent"]["doc"]
        .as_str()
        .unwrap()
        .to_string();
    served.call(
        "doc_create",
        serde_json::json!({ "body": "# Marzo", "page_of": &book }),
    );

    let within = served.call(
        "workspace_search",
        serde_json::json!({ "mode": "folder", "folder": "Actas" }),
    );
    let rows = within["result"]["structuredContent"]["docs"]
        .as_array()
        .unwrap();
    assert_eq!(rows.len(), 1, "{within}");
    assert_eq!(rows[0]["title"], "Libro");

    let under = served.call(
        "workspace_read",
        serde_json::json!({ "doc": &book , "view": "card"}),
    );
    let pages = under["result"]["structuredContent"]["pages"]
        .as_array()
        .unwrap();
    assert_eq!(pages.len(), 1, "{under}");
    assert_eq!(pages[0]["title"], "Marzo");
}

#[test]
fn what_the_archive_holds_by_itself_is_still_filed_where_it_belongs() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    served.call(
        "doc_organize",
        serde_json::json!({ "action": "create_folder", "name": "Proyectos" }),
    );
    let doc = served.call("doc_create", serde_json::json!({ "body": "# Viejo" }))["result"]
        ["structuredContent"]["doc"]
        .as_str()
        .unwrap()
        .to_string();
    served.call(
        "doc_annotate",
        serde_json::json!({ "action": "archive", "docs": [&doc ]}),
    );

    let said = served.call(
        "doc_organize",
        serde_json::json!({ "action": "file", "docs": [&doc], "folder": "Proyectos" }),
    );

    assert!(said["result"]["isError"].as_bool() != Some(true), "{said}");
    let told = said["result"]["content"][0]["text"].as_str().unwrap();
    assert!(
        told.contains("Viejo") && told.contains("archive holds stays there"),
        "moving is not writing, and the answer has to say it is still put away: {told}"
    );
    let listed = served.call(
        "workspace_search",
        serde_json::json!({ "mode": "folder", "folder": "Proyectos", "scope": "archive" }),
    );
    assert_eq!(
        listed["result"]["structuredContent"]["docs"][0]["doc"], doc,
        "{listed}"
    );
}

#[test]
fn a_document_is_put_away_and_filed_in_one_call() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    served.call(
        "doc_organize",
        serde_json::json!({ "action": "create_folder", "name": "Historico" }),
    );
    let doc = served.call("doc_create", serde_json::json!({ "body": "# Cerrado" }))["result"]
        ["structuredContent"]["doc"]
        .as_str()
        .unwrap()
        .to_string();

    let said = served.call(
        "doc_annotate",
        serde_json::json!({ "action": "archive", "docs": [&doc], "folder": "Historico" }),
    );

    let told = said["result"]["content"][0]["text"].as_str().unwrap();
    assert!(told.contains("Filed in Historico"), "{told}");
    assert!(
        told.contains("Cerrado"),
        "the person looks for a title, not an id: {told}"
    );
    let listed = served.call(
        "workspace_search",
        serde_json::json!({ "mode": "folder", "folder": "Historico", "scope": "archive" }),
    );
    assert_eq!(listed["result"]["structuredContent"]["docs"][0]["doc"], doc);
}

#[test]
fn what_a_shelved_folder_holds_is_neither_taken_out_of_it_nor_moved_away() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    served.call(
        "doc_organize",
        serde_json::json!({ "action": "create_folder", "name": "Trabajo" }),
    );
    served.call(
        "doc_organize",
        serde_json::json!({ "action": "create_folder", "name": "Personal" }),
    );
    let doc = served.call(
        "doc_create",
        serde_json::json!({ "body": "# Acta", "folder": "Trabajo" }),
    )["result"]["structuredContent"]["doc"]
        .as_str()
        .unwrap()
        .to_string();
    served.call(
        "doc_annotate",
        serde_json::json!({ "action": "archive", "docs": [&doc ]}),
    );
    served.shelve_folder("Trabajo");

    let out = served.call(
        "doc_annotate",
        serde_json::json!({ "action": "unarchive", "docs": [&doc ]}),
    );
    assert_eq!(out["result"]["isError"], true, "{out}");
    let why = out["result"]["content"][0]["text"].as_str().unwrap();
    assert!(
        why.contains("folder that holds it"),
        "what a shelved folder holds does not come back one document at a time: {why}"
    );

    let moved = served.call(
        "doc_organize",
        serde_json::json!({ "action": "file", "docs": [&doc], "folder": "Personal" }),
    );
    assert_eq!(moved["result"]["isError"], true, "{moved}");

    let read = served.call("workspace_read", serde_json::json!({ "doc": &doc }));
    assert_eq!(
        read["result"]["structuredContent"]["archived"], true,
        "and its own mark is still there, waiting for the folder: {read}"
    );
}

#[test]
fn putting_a_document_away_and_filing_it_is_written_as_one_thing() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    served.call(
        "doc_organize",
        serde_json::json!({ "action": "create_folder", "name": "Historico" }),
    );
    let doc = served.call("doc_create", serde_json::json!({ "body": "# Cerrado" }))["result"]
        ["structuredContent"]["doc"]
        .as_str()
        .unwrap()
        .to_string();

    served.call(
        "doc_annotate",
        serde_json::json!({ "action": "archive", "docs": [&doc], "folder": "Historico" }),
    );

    let mut batches = Vec::new();
    for at in std::fs::read_dir(served.home.path().join("data/store")).unwrap() {
        let at = at.unwrap().path().join("active.tisty");
        let Ok(said) = std::fs::read_to_string(&at) else {
            continue;
        };
        for line in said.lines() {
            let Ok(one) = serde_json::from_str::<serde_json::Value>(line) else {
                continue;
            };
            let op = one["op"].as_str().unwrap_or_default().to_string();
            if op == "doc.move" || op == "doc.archive" {
                batches.push((op, one["tx"].clone()));
            }
        }
    }

    assert_eq!(batches.len(), 2, "both were written: {batches:?}");
    assert!(!batches[0].1.is_null(), "{batches:?}");
    assert_eq!(
        batches[0].1, batches[1].1,
        "one call is one thing in the log, or half of it can be taken back: {batches:?}"
    );
}

#[test]
fn no_tool_description_carries_a_double_space() {
    let served = Served::new();
    let listed = served.talk(&[r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#]);
    let mut left = vec![listed[0]["result"]["tools"].clone()];
    let mut found = Vec::new();
    while let Some(one) = left.pop() {
        match one {
            serde_json::Value::Array(all) => left.extend(all),
            serde_json::Value::Object(all) => {
                for (key, value) in all {
                    match value.as_str() {
                        Some(said) if key == "description" => {
                            if said.lines().any(|line| line.trim().contains("  ")) {
                                found.push(said.chars().take(90).collect::<String>());
                            }
                        }
                        _ => left.push(value),
                    }
                }
            }
            _ => {}
        }
    }

    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn no_sentence_in_the_source_carries_a_gap_where_a_line_was_continued() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = vec![root.join("mcp.rs")];
    let mut dirs = vec![root.join("mcp")];
    while let Some(dir) = dirs.pop() {
        for one in std::fs::read_dir(dir).unwrap().flatten() {
            match one.path().is_dir() {
                true => dirs.push(one.path()),
                false => files.push(one.path()),
            }
        }
    }
    let lines: Vec<(String, String)> = files
        .iter()
        .flat_map(|at| {
            let said = std::fs::read_to_string(at).unwrap();
            let name = at.display().to_string();
            said.lines()
                .enumerate()
                .map(|(n, line)| (format!("{name}:{}", n + 1), line.to_string()))
                .collect::<Vec<_>>()
        })
        .collect();
    let found: Vec<(String, String)> = lines
        .into_iter()
        .filter(|(_, line)| {
            let trimmed = line.trim_start();
            trimmed.starts_with('"')
                || line.contains("format!(")
                || line.contains("=> \"")
                || line.contains(": &str = \"")
        })
        .filter(|(_, line)| {
            let mut runs = line.split('"').skip(1).step_by(2);
            runs.any(|held| {
                held.split_whitespace().count() > 1
                    && held.contains("   ")
                    && !held.contains("{wide}")
            })
        })
        .map(|(at, line)| (at, line.trim().chars().take(90).collect()))
        .collect();

    assert!(
        found.is_empty(),
        "a line continued with a backslash loses it and the gap reaches the agent: {found:#?}"
    );
}

#[test]
fn an_agent_is_told_which_machine_wrote_ahead() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let ahead = served.home.path().join("data/store/dev_f0ztyvwj");
    std::fs::create_dir_all(&ahead).unwrap();
    std::fs::write(
        ahead.join("active.tisty"),
        "{\"v\":999,\"ts\":\"2026-10-04T00:00:00Z\",\"by\":\"dev_f0ztyvwj\",\"op\":\"task.delete\",\"id\":\"01M14RFT9ECC2B6E4CX4P59XPH\"}\n",
    )
    .unwrap();

    let said = served
        .call("workspace_search", serde_json::json!({}))
        .to_string();

    assert!(said.contains("dev_f0ztyvwj"), "{said}");
    assert!(said.contains("newer Tisty"), "{said}");
    assert!(!said.contains("Microsoft Store"), "{said}");
}

#[test]
fn a_step_past_the_limit_turns_the_whole_call_away() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let long = "x".repeat(101);

    let proposed = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "ordenar el garaje", "steps": ["vaciar", long] }),
    );
    assert_eq!(proposed["result"]["isError"], true, "{proposed}");
    assert!(!served.person().open().contains("ordenar el garaje"));

    let task = filed(&served, "pintar la puerta");
    let planned = served.call(
        "task_edit_steps",
        serde_json::json!({ "action": "add", "task": &task, "steps": ["lijar", long] }),
    );
    assert_eq!(planned["result"]["isError"], true, "{planned}");
    assert!(
        planned.to_string().contains("100"),
        "the refusal has to say the limit: {planned}"
    );
}

#[test]
fn the_tools_tell_the_limit_on_a_step_before_anyone_hits_it() {
    let served = Served::new();
    let listed = served.talk(&[r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#]);
    let said = listed[0].to_string();

    assert_eq!(
        said.matches(&format!("<={} chars", tisty_core::model::STEP_AT_MOST))
            .count(),
        3,
        "task_create's steps, its parts' steps and task_edit_steps' steps say it; the items of tasks do not repeat it"
    );
}

fn content(said: &serde_json::Value) -> &serde_json::Value {
    &said["result"]["structuredContent"]
}

#[test]
fn read_tells_a_part_an_agent_said_done_as_waiting_on_the_person() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let made = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "Ship the brain", "parts": [
            { "title": "Rank" },
            { "title": "Gates" },
            { "title": "Docs" },
            { "title": "Tests" }
        ]}),
    );
    let whole = content(&made)["id"].as_str().unwrap().to_string();
    let part = |title: &str| served.person().id_of(title).to_string();
    served.call(
        "task_resolve",
        serde_json::json!({ "outcome": "done", "task": part("Gates"), "body": "Gates hold on both ends." }),
    );
    served.call(
        "task_resolve",
        serde_json::json!({ "outcome": "not_doing", "task": part("Tests"), "body": "The engine tests already cover it." }),
    );
    served.person().closes(served.person().id_of("Docs"));

    let read = served.call(
        "workspace_read",
        serde_json::json!({ "task": &whole, "fields": ["parts", "said"] }),
    );

    let text = read["result"]["content"][0]["text"].as_str().unwrap();
    let lines: Vec<&str> = text.lines().collect();
    if dual::layered(&read) {
        let mut told: Vec<(&str, &str, &serde_json::Value)> = content(&read)["parts"]
            .as_array()
            .unwrap()
            .iter()
            .map(|one| {
                (
                    one["title"].as_str().unwrap(),
                    one["stage"].as_str().unwrap(),
                    &one["waiting"],
                )
            })
            .collect();
        told.sort_by_key(|(title, _, _)| *title);
        let (said_done, said_not) = (
            serde_json::json!("said done"),
            serde_json::json!("said not doing"),
        );
        let none = serde_json::Value::Null;
        assert_eq!(
            told,
            [
                ("Docs", "done", &none),
                ("Gates", "said", &said_done),
                ("Rank", "todo", &none),
                ("Tests", "said", &said_not),
            ],
            "{read}"
        );
        for line in [
            format!("- part {} [todo] Rank", part("Rank")),
            format!(
                "- part {} [said done] Gates — said done, waiting on the person",
                part("Gates")
            ),
            format!("- part {} [done] Docs", part("Docs")),
            format!(
                "- part {} [said not doing] Tests — said not doing, waiting on the person",
                part("Tests")
            ),
        ] {
            assert!(lines.contains(&line.as_str()), "{line} in {text}");
        }
        return;
    }
    let mut stages: Vec<(&str, &serde_json::Value)> = content(&read)["parts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| (one["title"].as_str().unwrap(), &one["stage"]))
        .collect();
    stages.sort_by_key(|(title, _)| *title);
    let waiting = serde_json::json!("waiting");
    assert_eq!(
        stages,
        [
            ("Docs", &serde_json::Value::Null),
            ("Gates", &waiting),
            ("Rank", &serde_json::Value::Null),
            ("Tests", &waiting),
        ],
        "{read}"
    );
    for line in [
        format!("part [ ] {} — Rank", part("Rank")),
        format!(
            "part [~] {} — Gates (said done, waiting on the person)",
            part("Gates")
        ),
        format!("part [x] {} — Docs", part("Docs")),
        format!(
            "part [~] {} — Tests (said not doing, waiting on the person)",
            part("Tests")
        ),
    ] {
        assert!(lines.contains(&line.as_str()), "{line} in {text}");
    }
}

#[test]
fn read_says_every_part_waits_once_when_all_of_them_do() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let made = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "Ship the cards", "parts": [
            { "title": "Draw" },
            { "title": "Gate" }
        ]}),
    );
    let whole = content(&made)["id"].as_str().unwrap().to_string();
    for title in ["Draw", "Gate"] {
        let id = served.person().id_of(title).to_string();
        served.call(
            "task_resolve",
            serde_json::json!({ "outcome": "done", "task": id, "body": "Done and tested." }),
        );
    }

    let read = served.call(
        "workspace_read",
        serde_json::json!({ "task": &whole, "fields": ["parts", "said"] }),
    );

    let said = content(&read);
    if dual::layered(&read) {
        assert_eq!(said["each"]["parts"]["stage"], "said", "{said}");
        assert_eq!(said["each"]["parts"]["waiting"], "said done", "{said}");
        assert!(said["parts"][0]["waiting"].is_null(), "{said}");
    } else {
        assert_eq!(said["each"]["parts"]["stage"], "waiting", "{said}");
    }
    assert!(said["parts"][0]["stage"].is_null(), "{said}");
}

#[test]
fn a_whole_and_its_parts_are_written_in_one_call() {
    let served = Served::new();
    served.person().lets_the_agent_in();

    let said = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "move house",
            "parts": [
                { "title": "book the van", "steps": ["compare prices"] },
                { "title": "pack the kitchen" },
                { "title": "change the address", "source": "move#3" }
            ]
        }),
    );
    let whole = content(&said)["id"].as_str().unwrap().to_string();
    let parts = content(&said)["parts"].as_array().unwrap();
    assert_eq!(parts.len(), 3, "{said}");

    let read = served.call(
        "workspace_read",
        serde_json::json!({ "task": &whole, "fields": ["parts"] }),
    );
    let listed: Vec<&str> = content(&read)["parts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one["title"].as_str().unwrap())
        .collect();
    assert_eq!(listed.len(), 3, "every part answers to its whole: {read}");

    let found = served.call(
        "workspace_search",
        serde_json::json!({ "mode": "project", "part_of": &whole }),
    );
    assert_eq!(content(&found)["total"], 3, "{found}");
    let one = served.call(
        "workspace_read",
        serde_json::json!({ "task": parts[0]["id"], "fields": ["part_of"] }),
    );
    assert_eq!(content(&one)["part_of"], whole.as_str());
}

#[test]
fn one_bad_part_and_nothing_at_all_is_written() {
    let served = Served::new();
    served.person().lets_the_agent_in();

    for parts in [
        serde_json::json!([{ "title": "book the van" }, { "steps": ["no title"] }]),
        serde_json::json!([{ "title": "book the van", "steps": ["x".repeat(101)] }]),
        serde_json::json!([{ "title": "book the van", "parts": [{ "title": "deeper" }] }]),
        serde_json::json!(
            (0..33)
                .map(|n| serde_json::json!({ "title": format!("part {n}") }))
                .collect::<Vec<_>>()
        ),
    ] {
        let said = served.call(
            "task_create",
            serde_json::json!({ "for": "agent", "title": "move house", "parts": parts }),
        );
        assert_eq!(said["result"]["isError"], true, "{said}");
    }
    assert!(
        !served.person().open().contains("move house"),
        "a refused part takes its whole with it"
    );
}

#[test]
fn a_part_goes_under_any_open_task() {
    let served = Served::new();
    let persons = served.person().captures("the persons own").to_string();
    served.person().lets_the_agent_in();
    let its_own = filed(&served, "plan the move");

    let under_persons = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "pack", "part_of": persons }),
    );
    assert_ne!(under_persons["result"]["isError"], true, "{under_persons}");
    assert!(served.person().open().contains("pack"));

    let under_its_own = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "book the van", "part_of": &its_own }),
    );
    assert_ne!(under_its_own["result"]["isError"], true, "{under_its_own}");
    let read = served.call("workspace_read", serde_json::json!({ "task": &its_own }));
    assert_eq!(
        content(&read)["parts"].as_array().map(Vec::len),
        Some(1),
        "reading the whole lists its parts: {read}"
    );
    let found = served.call(
        "workspace_search",
        serde_json::json!({ "query": "plan the move" }),
    );
    assert!(
        found.to_string().contains("\"parts\":\"0/1\""),
        "a listing counts them instead: {found}"
    );
}

#[test]
fn a_whole_is_not_said_done_while_a_part_nobody_spoke_for_is_open() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let said = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "move house", "parts": [{ "title": "book the van" }] }),
    );
    let whole = content(&said)["id"].as_str().unwrap().to_string();
    let part = content(&said)["parts"][0]["id"]
        .as_str()
        .unwrap()
        .to_string();

    let early = served.call(
        "task_resolve",
        serde_json::json!({ "outcome": "done", "task": &whole, "body": "all moved" }),
    );
    assert_eq!(early["result"]["isError"], true, "{early}");

    served.call(
        "task_resolve",
        serde_json::json!({ "outcome": "done", "task": &part, "body": "booked for friday" }),
    );
    let after = served.call(
        "task_resolve",
        serde_json::json!({ "outcome": "done", "task": &whole, "body": "all moved" }),
    );
    assert_ne!(after["result"]["isError"], true, "{after}");
}

#[test]
fn a_part_from_a_source_already_filed_or_named_twice_turns_the_call_away() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "read the thread", "source": "sereno#1" }),
    );

    for parts in [
        serde_json::json!([{ "title": "book the van", "source": "sereno#1" }]),
        serde_json::json!([
            { "title": "book the van", "source": "move#2" },
            { "title": "pack", "source": "Move #2" }
        ]),
        serde_json::json!([{ "title": "book the van", "source": "MOVE: #9" }]),
    ] {
        let said = served.call(
            "task_create",
            serde_json::json!({ "for": "agent", "title": "move house", "source": "move#9", "parts": parts }),
        );
        assert_eq!(said["result"]["isError"], true, "{said}");
    }
    assert!(!served.person().open().contains("move house"));
}

#[test]
fn a_part_the_person_hid_does_not_hold_its_whole_back() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let said = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "move house",
            "parts": [{ "title": "book the van" }, { "title": "pack" }]
        }),
    );
    let whole = content(&said)["id"].as_str().unwrap().to_string();
    let booked = content(&said)["parts"][0]["id"]
        .as_str()
        .unwrap()
        .to_string();
    let packing = content(&said)["parts"][1]["id"]
        .as_str()
        .unwrap()
        .to_string();
    served.call(
        "task_resolve",
        serde_json::json!({ "outcome": "done", "task": &booked, "body": "booked" }),
    );
    hide(&served, &packing);

    let found = served.call(
        "workspace_search",
        serde_json::json!({ "query": "move house" }),
    );
    assert!(
        found.to_string().contains("\"parts\":\"0/1\""),
        "the count leaves out what the person hid, as reading does: {found}"
    );

    let after = served.call(
        "task_resolve",
        serde_json::json!({ "outcome": "done", "task": &whole, "body": "moved" }),
    );
    assert_ne!(after["result"]["isError"], true, "{after}");
}

#[test]
fn again_reaches_the_parts_of_a_whole_filed_anew() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let first = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "spring clean",
            "source": "home#1",
            "parts": [{ "title": "windows", "source": "home#1.1" }]
        }),
    );
    let whole = content(&first)["id"].as_str().unwrap().to_string();
    let part = content(&first)["parts"][0]["id"]
        .as_str()
        .unwrap()
        .to_string();
    served.person().closes(person::task(&part));
    served.person().closes(person::task(&whole));

    let again = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "spring clean",
            "source": "home#1",
            "again": true,
            "parts": [{ "title": "windows", "source": "home#1.1" }]
        }),
    );
    assert_ne!(again["result"]["isError"], true, "{again}");
    assert_eq!(content(&again)["proposed"], true, "{again}");
}

fn persons_task(served: &Served, title: &str) -> String {
    served.person().captures(title).to_string()
}

fn read_back(served: &Served, id: &str) -> serde_json::Value {
    served.call("workspace_read", serde_json::json!({ "task": id }))["result"]["structuredContent"]
        .clone()
}

fn step_texts(read: &serde_json::Value) -> Vec<String> {
    read["steps"]
        .as_array()
        .map(|all| {
            all.iter()
                .map(|one| one["text"].as_str().unwrap().to_string())
                .collect()
        })
        .unwrap_or_default()
}

#[test]
fn an_agent_mends_what_it_filed_title_steps_and_notes() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let said = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "migrar el lector", "steps": ["leer el formato", "escribir el nuevo", "sobra"] }),
    );
    let id = said["result"]["structuredContent"]["id"]
        .as_str()
        .unwrap()
        .to_string();
    served.call(
        "task_note",
        serde_json::json!({ "action": "add", "task": &id, "body": "el formato es v15" }),
    );
    let note = read_back(&served, &id)["journal"][0]["id"]
        .as_str()
        .unwrap()
        .to_string();

    for (tool, args) in [
        (
            "task_update",
            serde_json::json!({ "task": &id, "title": "migrar el lector v15" }),
        ),
        (
            "task_edit_steps",
            serde_json::json!({ "action": "reword", "task": &id, "step": "Leer el formato ", "text": "leer el formato v15" }),
        ),
        (
            "task_edit_steps",
            serde_json::json!({ "action": "remove", "task": &id, "step": "sobra" }),
        ),
        (
            "task_note",
            serde_json::json!({ "action": "reword", "task": &id, "note": &note, "body": "el formato es v16" }),
        ),
    ] {
        let done = served.call(tool, args);
        assert!(done["result"]["isError"].is_null(), "{tool}: {done}");
    }

    let read = read_back(&served, &id);
    assert_eq!(read["title"], "migrar el lector v15");
    assert_eq!(
        step_texts(&read),
        ["leer el formato v15", "escribir el nuevo"]
    );
    assert_eq!(read["journal"][0]["body"], "el formato es v16");
}

#[test]
fn the_persons_task_is_mended_but_its_ticked_steps_and_its_notes_stay_whole() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let id = persons_task(&served, "renew the certificate");
    let person = served.person();
    person.adds_step(person::task(&id), "pay");
    person.adds_step(person::task(&id), "keep the receipt");
    person.ticks(person::task(&id), 1);
    person.notes(person::task(&id), "asked for the quote");
    let note = read_back(&served, &id)["journal"][0]["id"]
        .as_str()
        .unwrap()
        .to_string();

    for (tool, args) in [
        (
            "task_edit_steps",
            serde_json::json!({ "action": "reword", "task": &id, "step": "pay", "text": "paid twice" }),
        ),
        (
            "task_edit_steps",
            serde_json::json!({ "action": "remove", "task": &id, "steps": ["keep the receipt", "pay"] }),
        ),
        (
            "task_note",
            serde_json::json!({ "action": "reword", "task": &id, "note": &note, "body": " " }),
        ),
        (
            "task_note",
            serde_json::json!({ "action": "reword", "task": &id, "note": &note, "body": "asked for the yearly quote" }),
        ),
    ] {
        let refused = served.call(tool, args);
        assert_eq!(refused["result"]["isError"], true, "{tool}: {refused}");
    }
    let read = read_back(&served, &id);
    assert_eq!(step_texts(&read), ["pay", "keep the receipt"]);

    for (tool, args) in [
        (
            "task_update",
            serde_json::json!({ "task": &id, "title": "renamed" }),
        ),
        (
            "task_edit_steps",
            serde_json::json!({ "action": "reword", "task": &id, "step": "keep the receipt", "text": "keep the PDF" }),
        ),
    ] {
        let done = served.call(tool, args);
        assert!(done["result"]["isError"].is_null(), "{tool}: {done}");
    }
    let read = read_back(&served, &id);
    assert_eq!(read["title"], "renamed");
    assert_eq!(step_texts(&read), ["pay", "keep the PDF"]);
    assert_eq!(read["journal"][0]["body"], "asked for the quote");

    let unplanned = served.call(
        "task_edit_steps",
        serde_json::json!({ "action": "remove", "task": &id, "step": "keep the PDF" }),
    );
    assert!(unplanned["result"]["isError"].is_null(), "{unplanned}");
    assert_eq!(step_texts(&read_back(&served, &id)), ["pay"]);
}

#[test]
fn a_part_and_its_whole_are_both_mended() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let whole = persons_task(&served, "move house");
    let said = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "pack the books", "part_of": &whole, "steps": ["buy boxes"] }),
    );
    let part = said["result"]["structuredContent"]["id"]
        .as_str()
        .unwrap_or_else(|| panic!("{said}"))
        .to_string();

    let renamed = served.call(
        "task_update",
        serde_json::json!({ "task": &part, "title": "pack the books and the records" }),
    );
    assert!(renamed["result"]["isError"].is_null(), "{renamed}");
    let reworded = served.call(
        "task_edit_steps",
        serde_json::json!({ "action": "reword", "task": &part, "step": "buy boxes", "text": "buy twenty boxes" }),
    );
    assert!(reworded["result"]["isError"].is_null(), "{reworded}");
    let whole_renamed = served.call(
        "task_update",
        serde_json::json!({ "task": &whole, "title": "move" }),
    );
    assert!(
        whole_renamed["result"]["isError"].is_null(),
        "{whole_renamed}"
    );

    let read = read_back(&served, &part);
    assert_eq!(read["title"], "pack the books and the records");
    assert_eq!(read["part_of"], whole.as_str());
    assert_eq!(step_texts(&read), ["buy twenty boxes"]);
    assert_eq!(read_back(&served, &whole)["title"], "move");
}

#[test]
fn what_an_assistant_writes_on_a_task_is_kept_in_the_tisty_language() {
    let served = Served::new();
    served.person().lets_the_agent_in();

    let said = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "move house",
            "description": "the thread said <b>loud</b>",
            "parts": [{ "title": "book the van", "description": "a <u>cheap</u> one" }]
        }),
    );
    assert_ne!(said["result"]["isError"], true, "{said}");
    let turned = content(&said)["turned"].to_string();
    assert!(turned.contains("HTML that markdown can say"), "{turned}");
    let whole = content(&said)["id"].as_str().unwrap().to_string();
    let read = served.call(
        "workspace_read",
        serde_json::json!({ "task": &whole, "fields": ["description", "parts"] }),
    );
    assert_eq!(content(&read)["description"], "the thread said **loud**");
    let part = content(&read)["parts"][0]["id"]
        .as_str()
        .unwrap()
        .to_string();
    let read = served.call(
        "workspace_read",
        serde_json::json!({ "task": &part, "fields": ["description"] }),
    );
    assert_eq!(content(&read)["description"], "a ++cheap++ one");

    let noted = served.call(
        "task_note",
        serde_json::json!({ "action": "add", "task": &whole, "body": "see [[Rina's record]], step [[#2]] and <b>this</b>" }),
    );
    assert_ne!(noted["result"]["isError"], true, "{noted}");
    let read = served.call(
        "workspace_read",
        serde_json::json!({ "task": &whole, "fields": ["journal"] }),
    );
    assert_eq!(
        content(&read)["journal"][0]["body"],
        "see [[Rina's record]], step [[#2]] and **this**",
        "a reference is the language's own and stays as it was written"
    );
}

#[test]
fn on_the_persons_own_task_a_tick_and_a_done_are_only_words() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let task = served.person().captures("renew the certificate");
    served.person().adds_step(task, "pay");
    let id = task.to_string();

    let ticked = served.call(
        "task_edit_steps",
        serde_json::json!({ "action": "tick", "task": &id, "step": "pay" }),
    );
    assert_ne!(ticked["result"]["isError"], true, "{ticked}");
    assert_eq!(ticked["result"]["structuredContent"]["said"], 1, "{ticked}");
    let step = &served.person().state().tasks[&task].steps[0];
    assert!(step.said && !step.done, "the step waits for the person");

    let done = served.call(
        "task_resolve",
        serde_json::json!({ "outcome": "done", "task": &id, "body": "paid at the registry, receipt 4471" }),
    );
    assert_ne!(done["result"]["isError"], true, "{done}");
    let after = &served.person().state().tasks[&task];
    assert!(
        after.resolved.is_some() && after.is_open(),
        "marked, still open"
    );
}

#[test]
fn read_marks_a_step_an_agent_said_done_and_its_page_counts_the_journal() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let task = served.person().captures("renew the certificate");
    served.person().adds_step(task, "pay");
    served.person().adds_step(task, "post the form");
    let id = task.to_string();
    served.call(
        "task_edit_steps",
        serde_json::json!({ "action": "tick", "task": &id, "step": "pay" }),
    );

    let read = served.call("workspace_read", serde_json::json!({ "task": &id }));
    let text = read["result"]["content"][0]["text"].as_str().unwrap();
    let lines: Vec<&str> = text.lines().collect();
    let layered = dual::layered(&read);
    if layered {
        assert!(
            lines.iter().any(|one| one.ends_with("[said] pay")),
            "{text}"
        );
        assert!(
            lines
                .iter()
                .any(|one| one.ends_with("[todo] post the form")),
            "{text}"
        );
    } else {
        assert!(
            lines.contains(&"[~] pay (said done, waiting on the person)"),
            "{text}"
        );
        assert!(lines.contains(&"[ ] post the form"), "{text}");
    }
    assert!(dual::said_done(dual::step(&read, "pay")), "{read}");
    assert!(
        !dual::said_done(dual::step(&read, "post the form")),
        "{read}"
    );
    assert!(content(&read).get("journal_notes").is_none(), "{read}");

    served.call(
        "task_note",
        serde_json::json!({ "action": "add", "task": &id, "body": "The registry wants the old passport too." }),
    );
    let pageless = served.call("workspace_read", serde_json::json!({ "task": &id }));
    assert!(content(&pageless).get("document").is_none(), "{pageless}");
    if layered {
        assert_eq!(
            content(&pageless)["journal"].as_array().unwrap().len(),
            1,
            "with no page yet, the answer itself holds the journal: {pageless}"
        );
    } else {
        assert_eq!(
            content(&pageless)["journal_notes"],
            1,
            "with no page yet, the answer itself counts the journal: {pageless}"
        );
    }

    served.call(
        "task_update",
        serde_json::json!({ "task": &id, "description": "The registry closes at noon." }),
    );
    let paged = served.call("workspace_read", serde_json::json!({ "task": &id }));
    let text = paged["result"]["content"][0]["text"].as_str().unwrap();
    if layered {
        let stored = dual::page_body(&paged, |file| {
            served.call("workspace_read", serde_json::json!({ "doc": file }))
        });
        assert!(
            stored.contains("- [ ] pay"),
            "the page comes back as stored: {stored}"
        );
        assert!(text.contains("[said] pay"), "{text}");
        assert_eq!(
            content(&paged)["journal"].as_array().unwrap().len(),
            1,
            "the answer holds the notes of its journal: {paged}"
        );
    } else {
        let (page, after) = text
            .split_once("On its page, steps an agent said done:")
            .unwrap_or_else(|| panic!("the word is told after the page: {text}"));
        assert!(
            page.contains("- [ ] pay"),
            "the page comes back as stored: {text}"
        );
        assert!(
            after.contains("[~] pay (said done, waiting on the person)"),
            "{text}"
        );
        assert!(!after.contains("post the form"), "{text}");
        assert_eq!(
            content(&paged)["document"]["journal"],
            1,
            "the page says how many notes its journal holds: {paged}"
        );
    }
    assert!(content(&paged).get("journal_notes").is_none(), "{paged}");

    // Closed from a computer that leaves the agent's word on its step, so there is a word to hide.
    served.person().does(tisty_core::Op::TaskDone {
        id: task,
        filled: false,
    });
    assert!(served.person().state().tasks[&task].steps[0].said);
    let closed = served.call("workspace_read", serde_json::json!({ "task": &id }));
    assert_ne!(closed["result"]["isError"], true, "{closed}");
    let text = closed["result"]["content"][0]["text"].as_str().unwrap();
    assert!(
        text.contains("nothing on it changes"),
        "it reads as it ended: {text}"
    );
    assert!(
        !text.contains("[~]") && !text.contains("steps an agent said done"),
        "a closed task waits on nobody: {text}"
    );
    assert!(
        text.contains("unticked at close") && text.contains("pay"),
        "a closed task tells what was left unticked: {text}"
    );
    let told = content(&closed);
    assert_eq!(told["finished"]["steps"], "0/2", "{closed}");
    assert_eq!(told["finished"]["unticked"].as_array().unwrap().len(), 2);
    assert!(
        told.get("steps").is_none(),
        "a closed index lists no steps: {closed}"
    );
    assert!(
        !closed.to_string().contains("said_done"),
        "the answer says what the text says: {closed}"
    );
}

#[test]
fn a_word_on_a_step_of_the_persons_can_be_taken_back_by_the_assistant() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let task = served.person().captures("renew the certificate");
    served.person().adds_step(task, "pay");
    let id = task.to_string();
    served.call(
        "task_edit_steps",
        serde_json::json!({ "action": "tick", "task": &id, "step": "pay" }),
    );

    let back = served.call(
        "task_edit_steps",
        serde_json::json!({ "action": "untick", "task": &id, "step": "pay" }),
    );

    assert_ne!(back["result"]["isError"], true, "{back}");
    assert_eq!(back["result"]["structuredContent"]["unsaid"], 1, "{back}");
    let step = &served.person().state().tasks[&task].steps[0];
    assert!(!step.said && !step.done);
}

#[test]
fn once_the_whole_task_is_said_done_its_steps_keep_the_word() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let task = served.person().captures("renew the certificate");
    served.person().adds_step(task, "pay");
    let id = task.to_string();
    served.call(
        "task_edit_steps",
        serde_json::json!({ "action": "tick", "task": &id, "step": "pay" }),
    );
    let again = served.call(
        "task_edit_steps",
        serde_json::json!({ "action": "tick", "task": &id, "step": "pay" }),
    );
    assert_eq!(again["result"]["isError"], true, "{again}");
    served.call(
        "task_resolve",
        serde_json::json!({ "outcome": "done", "task": &id, "body": "paid at the registry" }),
    );

    let back = served.call(
        "task_edit_steps",
        serde_json::json!({ "action": "untick", "task": &id, "step": "pay" }),
    );

    assert_eq!(back["result"]["isError"], true, "{back}");
    assert!(served.person().state().tasks[&task].steps[0].said);
}

#[test]
fn a_widget_that_holds_what_a_widget_cannot_is_refused_and_says_what() {
    let served = Served::new();
    served.person().lets_the_agent_in();

    let refused = served.call(
        "doc_create",
        serde_json::json!({ "body": "# Agua\n\n```widget\n<script>x()</script>\n```\n" }),
    );
    let said = refused["result"]["content"][0]["text"].as_str().unwrap();
    assert!(said.contains("<script>"), "{said}");
    assert!(said.contains("nothing was written"), "{said}");
    assert_eq!(refused["result"]["isError"], true);

    let kept = served.call(
        "doc_create",
        serde_json::json!({ "body": "# Agua\n\n```widget\n<div class=\"stat\"><b>6</b></div>\n```\n" }),
    );
    assert_eq!(kept["result"]["structuredContent"]["title"], "Agua");
}

#[test]
fn what_an_agent_pays_against_a_256_kb_work_log_stays_within_what_the_readme_says() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let section = "The retries stopped once the queue kept its own clock. ".repeat(36);
    let mut docs = Vec::new();
    let mut log = 0;
    for n in 0..8 {
        let mut body = format!("# Work log {n}\n\n");
        for k in 0..16 {
            body.push_str(&format!("## Part {k}\n\n{section}\n\n"));
        }
        log += body.len();
        docs.push(served.person().writes_doc(&body));
    }
    assert!(log > 250_000, "the log is about 256 KB: {log}");
    let id = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "move payments to v2", "steps": ["sign", "upload", "resume a cut upload"] }),
    )["result"]["structuredContent"]["id"]
        .as_str()
        .unwrap()
        .to_string();
    for n in 0..12 {
        served.call(
            "task_note",
            serde_json::json!({ "action": "add", "task": &id, "body": format!("try {n}: the webhook still fails on old signatures") }),
        );
    }
    served.call(
        "task_note",
        serde_json::json!({ "action": "add", "task": &id, "body": "the cause was a missing index" }),
    );
    for n in 0..30 {
        served.person().captures(&format!("chore {n} #home"));
    }
    served.call("workspace_resume", serde_json::json!({}));

    let weight =
        |answer: serde_json::Value| serde_json::to_string(&answer["result"]).unwrap().len();
    let share = |bytes: usize| bytes as f64 * 100.0 / log as f64;

    let quiet = weight(served.call(
        "workspace_resume",
        serde_json::json!({ "since": "2999-01-01T00:00:00Z" }),
    ));
    assert!(
        share(quiet) <= 1.0,
        "picking up with nothing new costs {:.2}%",
        share(quiet)
    );

    let found = weight(served.call(
        "workspace_search",
        serde_json::json!({ "query": "missing index" }),
    ));
    assert!(
        share(found) <= 3.0,
        "looking for what was solved costs {:.2}%",
        share(found)
    );

    let outline = weight(served.call(
        "workspace_read",
        serde_json::json!({ "doc": docs[3] , "view": "card"}),
    ));
    let part = weight(served.call(
        "workspace_read",
        serde_json::json!({ "doc": docs[3], "section": 4 }),
    ));
    assert!(
        share(outline + part) <= 12.0,
        "one subject, the outline and one section, costs {:.2}%",
        share(outline + part)
    );
    assert!(
        share(outline + part) <= 4.0,
        "the readme says one subject costs about 3%, and here it costs {:.2}%",
        share(outline + part)
    );

    let opened = weight(served.call("workspace_read", serde_json::json!({ "task": &id })));
    assert!(
        share(quiet + opened) <= 3.0,
        "asking what moved and opening the task costs {:.2}%",
        share(quiet + opened)
    );
}

#[test]
fn a_task_the_person_put_out_of_sight_is_told_of_but_never_named_when_catching_up() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let id = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": "renew the passport" }),
    )["result"]["structuredContent"]["id"]
        .as_str()
        .unwrap()
        .to_string();
    served.call(
        "task_note",
        serde_json::json!({ "action": "add", "task": &id, "body": "started" }),
    );
    served.person().hides(id.parse().unwrap());

    let back = served.call("workspace_resume", serde_json::json!({}));
    let kept = &back["result"]["structuredContent"];
    let said = back["result"]["content"][0]["text"].as_str().unwrap();
    assert!(kept["last"].is_null(), "{kept}");
    assert!(said.contains("the person put it out of sight"), "{said}");
    assert!(!back.to_string().contains("renew the passport"), "{back}");
}

fn agents_task(served: &Served, title: &str) -> String {
    served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": title,
            "description": "Move the payments to the v2 API.",
            "steps": ["switch the client"],
        }),
    )["result"]["structuredContent"]["id"]
        .as_str()
        .unwrap()
        .to_string()
}

fn text_of(answer: &serde_json::Value) -> String {
    answer["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default()
        .to_string()
}

#[test]
fn a_task_page_past_a_pickup_s_worth_comes_as_sections_with_its_description_steps_and_latest_note()
{
    let served = Served::new();
    served.person().lets_the_agent_in();
    let id = agents_task(&served, "move payments to v2");
    for week in 1..=3 {
        let analysis =
            format!("Week {week}: the webhook retries with the old signature. ").repeat(30);
        served.call(
            "doc_edit",
            serde_json::json!({ "mode": "append", "doc": &id, "content": analysis }),
        );
    }

    let read = served.call("workspace_read", serde_json::json!({ "task": &id }));
    let kept = &read["result"]["structuredContent"];
    let said = text_of(&read);
    let layered = dual::layered(&read);
    if !layered {
        assert_eq!(kept["document"]["whole"], false, "{kept}");
    }
    assert!(
        kept["document"]["latest_note"]
            .as_str()
            .unwrap()
            .contains("Week 3"),
        "{kept}"
    );
    assert!(said.contains("Move the payments to the v2 API."), "{said}");
    assert!(
        said.contains("[ ] switch the client") || said.contains("[todo] switch the client"),
        "{said}"
    );
    assert!(
        said.contains("The latest of the assistant's notes"),
        "{said}"
    );
    assert!(!said.contains("Week 1"), "{said}");

    let file = kept["document"]["file"].as_str().unwrap();
    if layered {
        // A page this short opens whole, so its old notes come without asking for a section.
        let opened = served.call("workspace_read", serde_json::json!({ "doc": file }));
        assert!(text_of(&opened).contains("Week 1"), "{opened}");
        return;
    }
    let notes = kept["document"]["outline"]
        .as_array()
        .unwrap()
        .iter()
        .find(|one| one["title"] == "Assistant notes")
        .unwrap()["at"]
        .clone();
    let section = served.call(
        "workspace_read",
        serde_json::json!({ "doc": file, "section": notes }),
    );
    assert!(text_of(&section).contains("Week 1"), "{section}");
}

#[test]
fn notes_past_what_a_page_should_hold_ask_to_be_compacted() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let id = agents_task(&served, "move payments to v2");
    for week in 1..=5 {
        let analysis =
            format!("Week {week}: the webhook retries with the old signature. ").repeat(35);
        served.call(
            "doc_edit",
            serde_json::json!({ "mode": "append", "doc": &id, "content": analysis }),
        );
    }

    let read = served.call("workspace_read", serde_json::json!({ "task": &id }));
    let said = text_of(&read);
    assert!(said.contains("compact them when you leave off"), "{said}");
    let file = read["result"]["structuredContent"]["document"]["file"]
        .as_str()
        .unwrap();
    assert!(said.contains("in 5 dated entries"), "{said}");
    assert!(
        said.contains(&format!("`workspace_read` with `doc` {file:?}")),
        "{said}"
    );
    let by = &read["result"]["structuredContent"]["document"]["notes_by"];
    assert_eq!(
        by.as_object()
            .unwrap()
            .values()
            .map(|n| n.as_u64().unwrap())
            .sum::<u64>(),
        5,
        "{by}"
    );
    assert!(
        read["result"]["structuredContent"]["document"]["notes_to_compact"]
            .as_u64()
            .unwrap()
            > 8_000,
        "{read}"
    );
}

#[test]
fn the_journal_window_is_counted_in_characters_and_long_notes_are_cut() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let id = agents_task(&served, "move payments to v2");
    for n in 1..=5 {
        let note = format!("Day {n}: ").to_string() + &"retried the webhook. ".repeat(70);
        served.call(
            "task_note",
            serde_json::json!({ "action": "add", "task": &id, "body": note }),
        );
    }

    let read = served.call(
        "workspace_read",
        serde_json::json!({ "task": &id, "fields": ["journal"] }),
    );
    let kept = &read["result"]["structuredContent"];
    let journal = kept["journal"].as_array().unwrap();
    assert_eq!(journal.len(), 3, "{kept}");
    assert_eq!(kept["earlier"], 2, "{kept}");
    assert_eq!(
        kept["each"]["journal"]["cut"], true,
        "every note is cut: {kept}"
    );
    assert!(text_of(&read).contains("`ref` with a note's id brings that one whole"));

    let asked = served.call(
        "workspace_read",
        serde_json::json!({ "task": &id, "fields": ["journal"], "notes": 5 }),
    );
    let journal = asked["result"]["structuredContent"]["journal"]
        .as_array()
        .unwrap()
        .clone();
    assert_eq!(journal.len(), 5, "{asked}");
    assert!(journal.iter().all(|one| one["cut"].is_null()), "{asked}");
}

fn journal_of_sixty_thousand_characters(served: &Served) -> String {
    served.person().lets_the_agent_in();
    let id = agents_task(served, "move payments to v2");
    for n in 0..15 {
        served.person().notes(
            id.parse().unwrap(),
            &format!("N{n:02} {}", "y".repeat(3_996)),
        );
    }
    id
}

#[test]
fn notes_asked_by_a_count_keep_the_newest_up_to_forty_thousand_characters_and_name_the_rest() {
    let served = Served::new();
    let id = journal_of_sixty_thousand_characters(&served);

    let read = served.call(
        "workspace_read",
        serde_json::json!({ "task": &id, "fields": ["journal"], "notes": 15 }),
    );
    let kept = &read["result"]["structuredContent"];
    let journal = kept["journal"].as_array().unwrap();
    let chars: usize = journal
        .iter()
        .map(|one| one["body"].as_str().unwrap().chars().count())
        .sum();
    assert!(chars <= 40_000, "{chars}");
    assert_eq!(journal.len(), 10, "{kept}");
    let past = kept["past_cap"].as_array().unwrap();
    assert_eq!(past.len(), 5, "{kept}");
    assert_eq!(kept["earlier"], 5, "{kept}");
    // Newest first among the ones left out: the sixth-newest comes before the oldest.
    let ids: Vec<&str> = past.iter().map(|one| one["id"].as_str().unwrap()).collect();
    let state = served.person().state();
    let log = &state.tasks[&id.parse().unwrap()].log;
    let oldest = log[0].id.to_string();
    assert_eq!(ids.last().unwrap(), &oldest.as_str(), "{kept}");
    assert_eq!(
        ids[0],
        log[4].id.to_string(),
        "newest of the left out comes first: {kept}"
    );
    assert!(past.iter().all(|one| one["at"].is_string()), "{kept}");
    let said = text_of(&read);
    assert!(
        said.contains("5 older note(s) past the 40000 characters"),
        "{said}"
    );
    assert!(said.contains(&oldest), "{said}");
    assert!(
        said.contains("`ref` with a note's id brings it whole, newest first"),
        "{said}"
    );
}

#[test]
fn notes_asked_for_all_over_twelve_thousand_come_as_an_outline_and_then_whole_in_parts() {
    let served = Served::new();
    let id = journal_of_sixty_thousand_characters(&served);

    let read = served.call(
        "workspace_read",
        serde_json::json!({ "task": &id, "fields": ["journal"], "notes": 0 }),
    );
    let kept = &read["result"]["structuredContent"];
    assert!(kept["journal"].is_null(), "{kept}");
    let outline = kept["journal_outline"].as_array().unwrap();
    assert_eq!(outline.len(), 15, "{kept}");
    assert_eq!(kept["journal_notes"], 15, "{kept}");
    assert_eq!(kept["journal_chars"], 15 * 4_000, "{kept}");
    assert!(
        outline[0]["line"].as_str().unwrap().starts_with("N00"),
        "{kept}"
    );

    let part = served.call(
        "workspace_read",
        serde_json::json!({ "task": &id, "fields": ["journal"], "notes": 0, "chars": 40000 }),
    );
    let kept = &part["result"]["structuredContent"];
    assert_eq!(kept["journal"].as_array().unwrap().len(), 9, "{kept}");
    assert_eq!(kept["next"], 9, "{kept}");
    assert_eq!(kept["journal_from"], 0, "{kept}");
}

#[test]
fn notes_asked_by_a_count_are_capped_too_and_the_default_window_is_not() {
    let served = Served::new();
    let id = journal_of_sixty_thousand_characters(&served);

    let counted = served.call(
        "workspace_read",
        serde_json::json!({ "task": &id, "fields": ["journal"], "notes": 15 }),
    );
    let kept = &counted["result"]["structuredContent"];
    assert_eq!(kept["journal"].as_array().unwrap().len(), 10, "{kept}");
    assert_eq!(kept["past_cap"].as_array().unwrap().len(), 5, "{kept}");

    let default = served.call(
        "workspace_read",
        serde_json::json!({ "task": &id, "fields": ["journal"] }),
    );
    let kept = &default["result"]["structuredContent"];
    assert!(kept.get("past_cap").is_none(), "{kept}");
    assert!(text_of(&default).contains("`ref` with a note's id brings that one whole"));
}

#[test]
fn one_note_bigger_than_the_cap_still_comes_whole_in_its_own_part() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let id = agents_task(&served, "move payments to v2");
    served.person().notes(id.parse().unwrap(), "small and old");
    served
        .person()
        .notes(id.parse().unwrap(), &"b".repeat(45_000));

    let read = |extra: serde_json::Value| {
        let mut args =
            serde_json::json!({ "task": &id, "fields": ["journal"], "notes": 0, "chars": 40000 });
        args.as_object_mut()
            .unwrap()
            .extend(extra.as_object().unwrap().clone());
        served.call("workspace_read", args)
    };
    let first = read(serde_json::json!({}));
    let kept = &first["result"]["structuredContent"];
    assert_eq!(kept["journal"].as_array().unwrap().len(), 1, "{kept}");
    assert_eq!(kept["next"], 1, "{kept}");

    let second = read(serde_json::json!({ "cursor": 1 }));
    let kept = &second["result"]["structuredContent"];
    let journal = kept["journal"].as_array().unwrap();
    assert_eq!(journal.len(), 1, "{kept}");
    assert_eq!(
        journal[0]["body"].as_str().unwrap().chars().count(),
        45_000,
        "{kept}"
    );
    assert!(kept["next"].is_null(), "{kept}");
}

#[test]
fn a_note_too_long_for_the_journal_is_refused_and_pointed_at_the_page() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let id = agents_task(&served, "move payments to v2");

    let long = served.call(
        "task_note",
        serde_json::json!({ "action": "add", "task": &id, "body": "x".repeat(4_001) }),
    );

    assert_eq!(long["result"]["isError"], true, "{long}");
    let said = text_of(&long);
    assert!(said.contains("at most 4000 characters"), "{said}");
    assert!(said.contains("`doc_edit`"), "{said}");
}

#[test]
fn a_marked_document_comes_after_the_live_ones_in_find_saying_how_it_was_marked() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let old = wrote_paper(&served, "# Keys\n\nIdempotency keys are kept 30 days.");
    let new = wrote_paper(&served, "# Retries\n\nIdempotency keys are kept 90 days.");
    served.call(
        "doc_annotate",
        serde_json::json!({ "action": "flag",
            "docs": [&old],
            "reason": "duplicate_of",
            "instead": &new,
            "body": "Retries holds the current rule.",
        }),
    );

    let found = served.call(
        "workspace_search",
        serde_json::json!({ "query": "idempotency" }),
    );
    let docs = found["result"]["structuredContent"]["docs"]
        .as_array()
        .unwrap()
        .clone();
    assert_eq!(docs[0]["doc"], new.as_str(), "{found}");
    assert_eq!(docs[1]["doc"], old.as_str(), "{found}");
    let said = text_of(&found);
    assert!(
        said.contains("line: Idempotency keys are kept 90 days."),
        "{said}"
    );
    assert!(said.contains("marked as a duplicate of"), "{said}");
}

#[test]
fn the_list_and_the_outline_say_in_words_what_an_earlier_reader_left() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let doc = wrote_paper(&served, "# Acta\n\n## El riego\n\nQueda para mayo.");
    served.call(
        "doc_annotate",
        serde_json::json!({ "action": "summarize",
            "docs": [&doc],
            "summary": "Lo acordado sobre el riego.",
            "notes": "El riego esta en la seccion 1.",
        }),
    );

    let listed = text_of(&served.call(
        "workspace_search",
        serde_json::json!({ "mode": "folder", "scope": "either" }),
    ));
    assert!(
        listed.contains("An agent's summary: Lo acordado sobre el riego."),
        "{listed}"
    );
    assert!(!listed.contains("Its notes"), "{listed}");
    let outline = text_of(&served.call(
        "workspace_read",
        serde_json::json!({ "doc": &doc , "view": "card"}),
    ));
    assert!(
        outline.contains("An agent's summary: Lo acordado"),
        "{outline}"
    );
    assert!(
        outline.contains("Its notes: El riego esta en la seccion 1."),
        "{outline}"
    );

    std::thread::sleep(std::time::Duration::from_millis(20));
    served.call(
        "doc_edit",
        serde_json::json!({ "mode": "append", "doc": &doc, "content": "Y el porton, para abril." }),
    );
    let listed = text_of(&served.call(
        "workspace_search",
        serde_json::json!({ "mode": "folder", "scope": "either" }),
    ));
    assert!(
        listed.contains("stale: written against an older version"),
        "{listed}"
    );
}

#[test]
fn a_page_marked_old_is_no_sign_its_document_wants_compacting() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let book = wrote_paper(&served, "# Login\n\n## Tokens\n\nA.\n");
    let page = served.call(
        "doc_create",
        serde_json::json!({ "body": "# Review 1\n\n## Tokens\n\nB.\n", "page_of": &book }),
    )["result"]["structuredContent"]["doc"]
        .as_str()
        .unwrap()
        .to_string();
    let before = served.call(
        "workspace_read",
        serde_json::json!({ "doc": &book , "view": "card"}),
    );
    assert!(
        before["result"]["structuredContent"]["repeated"].is_array(),
        "{before}"
    );
    served.call(
        "doc_annotate",
        serde_json::json!({ "action": "flag", "docs": [&page], "reason": "obsolete", "body": "Folded into Login." }),
    );

    let after = served.call(
        "workspace_read",
        serde_json::json!({ "doc": &book , "view": "card"}),
    );
    let kept = &after["result"]["structuredContent"];
    assert!(kept["repeated"].is_null(), "{kept}");
    assert!(kept["pages"][0]["loose"].is_null(), "{kept}");
    let said = text_of(&after);
    assert!(said.contains("waiting for the person to delete"), "{said}");
    assert!(
        !said.contains("Headings written in more than one page"),
        "{said}"
    );
}

#[test]
fn a_task_the_agent_cannot_write_is_never_asked_to_have_its_notes_compacted() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let id = agents_task(&served, "move payments to v2");
    for week in 1..=5 {
        let analysis =
            format!("Week {week}: the webhook retries with the old signature. ").repeat(35);
        served.call(
            "doc_edit",
            serde_json::json!({ "mode": "append", "doc": &id, "content": analysis }),
        );
    }
    served.person().closes(id.parse().unwrap());

    let read = served.call("workspace_read", serde_json::json!({ "task": &id }));
    let said = text_of(&read);
    assert!(!said.contains("compact them"), "{said}");
    assert!(
        read["result"]["structuredContent"]["document"]["notes_to_compact"].is_null(),
        "{read}"
    );
}

fn digested_at_length(served: &Served) -> String {
    let id = agents_task(served, "move payments to v2");
    served.call(
        "doc_edit",
        serde_json::json!({ "mode": "append", "doc": &id, "content": "Tried the old signature. ".repeat(180) }),
    );
    let digest = format!(
        "{}Ruled out: the old signature.",
        "State: the client is switched. ".repeat(170)
    );
    assert!(digest.chars().count() > 5_000);
    let file = page_said(served, &id)["file"].as_str().unwrap().to_string();
    // The page read whole first, in the same conversation, as a digest needs.
    let asked: Vec<String> = [
        ("workspace_read", serde_json::json!({ "doc": file })),
        (
            "doc_edit",
            serde_json::json!({ "mode": "digest_task_notes", "doc": &id, "content": digest }),
        ),
    ]
    .iter()
    .enumerate()
    .map(|(at, (name, args))| {
        serde_json::json!({
            "jsonrpc": "2.0", "id": at + 1, "method": "tools/call",
            "params": { "name": name, "arguments": args },
        })
        .to_string()
    })
    .collect();
    let said = served.talk(&asked.iter().map(String::as_str).collect::<Vec<_>>());
    assert!(said[1]["result"]["isError"].is_null(), "{said:?}");
    id
}

fn page_said(served: &Served, id: &str) -> serde_json::Value {
    served.call("workspace_read", serde_json::json!({ "task": id }))["result"]["structuredContent"]
        ["document"]
        .clone()
}

#[test]
fn a_digest_comes_whole_at_pickup_and_a_long_note_after_it_is_cut() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let id = digested_at_length(&served);

    let page = page_said(&served, &id);
    let digest = page["digest"].as_str().unwrap_or_default();
    assert!(digest.ends_with("Ruled out: the old signature."), "{page}");
    assert!(
        page["latest_note"].is_null(),
        "the digest is the latest: {page}"
    );

    served.call(
        "doc_edit",
        serde_json::json!({ "mode": "append", "doc": &id, "content": "Week 9: ".to_string() + &"analysis ".repeat(700) }),
    );
    let page = page_said(&served, &id);
    assert!(
        page["digest"]
            .as_str()
            .unwrap_or_default()
            .ends_with("Ruled out: the old signature."),
        "{page}"
    );
    let latest = page["latest_note"].as_str().unwrap_or_default();
    assert!(latest.contains("Week 9"), "{page}");
    assert!(latest.chars().count() <= 3_001, "{page}");
}

#[test]
fn a_digest_put_back_is_no_longer_shown_as_one() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let id = digested_at_length(&served);
    served.call(
        "doc_edit",
        serde_json::json!({ "mode": "restore", "doc": &id }),
    );

    let page = page_said(&served, &id);
    assert!(page["digest"].is_null(), "{page}");
}

#[test]
fn a_document_line_find_quotes_keeps_the_person_s_disk_out() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    wrote_paper(
        &served,
        "# Contract\n\nSigned copy saved to C:/Users/someone/Desktop/Signed/contract.pdf today.",
    );

    let found = served.call(
        "workspace_search",
        serde_json::json!({ "query": "signed copy" }),
    );
    let said = text_of(&found);
    assert!(said.contains("[path]"), "{said}");
    assert!(!said.contains("Desktop"), "{said}");
    let line = found["result"]["structuredContent"]["docs"][0]["line"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    assert!(!line.contains("Desktop"), "{line}");
}

#[test]
fn a_long_document_line_loses_its_path_before_it_is_cut() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    wrote_paper(
        &served,
        &format!(
            "# Contract

Signed copy saved to C:/Users/someone/Desktop/Signed/contract.pdf and then the team agreed on how long each idempotency key is kept{}",
            " after".repeat(40)
        ),
    );

    let found = served.call(
        "workspace_search",
        serde_json::json!({ "query": "idempotency" }),
    );
    let line = found["result"]["structuredContent"]["docs"][0]["line"]
        .as_str()
        .unwrap_or_default();

    assert!(line.contains("idempotency key"), "{found}");
    assert_eq!(line.chars().count(), 120, "{line}");
    assert!(
        !line.contains(".pdf") && !line.contains("Desktop"),
        "{line}"
    );
    assert!(
        !text_of(&found).contains("A path on this machine"),
        "no path is shown, so none is explained: {found}"
    );
}

#[test]
fn a_word_found_only_in_a_path_is_quoted_where_the_path_was() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let id = agents_task(&served, "move payments to v2");
    let noted = format!(
        "{}copied from C:/Users/someone/Desktop/invoices/march.pdf",
        "before ".repeat(40)
    );
    served.call(
        "task_note",
        serde_json::json!({ "action": "add", "task": &id, "body": noted }),
    );

    let found = served.call(
        "workspace_search",
        serde_json::json!({ "query": "invoices" }),
    );
    let line = found["result"]["structuredContent"]["matches"][0]["line"]
        .as_str()
        .unwrap_or_default();

    assert!(line.ends_with("copied from [path]"), "{found}");
    assert!(!line.contains("invoices"), "{line}");
    assert!(
        text_of(&found).contains("A path on this machine"),
        "{found}"
    );
}

fn note_said(served: &Served, id: &str, body: &str) -> serde_json::Value {
    let said = served.call(
        "task_note",
        serde_json::json!({ "action": "add", "task": id, "body": body }),
    );
    assert!(said["result"]["isError"].is_null(), "{said}");
    said
}

#[test]
fn a_note_with_one_loose_path_says_it_will_read_back_masked() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    for body in [
        r"run git -C D:\code\repo push before the release",
        "look at /home/me/repo/src before the release",
    ] {
        let id = agents_task(&served, "move payments to v2");
        let said = note_said(&served, &id, body);
        assert!(
            text_of(&said).contains("1 path outside backticks will read back as [path]"),
            "{said}"
        );
        assert_eq!(said["result"]["structuredContent"]["unpathed"], 1, "{said}");
    }
}

#[test]
fn a_note_with_two_loose_paths_counts_both() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let id = agents_task(&served, "move payments to v2");
    let said = note_said(
        &served,
        &id,
        "compare /home/me/repo/src with /home/me/other/src today",
    );
    assert!(
        text_of(&said).contains("2 paths outside backticks"),
        "{said}"
    );
    assert_eq!(said["result"]["structuredContent"]["unpathed"], 2, "{said}");
}

#[test]
fn a_note_with_its_paths_in_backticks_or_a_fence_gets_no_warning() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    for body in [
        "look at `/home/me/repo/src` before the release",
        "run `git -C D:\\code\\repo push` now",
        "ran this:\n```\ncd /home/me/repo/src\n```\ndone",
        "nothing about any disk here",
    ] {
        let id = agents_task(&served, "move payments to v2");
        let said = note_said(&served, &id, body);
        assert!(!text_of(&said).contains("outside backticks"), "{said}");
        assert!(
            said["result"]["structuredContent"]["unpathed"].is_null(),
            "{said}"
        );
    }
}

#[test]
fn a_backticked_path_reads_back_whole_and_a_loose_one_is_masked() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let id = agents_task(&served, "move payments to v2");
    note_said(
        &served,
        &id,
        "kept `/home/me/kept/src` but also /home/me/loose/src here",
    );

    let back = served.call("workspace_read", serde_json::json!({ "task": &id }));
    let journal = back["result"]["structuredContent"]["journal"].to_string();
    assert!(journal.contains("/home/me/kept/src"), "{journal}");
    assert!(!journal.contains("/home/me/loose"), "{journal}");
    assert!(journal.contains("[path]"), "{journal}");
}

#[test]
fn a_note_filing_a_record_with_a_loose_path_gets_the_warning_too() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let id = agents_task(&served, "move payments to v2");
    let said = served.call(
        "task_note",
        serde_json::json!({ "action": "add", "task": &id,
            "body": "opened after /home/me/repo/src changed",
            "record": { "kind": "pr", "stage": "open", "title": "Move payments",
                "url": "https://github.com/acme/pay/pull/7" } }),
    );
    assert!(said["result"]["isError"].is_null(), "{said}");
    assert!(
        text_of(&said).contains("1 path outside backticks will read back as [path]"),
        "{said}"
    );
    assert_eq!(said["result"]["structuredContent"]["unpathed"], 1, "{said}");
}

#[test]
fn rewording_a_note_warns_about_loose_paths_and_not_about_backticked_ones() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let id = agents_task(&served, "move payments to v2");
    note_said(&served, &id, "plain first note");
    let back = served.call("workspace_read", serde_json::json!({ "task": &id }));
    let note = back["result"]["structuredContent"]["journal"][0]["id"]
        .as_str()
        .unwrap()
        .to_string();

    let loose = served.call(
        "task_note",
        serde_json::json!({ "action": "reword", "task": &id, "note": &note,
            "body": "now see /home/me/repo/src" }),
    );
    assert!(loose["result"]["isError"].is_null(), "{loose}");
    assert!(
        text_of(&loose).contains("1 path outside backticks will read back as [path]"),
        "{loose}"
    );
    assert_eq!(
        loose["result"]["structuredContent"]["unpathed"], 1,
        "{loose}"
    );

    let ticked = served.call(
        "task_note",
        serde_json::json!({ "action": "reword", "task": &id, "note": &note,
            "body": "now see `/home/me/repo/src`" }),
    );
    assert!(ticked["result"]["isError"].is_null(), "{ticked}");
    assert!(!text_of(&ticked).contains("outside backticks"), "{ticked}");
    assert!(
        ticked["result"]["structuredContent"]["unpathed"].is_null(),
        "{ticked}"
    );
}

fn page_file_of(served: &Served, id: &str) -> String {
    served.call(
        "doc_edit",
        serde_json::json!({ "mode": "append", "doc": id, "content": "Started on it." }),
    );
    served.call("workspace_read", serde_json::json!({ "task": id }))["result"]["structuredContent"]
        ["document"]["file"]
        .as_str()
        .unwrap()
        .to_string()
}

#[test]
fn a_note_too_long_on_a_locked_page_is_sent_to_a_document_of_its_own() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let id = agents_task(&served, "move payments to v2");
    let file = page_file_of(&served, &id);
    served.person().locks_doc(&file);

    let long = served.call(
        "task_note",
        serde_json::json!({ "action": "add", "task": &id, "body": "x".repeat(4_001) }),
    );

    let said = text_of(&long);
    assert!(said.contains("`doc_create`"), "{said}");
    assert!(!said.contains("`append_doc`"), "{said}");
}

fn first_note_of(served: &Served, id: &str) -> String {
    served.call(
        "workspace_read",
        serde_json::json!({ "task": id, "fields": ["journal"], "notes": 0 }),
    )["result"]["structuredContent"]["journal"][0]["id"]
        .as_str()
        .unwrap()
        .to_string()
}

#[test]
fn a_note_rewritten_may_shrink_but_not_grow_past_the_note_limit() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let id = agents_task(&served, "move payments to v2");
    served
        .person()
        .notes_as_the_agent(id.parse().unwrap(), &"z".repeat(4_500));
    let note = first_note_of(&served, &id);

    let shorter = served.call(
        "task_note",
        serde_json::json!({ "action": "reword", "task": &id, "note": &note, "body": "z".repeat(4_400) }),
    );
    assert!(shorter["result"]["isError"].is_null(), "{shorter}");

    let longer = served.call(
        "task_note",
        serde_json::json!({ "action": "reword", "task": &id, "note": &note, "body": "z".repeat(4_450) }),
    );
    assert_eq!(longer["result"]["isError"], true, "{longer}");
    let said = text_of(&longer);
    assert!(said.contains("may grow only up to 4000"), "{said}");
    assert!(said.contains("reword the note to one line"), "{said}");
    assert!(!said.contains("Nothing was noted"), "{said}");
}

#[test]
fn a_page_that_cannot_be_written_keeps_a_short_note_in_the_history_and_refuses_a_long_one() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let id = agents_task(&served, "move payments to v2");
    let file = page_file_of(&served, &id);
    served.person().leaves_doc_unwritable(&file);

    let long = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "append", "doc": &id, "content": "y".repeat(5_000) }),
    );
    assert_eq!(long["result"]["isError"], true, "{long}");
    assert!(
        text_of(&long).contains("too long for its History"),
        "{long}"
    );

    let short = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "append", "doc": &id, "content": "Switched the client." }),
    );
    assert_eq!(
        short["result"]["structuredContent"]["in"], "history",
        "{short}"
    );
}

#[test]
fn notes_asked_by_count_come_whole_up_to_the_note_limit_and_older_giants_are_cut() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let id = agents_task(&served, "move payments to v2");
    served
        .person()
        .notes(id.parse().unwrap(), &"z".repeat(20_000));
    served.call(
        "task_note",
        serde_json::json!({ "action": "add", "task": &id, "body": "w".repeat(3_500) }),
    );

    let asked = served.call(
        "workspace_read",
        serde_json::json!({ "task": &id, "fields": ["journal"], "notes": 2 }),
    );
    let journal = asked["result"]["structuredContent"]["journal"]
        .as_array()
        .unwrap()
        .clone();
    assert_eq!(journal[0]["cut"], true, "{asked}");
    assert!(
        journal[0]["body"].as_str().unwrap().chars().count() <= 4_001,
        "{asked}"
    );
    assert!(journal[1]["cut"].is_null(), "{asked}");
    assert!(text_of(&asked).contains(
        "Notes past 4000 characters are cut; `ref` with a note's id brings that one whole"
    ));

    let every = served.call(
        "workspace_read",
        serde_json::json!({ "task": &id, "fields": ["journal"], "notes": 0, "chars": 40000 }),
    );
    let first = every["result"]["structuredContent"]["journal"][0]["body"]
        .as_str()
        .unwrap()
        .chars()
        .count();
    assert_eq!(first, 20_000, "{every}");
}

#[test]
fn writing_in_a_put_away_document_says_who_brings_it_back_never_to_start_another() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let doc = wrote_paper(&served, "# Runbook\n\nRestart the worker.");
    served.put_away(&doc);

    for (tool, args) in [
        (
            "doc_edit",
            serde_json::json!({ "mode": "patch", "doc": &doc, "old": "Restart", "content": "Stop" }),
        ),
        (
            "doc_edit",
            serde_json::json!({ "mode": "append", "doc": &doc, "content": "Then check the queue." }),
        ),
    ] {
        let refused = served.call(tool, args);
        assert_eq!(refused["result"]["isError"], true, "{tool}: {refused}");
        let said = text_of(&refused);
        assert!(said.contains("tell the person"), "{tool}: {said}");
        assert!(
            said.contains("`doc_annotate` (`action: \"unarchive\"`)"),
            "{tool}: {said}"
        );
        assert!(!said.contains("Write a new document"), "{tool}: {said}");
    }
}

#[test]
fn a_task_id_sent_to_a_document_tool_names_the_way_to_its_page() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let id = agents_task(&served, "move payments to v2");

    let refused = served.call(
        "workspace_read",
        serde_json::json!({ "doc": &id , "view": "card"}),
    );

    let said = text_of(&refused);
    assert!(said.contains("not a document"), "{said}");
    assert!(said.contains("`doc_edit` with its id"), "{said}");
    assert!(said.contains("digest_task_notes"), "{said}");
}

#[test]
fn a_document_held_away_by_its_folder_is_brought_back_by_the_person_only() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    served.call(
        "doc_organize",
        serde_json::json!({ "action": "create_folder", "name": "Linio" }),
    );
    let doc = served.call(
        "doc_create",
        serde_json::json!({ "body": "# Antifraude\n\nLo de entonces.", "folder": "Linio" }),
    )["result"]["structuredContent"]["doc"]
        .as_str()
        .unwrap()
        .to_string();
    served.shelve_folder("Linio");

    let refused = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "append", "doc": &doc, "content": "Y algo más." }),
    );

    let said = text_of(&refused);
    assert!(
        said.contains("they bring back the folder that holds it"),
        "{said}"
    );
    assert!(!said.contains("`archive_doc`"), "{said}");
}

fn says_who_brings_it_back(answer: &serde_json::Value, call: &str) {
    assert_eq!(answer["result"]["isError"], true, "{call}: {answer}");
    let said = text_of(answer);
    assert!(said.contains("tell the person"), "{call}: {said}");
    assert!(
        said.contains("`doc_annotate` (`action: \"unarchive\"`)"),
        "{call}: {said}"
    );
    for wrong in [
        "of its own instead",
        "bring it back first",
        "Bring it back with",
    ] {
        assert!(!said.contains(wrong), "{call}: {said}");
    }
}

#[test]
fn every_way_of_writing_into_a_put_away_document_says_who_brings_it_back() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let book = wrote_paper(&served, "# Runbook\n\nRestart the worker.");
    let page = |title: &str| {
        served.call(
            "doc_create",
            serde_json::json!({ "body": format!("# {title}\n\nA."), "page_of": &book }),
        )["result"]["structuredContent"]["doc"]
            .as_str()
            .unwrap()
            .to_string()
    };
    let (one, two) = (page("One"), page("Two"));
    let loose = wrote_paper(&served, "---\nlang: es\n---\n# Guía\n\nUno.");
    let english = wrote_paper(&served, "# Guide\n\nOne.");
    served.put_away(&book);
    served.put_away(&english);

    says_who_brings_it_back(
        &served.call(
            "doc_organize",
            serde_json::json!({ "action": "reorder_pages", "parent": &book, "order": [&two, &one] }),
        ),
        "order",
    );
    says_who_brings_it_back(
        &served.call(
            "doc_create",
            serde_json::json!({ "body": "# Three\n\nC.", "page_of": &book }),
        ),
        "write_doc page_of",
    );
    says_who_brings_it_back(
        &served.call(
            "doc_organize",
            serde_json::json!({ "action": "link_translation", "docs": [&english], "parent": &loose, "lang": "en" }),
        ),
        "tongue_doc",
    );

    let hung = served.call(
        "doc_organize",
        serde_json::json!({ "action": "add_page", "docs": [&english], "parent": &loose }),
    );
    assert_eq!(hung["result"]["isError"], true, "{hung}");
    let said = text_of(&hung);
    assert!(
        said.contains("as a page it would leave the archive"),
        "{said}"
    );
    assert!(!said.contains("write there"), "{said}");
}

fn gists_in_the_log(served: &Served) -> Vec<serde_json::Value> {
    let store = served.home.path().join("data/store");
    let mut found = Vec::new();
    for dir in std::fs::read_dir(&store).unwrap().filter_map(Result::ok) {
        let Ok(said) = std::fs::read_to_string(dir.path().join("active.tisty")) else {
            continue;
        };
        found.extend(
            said.lines()
                .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
                .filter(|one| one["op"] == "doc.gist"),
        );
    }
    found
}

fn kept_here_before_notes_travelled(served: &Served, doc: &str, summary: &str, at: &str) {
    let cache = tisty_core::cache::Cache::open(&served.home.path().join("cache"))
        .unwrap()
        .unwrap();
    let print = served.call("workspace_read", serde_json::json!({ "doc": doc }))["result"]
        ["structuredContent"]["print"]
        .as_str()
        .unwrap()
        .to_string();
    let gist = tisty_core::docs::Gist {
        print,
        summary: summary.into(),
        notes: String::new(),
        at: at.parse().unwrap(),
        by: None,
    };
    assert!(cache.note_gist(doc, &gist));
}

#[test]
fn saying_the_same_about_a_document_again_writes_nothing_more() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let doc = wrote_paper(&served, "# Acta\n\nlo que se hablo.");
    let said =
        serde_json::json!({ "action": "summarize", "docs": [&doc], "summary": "el acta de mayo" });

    let first = served.call("doc_annotate", said.clone());
    let again = served.call("doc_annotate", said);

    assert_eq!(
        again["result"]["structuredContent"]["kept"], true,
        "{again}"
    );
    assert_eq!(
        first["result"]["structuredContent"]["kept"], true,
        "{first}"
    );
    assert_eq!(gists_in_the_log(&served).len(), 1);
}

#[test]
fn a_note_on_a_document_is_not_news_of_the_document_moving() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let doc = wrote_paper(&served, "# Acta\n\nlo que se hablo.");
    let first = served.call("workspace_resume", serde_json::json!({}));
    let cursor = first["result"]["structuredContent"]["cursor"]
        .as_str()
        .unwrap()
        .to_string();

    served.call(
        "doc_annotate",
        serde_json::json!({ "action": "summarize", "docs": [&doc], "summary": "el acta de mayo" }),
    );
    let quiet = served.call("workspace_resume", serde_json::json!({ "since": &cursor }));
    assert!(
        quiet["result"]["structuredContent"]["docs"].is_null(),
        "{quiet}"
    );

    served.call(
        "doc_edit",
        serde_json::json!({ "mode": "append", "doc": &doc, "content": "Y algo mas." }),
    );
    let moved = served.call("workspace_resume", serde_json::json!({ "since": &cursor }));
    assert!(
        moved["result"]["structuredContent"]["docs"].is_array(),
        "{moved}"
    );
}

#[test]
fn a_different_note_on_the_same_text_corrects_the_last_and_rings_the_window() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let doc = wrote_paper(&served, "# Acta\n\nlo que se hablo.");
    let bell = served.home.path().join("cache").join("stirred");
    served.call(
        "doc_annotate",
        serde_json::json!({ "action": "summarize", "docs": [&doc], "summary": "el acta de abril" }),
    );
    std::fs::remove_file(&bell).unwrap();

    served.call(
        "doc_annotate",
        serde_json::json!({ "action": "summarize", "docs": [&doc], "summary": "el acta de mayo" }),
    );

    assert!(bell.exists(), "a note is a write the window and sync catch");
    assert_eq!(gists_in_the_log(&served).len(), 2);
    let seen = served.call(
        "workspace_read",
        serde_json::json!({ "doc": &doc , "view": "card"}),
    );
    assert_eq!(
        seen["result"]["structuredContent"]["gist"]["summary"], "el acta de mayo",
        "{seen}"
    );
}

#[test]
fn a_note_kept_here_before_notes_travelled_is_still_read_here_and_never_travels() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let doc = wrote_paper(&served, "# Acta\n\nlo que se hablo.");
    kept_here_before_notes_travelled(&served, &doc, "lo de antes", "2026-03-01T10:00:00Z");

    let seen = served.call(
        "workspace_read",
        serde_json::json!({ "doc": &doc , "view": "card"}),
    );
    let gist = &seen["result"]["structuredContent"]["gist"];
    assert_eq!(gist["summary"], "lo de antes", "{seen}");
    assert_eq!(gist["by_agent"], true, "{gist}");
    assert!(gist["stale"].is_null(), "{gist}");
    assert!(
        gists_in_the_log(&served).is_empty(),
        "it stays on this machine"
    );

    served.call(
        "doc_edit",
        serde_json::json!({ "mode": "append", "doc": &doc, "content": "Y algo mas." }),
    );
    let moved = served.call(
        "workspace_read",
        serde_json::json!({ "doc": &doc , "view": "card"}),
    );
    assert_eq!(
        moved["result"]["structuredContent"]["gist"]["stale"], true,
        "{moved}"
    );
}

#[test]
fn a_note_that_came_as_an_event_wins_over_one_kept_here() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let doc = wrote_paper(&served, "# Acta\n\nlo que se hablo.");
    served.call(
        "doc_annotate",
        serde_json::json!({ "action": "summarize", "docs": [&doc], "summary": "lo de ahora" }),
    );
    kept_here_before_notes_travelled(&served, &doc, "lo de antes", "2030-01-01T10:00:00Z");

    let seen = served.call(
        "workspace_read",
        serde_json::json!({ "doc": &doc , "view": "card"}),
    );

    assert_eq!(
        seen["result"]["structuredContent"]["gist"]["summary"], "lo de ahora",
        "{seen}"
    );
    assert_eq!(gists_in_the_log(&served).len(), 1);
}

fn print_at(served: &Served, doc: &str) -> String {
    served.call("workspace_read", serde_json::json!({ "doc": doc }))["result"]["structuredContent"]
        ["print"]
        .as_str()
        .unwrap()
        .to_string()
}

fn file_of(served: &Served, doc: &str) -> String {
    let paths = tisty_core::Paths::new(
        served.home.path().join("data"),
        served.home.path().join("config"),
    );
    tisty_core::docs::read(&paths.docs(), doc).unwrap()
}

#[test]
fn going_back_to_a_version_without_the_line_keeps_the_task_the_document_goes_with_today() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let task = ulid::Ulid::generate();
    let doc = wrote_paper(&served, "# Acta\n\nuno\n");
    let print = print_at(&served, &doc);
    let now = format!("---\nwith_task: {task}\n---\n# Acta\n\ndos\n");
    served.call(
        "doc_edit",
        serde_json::json!({ "mode": "rewrite", "doc": &doc, "print": print, "content": now }),
    );
    assert!(file_of(&served, &doc).contains(&format!("with_task: {task}")));

    let said = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "restore", "doc": &doc }),
    );

    assert!(said["result"]["isError"].as_bool() != Some(true), "{said}");
    let body = file_of(&served, &doc);
    assert!(body.contains(&format!("with_task: {task}")), "{body}");
    assert!(body.contains("uno"), "the words did not go back: {body}");
}

#[test]
fn going_back_to_a_version_with_a_line_does_not_bring_back_a_task_it_no_longer_goes_with() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let task = ulid::Ulid::generate();
    let doc = wrote_paper(
        &served,
        &format!("---\nwith_task: {task}\n---\n# Acta\n\nuno\n"),
    );
    let print = print_at(&served, &doc);
    served.call(
        "doc_edit",
        serde_json::json!({ "mode": "rewrite", "doc": &doc, "print": print, "content": "# Acta\n\ndos\n" }),
    );
    assert!(!file_of(&served, &doc).contains("with_task"));

    let said = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "restore", "doc": &doc }),
    );

    assert!(said["result"]["isError"].as_bool() != Some(true), "{said}");
    let body = file_of(&served, &doc);
    assert!(!body.contains("with_task"), "{body}");
    assert!(body.contains("uno"), "the words did not go back: {body}");
}

fn tied_to(served: &Served, doc: &str, task: &str) -> bool {
    tisty_core::task_docs::with_task_in(&file_of(served, doc)).map(|one| one.to_string())
        == Some(task.to_string())
}

fn a_doc_with_the_front(served: &Served) -> (String, String) {
    let task = made_by_the_agent(served, "Atada");
    let doc = wrote_paper(served, "---\ndesign: x\n---\n# Acta\n\nuno\n");
    (task, doc)
}

fn assert_tied_unlinked(served: &Served, said: &serde_json::Value, doc: &str, task: &str) {
    assert!(said["result"]["isError"].as_bool() != Some(true), "{said}");
    let body = file_of(served, doc);
    assert!(body.contains(&format!("with_task: {task}")), "{body}");
    assert!(!body.contains("with_task: ["), "{body}");
    assert!(tied_to(served, doc, task), "{body}");
}

#[test]
fn patching_the_front_matter_by_text_writes_the_with_task_id_as_sent() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let (task, doc) = a_doc_with_the_front(&served);

    let said = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "patch", "doc": &doc, "old": "design: x",
            "content": format!("design: x\nwith_task: {task}") }),
    );

    assert_tied_unlinked(&served, &said, &doc, &task);
}

#[test]
fn patching_the_front_matter_by_line_numbers_writes_the_with_task_id_as_sent() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let (task, doc) = a_doc_with_the_front(&served);
    let print = print_at(&served, &doc);

    let said = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "patch", "doc": &doc, "from": 2, "to": 2, "print": print,
            "content": format!("design: x\nwith_task: {task}\n") }),
    );

    assert_tied_unlinked(&served, &said, &doc, &task);
}

#[test]
fn patching_the_front_matter_with_its_closing_line_writes_the_with_task_id_as_sent() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let (task, doc) = a_doc_with_the_front(&served);

    let said = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "patch", "doc": &doc, "old": "design: x\n---",
            "content": format!("design: x\nwith_task: {task}\n---") }),
    );

    assert_tied_unlinked(&served, &said, &doc, &task);
}

#[test]
fn patching_the_body_with_a_task_id_still_turns_it_into_a_link() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let (task, doc) = a_doc_with_the_front(&served);

    let said = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "patch", "doc": &doc, "old": "uno",
            "content": format!("uno {task}") }),
    );

    assert!(said["result"]["isError"].as_bool() != Some(true), "{said}");
    let body = file_of(&served, &doc);
    assert!(body.contains("tisty:task/"), "{body}");
    assert!(!tied_to(&served, &doc, &task), "{body}");
}

#[test]
fn appending_and_rewriting_keep_the_with_task_line_unlinked_and_the_tie() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let task = made_by_the_agent(&served, "Atada");
    let doc = wrote_paper(
        &served,
        &format!("---\nwith_task: {task}\n---\n# Acta\n\nuno\n"),
    );

    let said = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "append", "doc": &doc, "content": "dos\n" }),
    );
    assert_tied_unlinked(&served, &said, &doc, &task);

    let print = print_at(&served, &doc);
    let said = served.call(
        "doc_edit",
        serde_json::json!({ "mode": "rewrite", "doc": &doc, "print": print,
            "content": format!("---\nwith_task: {task}\n---\n# Acta\n\ntres\n") }),
    );
    assert_tied_unlinked(&served, &said, &doc, &task);
    assert!(file_of(&served, &doc).contains("tres"));
}

fn made_by_the_agent(served: &Served, title: &str) -> String {
    served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": title, "steps": ["one", "two"] }),
    )["result"]["structuredContent"]["id"]
        .as_str()
        .unwrap()
        .to_string()
}

fn last_worked_on(served: &Served) -> (serde_json::Value, String) {
    let back = served.call("workspace_resume", serde_json::json!({}));
    (
        back["result"]["structuredContent"]["last"].clone(),
        text_of(&back),
    )
}

#[test]
fn a_task_an_agent_only_created_is_not_the_last_one_it_worked_on() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    made_by_the_agent(&served, "renew the passport");

    let (last, said) = last_worked_on(&served);

    assert!(last.is_null(), "{last}");
    assert!(
        !said.contains("Last open task an agent worked on"),
        "{said}"
    );
}

#[test]
fn ticking_a_step_makes_the_task_the_last_one_worked_on() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let id = made_by_the_agent(&served, "renew the passport");
    served.call(
        "task_edit_steps",
        serde_json::json!({ "action": "tick", "task": &id, "step": "one" }),
    );

    let (last, said) = last_worked_on(&served);

    assert_eq!(last["title"], "renew the passport", "{last}");
    assert!(said.contains("Last open task an agent worked on"), "{said}");
    assert!(said.contains("renew the passport"), "{said}");
}

#[test]
fn a_note_makes_the_task_the_last_one_worked_on_over_one_only_created_later() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let worked = made_by_the_agent(&served, "renew the passport");
    served.call(
        "task_note",
        serde_json::json!({ "action": "add", "task": &worked, "body": "asked at the office" }),
    );
    made_by_the_agent(&served, "pay the fee");

    let (last, _) = last_worked_on(&served);

    assert_eq!(last["title"], "renew the passport", "{last}");
}

#[test]
fn the_text_of_a_catch_up_carries_the_same_cursor_as_the_structured_one() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    served.person().captures("cambiar el porton");

    let back = served.call("workspace_resume", serde_json::json!({}));
    let cursor = back["result"]["structuredContent"]["cursor"]
        .as_str()
        .unwrap();
    let said = text_of(&back);

    assert!(
        said.contains(&format!("`cursor` {cursor}: send it as `since`")),
        "{said}"
    );
    assert!(said.contains("not archived"), "{said}");
    assert!(!said.contains("not put away"), "{said}");
}

#[test]
fn the_newest_documents_are_three_at_most_and_the_text_names_them() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    for title in ["Uno", "Dos", "Tres", "Cuatro", "Cinco"] {
        served.person().writes_doc(&format!("# {title}\n\nTexto."));
    }

    let back = served.call("workspace_resume", serde_json::json!({}));
    let newest = back["result"]["structuredContent"]["newest"]
        .as_array()
        .unwrap();
    let said = text_of(&back);

    assert_eq!(newest.len(), 3, "{newest:?}");
    assert!(said.contains("Newest documents: "), "{said}");
    for one in newest {
        let title = one["title"].as_str().unwrap();
        let file = one["doc"].as_str().unwrap();
        assert!(said.contains(&format!("\"{title}\" [{file}]")), "{said}");
    }
}

#[test]
fn five_tasks_moved_come_at_a_time_and_none_is_lost_across_the_pages() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    served.call("workspace_resume", serde_json::json!({}));
    for n in 0..12 {
        served.person().captures(&format!("chore {n:02}"));
    }

    let mut heard: Vec<String> = Vec::new();
    for (page, more) in [(5, Some(7)), (5, Some(2)), (2, None)] {
        let back = served.call("workspace_resume", serde_json::json!({}));
        let kept = &back["result"]["structuredContent"];
        let tasks = kept["tasks"].as_array().unwrap();
        assert_eq!(tasks.len(), page, "{kept}");
        match more {
            Some(left) => assert_eq!(kept["tasks_more"], left, "{kept}"),
            None => assert!(kept["tasks_more"].is_null(), "{kept}"),
        }
        heard.extend(
            tasks
                .iter()
                .map(|one| one["title"].as_str().unwrap().to_string()),
        );
    }

    let wanted: Vec<String> = (0..12).map(|n| format!("chore {n:02}")).collect();
    assert_eq!(heard, wanted);
}

#[test]
fn a_task_read_refuses_cursor_without_all_the_notes_and_chars_without_full_or_all_the_notes() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let id = filed(&served, "Sized reads");

    let refusal = |args: serde_json::Value| {
        let told = served.call("workspace_read", args);
        assert_eq!(told["result"]["isError"], true, "{told}");
        told["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .to_string()
    };

    let cursor = refusal(serde_json::json!({ "task": &id, "cursor": 2 }));
    assert!(
        cursor.contains("notes: 0") && cursor.contains("trail"),
        "{cursor}"
    );
    let chars = refusal(serde_json::json!({ "task": &id, "chars": 5000 }));
    assert!(
        chars.contains("full: true") && chars.contains("notes: 0"),
        "{chars}"
    );

    for ok in [
        serde_json::json!({ "task": &id, "notes": 0, "chars": 5000 }),
        serde_json::json!({ "task": &id, "full": true, "chars": 5000 }),
    ] {
        let told = served.call("workspace_read", ok);
        assert_ne!(told["result"]["isError"], true, "{told}");
    }
}

#[test]
fn a_folder_icon_that_does_not_exist_is_refused_naming_the_nearest() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let drawn = served.call(
        "doc_organize",
        serde_json::json!({ "action": "create_folder", "name": "Casa", "icon": "hom" }),
    );
    let said = drawn["result"]["content"][0]["text"].as_str().unwrap();
    assert!(said.contains("Near it:") && said.contains("home"), "{said}");
    assert!(said.contains("icons/<family or word>"), "{said}");
}

#[test]
fn an_unknown_icon_in_a_body_stays_a_word_and_the_answer_names_the_nearest() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let made = served.call(
        "doc_create",
        serde_json::json!({ "body": "# Pets\n\n::dgo:: Rina and ::dog:: and ::dgo::" }),
    );
    assert_ne!(made["result"]["isError"], true, "{made}");
    let said = made["result"]["content"][0]["text"].as_str().unwrap();
    let note = "No icon is called `dgo`, so it stays a word; near it: dog";
    assert_eq!(said.matches(note).count(), 1, "{said}");
    assert_eq!(
        made["result"]["structuredContent"]["unknown_icons"],
        serde_json::json!(["dgo"]),
        "{made}"
    );
}

#[test]
fn a_body_with_only_known_icons_has_no_icon_note() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let made = served.call(
        "doc_create",
        serde_json::json!({ "body": "# Pets\n\n::dog:: Rina" }),
    );
    let said = made["result"]["content"][0]["text"].as_str().unwrap();
    assert!(!said.contains("No icon is called"), "{said}");
}
