use serde::{Deserialize, Serialize};

use crate::event::{DeviceId, Event, Op};
use crate::model::{DocId, Kept, Reading};
use crate::state::State;

pub const KEPT_FOR_DAYS: i64 = 30;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Trashed {
    pub kept: Kept,
    pub at: jiff::Timestamp,
    pub by: DeviceId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub with: Option<DocId>,
}

impl Trashed {
    pub fn until(&self) -> jiff::Timestamp {
        self.at
            .checked_add(jiff::SignedDuration::from_hours(24 * KEPT_FOR_DAYS))
            .unwrap_or(self.at)
    }
}

// A restore stamped before the deadline wins the replay, so no machine purges until every other one is heard past it.
pub fn due(state: &State, now: jiff::Timestamp, me: &DeviceId) -> Vec<Op> {
    let others: Vec<DeviceId> = crate::person::machines(state)
        .into_iter()
        .filter(|one| one != me)
        .collect();
    thrown(state)
        .into_iter()
        .filter(|row| row.until() <= now)
        .filter(|row| {
            let deadline = row.until().as_second();
            others
                .iter()
                .all(|one| state.heard.get(one).is_some_and(|at| *at > deadline))
        })
        .map(|row| Op::DocPurge {
            id: row.kept.id,
            thrown: row.at,
        })
        .collect()
}

pub fn picked(state: &State, now: jiff::Timestamp) -> Vec<&Trashed> {
    thrown(state)
        .into_iter()
        .filter(|row| row.until() > now)
        .collect()
}

pub fn thrown(state: &State) -> Vec<&Trashed> {
    let mut rows: Vec<&Trashed> = state
        .trash
        .values()
        .filter(|row| row.with.is_none_or(|up| !state.trash.contains_key(&up)))
        .collect();
    rows.sort_by(|a, b| b.at.cmp(&a.at).then(a.kept.id.cmp(&b.kept.id)));
    rows
}

pub fn along(state: &State, id: DocId) -> Vec<&Trashed> {
    let mut found: Vec<&Trashed> = Vec::new();
    let mut next = vec![id];
    while let Some(up) = next.pop() {
        for row in state.trash.values().filter(|row| row.with == Some(up)) {
            if row.kept.id != id && !found.iter().any(|one| one.kept.id == row.kept.id) {
                next.push(row.kept.id);
                found.push(row);
            }
        }
    }
    found
}

pub fn files(state: &State) -> impl Iterator<Item = &str> {
    state.trash.values().map(|row| row.kept.file.as_str())
}

pub fn holds_file(state: &State, file: &str) -> bool {
    files(state).any(|one| one == file)
}

impl State {
    pub(crate) fn binned(&mut self, event: &Event) {
        match &event.op {
            Op::DocTrash { .. } if self.assistants.contains(&event.device) => {}
            Op::DocTrash { id, with } => self.doc_trashed(event, *id, *with),
            Op::DocRestore { id }
                if self
                    .trash
                    .get(id)
                    .is_some_and(|row| row.until() > event.timestamp) =>
            {
                self.doc_restored(*id);
            }
            Op::DocPurge { id, thrown } => self.doc_purged(*id, *thrown),
            _ => {}
        }
    }

    fn doc_trashed(&mut self, event: &Event, id: DocId, with: Option<DocId>) {
        let story = self
            .docs
            .get(&id)
            .and_then(|one| one.task_of)
            .is_some_and(|task| {
                self.tasks
                    .get(&task)
                    .is_some_and(|one| one.read_as == Some(Reading::Story))
            });
        if story {
            return;
        }
        let Some(kept) = self.docs.remove(&id) else {
            return;
        };
        let pages: Vec<DocId> = self
            .docs
            .values()
            .filter(|one| one.page_of == Some(id))
            .map(|one| one.id)
            .collect();
        for page in pages {
            if let Some(one) = self.docs.remove(&page) {
                self.trash.insert(page, row(event, one, Some(id)));
            }
        }
        self.trash.insert(id, row(event, kept, with));
    }

    fn doc_restored(&mut self, id: DocId) {
        let Some(row) = self.trash.remove(&id) else {
            return;
        };
        self.put_back(row.kept);
        for one in self.went_with(id) {
            self.doc_restored(one);
        }
        self.hung_again(id);
    }

    fn put_back(&mut self, mut kept: Kept) {
        if kept
            .folder
            .is_some_and(|at| !self.folders.contains_key(&at))
        {
            kept.folder = None;
        }
        if let Some(up) = kept.page_of.filter(|up| !self.docs.contains_key(up)) {
            kept.page_of = None;
            self.unhung.insert(kept.id, (up, kept.folder));
        }
        self.docs.insert(kept.id, kept);
    }

    fn hung_again(&mut self, up: DocId) {
        let Some(under) = self.docs.get(&up).filter(|one| one.page_of.is_none()) else {
            return;
        };
        let folder = under.folder;
        let pages: Vec<(DocId, Option<crate::model::FolderId>)> = self
            .unhung
            .iter()
            .filter(|(_, (was, _))| *was == up)
            .map(|(page, (_, left))| (*page, *left))
            .collect();
        for (page, left) in pages {
            self.unhung.remove(&page);
            let holds_pages = self.docs.values().any(|one| one.page_of == Some(page));
            if let Some(one) = self
                .docs
                .get_mut(&page)
                .filter(|one| one.page_of.is_none() && one.folder == left && !holds_pages)
            {
                one.page_of = Some(up);
                one.folder = folder;
            }
        }
    }

    fn doc_purged(&mut self, id: DocId, thrown: jiff::Timestamp) {
        if self.trash.get(&id).is_some_and(|row| row.at == thrown) {
            self.purge_row(id);
        }
    }

    pub(crate) fn purge_row(&mut self, id: DocId) {
        let Some(row) = self.trash.remove(&id) else {
            return;
        };
        for one in self.went_with(id) {
            self.purge_row(one);
        }
        self.shed.insert(row.kept.file);
        self.unhung.retain(|page, (up, _)| *page != id && *up != id);
        self.agent_notes.remove(&id);
        self.proposals.remove(&id);
        self.came.remove(&id);
        self.tombstones.insert(id);
    }

    fn went_with(&self, id: DocId) -> Vec<DocId> {
        self.trash
            .values()
            .filter(|one| one.with == Some(id))
            .map(|one| one.kept.id)
            .collect()
    }

    // A print that left before the throw reached here still lands, or a restore brings it back stale.
    pub(crate) fn held_in_trash(&self, event: &Event) -> Option<DocId> {
        if matches!(
            event.op,
            Op::DocAdd { .. }
                | Op::DocDelete { .. }
                | Op::DocTrash { .. }
                | Op::DocRestore { .. }
                | Op::DocPurge { .. }
        ) {
            return None;
        }
        event.entity_id().filter(|id| self.trash.contains_key(id))
    }

    pub(crate) fn through_the_trash(&mut self, id: DocId, apply: impl FnOnce(&mut Self)) {
        let Some(row) = self.trash.remove(&id) else {
            return;
        };
        self.docs.insert(id, row.kept.clone());
        apply(self);
        if let Some(kept) = self.docs.remove(&id) {
            self.trash.insert(id, Trashed { kept, ..row });
        }
    }
}

fn row(event: &Event, kept: Kept, with: Option<DocId>) -> Trashed {
    Trashed {
        kept,
        at: event.timestamp,
        by: event.device.clone(),
        with,
    }
}

#[cfg(test)]
#[path = "trash_test.rs"]
mod tests;
