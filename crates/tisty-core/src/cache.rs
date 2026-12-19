use std::path::Path;

use rusqlite::Connection;

use crate::{
    Result, State,
    event::Event,
    store,
    witness::{self, Fact, channel},
};

/// Tied to the event schema: an older build then misses the cache and meets the version guard.
/// Moved on when a cache already written may hold rows the log never had, so it is built again.
const SCHEMA: i64 = crate::event::SCHEMA_VERSION as i64 + 51;

pub struct Cache {
    db: Connection,
}

impl Cache {
    pub fn open(cache_dir: &Path) -> Result<Option<Self>> {
        if let Err(e) = std::fs::create_dir_all(cache_dir) {
            witness::warn(
                channel::CACHE,
                "cache folder unusable",
                &[
                    ("at", Fact::Path(cache_dir.to_path_buf())),
                    ("why", Fact::Why(e.to_string())),
                ],
            );
            return Ok(None);
        }
        let at = cache_dir.join("read.db");
        let db = match Connection::open(&at) {
            Ok(db) => db,
            Err(e) => {
                witness::warn(
                    channel::CACHE,
                    "cache unopenable",
                    &[("at", Fact::Path(at)), ("why", Fact::Why(e.to_string()))],
                );
                return Ok(None);
            }
        };
        // A schema that moved is a cache that is thrown away whole, tables included: `IF NOT
        // EXISTS` keeps an old table's columns, and a write into it fails forever after.
        let held = db
            .query_row("SELECT value FROM meta WHERE key = 'schema'", [], |row| {
                row.get::<_, String>(0)
            })
            .ok();
        let moved = held.filter(|had| *had != SCHEMA.to_string());
        if moved.is_some()
            && let Err(e) = db.execute_batch(
                "DROP TABLE IF EXISTS meta;
                 DROP TABLE IF EXISTS task;
                 DROP TABLE IF EXISTS task_body;
                 DROP TABLE IF EXISTS list;
                 DROP TABLE IF EXISTS folder;
                 DROP TABLE IF EXISTS doc;
                 DROP TABLE IF EXISTS tombstone;
                 DROP TABLE IF EXISTS paper;
                 DROP TABLE IF EXISTS kept;
                 DROP TABLE IF EXISTS holder;
                 DROP TABLE IF EXISTS agent_note;
                 DROP TABLE IF EXISTS agent_proposal;",
            )
        {
            witness::warn(
                channel::CACHE,
                "an older cache could not be cleared",
                &[("why", Fact::Why(e.to_string()))],
            );
            return Ok(None);
        }
        if let Some(had) = &moved {
            witness::note(
                channel::CACHE,
                "an older cache was cleared for this version's schema",
                &[
                    ("from", schema_said(had)),
                    ("to", Fact::Count(SCHEMA as usize)),
                ],
            );
        }
        if let Err(e) = db.execute_batch(
            "PRAGMA journal_mode=WAL;
                 PRAGMA synchronous=NORMAL;
                 CREATE TABLE IF NOT EXISTS meta(key TEXT PRIMARY KEY, value TEXT NOT NULL);
                 CREATE TABLE IF NOT EXISTS task(id TEXT PRIMARY KEY, doc TEXT NOT NULL);
                 CREATE TABLE IF NOT EXISTS task_body(id TEXT PRIMARY KEY, doc TEXT NOT NULL);
                 CREATE TABLE IF NOT EXISTS list(id TEXT PRIMARY KEY, doc TEXT NOT NULL);
                 CREATE TABLE IF NOT EXISTS folder(id TEXT PRIMARY KEY, doc TEXT NOT NULL);
                 CREATE TABLE IF NOT EXISTS doc(id TEXT PRIMARY KEY, doc TEXT NOT NULL);
                 CREATE TABLE IF NOT EXISTS tombstone(id TEXT PRIMARY KEY, source TEXT);
                 CREATE TABLE IF NOT EXISTS kept(
                     id TEXT PRIMARY KEY,
                     sha256 TEXT NOT NULL,
                     bytes INTEGER NOT NULL);
                 CREATE TABLE IF NOT EXISTS agent_note(id TEXT PRIMARY KEY, said TEXT NOT NULL);
                 CREATE TABLE IF NOT EXISTS agent_proposal(id TEXT PRIMARY KEY, said TEXT NOT NULL);
                 CREATE TABLE IF NOT EXISTS holder(
                     id TEXT NOT NULL,
                     device TEXT NOT NULL,
                     PRIMARY KEY (id, device));
                 CREATE TABLE IF NOT EXISTS paper(
                     id TEXT PRIMARY KEY,
                     bytes INTEGER NOT NULL,
                     wrote INTEGER NOT NULL,
                     card TEXT NOT NULL,
                     flat TEXT NOT NULL DEFAULT '');
                 CREATE TABLE IF NOT EXISTS gist(
                     id TEXT PRIMARY KEY,
                     said TEXT NOT NULL);",
        ) {
            witness::warn(
                channel::CACHE,
                "cache schema refused",
                &[("why", Fact::Why(e.to_string()))],
            );
            return Ok(None);
        }
        Ok(Some(Self { db }))
    }

    fn every_kept(&self) -> std::collections::BTreeMap<String, (String, u64)> {
        let Ok(mut asked) = self.db.prepare("SELECT id, sha256, bytes FROM kept") else {
            return Default::default();
        };
        let Ok(rows) = asked.query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                (row.get::<_, String>(1)?, row.get::<_, i64>(2)? as u64),
            ))
        }) else {
            return Default::default();
        };
        rows.filter_map(|one| one.ok()).collect()
    }

    fn every_holder(
        &self,
    ) -> std::collections::BTreeMap<String, std::collections::BTreeSet<crate::event::DeviceId>>
    {
        let Ok(mut asked) = self.db.prepare("SELECT id, device FROM holder") else {
            return Default::default();
        };
        let Ok(rows) = asked.query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        }) else {
            return Default::default();
        };
        let mut held: std::collections::BTreeMap<String, std::collections::BTreeSet<_>> =
            Default::default();
        for (at, who) in rows.filter_map(|one| one.ok()) {
            held.entry(at)
                .or_default()
                .insert(crate::event::DeviceId(who));
        }
        held
    }

    // Read back whole or not at all: one row lost would read as a note never written.
    fn every_agent_note(
        &self,
    ) -> Option<std::collections::BTreeMap<crate::model::DocId, crate::model::AgentNote>> {
        let mut asked = self.db.prepare("SELECT id, said FROM agent_note").ok()?;
        let rows = asked
            .query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })
            .ok()?;
        rows.map(|one| {
            let (id, said) = one.ok()?;
            Some((id.parse().ok()?, serde_json::from_str(&said).ok()?))
        })
        .collect()
    }

    fn agent_note_carried(&self, state: &State, entity: ulid::Ulid) -> rusqlite::Result<()> {
        if let Some(note) = state.agent_notes.get(&entity) {
            self.db.execute(
                "INSERT OR REPLACE INTO agent_note VALUES (?,?)",
                rusqlite::params![
                    entity.to_string(),
                    serde_json::to_string(note).unwrap_or_default()
                ],
            )?;
        }
        Ok(())
    }

    fn every_proposal(
        &self,
    ) -> Option<std::collections::BTreeMap<crate::model::DocId, crate::model::Proposed>> {
        let mut asked = self
            .db
            .prepare("SELECT id, said FROM agent_proposal")
            .ok()?;
        let rows = asked
            .query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })
            .ok()?;
        rows.map(|one| {
            let (id, said) = one.ok()?;
            Some((id.parse().ok()?, serde_json::from_str(&said).ok()?))
        })
        .collect()
    }

    // A settled proposal leaves no row behind, or it would read back as still waiting.
    fn proposal_carried(&self, state: &State, entity: ulid::Ulid) -> rusqlite::Result<()> {
        let id = entity.to_string();
        match state.proposals.get(&entity) {
            Some(one) => self.db.execute(
                "INSERT OR REPLACE INTO agent_proposal VALUES (?,?)",
                rusqlite::params![id, serde_json::to_string(one).unwrap_or_default()],
            ),
            None if state.tombstones.contains(&entity) || state.docs.contains_key(&entity) => self
                .db
                .execute("DELETE FROM agent_proposal WHERE id = ?", [id]),
            None => Ok(0),
        }
        .map(|_| ())
    }

    pub fn load(&self, fingerprint: &str, bodies: bool) -> Option<State> {
        self.snapshot(|cache| cache.load_held(fingerprint, bodies))
    }

    /// Reads as one moment of the cache. Each statement on its own sees whatever another process
    /// committed in between, and rows newer than the fingerprint they were read under would have
    /// the same tail applied to them a second time.
    fn snapshot<T>(&self, read: impl FnOnce(&Self) -> Option<T>) -> Option<T> {
        // Deferred: the first read takes the snapshot, and no write lock is asked for.
        let held = self.db.unchecked_transaction().ok()?;
        let read = read(self);
        drop(held);
        read
    }

    fn load_held(&self, fingerprint: &str, bodies: bool) -> Option<State> {
        if self.meta("schema")? != SCHEMA.to_string() || self.meta("fingerprint")? != fingerprint {
            return None;
        }
        seam("rows");

        let mut state = State::default();
        state.signed = self
            .meta("signed")
            .and_then(|said| serde_json::from_str(&said).ok())
            .unwrap_or_default();
        state.signed_before = self
            .meta("signed_before")
            .and_then(|said| serde_json::from_str(&said).ok())
            .unwrap_or_default();
        state.devices = self
            .meta("devices")
            .and_then(|said| serde_json::from_str(&said).ok())
            .unwrap_or_default();
        state.keys = self
            .meta("keys")
            .and_then(|said| serde_json::from_str(&said).ok())
            .unwrap_or_default();
        state.dropped = self
            .meta("dropped")
            .and_then(|said| serde_json::from_str(&said).ok())
            .unwrap_or_default();
        state.shed = self
            .meta("shed")
            .and_then(|said| serde_json::from_str(&said).ok())
            .unwrap_or_default();
        state.trash = self
            .meta("trash")
            .and_then(|said| serde_json::from_str(&said).ok())
            .unwrap_or_default();
        state.unhung = self
            .meta("unhung")
            .and_then(|said| serde_json::from_str(&said).ok())
            .unwrap_or_default();
        state.retired = self
            .meta("retired")
            .and_then(|said| serde_json::from_str(&said).ok())
            .unwrap_or_default();
        state.kept = self.every_kept();
        state.holders = self.every_holder();
        state.agent_notes = self.every_agent_note()?;
        state.proposals = self.every_proposal()?;
        state.agents = self
            .meta("agents")
            .and_then(|said| serde_json::from_str(&said).ok())
            .unwrap_or_default();
        state.forebears = self
            .meta("forebears")
            .and_then(|said| serde_json::from_str(&said).ok())
            .unwrap_or_default();
        state.assistants = self
            .meta("assistants")
            .and_then(|said| serde_json::from_str(&said).ok())
            .unwrap_or_default();
        state.hosts = self
            .meta("hosts")
            .and_then(|said| serde_json::from_str(&said).ok())
            .unwrap_or_default();
        state.named = self
            .meta("named")
            .and_then(|said| serde_json::from_str(&said).ok())
            .unwrap_or_default();
        state.runs = self
            .meta("runs")
            .and_then(|said| serde_json::from_str(&said).ok())
            .unwrap_or_default();
        state.heard = self
            .meta("heard")
            .and_then(|said| serde_json::from_str(&said).ok())
            .unwrap_or_default();
        state.sealed_at = self
            .meta("sealed_at")
            .and_then(|said| serde_json::from_str(&said).ok())
            .unwrap_or_default();
        state.sealed = serde_json::from_str(&self.meta("sealed")?).ok()?;
        // Read back whole or not at all: an empty person here would quietly unsay every certificate.
        state.persons = serde_json::from_str(&self.meta("persons")?).ok()?;
        state.sharing = serde_json::from_str(&self.meta("sharing")?).ok()?;
        state.sharing_stopped = serde_json::from_str(&self.meta("sharing_stopped")?).ok()?;
        state.sharing_editors = serde_json::from_str(&self.meta("sharing_editors")?).ok()?;
        state.diary_open = self.meta("diary_open").as_deref() == Some("true");
        state.relay_passed = self
            .meta("relay_passed")
            .and_then(|said| serde_json::from_str(&said).ok())
            .unwrap_or_default();
        state.drafts = self
            .meta("drafts")
            .and_then(|said| serde_json::from_str(&said).ok())
            .unwrap_or_default();
        // Read back whole or not at all: a guard lost here would let the next write loosen its folder.
        state.guards = serde_json::from_str(&self.meta("guards")?).ok()?;
        state.policies = serde_json::from_str(&self.meta("policies")?).ok()?;
        state.asks = serde_json::from_str(&self.meta("asks")?).ok()?;
        state.came = self
            .meta("came")
            .and_then(|said| serde_json::from_str(&said).ok())
            .unwrap_or_default();
        state.fill = if bodies {
            crate::state::Fill::Whole
        } else {
            crate::state::Fill::Summary
        };
        for (table, into) in [("task", true), ("list", false)] {
            let mut q = self.db.prepare(&format!("SELECT doc FROM {table}")).ok()?;
            let rows = q
                .query_map([], |r| r.get::<_, String>(0))
                .ok()?
                .filter_map(|r| r.ok());
            for doc in rows {
                if into {
                    let task: crate::Task = serde_json::from_str(&doc).ok()?;
                    if let Some(source) = &task.source {
                        state.sourced.insert(source.clone(), task.id);
                    }
                    state.tasks.insert(task.id, task);
                } else {
                    let list: crate::List = serde_json::from_str(&doc).ok()?;
                    state.lists.insert(list.id, list);
                }
            }
        }
        {
            let mut q = self.db.prepare("SELECT doc FROM folder").ok()?;
            let rows = q
                .query_map([], |r| r.get::<_, String>(0))
                .ok()?
                .filter_map(|r| r.ok());
            for doc in rows {
                let folder: crate::model::Folder = serde_json::from_str(&doc).ok()?;
                state.folders.insert(folder.id, folder);
            }
            let mut q = self.db.prepare("SELECT doc FROM doc").ok()?;
            let rows = q
                .query_map([], |r| r.get::<_, String>(0))
                .ok()?
                .filter_map(|r| r.ok());
            for doc in rows {
                let kept: crate::model::Kept = serde_json::from_str(&doc).ok()?;
                state.docs.insert(kept.id, kept);
            }
        }

        if bodies {
            let mut q = self.db.prepare("SELECT id, doc FROM task_body").ok()?;
            let rows = q
                .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))
                .ok()?
                .filter_map(|r| r.ok());
            for (id, doc) in rows {
                let (Ok(id), Ok(body)) = (id.parse(), serde_json::from_str::<Body>(&doc)) else {
                    witness::warn(
                        channel::CACHE,
                        "a cached body could not be read, so the whole cache is built again",
                        &[
                            ("at", Fact::Id(id)),
                            ("bytes", Fact::Bytes(doc.len() as u64)),
                        ],
                    );
                    return None;
                };
                if let Some(task) = state.tasks.get_mut(&id) {
                    task.description = body.description;
                    task.log = body.log;
                    task.steps = body.steps;
                    task.records = body.records;
                    task.marks = body.marks;
                }
            }
        }

        let mut erased = self.db.prepare("SELECT id, source FROM tombstone").ok()?;
        let gone = erased
            .query_map([], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, Option<String>>(1)?))
            })
            .ok()?
            .filter_map(|r| r.ok());
        // A source filed again and erased again has two graves: the later one is the one the
        // log leaves it pointing at, and a task still alive under it wins over both.
        for (id, source) in gone {
            if let Ok(id) = id.parse::<ulid::Ulid>() {
                state.mark_erased(id);
                if let Some(source) = source
                    && state
                        .sourced
                        .get(&source)
                        .is_none_or(|held| state.is_erased(*held) && *held < id)
                {
                    state.sourced.insert(source, id);
                }
            }
        }
        Some(state)
    }

    pub fn store(&mut self, state: &State, fingerprint: &str) -> Result<()> {
        self.store_through(state, fingerprint, None)
    }

    /// As `store`, with the last event the state holds written in the same transaction: a reader
    /// in between would otherwise take the new rows for the old ones and apply their tail again.
    fn store_through(
        &mut self,
        state: &State,
        fingerprint: &str,
        last: Option<&str>,
    ) -> Result<()> {
        if !state.has_bodies() {
            return Ok(());
        }
        let tx = match self
            .db
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
        {
            Ok(tx) => tx,
            Err(_) => return Ok(()),
        };
        let written = (|| -> rusqlite::Result<()> {
            tx.execute("DELETE FROM task", [])?;
            tx.execute("DELETE FROM task_body", [])?;
            tx.execute("DELETE FROM list", [])?;
            tx.execute("DELETE FROM folder", [])?;
            tx.execute("DELETE FROM doc", [])?;
            tx.execute("DELETE FROM tombstone", [])?;
            tx.execute("DELETE FROM kept", [])?;
            tx.execute("DELETE FROM holder", [])?;
            tx.execute("DELETE FROM agent_note", [])?;
            tx.execute("DELETE FROM agent_proposal", [])?;
            {
                let mut task = tx.prepare("INSERT INTO task VALUES (?,?)")?;
                let mut body = tx.prepare("INSERT INTO task_body VALUES (?,?)")?;
                for t in state.tasks.values() {
                    let (summary, detail) = split(t);
                    task.execute(rusqlite::params![t.id.to_string(), summary])?;
                    if let Some(detail) = detail {
                        body.execute(rusqlite::params![t.id.to_string(), detail])?;
                    }
                }
                let mut list = tx.prepare("INSERT INTO list VALUES (?,?)")?;
                for l in state.lists.values() {
                    let doc = serde_json::to_string(l).unwrap_or_default();
                    list.execute(rusqlite::params![l.id.to_string(), doc])?;
                }
                let mut folder = tx.prepare("INSERT INTO folder VALUES (?,?)")?;
                for f in state.folders.values() {
                    let doc = serde_json::to_string(f).unwrap_or_default();
                    folder.execute(rusqlite::params![f.id.to_string(), doc])?;
                }
                let mut kept = tx.prepare("INSERT INTO doc VALUES (?,?)")?;
                for d in state.docs.values() {
                    let doc = serde_json::to_string(d).unwrap_or_default();
                    kept.execute(rusqlite::params![d.id.to_string(), doc])?;
                }
            }
            {
                let mut said = tx.prepare("INSERT INTO kept VALUES (?,?,?)")?;
                for (at, (sha256, bytes)) in &state.kept {
                    said.execute(rusqlite::params![at, sha256, *bytes as i64])?;
                }
                let mut whose = tx.prepare("INSERT INTO holder VALUES (?,?)")?;
                for (at, who) in &state.holders {
                    for one in who {
                        whose.execute(rusqlite::params![at, one.0])?;
                    }
                }
                let mut noted = tx.prepare("INSERT INTO agent_note VALUES (?,?)")?;
                for (id, note) in &state.agent_notes {
                    let said = serde_json::to_string(note).unwrap_or_default();
                    noted.execute(rusqlite::params![id.to_string(), said])?;
                }
                let mut proposed = tx.prepare("INSERT INTO agent_proposal VALUES (?,?)")?;
                for (id, one) in &state.proposals {
                    let said = serde_json::to_string(one).unwrap_or_default();
                    proposed.execute(rusqlite::params![id.to_string(), said])?;
                }
            }
            {
                let mut gone = tx.prepare("INSERT INTO tombstone VALUES (?,?)")?;
                for id in state.erased() {
                    gone.execute(rusqlite::params![
                        id.to_string(),
                        source_of_the_grave(state, *id)
                    ])?;
                }
            }
            tx.execute(
                "INSERT OR REPLACE INTO meta VALUES ('schema', ?), ('fingerprint', ?), ('signed', ?), ('signed_before', ?), ('devices', ?), ('keys', ?), ('dropped', ?), ('retired', ?), ('shed', ?), ('agents', ?), ('assistants', ?), ('forebears', ?), ('hosts', ?), ('named', ?), ('runs', ?), ('heard', ?), ('sealed_at', ?), ('sealed', ?), ('persons', ?), ('sharing', ?), ('sharing_stopped', ?), ('sharing_editors', ?), ('diary_open', ?), ('relay_passed', ?), ('came', ?), ('trash', ?), ('unhung', ?), ('drafts', ?), ('guards', ?), ('policies', ?), ('asks', ?)",
                rusqlite::params![
                    SCHEMA.to_string(),
                    fingerprint,
                    serde_json::to_string(&state.signed).unwrap_or_default(),
                    serde_json::to_string(&state.signed_before).unwrap_or_default(),
                    serde_json::to_string(&state.devices).unwrap_or_default(),
                    serde_json::to_string(&state.keys).unwrap_or_default(),
                    serde_json::to_string(&state.dropped).unwrap_or_default(),
                    serde_json::to_string(&state.retired).unwrap_or_default(),
                    serde_json::to_string(&state.shed).unwrap_or_default(),
                    serde_json::to_string(&state.agents).unwrap_or_default(),
                    serde_json::to_string(&state.assistants).unwrap_or_default(),
                    serde_json::to_string(&state.forebears).unwrap_or_default(),
                    serde_json::to_string(&state.hosts).unwrap_or_default(),
                    serde_json::to_string(&state.named).unwrap_or_default(),
                    serde_json::to_string(&state.runs).unwrap_or_default(),
                    serde_json::to_string(&state.heard).unwrap_or_default(),
                    serde_json::to_string(&state.sealed_at).unwrap_or_default(),
                    serde_json::to_string(&state.sealed).unwrap_or_default(),
                    serde_json::to_string(&state.persons).unwrap_or_default(),
                    serde_json::to_string(&state.sharing).unwrap_or_default(),
                    serde_json::to_string(&state.sharing_stopped).unwrap_or_default(),
                    serde_json::to_string(&state.sharing_editors).unwrap_or_default(),
                    state.diary_open.to_string(),
                    serde_json::to_string(&state.relay_passed).unwrap_or_default(),
                    serde_json::to_string(&state.came).unwrap_or_default(),
                    serde_json::to_string(&state.trash).unwrap_or_default(),
                    serde_json::to_string(&state.unhung).unwrap_or_default(),
                    serde_json::to_string(&state.drafts).unwrap_or_default(),
                    serde_json::to_string(&state.guards).unwrap_or_default(),
                    serde_json::to_string(&state.policies).unwrap_or_default(),
                    serde_json::to_string(&state.asks).unwrap_or_default(),
                ],
            )?;
            match last {
                Some(key) => {
                    tx.execute("INSERT OR REPLACE INTO meta VALUES ('last_key', ?)", [key])?
                }
                None => tx.execute("DELETE FROM meta WHERE key = 'last_key'", [])?,
            };
            tx.commit()
        })();
        if let Err(e) = written {
            witness::warn(
                channel::CACHE,
                "cache not written",
                &[("why", Fact::Why(e.to_string()))],
            );
        }
        Ok(())
    }

    // Small enough to write whole on every step, so it never costs the cache a rebuild.
    fn heard_up(&self, state: &State) -> rusqlite::Result<usize> {
        self.db.execute(
            "INSERT OR REPLACE INTO meta VALUES ('heard', ?)",
            [serde_json::to_string(&state.heard).unwrap_or_default()],
        )
    }

    // What the person took out of Pick up: small, and kept up on every step like `heard`.
    fn passed_up(&self, state: &State) -> rusqlite::Result<usize> {
        self.db.execute(
            "INSERT OR REPLACE INTO meta VALUES ('relay_passed', ?)",
            [serde_json::to_string(&state.relay_passed).unwrap_or_default()],
        )
    }

    fn drafts_up(&self, state: &State) -> rusqlite::Result<usize> {
        self.db.execute(
            "INSERT OR REPLACE INTO meta VALUES ('drafts', ?)",
            [serde_json::to_string(&state.drafts).unwrap_or_default()],
        )
    }

    fn asks_up(&self, state: &State) -> rusqlite::Result<usize> {
        self.db.execute(
            "INSERT OR REPLACE INTO meta VALUES ('asks', ?)",
            [serde_json::to_string(&state.asks).unwrap_or_default()],
        )
    }

    fn guards_up(&self, state: &State) -> rusqlite::Result<usize> {
        self.db.execute(
            "INSERT OR REPLACE INTO meta VALUES ('guards', ?)",
            [serde_json::to_string(&state.guards).unwrap_or_default()],
        )
    }

    fn came_up(&self, state: &State) -> rusqlite::Result<usize> {
        self.db.execute(
            "INSERT OR REPLACE INTO meta VALUES ('came', ?)",
            [serde_json::to_string(&state.came).unwrap_or_default()],
        )
    }

    pub fn touch(&mut self, state: &State, entity: ulid::Ulid, fingerprint: &str) -> Result<()> {
        if !state.has_bodies() {
            self.invalidate();
            return Ok(());
        }
        // A cache thrown out stays thrown out: stamping the fingerprint for one row would
        // declare the whole of it current, and every row nobody touched since — an archived
        // document, a deleted list and its tombstone — would read back as it was.
        if self.meta("fingerprint").is_none_or(|one| one.is_empty()) {
            return Ok(());
        }
        let carried = (|| -> rusqlite::Result<()> {
            self.agent_note_carried(state, entity)?;
            self.proposal_carried(state, entity)?;
            let id = entity.to_string();
            if let Some(folder) = state.folders.get(&entity) {
                let doc = serde_json::to_string(folder).unwrap_or_default();
                self.db.execute(
                    "INSERT OR REPLACE INTO folder VALUES (?,?)",
                    rusqlite::params![id, doc],
                )?;
                self.db.execute(
                    "INSERT OR REPLACE INTO meta VALUES ('fingerprint', ?)",
                    [fingerprint],
                )?;
                return Ok(());
            }
            if let Some(kept) = state.docs.get(&entity) {
                let doc = serde_json::to_string(kept).unwrap_or_default();
                self.db.execute(
                    "INSERT OR REPLACE INTO doc VALUES (?,?)",
                    rusqlite::params![id, doc],
                )?;
                self.db.execute(
                    "INSERT OR REPLACE INTO meta VALUES ('fingerprint', ?)",
                    [fingerprint],
                )?;
                return Ok(());
            }
            match (state.tasks.get(&entity), state.lists.get(&entity)) {
                (Some(task), _) => {
                    let (summary, detail) = split(task);
                    self.db.execute(
                        "INSERT OR REPLACE INTO task VALUES (?,?)",
                        rusqlite::params![id, summary],
                    )?;
                    match detail {
                        Some(detail) => self.db.execute(
                            "INSERT OR REPLACE INTO task_body VALUES (?,?)",
                            rusqlite::params![id, detail],
                        )?,
                        None => self
                            .db
                            .execute("DELETE FROM task_body WHERE id = ?", [&id])?,
                    };
                }
                (_, Some(list)) => {
                    let doc = serde_json::to_string(list).unwrap_or_default();
                    self.db.execute(
                        "INSERT OR REPLACE INTO list VALUES (?,?)",
                        rusqlite::params![id, doc],
                    )?;
                }
                _ => {
                    self.db.execute("DELETE FROM task WHERE id = ?", [&id])?;
                    self.db
                        .execute("DELETE FROM task_body WHERE id = ?", [&id])?;
                    self.db.execute("DELETE FROM list WHERE id = ?", [&id])?;
                    self.db.execute("DELETE FROM folder WHERE id = ?", [&id])?;
                    self.db.execute("DELETE FROM doc WHERE id = ?", [&id])?;
                    if state.is_erased(entity) {
                        let source = source_of_the_grave(state, entity);
                        if let Some(source) = &source {
                            self.db.execute(
                                "UPDATE tombstone SET source = NULL WHERE source = ?",
                                [source],
                            )?;
                        }
                        self.db.execute(
                            "INSERT OR REPLACE INTO tombstone VALUES (?,?)",
                            rusqlite::params![&id, source],
                        )?;
                    }
                }
            }
            self.db.execute(
                "INSERT OR REPLACE INTO meta VALUES ('fingerprint', ?)",
                [fingerprint],
            )?;
            Ok(())
        })();
        if let Err(e) = carried {
            witness::warn(
                channel::CACHE,
                "cache entry not carried",
                &[
                    ("id", Fact::Id(entity.to_string())),
                    ("why", Fact::Why(e.to_string())),
                ],
            );
            return Err(std::io::Error::other(e.to_string()).into());
        }
        Ok(())
    }

    /// The card a document reads at, or nothing if the file has been written since it was
    /// worked out. Nobody is told a stale one: the caller reads the body again instead.
    pub fn card(&self, id: &str, stamp: (u64, u64)) -> Option<crate::docs::Card> {
        let (said, flat): (String, String) = self
            .db
            .query_row(
                "SELECT card, flat FROM paper WHERE id = ? AND bytes = ? AND wrote = ?",
                rusqlite::params![id, stamp.0 as i64, stamp.1 as i64],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .ok()?;
        let card: crate::docs::Card = serde_json::from_str(&said).ok()?;
        // A row written before the text was kept alongside would answer searches with silence.
        if flat.is_empty() && card.chars > 0 {
            return None;
        }
        Some(card)
    }

    pub fn note_card(&self, id: &str, stamp: (u64, u64), card: &crate::docs::Card, flat: &str) {
        let Ok(said) = serde_json::to_string(card) else {
            return;
        };
        if let Err(e) = self.db.execute(
            "INSERT OR REPLACE INTO paper VALUES (?, ?, ?, ?, ?)",
            rusqlite::params![id, stamp.0 as i64, stamp.1 as i64, said, flat],
        ) {
            // Nothing is lost when this fails — the body is read again — and the window holding
            // the database is the ordinary reason, so it is not the person's to read about.
            witness::trace(
                channel::CACHE,
                "what a document holds could not be remembered",
                &[
                    ("id", Fact::Id(id.into())),
                    ("why", Fact::Why(e.to_string())),
                ],
            );
        }
    }

    /// Which documents hold every one of these words, answered without opening a single file.
    /// The text was folded when it was kept, so the terms are matched the same way.
    pub fn holding(&self, terms: &[String]) -> Option<Vec<String>> {
        if terms.is_empty() {
            return Some(Vec::new());
        }
        let where_all = terms
            .iter()
            .map(|_| "flat LIKE '%' || ? || '%'")
            .collect::<Vec<_>>()
            .join(" AND ");
        let mut asked = self
            .db
            .prepare(&format!("SELECT id FROM paper WHERE {where_all}"))
            .ok()?;
        let found = asked
            .query_map(rusqlite::params_from_iter(terms.iter()), |row| row.get(0))
            .ok()?
            .filter_map(std::result::Result::ok)
            .collect();
        Some(found)
    }

    /// Unlike a card, this was written rather than worked out, so it is not thrown away when the
    /// body moves: it is handed back with the print it was written against, and read as old.
    pub fn gist(&self, id: &str) -> Option<crate::docs::Gist> {
        let said: String = self
            .db
            .query_row(
                "SELECT said FROM gist WHERE id = ?",
                rusqlite::params![id],
                |row| row.get(0),
            )
            .ok()?;
        serde_json::from_str(&said).ok()
    }

    pub fn note_gist(&self, id: &str, gist: &crate::docs::Gist) -> bool {
        let Ok(said) = serde_json::to_string(gist) else {
            return false;
        };
        match self.db.execute(
            "INSERT OR REPLACE INTO gist VALUES (?, ?)",
            rusqlite::params![id, said],
        ) {
            Ok(_) => true,
            Err(e) => {
                witness::warn(
                    channel::CACHE,
                    "what an agent wrote about a document could not be kept",
                    &[
                        ("id", Fact::Id(id.into())),
                        ("why", Fact::Why(e.to_string())),
                    ],
                );
                false
            }
        }
    }

    /// A document deleted or renamed leaves its card behind, and nothing ever asks for it again.
    pub fn forget_cards(&self, kept: &std::collections::BTreeSet<String>) {
        let Ok(mut all) = self
            .db
            .prepare("SELECT id FROM paper UNION SELECT id FROM gist")
        else {
            return;
        };
        let Ok(found) = all.query_map([], |row| row.get::<_, String>(0)) else {
            return;
        };
        let gone: Vec<String> = found
            .filter_map(std::result::Result::ok)
            .filter(|one| !kept.contains(one))
            .collect();
        for one in gone {
            let _ = self
                .db
                .execute("DELETE FROM paper WHERE id = ?", rusqlite::params![one]);
            let _ = self
                .db
                .execute("DELETE FROM gist WHERE id = ?", rusqlite::params![one]);
        }
    }

    pub fn already(&self) -> crate::tidy::Already {
        self.meta("already")
            .and_then(|said| serde_json::from_str(&said).ok())
            .unwrap_or_default()
    }

    pub fn note_already(&self, done: &crate::tidy::Already) {
        let Ok(said) = serde_json::to_string(done) else {
            return;
        };
        if let Err(e) = self.db.execute(
            "INSERT OR REPLACE INTO meta VALUES ('already', ?)",
            rusqlite::params![said],
        ) {
            witness::warn(
                channel::CACHE,
                "what was already taken out could not be remembered",
                &[("why", Fact::Why(e.to_string()))],
            );
        }
    }

    pub fn invalidate(&mut self) {
        if let Err(e) = self
            .db
            .execute("DELETE FROM meta WHERE key = 'fingerprint'", [])
        {
            witness::warn(
                channel::CACHE,
                "cache not invalidated",
                &[("why", Fact::Why(e.to_string()))],
            );
        }
    }

    pub fn mark(&mut self, key: &str) {
        let _ = self.marked(key);
    }

    fn marked(&self, key: &str) -> rusqlite::Result<()> {
        if self.meta("last_key").is_some_and(|had| had.as_str() >= key) {
            return Ok(());
        }
        self.db
            .execute("INSERT OR REPLACE INTO meta VALUES ('last_key', ?)", [key])
            .map(|_| ())
    }

    fn meta(&self, key: &str) -> Option<String> {
        self.db
            .query_row("SELECT value FROM meta WHERE key = ?", [key], |r| r.get(0))
            .ok()
    }
}

fn split(task: &crate::Task) -> (String, Option<String>) {
    let mut summary = task.clone();
    let body = Body {
        description: summary.description.take(),
        log: std::mem::take(&mut summary.log),
        steps: std::mem::take(&mut summary.steps),
        records: std::mem::take(&mut summary.records),
        marks: std::mem::take(&mut summary.marks),
    };

    let detail = (body.description.is_some()
        || !body.log.is_empty()
        || !body.steps.is_empty()
        || !body.records.is_empty()
        || !body.marks.is_empty())
    .then(|| serde_json::to_string(&body).unwrap_or_default());
    (serde_json::to_string(&summary).unwrap_or_default(), detail)
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Body {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    description: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    log: Vec<crate::LogEntry>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    steps: Vec<crate::Step>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    records: Vec<crate::model::Record>,
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    marks: std::collections::BTreeMap<ulid::Ulid, crate::model::Marked>,
}

/// A schema read back from the file is only ever a number; anything else is not repeated.
fn schema_said(had: &str) -> Fact {
    match had.parse::<usize>() {
        Ok(number) => Fact::Count(number),
        Err(_) => Fact::Word("other"),
    }
}

pub fn fingerprint(store_root: &Path) -> String {
    let mut parts: Vec<String> = Vec::new();
    let Ok(devices) = std::fs::read_dir(store_root) else {
        return String::new();
    };

    for device in devices.filter_map(|e| e.ok()) {
        parts.extend(folder_print(&device.path()));
    }
    parts.sort();
    parts.join("|")
}

/// One device's share of the fingerprint, sorted as the whole one sorts it.
pub fn folder_print(folder: &Path) -> Vec<String> {
    let Ok(files) = std::fs::read_dir(folder) else {
        return Vec::new();
    };
    let mut parts: Vec<String> = files
        .filter_map(|e| e.ok())
        .filter_map(|file| {
            let path = file.path();
            let meta = file.metadata().ok()?;
            path.extension()
                .is_some_and(|e| e == "tisty")
                .then(|| format!("{}:{}", path.display(), meta.len()))
        })
        .collect();
    parts.sort();
    parts
}

pub fn audit(store_root: &Path, cache_dir: &Path) -> Result<Audit> {
    let truth = State::replay(&store::read_all(store_root)?);
    let Some(cache) = Cache::open(cache_dir)? else {
        return Ok(Audit::Unavailable);
    };

    let print = fingerprint(store_root);
    match cache.load(&print, true) {
        None => Ok(Audit::Stale { truth }),
        Some(held) if held == truth => Ok(Audit::Agrees { truth }),
        Some(held) => {
            let tasks = (held.tasks.len(), truth.tasks.len());
            let lists = (held.lists.len(), truth.lists.len());
            witness::warn(
                channel::CACHE,
                "the cache disagreed with the store, so it is read from the store",
                &[
                    ("tasks_cached", Fact::Count(tasks.0)),
                    ("tasks_stored", Fact::Count(tasks.1)),
                    ("lists_cached", Fact::Count(lists.0)),
                    ("lists_stored", Fact::Count(lists.1)),
                    ("docs_cached", Fact::Count(held.docs.len())),
                    ("docs_stored", Fact::Count(truth.docs.len())),
                ],
            );
            Ok(Audit::Diverged {
                tasks,
                lists,
                truth,
            })
        }
    }
}

pub enum Audit {
    Unavailable,
    Stale {
        truth: State,
    },
    Agrees {
        truth: State,
    },
    Diverged {
        tasks: (usize, usize),
        lists: (usize, usize),
        truth: State,
    },
}

impl Audit {
    pub fn state(&self) -> Option<&State> {
        match self {
            Audit::Unavailable => None,
            Audit::Stale { truth } | Audit::Agrees { truth } | Audit::Diverged { truth, .. } => {
                Some(truth)
            }
        }
    }
}

pub fn discard(cache_dir: &Path) -> Result<()> {
    if let Some(mut cache) = Cache::open(cache_dir)? {
        cache.invalidate();
    }
    Ok(())
}

fn reaches_pages(state: &State, id: &crate::model::DocId, d: &crate::event::Filed) -> bool {
    if d.page_of.is_some() {
        return true;
    }
    d.folder.is_some() && state.docs.values().any(|one| one.page_of == Some(*id))
}

pub fn advance(
    cache: Option<&mut Cache>,
    state: &State,
    events: &[crate::Event],
    store_root: &Path,
    overtaken: bool,
) -> String {
    let print = fingerprint(store_root);
    reached(cache, state, events, print, overtaken, None)
}

/// `before` is the fingerprint the state was read under, when it was read from this cache: it is
/// only written back over that same cache.
fn reached(
    cache: Option<&mut Cache>,
    state: &State,
    events: &[crate::Event],
    print: String,
    overtaken: bool,
    before: Option<&str>,
) -> String {
    let Some(cache) = cache else { return print };

    if overtaken {
        cache.invalidate();
        return print;
    }

    if !state.has_bodies() {
        cache.invalidate();
        return print;
    }

    if events.iter().any(|e| {
        matches!(
            e.op,
            crate::Op::ListDelete { .. }
                | crate::Op::FolderDelete { .. }
                | crate::Op::DeviceJoin { .. }
                | crate::Op::DeviceHost { .. }
                | crate::Op::DeviceKey { .. }
                | crate::Op::DeviceRotate { .. }
                | crate::Op::DeviceNamed { .. }
                | crate::Op::DeviceRelease { .. }
                | crate::Op::CloudSealed { .. }
                | crate::Op::DeviceRemove { .. }
                | crate::Op::DiaryAgents { .. }
                | crate::Op::DocPolicy { .. }
                | crate::Op::AttachKept { .. }
                | crate::Op::AttachLetGo { .. }
                | crate::Op::AttachRetire { .. }
                | crate::Op::Signed { .. }
                | crate::Op::SharingKept { .. }
                | crate::Op::SharingForgotten { .. }
                | crate::Op::ShareKey { .. }
                | crate::Op::ShareRoot { .. }
                | crate::Op::ShareCertified { .. }
                | crate::Op::ShareRevoked { .. }
                // These reach the pages of a document, and a row at a time cannot say so.
                | crate::Op::DocDelete { .. }
                | crate::Op::DocArchive { .. }
                | crate::Op::DocUnarchive { .. }
                | crate::Op::DocTrash { .. }
                | crate::Op::DocRestore { .. }
                | crate::Op::DocPurge { .. }
                | crate::Op::DocLock { .. }
                | crate::Op::DocUnlock { .. }
                // Joining brings the anchor's own languages along.
                | crate::Op::DocTongue { .. }
        ) || matches!(&e.op, crate::Op::DocMove { id, d } if reaches_pages(state, id, d))
            || e.entity_id().is_some_and(|id| state.trash.contains_key(&id))
            // Deleting a task leaves what it put away in the archive, on rows it never names.
            || (matches!(e.op, crate::Op::TaskDelete { .. })
                && state.docs.values().any(|one| one.with_task.is_some()))
    }) {
        cache.invalidate();
        return print;
    }

    // One write transaction taken up front: cut halfway the cache would call itself current, and a read first would lock out other writers.
    // Without it every row would be stamped on its own: the cache is left as it stood, behind but true.
    if cache.db.execute_batch("BEGIN IMMEDIATE").is_err() {
        return print;
    }
    // Another process caught the cache up meanwhile: what it wrote stands.
    if let Some(before) = before
        && cache.meta("fingerprint").as_deref() != Some(before)
    {
        let _ = cache.db.execute_batch("ROLLBACK");
        return print;
    }
    // A row left behind under a fingerprint that calls the whole cache current would be served stale.
    // Every event moves when its machine was heard, whatever entity it touched, so that row is kept with them.
    let carried = events
        .iter()
        // A part hung on a task writes on that task too, so its row is carried with the part's.
        .flat_map(|event| [event.entity_id(), crate::layered::hung_on(&event.op)])
        .flatten()
        .all(|id| cache.touch(state, id, &print).is_ok())
        && cache.heard_up(state).is_ok()
        && cache.passed_up(state).is_ok()
        && cache.came_up(state).is_ok()
        // Only a draft event moves the drafts: every other write skips the row.
        && (!events.iter().any(|event| matches!(event.op, crate::Op::AgentDraft { .. }))
            || cache.drafts_up(state).is_ok())
        // Only a word to guard a folder moves the guards.
        && (!events.iter().any(|event| matches!(event.op, crate::Op::FolderGuard { .. }))
            || cache.guards_up(state).is_ok())
        && (!events.iter().any(|event| matches!(event.op, crate::Op::DocAsk { .. }))
            || cache.asks_up(state).is_ok())
        // In the same transaction as the rows: a reader between the two would apply their tail again.
        && highest(events).is_none_or(|onward| cache.marked(&onward).is_ok());
    if !carried || cache.db.execute_batch("COMMIT").is_err() {
        let _ = cache.db.execute_batch("ROLLBACK");
        cache.invalidate();
        return print;
    }
    print
}

/// The tombstone keeps what the task was written from, so a cache read back knows the source
/// as the log does, and an assistant reading the same message is told it was let go.
fn source_of_the_grave(state: &State, id: ulid::Ulid) -> Option<String> {
    state
        .sourced
        .iter()
        .find(|(_, held)| **held == id)
        .map(|(source, _)| source.clone())
}

/// The log only ever grows, so a cache left behind by files growing, as when a round brings
/// another machine's lines, can be caught up from their tails instead of replaying every event.
fn grown(before: &str, now: &str) -> Option<Vec<(std::path::PathBuf, u64)>> {
    if before.is_empty() || now.is_empty() {
        return None;
    }
    let was: Vec<&str> = before.split('|').collect();
    let is: Vec<&str> = now.split('|').collect();
    if was.len() != is.len() {
        return None;
    }
    let mut found = Vec::new();
    for (a, b) in was.iter().zip(is.iter()) {
        if a == b {
            continue;
        }
        let (at, was_len) = a.rsplit_once(':')?;
        let (also, is_len) = b.rsplit_once(':')?;
        let (was_len, is_len) = (was_len.parse::<u64>().ok()?, is_len.parse::<u64>().ok()?);
        if at != also || is_len <= was_len || was_len == 0 {
            return None;
        }
        found.push((std::path::PathBuf::from(at), was_len));
    }
    (!found.is_empty()).then_some(found)
}

/// Padded so that comparing the text compares the same way the tuple does.
fn keyed(event: &crate::Event) -> Option<String> {
    let (at, device, seq) = event.sort_key();
    let nanos = at.as_nanosecond();
    (nanos >= 0).then(|| format!("{nanos:039}\u{1}{}\u{1}{seq:020}", device.0))
}

fn highest(events: &[crate::Event]) -> Option<String> {
    events.iter().filter_map(keyed).max()
}

/// A tail that begins mid-line is not a tail: the file was rewritten, not appended to.
fn appended(at: &Path, from: u64) -> bool {
    use std::io::{Read, Seek};
    let Ok(mut file) = std::fs::File::open(at) else {
        return false;
    };
    if file.seek(std::io::SeekFrom::Start(from - 1)).is_err() {
        return false;
    }
    let mut byte = [0u8; 1];
    file.read_exact(&mut byte).is_ok() && byte[0] == b'\n'
}

fn caught_up(cache: &mut Cache, print: &str, bodies: bool) -> Option<State> {
    if !bodies {
        return None;
    }
    // The fingerprint, the last event and the rows are read as one: rows another process caught
    // up in between already hold the tail this one is about to apply.
    let (before, last, tails, mut state) = cache.snapshot(|cache| {
        let before = cache.meta("fingerprint")?;
        let last = cache.meta("last_key")?;
        let tails = grown(&before, print)?;
        // A closed segment never grows: one that did is read whole, where its count is checked.
        let all_appended = tails.iter().all(|(at, from)| {
            at.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| store::is_segment(n) && !store::is_closed(n))
                && appended(at, *from)
        });
        if !all_appended {
            return None;
        }
        let state = cache.load_held(&before, bodies)?;
        Some((before, last, tails, state))
    })?;
    let mut fresh = Vec::new();
    for (at, from) in &tails {
        fresh.extend(store::read_tail(at, *from).ok()?);
    }
    if fresh.is_empty() {
        return None;
    }
    fresh.sort_by(|a, b| a.sort_key().cmp(&b.sort_key()));
    fresh.dedup_by(|a, b| a.sort_key() == b.sort_key());
    // Replaying sorts every event together. Applying a tail on top only lands in the same place
    // when nothing in it belongs before what the cache already holds.
    if fresh.iter().any(|one| keyed(one).is_none_or(|k| k <= last)) {
        return None;
    }

    for event in &fresh {
        state.apply(event);
    }
    reached(
        Some(cache),
        &state,
        &fresh,
        print.to_string(),
        false,
        Some(&before),
    );
    Some(state)
}

pub fn project(store_root: &Path, cache_dir: &Path) -> Result<State> {
    projected(store_root, cache_dir, true).map(|(state, _)| state)
}

/// As `project`, saying too how the cache stood: whoever opens the store for good tells it once.
pub fn project_telling(store_root: &Path, cache_dir: &Path) -> Result<(State, Read)> {
    projected(store_root, cache_dir, true)
}

pub fn summarised(store_root: &Path, cache_dir: &Path) -> Result<State> {
    projected(store_root, cache_dir, false).map(|(state, _)| state)
}

/// How a projection found the cache, which is all a log can say of its health without a replay.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Read {
    /// The cache answered for the store as it is.
    Fresh,
    /// The cache was behind and only the new tail was applied on top of it.
    CaughtUp,
    /// The cache was stale or unreadable, so the whole history was read again and written back.
    Rebuilt,
    /// No cache could be opened, so the whole history was read and nothing was kept.
    Uncached,
}

impl Read {
    pub fn code(self) -> &'static str {
        match self {
            Read::Fresh => "fresh",
            Read::CaughtUp => "caught-up",
            Read::Rebuilt => "rebuilt",
            Read::Uncached => "none",
        }
    }
}

fn projected(store_root: &Path, cache_dir: &Path, bodies: bool) -> Result<(State, Read)> {
    let print = fingerprint(store_root);
    let mut cache = Cache::open(cache_dir)?;

    if let Some(cache) = &cache
        && let Some(state) = cache.load(&print, bodies)
    {
        return Ok((state, Read::Fresh));
    }

    if let Some(cache) = &mut cache
        && let Some(state) = caught_up(cache, &print, bodies)
    {
        return Ok((state, Read::CaughtUp));
    }

    let began = std::time::Instant::now();
    seam("print");
    let events: Vec<Event> = store::read_all(store_root)?;
    let state = State::replay(&events);
    let read = match cache {
        Some(_) => Read::Rebuilt,
        None => Read::Uncached,
    };
    crate::opened::replayed(read, events.len(), began.elapsed());

    if let Some(cache) = &mut cache {
        if cache
            .store_through(&state, &print, highest(&events).as_deref())
            .is_err()
        {
            return Ok((state, Read::Uncached));
        }
        seam("stored");
        if !bodies && let Some(light) = cache.load(&print, false) {
            return Ok((light, read));
        }
        return Ok((state, read));
    }
    Ok((state, read))
}

/// Where another process could step in between two reads or two writes of this one.
#[cfg(not(test))]
#[inline(always)]
fn seam(_: &'static str) {}

#[cfg(test)]
type Step = Box<dyn FnOnce()>;

#[cfg(test)]
thread_local! {
    static SEAMS: std::cell::RefCell<std::collections::HashMap<&'static str, Step>> =
        Default::default();
}

#[cfg(test)]
fn seam(at: &'static str) {
    let step = SEAMS.with(|all| all.borrow_mut().remove(at));
    if let Some(step) = step {
        step();
    }
}

/// Runs `step` once, the next time this thread reaches the seam called `at`.
#[cfg(test)]
pub(crate) fn step_in(at: &'static str, step: impl FnOnce() + 'static) {
    SEAMS.with(|all| all.borrow_mut().insert(at, Box::new(step)));
}

#[cfg(test)]
#[path = "cache_test.rs"]
mod tests;
