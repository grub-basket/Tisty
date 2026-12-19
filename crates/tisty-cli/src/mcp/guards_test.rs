use serde_json::json;
use tisty_core::{Config, Op, Paths, Store};
use ulid::Ulid;

use super::*;

fn persons(paths: &Paths, ops: Vec<Op>) {
    let config = Config::load_or_init(paths).unwrap();
    Store::open(paths.store(), config.device_id.clone())
        .unwrap()
        .signing_with(tisty_core::signing::mine(paths, &config.device_id))
        .append_batch_tagged(ops, false, false)
        .unwrap();
}

fn folder(id: Ulid, name: &str, parent: Option<Ulid>, icon: Option<&str>) -> Op {
    Op::FolderAdd {
        id,
        d: tisty_core::event::FolderAdd {
            name: name.into(),
            order: "a0".into(),
            parent,
            icon: icon.map(str::to_string),
            color: None,
            computer: None,
        },
    }
}

// A store with the AGENTS folder holding one rule document; returns its file name.
fn home() -> (tempfile::TempDir, Paths, String) {
    let room = tempfile::tempdir().unwrap();
    let paths = Paths::new(room.path().join("data"), room.path().join("config"));
    persons(&paths, tisty_core::model::sown("en"));
    tisty_core::agent::register(&paths).unwrap();
    let (root, claude) = (Ulid::generate(), Ulid::generate());
    persons(
        &paths,
        vec![
            folder(
                root,
                tisty_core::agents::FOLDER,
                None,
                Some(tisty_core::agents::ICON),
            ),
            folder(claude, "Claude", Some(root), None),
        ],
    );
    let body = "---\nagent: claude/rule/CLAUDE.md\ntitle: claude · CLAUDE.md\n---\n# Claude\nTests first.\n";
    let config = Config::load_or_init(&paths).unwrap();
    let made = tisty_core::docs::create(&paths.docs(), &config.device_id, body).unwrap();
    persons(
        &paths,
        vec![Op::DocAdd {
            id: Ulid::generate(),
            d: tisty_core::event::DocAdd {
                file: made.id.clone(),
                order: "a0".into(),
                said: Some(tisty_core::event::Said::of(body).agreed()),
                folder: Some(claude),
                ..Default::default()
            },
        }],
    );
    (room, paths, made.id)
}

fn is_tool_refusal(said: &Result<Option<Value>, Refused>) -> bool {
    matches!(said, Err(Refused::Tool(_)))
}

#[test]
fn an_ask_is_noted_first_then_agents_kept_and_the_diary() {
    let names: Vec<&str> = GUARDS.iter().map(|(name, _)| *name).collect();
    assert_eq!(names, ["asked", "agents_kept", "diary"]);
}

#[test]
fn a_read_only_tool_passes_every_guard() {
    let (_room, paths, file) = home();
    for (name, args) in [
        ("workspace_read", json!({ "docs": [file] })),
        ("workspace_search", json!({ "query": "Claude" })),
        ("workspace_resume", json!({})),
        ("workspace_help", json!({})),
    ] {
        for (guard, run) in GUARDS {
            assert!(
                matches!(run(&paths, name, &args), Ok(None)),
                "{guard} let {name} pass"
            );
        }
        assert!(matches!(ruled(&paths, name, &args), Ok(None)), "{name}");
    }
}

#[test]
fn a_write_aimed_at_a_document_in_agents_is_refused_by_agents_kept_first() {
    let (_room, paths, file) = home();
    let args = json!({ "action": "archive", "docs": [file] });

    let (_, agents_kept) = GUARDS[1];
    assert!(is_tool_refusal(&agents_kept(&paths, "doc_annotate", &args)));

    // The registry's answer is the first guard's, not the diary's or a pass.
    let ruled = ruled(&paths, "doc_annotate", &args);
    assert!(is_tool_refusal(&ruled));
    let Err(Refused::Tool(first)) = agents_kept(&paths, "doc_annotate", &args) else {
        unreachable!()
    };
    let Err(Refused::Tool(said)) = ruled else {
        unreachable!()
    };
    assert_eq!(said, first);

    // The diary guard alone, with the diary closed, has nothing to say about it.
    let (_, diary) = GUARDS[2];
    assert!(matches!(diary(&paths, "doc_annotate", &args), Ok(None)));
}

#[test]
fn when_no_guard_answers_the_call_goes_on_to_its_tool() {
    let (_room, paths, _file) = home();
    for (name, args) in [
        ("task_create", json!({ "title": "Comprar pan" })),
        (
            "doc_create",
            json!({ "name": "Notas", "body": "# Notas\n" }),
        ),
        (
            "doc_edit",
            json!({ "doc": "ab12cd34-9999", "mode": "append", "text": "x" }),
        ),
    ] {
        assert!(matches!(ruled(&paths, name, &args), Ok(None)), "{name}");
    }
}
