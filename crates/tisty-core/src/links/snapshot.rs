use super::Brain;
use super::alike::SHOWN;

// A node as the index keeps it: `uid` names it too, as another's document ULID does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Indexed {
    pub id: String,
    pub kind: String,
    pub title: String,
    pub group: Option<String>,
    pub state: Option<String>,
    pub uid: Option<String>,
}

// Ties travel as source, target and layer; guesses as both ends, the score and the shared words.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Snapshot {
    pub nodes: Vec<Indexed>,
    pub ties: Vec<(String, String, String)>,
    pub guessed: Vec<(String, String, f64, String)>,
}

impl Brain {
    // The whole index in one snapshot, so a round that commits meanwhile never leaves a tie without its node.
    pub fn snapshot(&self) -> rusqlite::Result<Option<Snapshot>> {
        if self.seen().is_none() {
            return Ok(None);
        }
        let tx = self.db.unchecked_transaction()?;
        let mut held = Snapshot::default();
        {
            let mut asked =
                tx.prepare("SELECT id, kind, title, grp, state, uid FROM node ORDER BY id")?;
            let rows = asked.query_map([], |row| {
                Ok(Indexed {
                    id: row.get(0)?,
                    kind: row.get(1)?,
                    title: row.get(2)?,
                    group: row.get(3)?,
                    state: row.get(4)?,
                    uid: row.get(5)?,
                })
            })?;
            for row in rows {
                held.nodes.push(row?);
            }
        }
        {
            let mut asked = tx.prepare("SELECT source, target, kind FROM edge")?;
            let rows = asked.query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?;
            for row in rows {
                held.ties.push(row?);
            }
        }
        {
            let mut asked = tx.prepare(&format!(
                "SELECT a, b, score, shared FROM alike WHERE {SHOWN}"
            ))?;
            let rows = asked.query_map([], |row| {
                Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
            })?;
            for row in rows {
                held.guessed.push(row?);
            }
        }
        Ok(Some(held))
    }

    // What uses a file, as its `uses` ties say.
    pub fn used_by(&self, file: &str) -> rusqlite::Result<Vec<String>> {
        let mut asked = self
            .db
            .prepare("SELECT source FROM edge WHERE target = ?1 AND kind = 'uses'")?;
        let users = asked.query_map([file], |row| row.get::<_, String>(0))?;
        users.collect()
    }
}
