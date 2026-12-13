use std::collections::BTreeMap;

use tisty_core::model::{LogEntry, Record, RecordKind, Step, Task};
use ulid::Ulid;

// Ids made in the same instant differ at their end, since the generator counts up from there.
const TAIL_AT_LEAST: usize = 6;
const ID_LETTERS: usize = 26;

#[derive(Debug, Clone, Copy)]
pub(super) enum Held<'a> {
    Step(&'a Step),
    Record(&'a Record),
    /// Only a mark reaches a note this way: `Refs::find` names steps and records alone.
    Note(&'a LogEntry),
}

pub(super) struct Refs {
    named: BTreeMap<Ulid, String>,
}

pub(super) fn kind_word(kind: RecordKind) -> &'static str {
    match kind {
        RecordKind::Pr => "pr",
        RecordKind::Issue => "issue",
        RecordKind::Pending => "pending",
    }
}

impl Refs {
    pub(super) fn of(task: &Task) -> Self {
        Self::with(task, None)
    }

    /// As they will read once `fresh`, a record not written yet, is on the task.
    pub(super) fn with(task: &Task, fresh: Option<(Ulid, RecordKind)>) -> Self {
        let all: Vec<(Ulid, String, &'static str)> = task
            .steps
            .iter()
            .map(|one| (one.id, "s"))
            .chain(task.records.iter().map(|one| (one.id, kind_word(one.kind))))
            .chain(fresh.map(|(id, kind)| (id, kind_word(kind))))
            .map(|(id, word)| (id, id.to_string().to_ascii_lowercase(), word))
            .collect();
        let tail = |written: &str, letters: usize| written[ID_LETTERS - letters..].to_string();
        let unique_at = |id: Ulid, written: &str| {
            (TAIL_AT_LEAST..=ID_LETTERS)
                .find(|letters| {
                    all.iter().all(|(other, theirs, _)| {
                        *other == id
                            || theirs[ID_LETTERS - letters..] != written[ID_LETTERS - letters..]
                    })
                })
                .unwrap_or(ID_LETTERS)
        };
        let named = all
            .iter()
            .map(|(id, written, word)| {
                (
                    *id,
                    format!("{word}-{}", tail(written, unique_at(*id, written))),
                )
            })
            .collect();
        Self { named }
    }

    pub(super) fn of_id(&self, id: Ulid) -> String {
        self.named.get(&id).cloned().unwrap_or_default()
    }

    pub(super) fn find<'a>(&self, task: &'a Task, said: &str) -> Option<Held<'a>> {
        let said = said.trim().to_ascii_lowercase();
        let (id, _) = self.named.iter().find(|(_, one)| **one == said)?;
        task.step(*id)
            .map(Held::Step)
            .or_else(|| task.record(*id).map(Held::Record))
    }

    pub(super) fn step<'a>(&self, task: &'a Task, said: &str) -> Option<&'a Step> {
        match self.find(task, said)? {
            Held::Step(one) => Some(one),
            Held::Record(_) | Held::Note(_) => None,
        }
    }
}

/// A journal note named by its whole id, as the index prints it. Only a reading opens one: no
/// write takes a note as a `ref`.
pub(super) fn note<'a>(task: &'a Task, said: &str) -> Option<&'a LogEntry> {
    let id = said.trim().to_ascii_uppercase().parse::<Ulid>().ok()?;
    task.entry(id).filter(|one| !one.body.trim().is_empty())
}

/// A line repeated names its one open copy; with two open, only a `ref` tells which is meant.
pub(super) fn open_alike<'a>(task: &'a Task, said: &str) -> Result<Option<&'a Step>, String> {
    let sought = tisty_core::text::folded(said.trim());
    let alike: Vec<&Step> = task
        .steps
        .iter()
        .filter(|step| tisty_core::text::folded(step.text.trim()) == sought)
        .collect();
    let open: Vec<&Step> = alike
        .iter()
        .copied()
        .filter(|step| !step.done && step.dropped.is_none())
        .collect();
    match open.as_slice() {
        [] => Ok(alike.first().copied()),
        [one] => Ok(Some(one)),
        many => {
            let refs = Refs::of(task);
            let named: Vec<String> = many.iter().map(|step| refs.of_id(step.id)).collect();
            Err(format!(
                "{} open steps of {:?} read {said:?}: {}. Name the one you mean by its `ref`.",
                many.len(),
                task.title,
                named.join(", ")
            ))
        }
    }
}

#[cfg(test)]
#[path = "layer_refs_test.rs"]
mod tests;
