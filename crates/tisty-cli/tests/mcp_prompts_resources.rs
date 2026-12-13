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
        served.person().begins("algo mio");
        served
    }

    fn person(&self) -> person::Person {
        person::Person::at(self.home.path())
    }

    fn talk(&self, asked: &[(&str, Value)]) -> Vec<Value> {
        let root = self.home.path();
        let mut child = Command::new(env!("CARGO_BIN_EXE_tisty"))
            .arg("mcp")
            .env("TISTY_DATA", root.join("data"))
            .env("TISTY_CONFIG", root.join("config"))
            .env("TISTY_CACHE", root.join("cache"))
            .env("NO_COLOR", "1")
            .env("LANG", "en_US.UTF-8")
            .env_remove("LC_ALL")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        {
            let mut pipe = child.stdin.take().unwrap();
            for (at, (method, params)) in asked.iter().enumerate() {
                let one =
                    json!({ "jsonrpc": "2.0", "id": at + 1, "method": method, "params": params });
                writeln!(pipe, "{one}").unwrap();
            }
        }
        let out = child.wait_with_output().unwrap();
        String::from_utf8_lossy(&out.stdout)
            .lines()
            .filter(|line| !line.trim().is_empty())
            .map(|line| serde_json::from_str(line).expect(line))
            .collect()
    }

    fn ask(&self, method: &str, params: Value) -> Value {
        self.talk(&[(method, params)]).remove(0)
    }

    fn call(&self, name: &str, arguments: Value) -> Value {
        let said = self.ask(
            "tools/call",
            json!({ "name": name, "arguments": arguments }),
        );
        assert_ne!(said["result"]["isError"], true, "{said}");
        said["result"]["structuredContent"].clone()
    }

    fn prompted(&self, name: &str, arguments: Value) -> String {
        let said = self.ask(
            "prompts/get",
            json!({ "name": name, "arguments": arguments }),
        );
        let messages = said["result"]["messages"].as_array().expect("messages");
        assert_eq!(messages.len(), 1, "{said}");
        assert_eq!(messages[0]["role"], "user", "{said}");
        messages[0]["content"]["text"].as_str().unwrap().to_string()
    }

    fn written(&self, body: &str) -> String {
        self.call("doc_create", json!({ "body": body }))["doc"]
            .as_str()
            .unwrap()
            .to_string()
    }

    fn knocked(&self) -> bool {
        self.home
            .path()
            .join("config/private/knocked.json")
            .exists()
    }
}

fn read_back(said: &Value) -> (&str, &str) {
    let one = &said["result"]["contents"][0];
    (
        one["mimeType"].as_str().unwrap(),
        one["text"].as_str().unwrap(),
    )
}

#[test]
fn every_version_it_speaks_is_told_it_offers_prompts_and_resources_beside_tools() {
    let served = Served::new();
    let versions = ["2026-07-28", "2025-11-25", "2025-06-18"];

    let discovered = served.ask("server/discover", json!({}));
    assert_eq!(
        discovered["result"]["supportedVersions"],
        json!(versions),
        "{discovered}"
    );
    let offered = json!({ "tools": { "listChanged": true }, "prompts": {}, "resources": {} });
    assert_eq!(discovered["result"]["capabilities"], offered);

    for version in versions {
        let greeted = served.ask(
            "initialize",
            json!({ "protocolVersion": version, "capabilities": {},
                    "clientInfo": { "name": "old", "version": "1" } }),
        );
        assert_eq!(greeted["result"]["protocolVersion"], version, "{greeted}");
        assert_eq!(greeted["result"]["capabilities"], offered, "{greeted}");
    }
}

#[test]
fn the_prompts_a_person_is_offered_as_commands() {
    let served = Served::new();

    let said = served.ask("prompts/list", json!({}));

    insta::assert_json_snapshot!(said["result"]);
}

#[test]
fn every_prompt_takes_at_most_one_word_and_works_without_it() {
    let served = Served::new();
    let said = served.ask("prompts/list", json!({}));

    for prompt in said["result"]["prompts"].as_array().unwrap() {
        let name = prompt["name"].as_str().unwrap();
        let takes = prompt["arguments"].as_array().unwrap();
        assert_eq!(
            takes.len(),
            1,
            "a client splits what is typed on spaces: {prompt}"
        );
        assert_ne!(takes[0]["required"], true, "{prompt}");

        let bare = served.prompted(name, json!({}));
        let given = served.prompted(
            name,
            json!({ takes[0]["name"].as_str().unwrap(): "passport" }),
        );
        assert!(bare.contains('`'), "a prompt names the tools: {bare}");
        assert!(given.contains("«passport»"), "{given}");
        assert!(!bare.contains("passport"), "{bare}");
    }
}

#[test]
fn the_words_each_prompt_hands_the_agent() {
    let served = Served::new();
    let mut said = String::new();
    for (name, takes) in [
        ("plan_task", "work"),
        ("solved_before", "problem"),
        ("keep_decision", "subject"),
        ("leave_off", "task"),
        ("pick_up", "task"),
        ("brainstorm", "subject"),
        ("sort_ideas", "subject"),
        ("tidy", "subject"),
        ("consolidate", "document"),
    ] {
        let given = served.prompted(name, json!({ takes: "the passport" }));
        said.push_str(&format!("## {name} «the passport»\n\n{given}\n\n"));
        if name != "pick_up" {
            let bare = served.prompted(name, Value::Null);
            said.push_str(&format!("## {name}\n\n{bare}\n\n"));
        }
    }

    insta::assert_snapshot!(said);
}

#[test]
fn picking_up_names_the_open_task_the_agent_last_worked_on() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let passport = served.call(
        "task_create",
        json!({ "for": "agent", "title": "Renew the passport" }),
    )["id"]
        .as_str()
        .unwrap()
        .to_string();
    let stamps = served.call(
        "task_create",
        json!({ "for": "agent", "title": "Buy stamps" }),
    )["id"]
        .as_str()
        .unwrap()
        .to_string();
    served.call(
        "task_note",
        json!({ "action": "add", "task": passport, "body": "The photo is ready." }),
    );

    let said = served.prompted("pick_up", json!({}));
    assert!(said.contains("`workspace_resume`"), "{said}");
    assert!(
        said.contains(&format!("\"Renew the passport\" in the inbox [{passport}]")),
        "{said}"
    );
    let leaving = served.prompted("leave_off", json!({}));
    assert!(
        leaving.contains(&format!("\"Renew the passport\" in the inbox [{passport}]")),
        "{leaving}"
    );

    served.person().closes(person::task(&passport));

    let said = served.prompted("pick_up", json!({}));
    assert!(
        !said.contains("Buy stamps"),
        "the task it was on is closed, and an older one does not stand in for it: {said}"
    );
    assert!(!said.contains("Renew the passport"), "{said}");
    assert!(said.contains("the open task we were on"), "{said}");

    served.call(
        "task_note",
        json!({ "action": "add", "task": stamps, "body": "Ten, at the corner shop." }),
    );
    let said = served.prompted("pick_up", json!({}));
    assert!(
        said.contains("\"Buy stamps\""),
        "working on it again makes it the one: {said}"
    );

    served.call(
        "task_resolve",
        json!({ "outcome": "done", "task": stamps, "body": "Bought ten." }),
    );

    let said = served.prompted("pick_up", json!({}));
    assert!(
        !said.contains("Buy stamps"),
        "what it said is done waits for the person, not for more work: {said}"
    );
    assert!(said.contains("the open task we were on"), "{said}");
}

#[test]
fn picking_up_before_an_agent_is_let_in_does_not_knock() {
    let served = Served::new();

    let said = served.prompted("pick_up", json!({}));

    assert!(said.contains("the open task we were on"), "{said}");
    assert!(!served.knocked());
}

const TIDY_READS: [&str; 8] = [
    "gist",
    "stale",
    "flagged",
    "dead",
    "alike",
    "repeated",
    "mislabeled",
    "state_old",
];

fn backticked(said: &str) -> Vec<&str> {
    said.split('`').skip(1).step_by(2).collect()
}

#[test]
fn every_tool_and_field_tidying_names_is_one_the_server_has() {
    let served = Served::new();
    let listed = served.ask("tools/list", json!({}));
    let tools = listed["result"]["tools"].as_array().unwrap();
    let takes = |tool: &str| -> Vec<String> {
        let found = tools
            .iter()
            .find(|one| one["name"] == tool)
            .unwrap_or_else(|| panic!("no tool `{tool}`"));
        found["inputSchema"]["properties"]
            .as_object()
            .map(|fields| fields.keys().cloned().collect())
            .unwrap_or_default()
    };
    let mut known: Vec<String> = Vec::new();
    for tool in tools {
        let name = tool["name"].as_str().unwrap();
        known.push(name.to_string());
        known.extend(takes(name));
    }

    for asked in [Value::Null, json!({ "subject": "Kitchen" })] {
        let said = served.prompted("tidy", asked);
        for named in backticked(&said) {
            if named == "{}" {
                continue;
            }
            let key = named.split(':').next().unwrap_or(named).trim();
            assert!(
                known.iter().any(|one| one == key) || TIDY_READS.contains(&key),
                "`{named}` is neither a tool, an argument nor a field the prompt reads: {said}"
            );
        }
    }

    let paired = [
        ("workspace_search", &["folder", "query", "part_of"][..]),
        ("workspace_read", &["doc", "task"][..]),
        ("doc_annotate", &["instead"]),
        ("doc_edit", &["person_asked"]),
        ("task_edit_steps", &["state"]),
    ];
    let said = served.prompted("tidy", json!({ "subject": "Kitchen" }));
    for (tool, fields) in paired {
        let has = takes(tool);
        for field in fields {
            assert!(
                said.contains(&format!("`{field}`")) || said.contains(&format!("`{field}:")),
                "{field}: {said}"
            );
            assert!(
                has.iter().any(|one| one == field),
                "the prompt sends `{field}` with `{tool}`, which takes {has:?}"
            );
        }
    }
}

#[test]
fn what_tidying_reads_is_what_brain_answers() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    served.call(
        "doc_organize",
        json!({ "action": "create_folder", "name": "Kitchen" }),
    );
    let recipes = served.call(
        "doc_create",
        json!({ "body": "# Recipes\n\nRice. See [gone](tisty:doc/zzzzzzzz-9999).", "folder": "Kitchen" }),
    )["doc"]
        .as_str()
        .unwrap()
        .to_string();
    let scratch = served.call(
        "doc_create",
        json!({ "body": "# Scratch\n\nNothing.", "folder": "Kitchen" }),
    )["doc"]
        .as_str()
        .unwrap()
        .to_string();
    served.call(
        "doc_annotate",
        json!({ "action": "summarize", "docs": [recipes], "summary": "Rice." }),
    );
    served.call(
        "doc_edit",
        json!({ "mode": "append", "doc": recipes, "content": "Beans too." }),
    );
    served.call(
        "doc_annotate",
        json!({ "action": "flag", "docs": [scratch], "reason": "scratch", "body": "Nobody needs it." }),
    );
    let whole = served.call(
        "task_create",
        json!({ "for": "agent", "title": "Cook for ten", "parts": [{ "title": "Buy rice", "steps": ["Rice"] }] }),
    )["id"]
        .as_str()
        .unwrap()
        .to_string();
    let task = served.person().id_of("Buy rice").to_string();
    served.call(
        "task_edit_steps",
        json!({ "action": "set_state", "task": task, "state": "Half bought." }),
    );
    served
        .person()
        .notes(task.parse().unwrap(), "Decided: beans.");

    let listed = served.call("workspace_search", json!({ "folder": "Kitchen" }));
    let card = served.call("workspace_read", json!({ "doc": recipes, "view": "card" }));
    let task_card = served.call("workspace_read", json!({ "task": task, "view": "card" }));
    let project = served.call("workspace_search", json!({ "part_of": whole }));

    let docs = listed["docs"].as_array().expect("docs");
    let row = |id: &str| docs.iter().find(|one| one["doc"] == id).expect(id).clone();
    assert_eq!(row(&recipes)["gist"]["stale"], true, "{listed}");
    assert_eq!(row(&scratch)["flagged"], true, "{listed}");
    assert_eq!(card["dead"][0]["to"], "tisty:doc/zzzzzzzz-9999", "{card}");
    assert_eq!(task_card["state_old"], true, "{task_card}");
    assert_eq!(project["parts"][0]["id"], task.as_str(), "{project}");
    assert_eq!(project["parts"][0]["state"], "Half bought.", "{project}");
}

#[test]
fn tidying_proposes_first_and_never_deletes() {
    let served = Served::new();

    let said = served.prompted("tidy", json!({}));

    assert!(
        said.contains("Change nothing until the person says which"),
        "{said}"
    );
    assert!(said.contains("Never delete"), "{said}");
    assert!(
        said.contains("`doc_annotate` (`action: \"flag\"`)"),
        "{said}"
    );
    assert!(!said.contains("archive"), "{said}");
    assert!(
        !served.knocked(),
        "a prompt reads nothing before an agent is let in"
    );
}

#[test]
fn a_prompt_it_does_not_know_or_an_argument_it_does_not_take_is_refused() {
    let served = Served::new();

    let unknown = served.ask("prompts/get", json!({ "name": "plan" }));
    let misnamed = served.ask(
        "prompts/get",
        json!({ "name": "plan_task", "arguments": { "task": "x" } }),
    );
    let numbered = served.ask(
        "prompts/get",
        json!({ "name": "plan_task", "arguments": { "work": 3 } }),
    );

    for refused in [&unknown, &misnamed, &numbered] {
        assert_eq!(refused["error"]["code"], -32602, "{refused}");
    }
    assert!(
        unknown["error"]["message"]
            .as_str()
            .unwrap()
            .contains("plan_task"),
        "{unknown}"
    );
}

#[test]
fn before_an_agent_is_let_in_nothing_is_listed_and_listing_does_not_knock() {
    let served = Served::new();
    served.person().writes_doc("# Recipes\n\nRice.");

    let said = served.ask("resources/list", json!({}));

    assert_eq!(said["result"]["resources"], json!([]), "{said}");
    assert!(said["result"].get("nextCursor").is_none(), "{said}");
    assert!(!served.knocked());
}

#[test]
fn every_document_not_put_away_is_listed_newest_first_with_where_it_sits() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    served.call(
        "doc_organize",
        json!({ "action": "create_folder", "name": "Kitchen" }),
    );
    let recipes = served.call(
        "doc_create",
        json!({ "body": "# Recipes\n\nRice.", "folder": "Kitchen" }),
    )["doc"]
        .as_str()
        .unwrap()
        .to_string();
    let old = served.written("# Old plan\n\nGone.");
    let plan = served.written("# Release plan\n\nShip it.");
    served.call(
        "doc_annotate",
        json!({ "action": "archive", "docs": [old] }),
    );

    let said = served.ask("resources/list", json!({}));

    assert_eq!(
        said["result"]["resources"],
        json!([
            { "uri": format!("tisty:doc/{plan}"), "name": "Release plan", "mimeType": "text/markdown" },
            { "uri": format!("tisty:doc/{recipes}"), "name": "Recipes", "mimeType": "text/markdown",
              "description": "Recipes — in Kitchen" },
        ]),
        "{said}"
    );
    assert_eq!(said["result"]["cacheScope"], "private");
}

#[test]
fn a_long_list_goes_on_with_the_cursor_it_hands_back() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let writes: Vec<(&str, Value)> = (0..51)
        .map(|n| {
            (
                "tools/call",
                json!({ "name": "doc_create", "arguments": { "body": format!("# Note {n}\n\nOne.") } }),
            )
        })
        .collect();
    let wrote = served.talk(&writes);
    let oldest = wrote[0]["result"]["structuredContent"]["doc"]
        .as_str()
        .unwrap()
        .to_string();

    let first = served.ask("resources/list", json!({}));
    let cursor = first["result"]["nextCursor"].as_str().expect("a cursor");
    served.written("# Written between pages\n\nNew.");
    served.call(
        "doc_edit",
        json!({ "mode": "append", "doc": oldest, "content": "Edited between pages." }),
    );
    let rest = served.ask("resources/list", json!({ "cursor": cursor }));
    let wrong = served.ask("resources/list", json!({ "cursor": "page two" }));

    assert_eq!(first["result"]["resources"].as_array().unwrap().len(), 50);
    assert_eq!(rest["result"]["resources"].as_array().unwrap().len(), 1);
    assert_eq!(rest["result"]["resources"][0]["name"], "Note 0", "{rest}");
    assert!(rest["result"].get("nextCursor").is_none(), "{rest}");
    assert_eq!(wrong["error"]["code"], -32602, "{wrong}");
}

#[test]
fn a_short_document_is_read_whole_as_markdown() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let doc = served.written("# Recipes\n\nRice with *beans*.");
    let uri = format!("tisty:doc/{doc}");

    let said = served.ask("resources/read", json!({ "uri": uri }));

    let (mime, text) = read_back(&said);
    assert_eq!(said["result"]["contents"][0]["uri"], uri.as_str());
    assert_eq!(mime, "text/markdown");
    assert!(text.starts_with("# Recipes"), "{text}");
    assert!(text.contains("Rice with *beans*."), "{text}");
}

#[test]
fn a_long_document_comes_as_its_outline_and_never_poured_whole() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let filler = "Words that only fill the page. ".repeat(12);
    let mut body = String::from("# Handbook\n\n");
    for n in 1..=20 {
        body.push_str(&format!("## Chapter {n}\n\n"));
        for line in 0..3 {
            body.push_str(&format!("Paragraph {n}.{line}: {filler}\n\n"));
        }
    }
    assert!(body.chars().count() > 12_000);
    let doc = served.written(&body);

    let outline = served.ask(
        "resources/read",
        json!({ "uri": format!("tisty:doc/{doc}") }),
    );
    let (mime, text) = read_back(&outline);
    assert_eq!(mime, "text/plain");
    assert!(text.contains("Chapter 20"), "{text}");
    assert!(!text.contains("Paragraph 20.2"), "{text}");
    assert!(text.contains(&format!("tisty:doc/{doc}?from=")), "{text}");

    let part = served.ask(
        "resources/read",
        json!({ "uri": format!("tisty:doc/{doc}?from=3&to=9") }),
    );
    let (mime, text) = read_back(&part);
    assert_eq!(mime, "text/markdown");
    assert!(text.starts_with("## Chapter 1"), "{text}");
    assert!(!text.contains("Chapter 2"), "{text}");

    let all = served.ask(
        "resources/read",
        json!({ "uri": format!("tisty:doc/{doc}?from=1") }),
    );
    let (_, text) = read_back(&all);
    assert!(!text.contains("Paragraph 20.2"), "{text}");
    assert!(
        text.contains("it goes on at") && text.contains(&format!("tisty:doc/{doc}?from=")),
        "{text}"
    );
}

#[test]
fn an_address_that_leads_nowhere_is_refused_with_why() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let doc = served.written("# Recipes\n\nRice.");

    let unknown = served.ask(
        "resources/read",
        json!({ "uri": "tisty:doc/q7ntmzbm-0001" }),
    );
    let elsewhere = served.ask("resources/read", json!({ "uri": format!("file:///{doc}") }));
    let paged = served.ask(
        "resources/read",
        json!({ "uri": format!("tisty:doc/{doc}?page=2") }),
    );
    let zero = served.ask(
        "resources/read",
        json!({ "uri": format!("tisty:doc/{doc}?from=0") }),
    );
    let backwards = served.ask(
        "resources/read",
        json!({ "uri": format!("tisty:doc/{doc}?from=3&to=1") }),
    );

    assert_eq!(unknown["error"]["code"], -32002, "{unknown}");
    assert_eq!(elsewhere["error"]["code"], -32002, "{elsewhere}");
    assert_eq!(paged["error"]["code"], -32602, "{paged}");
    assert_eq!(zero["error"]["code"], -32602, "{zero}");
    assert_eq!(backwards["error"]["code"], -32602, "{backwards}");
}

#[test]
fn a_document_is_read_at_the_address_the_window_copies_too() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let doc = served.written("# Recipes\n\nRice.");

    let said = served.ask(
        "resources/read",
        json!({ "uri": format!("tisty://doc/kitchen/recipes?id={doc}") }),
    );

    let text = said["result"]["contents"][0]["text"]
        .as_str()
        .unwrap_or_default();
    assert!(text.contains("Rice."), "{said}");
}

#[test]
fn reading_a_document_before_an_agent_is_let_in_says_who_turns_one_on() {
    let served = Served::new();
    let doc = served.person().writes_doc("# Recipes\n\nRice.");

    let said = served.ask(
        "resources/read",
        json!({ "uri": format!("tisty:doc/{doc}") }),
    );

    assert!(
        said["error"]["message"]
            .as_str()
            .unwrap()
            .contains("no agent is registered"),
        "{said}"
    );
    assert_eq!(
        said["error"]["code"], -32603,
        "the document is there: {said}"
    );
}

#[test]
fn the_template_says_the_address_a_document_and_its_lines_are_read_at() {
    let served = Served::new();

    let said = served.ask("resources/templates/list", json!({}));

    let templates = said["result"]["resourceTemplates"].as_array().unwrap();
    assert_eq!(templates.len(), 1, "{said}");
    assert_eq!(templates[0]["uriTemplate"], "tisty:doc/{doc}{?from,to}");
    assert_eq!(templates[0]["mimeType"], "text/markdown");
}

#[test]
fn consolidate_puts_one_document_in_order_and_is_not_tidy() {
    let served = Served::new();

    let listed = served.ask("prompts/list", json!({}));
    let prompts = listed["result"]["prompts"].as_array().unwrap();
    assert_eq!(prompts.len(), 9, "{listed}");
    for one in prompts {
        let description = one["description"].as_str().unwrap_or_default();
        assert!(!description.contains("Moved to"), "{one}");
    }
    let consolidate = prompts
        .iter()
        .find(|one| one["name"] == "consolidate")
        .expect("consolidate is listed");
    let takes = consolidate["arguments"].as_array().unwrap();
    assert_eq!(takes.len(), 1, "{consolidate}");
    assert_eq!(takes[0]["name"], "document", "{consolidate}");
    assert_ne!(takes[0]["required"], true, "{consolidate}");

    let given = served.prompted("consolidate", json!({ "document": "Kitchen" }));
    assert!(given.contains("`tisty-consolidate`"), "{given}");
    assert!(given.contains("«Kitchen»"), "{given}");
    assert!(
        given.contains("`kind: \"rules\"`, `topic: \"tisty-consolidate\"`"),
        "{given}"
    );
    assert!(!given.starts_with("Tidy "), "{given}");
    assert_ne!(
        given,
        served.prompted("tidy", json!({ "subject": "Kitchen" }))
    );

    for bare in [Value::Null, json!({})] {
        let asked = served.prompted("consolidate", bare.clone());
        assert!(asked.contains("`tisty-consolidate`"), "{asked}");
        assert!(asked.contains("ask me which"), "{asked}");
        assert!(!asked.contains("Kitchen"), "{asked}");
        assert!(!asked.starts_with("Tidy "), "{asked}");
        assert_ne!(asked, served.prompted("tidy", bare));
    }

    let old = served.ask(
        "prompts/get",
        json!({ "name": "consolidate", "arguments": { "subject": "Kitchen" } }),
    );
    assert_eq!(old["error"]["code"], -32602, "{old}");
    assert!(
        old["error"]["message"]
            .as_str()
            .unwrap()
            .contains("takes only `document`"),
        "{old}"
    );

    let long = served.ask(
        "prompts/get",
        json!({ "name": "consolidate", "arguments": { "document": "x".repeat(2_001) } }),
    );
    assert_eq!(long["error"]["code"], -32602, "{long}");
    let most = served.prompted("consolidate", json!({ "document": "x".repeat(2_000) }));
    assert!(most.chars().count() < 3_000, "{}", most.chars().count());
}

#[test]
fn each_prompt_that_has_a_recipe_hands_it_whole() {
    let served = Served::new();

    for (prompt, heading) in [
        ("pick_up", "## Catch up"),
        ("leave_off", "# Tisty handoff"),
        ("tidy", "## Tidy"),
    ] {
        let said = served.prompted(prompt, Value::Null);
        assert!(said.contains(heading), "{prompt}: {said}");
        assert!(
            said.contains("«The person» below is me."),
            "{prompt}: {said}"
        );
    }
}
