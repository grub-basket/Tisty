use std::io::Write;
use std::process::{Command, Stdio};

use serde_json::{Value, json};
use tempfile::TempDir;
use tisty_core::Op;
use tisty_core::event::TaskPatch;
use tisty_core::model::DateSpec;

mod person;

struct Served {
    home: TempDir,
    lang: &'static str,
}

impl Served {
    fn new() -> Self {
        Self::speaking("en_US.UTF-8")
    }

    fn speaking(lang: &'static str) -> Self {
        let served = Self {
            home: tempfile::tempdir().unwrap(),
            lang,
        };
        served.person().begins("algo mio");
        served.person().lets_the_agent_in();
        served
    }

    fn person(&self) -> person::Person {
        person::Person::at(self.home.path())
    }

    fn talk(&self, said: &[String]) -> Vec<Value> {
        let root = self.home.path();
        let mut child = Command::new(env!("CARGO_BIN_EXE_tisty"))
            .arg("mcp")
            .env("TISTY_DATA", root.join("data"))
            .env("TISTY_CONFIG", root.join("config"))
            .env("TISTY_CACHE", root.join("cache"))
            .env("TZ", "America/Santiago")
            .env("NO_COLOR", "1")
            .env("LANG", self.lang)
            .env_remove("LC_ALL")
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

    fn call(&self, name: &str, args: Value) -> Value {
        let asked = json!({
            "jsonrpc": "2.0", "id": 1, "method": "tools/call",
            "params": { "name": name, "arguments": args },
        })
        .to_string();
        self.talk(&[asked]).remove(0)
    }

    #[allow(dead_code)]
    fn tools(&self) -> Vec<Value> {
        let asked = json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list" }).to_string();
        let said = self.talk(&[asked]).remove(0);
        said["result"]["tools"].as_array().unwrap().clone()
    }

    fn files(&self, args: Value) -> String {
        let said = self.call("task_create", args);
        assert_ne!(said["result"]["isError"], json!(true), "{said}");
        said["result"]["structuredContent"]["id"]
            .as_str()
            .unwrap()
            .to_string()
    }
}

fn text(said: &Value) -> String {
    said["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default()
        .to_string()
}

fn refused(said: &Value) -> String {
    assert_eq!(said["result"]["isError"], json!(true), "{said}");
    text(said)
}

fn answered(said: &Value) -> Value {
    assert_ne!(said["result"]["isError"], json!(true), "{said}");
    said["result"]["structuredContent"].clone()
}

fn open_ids(served: &Served) -> usize {
    served.person().state().tasks.len()
}

fn day_of(served: &Served, id: &str, field: &str) -> Option<String> {
    let state = served.person().state();
    let task = &state.tasks[&person::task(id)];
    let held = match field {
        "date" => task.date.as_ref(),
        _ => task.deadline.as_ref(),
    };
    held.map(|one| one.date().to_string())
}

fn person_moves_deadline(served: &Served, id: &str, to: &str) {
    served.person().does(Op::TaskUpdate {
        id: person::task(id),
        d: TaskPatch {
            deadline: Some(Some(DateSpec::all_day(
                to.parse().unwrap(),
                "America/Santiago",
            ))),
            ..Default::default()
        },
    });
}

fn agent_files_for_person(served: &Served, title: &str, extra: Value) -> String {
    let mut args = json!({ "title": title, "for": "person" });
    args.as_object_mut()
        .unwrap()
        .extend(extra.as_object().unwrap().clone());
    served.files(args)
}

// dev-qa-tl L27 -> L117, L118
#[test]
fn a_second_part_handing_steps_over_gets_its_own_companion_under_the_top_task() {
    let served = Served::new();
    let top = served.files(json!({
        "for": "agent", "title": "Release 3.4.0 y BUG-88", "list": "Work",
        "parts": [
            { "title": "BUG-88 · Doble cobro al refrescar la confirmación",
              "steps": ["Probar el refresco en un iPhone real con Safari", "Escribir la prueba de regresión"] },
            { "title": "Release 3.4.0",
              "steps": ["Aprobar la salida a producción", "Publicar en App Store y Play Store", "Actualizar el changelog"] },
        ]
    }));
    let bug = served
        .person()
        .id_of("BUG-88 · Doble cobro al refrescar la confirmación");
    let release = served.person().id_of("Release 3.4.0");

    let first = served.call(
        "task_edit_steps",
        json!({
            "task": bug.to_string(), "action": "remove", "to_person": true,
            "steps": ["Probar el refresco en un iPhone real con Safari"],
            "title": "BUG-88 · Prueba manual en iPhone",
        }),
    );
    assert_eq!(answered(&first)["companion_made"], json!(true), "{first}");
    assert!(
        text(&first).contains("a part of \"Release 3.4.0 y BUG-88\""),
        "{first}"
    );
    assert!(!text(&first).contains("made its part"), "{first}");

    let second = served.call(
        "task_edit_steps",
        json!({
            "task": release.to_string(), "action": "remove", "to_person": true,
            "steps": ["Aprobar la salida a producción", "Publicar en App Store y Play Store"],
            "title": "Release 3.4.0 · Aprobar y publicar",
        }),
    );
    assert_eq!(answered(&second)["companion_made"], json!(true), "{second}");
    assert!(
        text(&second).contains("a part of \"Release 3.4.0 y BUG-88\""),
        "{second}"
    );

    let state = served.person().state();
    let steps = |title: &str| -> Vec<String> {
        state.tasks[&served.person().id_of(title)]
            .steps
            .iter()
            .map(|one| one.text.clone())
            .collect()
    };
    assert_eq!(
        steps("BUG-88 · Prueba manual en iPhone"),
        vec!["Probar el refresco en un iPhone real con Safari"]
    );
    assert_eq!(
        steps("Release 3.4.0 · Aprobar y publicar"),
        vec![
            "Aprobar la salida a producción",
            "Publicar en App Store y Play Store"
        ]
    );
    let companion = &state.tasks[&served.person().id_of("Release 3.4.0 · Aprobar y publicar")];
    assert_eq!(companion.part_of, Some(person::task(&top)));
    assert!(companion.for_person);
}

// dev-qa-tl L117: a titled second handover lands in the person's part of that title, not another's
#[test]
fn handing_over_with_the_title_of_an_existing_person_part_adds_to_that_part() {
    let served = Served::new();
    served.files(json!({
        "for": "agent", "title": "Release", "list": "Work",
        "parts": [
            { "title": "Part A", "steps": ["a1", "a2"] },
            { "title": "Part B", "steps": ["b1", "b2"] },
        ]
    }));
    let a = served.person().id_of("Part A").to_string();
    let b = served.person().id_of("Part B").to_string();
    served.call(
        "task_edit_steps",
        json!({ "task": a, "action": "remove", "to_person": true, "step": "a1", "title": "Mine one" }),
    );
    served.call(
        "task_edit_steps",
        json!({ "task": b, "action": "remove", "to_person": true, "step": "b1", "title": "Mine two" }),
    );
    let said = served.call(
        "task_edit_steps",
        json!({ "task": b, "action": "remove", "to_person": true, "step": "b2", "title": "Mine two" }),
    );
    assert_eq!(answered(&said)["companion_made"], json!(false), "{said}");
    assert!(text(&said).contains("at the end of its steps"), "{said}");
    let state = served.person().state();
    let steps = |title: &str| state.tasks[&served.person().id_of(title)].steps.len();
    assert_eq!(steps("Mine one"), 1);
    assert_eq!(steps("Mine two"), 2);
}

// dev-qa-tl L27: without a title the first hand-over names the companion after the part, and the
// next one without a title reuses it: the person has one part on the top task
#[test]
fn a_part_handing_over_without_title_reuses_the_persons_one_part_of_the_top_task() {
    let served = Served::new();
    served.files(json!({
        "for": "agent", "title": "Release", "list": "Work",
        "parts": [
            { "title": "Part A", "steps": ["a1", "a2"] },
            { "title": "Part B", "steps": ["b1", "b2"] },
        ]
    }));
    for (part, step, made) in [("Part A", "a1", true), ("Part B", "b1", false)] {
        let id = served.person().id_of(part).to_string();
        let said = served.call(
            "task_edit_steps",
            json!({ "task": id, "action": "remove", "to_person": true, "step": step }),
        );
        assert_eq!(answered(&said)["companion_made"], json!(made), "{said}");
    }
    let state = served.person().state();
    let one = &state.tasks[&served.person().id_of("Part A: your part")];
    assert_eq!(one.steps.len(), 2);
    assert!(one.for_person);
    assert!(
        state
            .tasks
            .values()
            .all(|task| task.title != "Part B: your part")
    );
}

#[test]
fn the_top_task_handing_over_without_title_reuses_the_persons_one_part() {
    let served = Served::new();
    let root = served.files(json!({
        "for": "agent", "title": "Sprint 12", "steps": ["Aprobar la salida"],
        "parts": [{ "title": "BUG-88", "steps": ["Probar en iPhone"] }]
    }));
    let part = served.person().id_of("BUG-88").to_string();
    answered(&served.call(
        "task_edit_steps",
        json!({ "action": "remove", "task": part, "step": "Probar en iPhone", "to_person": true, "title": "BUG-88 · Prueba manual en iPhone" }),
    ));
    let said = served.call(
        "task_edit_steps",
        json!({ "action": "remove", "task": root, "step": "Aprobar la salida", "to_person": true }),
    );
    assert_eq!(answered(&said)["companion_made"], json!(false), "{said}");
    let state = served.person().state();
    let iphone = &state.tasks[&served.person().id_of("BUG-88 · Prueba manual en iPhone")];
    assert_eq!(iphone.steps.len(), 2, "{said}");
    assert!(
        state
            .tasks
            .values()
            .all(|task| task.title != "Sprint 12: your part")
    );
}

fn assert_moves(
    served: &Served,
    id: &str,
    field: &str,
    from: &str,
    to: &str,
    extra: Value,
) -> Value {
    assert_eq!(day_of(served, id, field).as_deref(), Some(from));
    let mut args = json!({ "task": id, field: to });
    args.as_object_mut()
        .unwrap()
        .extend(extra.as_object().cloned().unwrap_or_default());
    let said = served.call("task_update", args);
    let kept = answered(&said);
    assert_eq!(day_of(served, id, field).as_deref(), Some(to), "{said}");
    assert!(
        text(&said).contains(&format!("{field} {from} \u{2192} {to}")),
        "{said}"
    );
    kept
}

// estudiante L4 -> L30
#[test]
fn an_agent_moves_the_deadline_of_a_person_task_it_filed_in_a_batch() {
    let served = Served::new();
    let said = served.call(
        "task_create",
        json!({ "tasks": [
            { "title": "Control de Cálculo II", "for": "person", "list": "Learning", "deadline": "2026-12-17" },
            { "title": "Examen de Programación", "for": "person", "list": "Learning",
              "deadline": "2026-12-19", "remind": ["2026-12-18T20:00"] },
        ] }),
    );
    answered(&said);
    let id = served.person().id_of("Examen de Programación").to_string();
    assert_moves(
        &served,
        &id,
        "deadline",
        "2026-12-19",
        "2026-12-18",
        json!({}),
    );
}

// estudiante L36
#[test]
fn an_agent_moves_the_deadline_of_a_person_task_filed_on_its_own() {
    let served = Served::new();
    let id = agent_files_for_person(
        &served,
        "Pagar la matrícula",
        json!({ "list": "Learning", "deadline": "2026-12-18" }),
    );
    assert_moves(
        &served,
        &id,
        "deadline",
        "2026-12-18",
        "2026-12-16",
        json!({}),
    );
}

// hogar L4 -> L7
#[test]
fn an_agent_moves_the_deadline_of_the_person_task_it_just_filed() {
    let served = Served::new();
    let id = agent_files_for_person(
        &served,
        "Pagar la luz",
        json!({ "list": "Money", "deadline": "2026-12-15", "remind": ["2026-12-14T09:00"] }),
    );
    assert_moves(
        &served,
        &id,
        "deadline",
        "2026-12-15",
        "2026-12-16",
        json!({}),
    );
}

// hogar L38
#[test]
fn an_agent_moves_the_date_of_a_person_task() {
    let served = Served::new();
    let id = agent_files_for_person(
        &served,
        "Cumpleaños de Mateo (8 años)",
        json!({ "list": "Family", "date": "2026-12-19" }),
    );
    assert_moves(&served, &id, "date", "2026-12-19", "2026-12-20", json!({}));
}

// freelance L95
#[test]
fn an_agent_moves_the_deadline_of_an_invoice_task_for_the_person() {
    let served = Served::new();
    let id = agent_files_for_person(
        &served,
        "Cobrar factura 0123 a Taller Norte",
        json!({ "deadline": "2026-12-18" }),
    );
    assert_moves(
        &served,
        &id,
        "deadline",
        "2026-12-18",
        "2026-12-20",
        json!({}),
    );
}

// influencer L81
#[test]
fn an_agent_moves_a_deadline_the_person_has_changed_since() {
    let served = Served::new();
    let id = agent_files_for_person(
        &served,
        "Grabar short setup de escritorio en 15 s",
        json!({ "list": "Work", "deadline": "2026-12-15" }),
    );
    person_moves_deadline(&served, &id, "2026-12-14");
    assert_moves(
        &served,
        &id,
        "deadline",
        "2026-12-14",
        "2026-12-16",
        json!({}),
    );
}

// opensource L68
#[test]
fn an_agent_moves_the_date_of_a_thank_you_task_it_filed_for_the_person() {
    let served = Served::new();
    let id = agent_files_for_person(
        &served,
        "Agradecer a @dmoreno por el PR #416",
        json!({ "date": "2026-12-12" }),
    );
    assert_moves(&served, &id, "date", "2026-12-12", "2026-12-16", json!({}));
}

#[test]
fn a_day_of_a_task_the_person_wrote_moves_and_says_what_it_was() {
    let served = Served::new();
    let id = served.person().captures("Pagar el arriendo").to_string();
    served.person().dates(person::task(&id), "2026-12-12");
    let said = served.call("task_update", json!({ "task": id, "date": "2026-12-16" }));
    assert!(text(&said).contains("2026-12-12 → 2026-12-16"), "{said}");
    assert_eq!(day_of(&served, &id, "date").as_deref(), Some("2026-12-16"));
}

#[test]
fn a_reminder_lands_on_any_task_of_the_person_once_the_log_is_replayed() {
    let served = Served::new();
    let written = served.person().captures("Pagar el arriendo").to_string();
    let filed = agent_files_for_person(&served, "Pagar la luz", json!({}));
    for id in [&written, &filed] {
        answered(&served.call(
            "task_update",
            json!({ "task": id, "add_reminders": ["2026-12-14T09:00"] }),
        ));
        let state = served.person().state();
        assert_eq!(state.tasks[&person::task(id)].reminders.len(), 1, "{id}");
    }
}

// estudiante L131
#[test]
fn a_title_with_the_same_date_it_already_has_is_not_an_error() {
    let served = Served::new();
    let id = agent_files_for_person(
        &served,
        "Turno en la cafetería",
        json!({ "list": "Work", "date": "2026-12-12" }),
    );
    let said = served.call(
        "task_update",
        json!({ "task": id, "title": "Turno en la cafetería (sábado)", "date": "2026-12-12" }),
    );
    answered(&said);
    let state = served.person().state();
    assert_eq!(
        state.tasks[&person::task(&id)].title,
        "Turno en la cafetería (sábado)"
    );
    assert_eq!(day_of(&served, &id, "date").as_deref(), Some("2026-12-12"));
}

// estudiante L131 on a task the person wrote
#[test]
fn a_title_with_a_new_date_on_a_task_the_person_wrote_applies_both() {
    let served = Served::new();
    let id = served
        .person()
        .captures("Turno en la cafetería")
        .to_string();
    served.person().dates(person::task(&id), "2026-12-12");
    let said = served.call(
        "task_update",
        json!({ "task": id, "title": "Turno en la cafetería (sábado)", "date": "2026-12-13" }),
    );
    let kept = answered(&said);
    assert!(kept["kept_theirs"].is_null(), "{said}");
    let state = served.person().state();
    assert_eq!(
        state.tasks[&person::task(&id)].title,
        "Turno en la cafetería (sábado)"
    );
    assert_eq!(day_of(&served, &id, "date").as_deref(), Some("2026-12-13"));
}

// hogar L4, influencer L21, estudiante L4
#[test]
fn a_task_for_the_person_is_not_told_it_is_tagged_agent_nor_the_one_owner_rule() {
    let served = Served::new();
    let single = served.call(
        "task_create",
        json!({ "title": "Pagar la luz", "for": "person", "list": "Money", "deadline": "2026-12-15" }),
    );
    let said = text(&single);
    assert!(!said.contains("tagged #agent"), "{said}");
    assert!(!said.contains("A task is yours or the person's"), "{said}");
    let id = answered(&single)["id"].as_str().unwrap().to_string();
    let state = served.person().state();
    assert!(
        state.tasks[&person::task(&id)]
            .tags
            .iter()
            .any(|one| one.as_str() == "agent")
    );

    let own = served.call("task_create", json!({ "title": "Run it", "for": "agent" }));
    assert!(
        !text(&own).contains("A task is yours or the person's"),
        "{own}"
    );

    let batch = served.call(
        "task_create",
        json!({ "tasks": [
            { "title": "Control de Cálculo II", "for": "person", "deadline": "2026-12-17" },
            { "title": "Entrega informe de Física", "for": "person", "deadline": "2026-12-14" },
        ] }),
    );
    assert!(
        !text(&batch).contains("A task is yours or the person's"),
        "{batch}"
    );
}

const TICKET: &str = "https://tickets.tallernorte.example/BUG-31";

fn said_done_ticket(served: &Served) -> String {
    let id = served.files(json!({
        "for": "agent", "title": "Taller Norte: carrito falla con cupones", "source": TICKET,
    }));
    let said = served.call(
        "task_resolve",
        json!({ "task": id, "outcome": "done", "body": "Arreglado y verificado." }),
    );
    answered(&said);
    id
}

fn assert_way_out(said: &Value) {
    let words = text(said);
    assert!(words.contains("for the person"), "{said}");
    assert!(words.contains("`task_note`"), "{said}");
    assert!(words.contains("`source` of its own"), "{said}");
}

// freelance L101, L104, L157-L163
#[test]
fn creating_again_from_a_ticket_said_done_gives_the_way_out_and_writes_nothing() {
    let served = Served::new();
    said_done_ticket(&served);
    let before = open_ids(&served);
    for args in [
        json!({ "title": "BUG-31 reabierto", "for": "agent", "source": TICKET }),
        json!({ "title": "BUG-31 reabierto", "for": "agent", "source": TICKET, "again": true }),
        json!({ "title": "BUG-31 reabierto", "for": "agent", "source": format!("{TICKET}#2") }),
    ] {
        let said = served.call("task_create", args.clone());
        assert_way_out(&said);
        assert_eq!(open_ids(&served), before, "{args}");
    }
}

// freelance L158
#[test]
fn a_batch_hitting_a_ticket_said_done_gives_the_way_out() {
    let served = Served::new();
    said_done_ticket(&served);
    let said = served.call(
        "task_create",
        json!({ "tasks": [{ "title": "BUG-31 reabierto", "for": "agent", "source": TICKET }] }),
    );
    assert_way_out(&said);
    assert!(
        text(&said).contains("already there and said done on"),
        "{said}"
    );
}

// freelance L159
#[test]
fn searching_a_ticket_said_done_gives_the_way_out() {
    let served = Served::new();
    said_done_ticket(&served);
    assert_way_out(&served.call("workspace_search", json!({ "source": TICKET })));
}

// freelance L101, L157
#[test]
fn not_doing_on_a_task_said_done_gives_the_way_out_and_reopen_takes_the_word_back() {
    let served = Served::new();
    let id = said_done_ticket(&served);
    let said = served.call(
        "task_resolve",
        json!({ "task": id, "outcome": "not_doing", "body": "El cupón falla con productos en oferta." }),
    );
    let words = refused(&said);
    assert!(words.contains("`task_note`"), "{said}");
    assert!(words.contains("`source` of its own"), "{said}");

    let said = served.call(
        "task_resolve",
        json!({ "task": id, "outcome": "reopen", "body": "El cupón falla con productos en oferta." }),
    );
    assert_eq!(answered(&said)["said_done"], json!(false), "{said}");
    let state = served.person().state();
    assert!(state.tasks[&person::task(&id)].resolved.is_none());
}

// hogar L74-L76, opensource L91/L106
#[test]
fn a_task_said_done_shows_it_in_every_search_that_lists_it() {
    let served = Served::new();
    let id = agent_files_for_person(
        &served,
        "Pagar la luz",
        json!({ "list": "Money", "deadline": "2026-12-15" }),
    );
    answered(&served.call(
        "task_resolve",
        json!({ "task": id, "outcome": "done", "body": "La persona dijo que ya pagó." }),
    ));
    let mine = served.files(json!({
        "for": "agent", "title": "CI roja en main", "list": "Personal", "deadline": "2026-12-12",
    }));
    answered(&served.call(
        "task_resolve",
        json!({ "task": mine, "outcome": "done", "body": "Verificado en windows-latest." }),
    ));
    for args in [
        json!({ "said_done": true }),
        json!({ "list": "Money" }),
        json!({ "list": "Personal" }),
        json!({ "date_from": "2026-12-10", "date_to": "2026-12-20", "lines": false }),
    ] {
        let said = served.call("workspace_search", args.clone());
        let line = text(&said)
            .lines()
            .find(|one| one.contains("Pagar la luz") || one.contains("CI roja"))
            .unwrap_or_default()
            .to_string();
        assert!(line.contains("said done"), "{args}: {said}");
    }
}

// influencer L120
#[test]
fn ticking_the_last_step_asks_for_the_branch_only_where_there_is_code() {
    let served = Served::new();
    let plain = served.files(json!({
        "for": "agent", "title": "Preparar stand del evento", "steps": ["Confirmar horario de charla"],
    }));
    let said = served.call(
        "task_edit_steps",
        json!({ "task": plain, "action": "tick", "step": "Confirmar horario de charla", "state": "Listo." }),
    );
    assert!(text(&said).contains("saying how you checked it"), "{said}");
    assert!(!text(&said).contains("the branch, the commit"), "{said}");

    let coded = served.files(json!({
        "for": "agent", "title": "Arreglar el parser", "steps": ["Escribir el arreglo"],
    }));
    answered(&served.call(
        "task_note",
        json!({
            "action": "add", "task": coded, "body": "PR abierto",
            "record": { "kind": "pr", "url": "https://github.com/acme/x/pull/1", "stage": "open" },
        }),
    ));
    let said = served.call(
        "task_edit_steps",
        json!({ "task": coded, "action": "tick", "step": "Escribir el arreglo", "state": "Listo." }),
    );
    assert!(text(&said).contains("the branch, the commit"), "{said}");
}

// B2
#[test]
fn searching_by_tag_alone_lists_the_documents_with_that_tag() {
    let served = Served::new();
    served.files(json!({ "for": "agent", "title": "Pay the rent", "tags": ["casa"] }));
    let doc = served.call(
        "doc_create",
        json!({ "body": "# Casa notes\n\nThe boiler #casa", "anyway": true }),
    );
    answered(&doc);
    served.call(
        "doc_create",
        json!({ "body": "# Other notes\n\nNothing here #trabajo", "anyway": true }),
    );

    let said = served.call("workspace_search", json!({ "tag": "casa" }));
    let kept = answered(&said);
    assert!(text(&said).contains("1 document(s)"), "{said}");
    assert!(kept.to_string().contains("Casa notes"), "{said}");
    assert!(!kept.to_string().contains("Other notes"), "{said}");

    let tasks_only = served.call(
        "workspace_search",
        json!({ "tag": "casa", "by_agent": true }),
    );
    assert!(text(&tasks_only).contains("1 task(s)"), "{tasks_only}");
    assert!(!text(&tasks_only).contains("Casa notes"), "{tasks_only}");
}
