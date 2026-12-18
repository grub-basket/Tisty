use rusqlite::types::Value;

use super::tests::{World, doc, task};
use super::*;
use crate::brainsty::{Network, network};

const PREVIOUS_SCHEMA: i64 = 12;

const PREVIOUS_TABLES: &str =
    "CREATE TABLE IF NOT EXISTS meta(key TEXT PRIMARY KEY, value TEXT NOT NULL);
    CREATE TABLE IF NOT EXISTS node(
        id TEXT PRIMARY KEY,
        kind TEXT NOT NULL,
        title TEXT NOT NULL,
        grp TEXT,
        state TEXT,
        uid TEXT,
        stamp TEXT NOT NULL);
    CREATE INDEX IF NOT EXISTS node_by_uid ON node(uid);
    CREATE INDEX IF NOT EXISTS node_by_title ON node(title);
    CREATE TABLE IF NOT EXISTS edge(
        source TEXT NOT NULL,
        target TEXT NOT NULL,
        kind TEXT NOT NULL,
        PRIMARY KEY (source, target, kind)) WITHOUT ROWID;
    CREATE INDEX IF NOT EXISTS edge_by_target ON edge(target);
    CREATE TABLE IF NOT EXISTS card(
        id TEXT PRIMARY KEY,
        stamp TEXT NOT NULL,
        said TEXT NOT NULL);
    CREATE TABLE IF NOT EXISTS note(
        id TEXT PRIMARY KEY,
        said TEXT NOT NULL);
    CREATE TABLE IF NOT EXISTS zone(
        id TEXT PRIMARY KEY,
        name TEXT NOT NULL);
    CREATE TABLE IF NOT EXISTS words(
        id TEXT PRIMARY KEY,
        stamp TEXT NOT NULL,
        lang TEXT,
        guess TEXT,
        kin TEXT NOT NULL,
        said TEXT NOT NULL);
    CREATE TABLE IF NOT EXISTS alike(
        a TEXT NOT NULL,
        b TEXT NOT NULL,
        score REAL NOT NULL,
        shared TEXT NOT NULL,
        method TEXT NOT NULL,
        PRIMARY KEY (a, b)) WITHOUT ROWID;
    CREATE INDEX IF NOT EXISTS alike_by_b ON alike(b);";

const PREVIOUS_NAMES: [&str; 8] = [
    "meta", "node", "edge", "card", "note", "zone", "words", "alike",
];

type Rows = Vec<Vec<Value>>;

fn dump(db: &Connection) -> Vec<(String, Rows)> {
    PREVIOUS_NAMES
        .iter()
        .map(|table| {
            let columns: Vec<String> = db
                .prepare(&format!("PRAGMA table_info({table})"))
                .unwrap()
                .query_map([], |row| row.get(1))
                .unwrap()
                .map(Result::unwrap)
                .collect();
            let order = (1..=columns.len())
                .map(|one| one.to_string())
                .collect::<Vec<_>>()
                .join(", ");
            let mut asked = db
                .prepare(&format!("SELECT * FROM {table} ORDER BY {order}"))
                .unwrap();
            let rows = asked
                .query_map([], |row| {
                    (0..columns.len())
                        .map(|at| row.get::<_, Value>(at))
                        .collect()
                })
                .unwrap()
                .map(Result::unwrap)
                .collect();
            (table.to_string(), rows)
        })
        .collect()
}

fn shape(db: &Connection) -> Vec<(String, String, Option<String>)> {
    db.prepare("SELECT type, name, sql FROM sqlite_master ORDER BY type, name")
        .unwrap()
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
        .unwrap()
        .map(Result::unwrap)
        .collect()
}

fn rows_of<'a>(all: &'a [(String, Rows)], table: &str) -> &'a Rows {
    &all.iter().find(|(name, _)| name == table).unwrap().1
}

fn insert(db: &Connection, table: &str, row: &[Value]) {
    let marks = vec!["?"; row.len()].join(", ");
    db.execute(
        &format!("INSERT INTO {table} VALUES ({marks})"),
        rusqlite::params_from_iter(row),
    )
    .unwrap();
}

fn text(one: &str) -> Value {
    Value::Text(one.to_string())
}

struct Answers {
    doc_card: Card,
    task_card: Card,
    cited: Option<Vec<Citing>>,
    network: Option<Network>,
}

fn answers(paths: &Paths, doc_file: &str, errand: &str, cited_file: &str) -> Answers {
    let brain = Brain::open(paths.cache()).expect("a brain opens");
    let today = jiff::civil::date(2026, 11, 17);
    let card = |id: &str| brain.card(id, today, |_| true).unwrap().expect("a card");
    let mut headed = Headed::default();
    Answers {
        doc_card: card(doc_file),
        task_card: card(errand),
        cited: brain
            .cited_by(cited_file, &paths.docs(), &mut headed)
            .unwrap(),
        network: network(paths, |_| true, &[]),
    }
}

#[test]
fn a_brain_written_by_the_previous_version_opens_and_answers_the_same() {
    let world = World::new();
    let mut store = world.store();
    let errand = task(&mut store, "call the bank", &["errands"]).to_string();
    let (_, trips_file) = doc(&world, &mut store, "# Trips\n\n#travel\n", None, None);
    let (_, notes_file) = doc(
        &world,
        &mut store,
        &format!(
            "# Notes\n\n![Trips](tisty:doc/{trips_file})\n\nCall [the bank](tisty:task/{errand}).\n"
        ),
        None,
        None,
    );
    let (book, book_file) = doc(&world, &mut store, "# Book\n", None, None);
    doc(&world, &mut store, "# Lisbon\n", Some(book), None);
    assert!(matches!(
        kept_up(&world.paths, Round::Starting),
        Some(Refreshed::Moved { .. })
    ));
    let before = answers(&world.paths, &notes_file, &errand, &trips_file);
    assert_eq!(before.cited.as_ref().map(Vec::len), Some(1));
    assert!(before.network.is_some());

    let carried = {
        let db = Connection::open(world.paths.cache().join(FILE)).unwrap();
        dump(&db)
    };
    for tail in ["-wal", "-shm", ""] {
        let _ = std::fs::remove_file(world.paths.cache().join(format!("{FILE}{tail}")));
    }
    let at = world.paths.cache().join(FILE);
    let old = Connection::open(&at).unwrap();
    old.execute_batch(PREVIOUS_TABLES).unwrap();
    for (table, rows) in &carried {
        for row in rows {
            insert(&old, table, row);
        }
    }
    insert(&old, "note", &[text("old-note"), text("said long ago")]);
    insert(
        &old,
        "alike",
        &[
            text(&trips_file),
            text(&notes_file),
            Value::Real(0.5),
            text("[]"),
            text("old"),
        ],
    );
    insert(
        &old,
        "alike",
        &[
            text(&book_file),
            text(&trips_file),
            Value::Real(0.4),
            text("travel trips"),
            text("words"),
        ],
    );
    for key in ["words_turn", "alike_turn"] {
        old.execute("INSERT OR IGNORE INTO meta VALUES (?, '1')", [key])
            .unwrap();
    }
    let planted = dump(&old);
    let planted_shape = shape(&old);
    drop(old);
    assert_eq!(
        rows_of(&planted, "meta")
            .iter()
            .find(|row| row[0] == text("schema"))
            .map(|row| row[1].clone()),
        Some(text(&PREVIOUS_SCHEMA.to_string()))
    );

    let brain = Brain::open(world.paths.cache()).expect("the previous brain opens");
    assert_eq!(dump(&brain.db), planted);
    assert_eq!(shape(&brain.db), planted_shape);
    drop(brain);

    assert_eq!(
        kept_up(&world.paths, Round::Looking),
        Some(Refreshed::Unchanged)
    );
    let db = Connection::open(&at).unwrap();
    assert_eq!(dump(&db), planted);
    assert_eq!(shape(&db), planted_shape);
    drop(db);

    let after = answers(&world.paths, &notes_file, &errand, &trips_file);
    assert_eq!(after.doc_card, before.doc_card);
    assert_eq!(after.task_card, before.task_card);
    assert_eq!(after.cited, before.cited);
    let (mut after, before) = (after.network.unwrap(), before.network.unwrap());
    assert!(before.alike.is_empty());
    let at = |file: &str| {
        u32::try_from(after.nodes.iter().position(|one| one.id == file).unwrap()).unwrap()
    };
    assert_eq!(
        after.alike,
        [(
            at(&book_file),
            at(&trips_file),
            400,
            "travel trips".to_string()
        )]
    );
    after.alike.clear();
    assert_eq!(after, before);

    let brain = Brain::open(world.paths.cache()).unwrap();
    let today = jiff::civil::date(2026, 11, 17);
    let guessed = brain
        .card(&trips_file, today, |_| true)
        .unwrap()
        .unwrap()
        .guessed;
    assert_eq!(guessed.len(), 1);
    assert_eq!(guessed[0].id, book_file);
    assert_eq!(guessed[0].shared, ["travel", "trips"]);
}
