use std::collections::BTreeMap;

use serde_json::{Map, Value, json};
use tisty_core::Event;
use tisty_core::api::tasks::mother::PartLine;
use tisty_core::api::tasks::story::{Correction, Story, correction};
use tisty_core::model::{StepId, Task, TaskId};

use super::{Reading, Told};
use tisty_core::api::documents::history;
use tisty_core::api::tasks::story;
use tisty_core::api::tasks::task_docs;

// Where each kind is read again, said where they are counted: the trail keeps its corrections,
// the journal its replaced notes, the page's history its versions.
const LISTED_BY: &str =
    "`workspace_read` with `view: \"trail\"` and `only: \"corrections\"` lists those on its trail";
const NOTES_LISTED_BY: &str = "`notes` 0 brings the replaced notes, each saying so";
const VERSIONS_LISTED_BY: &str = "`view: \"versions\"` lists its page's versions";

/// What was set right on one task: its trail's corrections, its notes replaced and, for the task
/// that owns its page, the page's earlier versions.
#[derive(Default)]
pub(super) struct Corrected {
    kinds: BTreeMap<Correction, usize>,
    notes_replaced: usize,
    page_versions: usize,
}

/// What a part's line and its mother's say of each class, each read again its own way: only
/// what the trail's filter lists is a correction.
#[derive(Default, Clone, Copy, PartialEq, Debug)]
pub(super) struct Counted {
    pub(super) corrections: usize,
    pub(super) notes_replaced: usize,
    pub(super) page_versions: usize,
}

impl Counted {
    pub(super) fn any(&self) -> bool {
        self.corrections + self.notes_replaced + self.page_versions > 0
    }

    fn add(&mut self, other: Counted) {
        self.corrections += other.corrections;
        self.notes_replaced += other.notes_replaced;
        self.page_versions += other.page_versions;
    }

    pub(super) fn said(&self) -> String {
        let mut said = Vec::new();
        for (n, word) in [
            (self.corrections, "correction(s)"),
            (self.notes_replaced, "note(s) replaced"),
            (self.page_versions, "page version(s)"),
        ] {
            if n > 0 {
                said.push(format!("{n} {word}"));
            }
        }
        said.join(", ")
    }

    /// Its keys beside a part's other counts, each there only when it is not zero.
    pub(super) fn put(&self, kept: &mut Value, prefix: &str) {
        for (key, n) in [
            ("corrections", self.corrections),
            ("notes_replaced", self.notes_replaced),
            ("page_versions", self.page_versions),
        ] {
            if n > 0 {
                kept[format!("{prefix}{key}")] = json!(n);
            }
        }
    }
}

impl Corrected {
    fn counted(&self) -> Counted {
        Counted {
            corrections: self.kinds.values().sum(),
            notes_replaced: self.notes_replaced,
            page_versions: self.page_versions,
        }
    }

    fn listed_by(&self) -> Vec<&'static str> {
        let mut by = Vec::new();
        if !self.kinds.is_empty() {
            by.push(LISTED_BY);
        }
        if self.notes_replaced > 0 {
            by.push(NOTES_LISTED_BY);
        }
        if self.page_versions > 0 {
            by.push(VERSIONS_LISTED_BY);
        }
        by
    }

    fn said(&self) -> Vec<String> {
        let mut said: Vec<String> = self
            .kinds
            .iter()
            .map(|(kind, n)| match kind {
                Correction::Retitled | Correction::TaskReopened | Correction::Undone => {
                    format!("{} {n} time(s)", kind.said())
                }
                _ => format!("{n} {}", kind.said()),
            })
            .collect();
        if self.notes_replaced > 0 {
            said.push(format!("{} note(s) replaced", self.notes_replaced));
        }
        if self.page_versions > 0 {
            said.push(format!("{} page version(s)", self.page_versions));
        }
        said
    }

    fn kept(&self) -> Value {
        let mut kept = Map::new();
        for (kind, n) in &self.kinds {
            kept.insert(kind.key().into(), json!(n));
        }
        if self.notes_replaced > 0 {
            kept.insert("notes_replaced".into(), json!(self.notes_replaced));
        }
        if self.page_versions > 0 {
            kept.insert("page_versions".into(), json!(self.page_versions));
        }
        Value::Object(kept)
    }
}

fn notes_replaced(task: &Task) -> usize {
    task.journal().filter(|one| one.replaces.is_some()).count()
}

impl Reading<'_> {
    /// The whole log, read once for the index, its steps and its parts.
    fn log(&self) -> Option<&[Event]> {
        self.log
            .get_or_init(|| self.store.read_all().ok())
            .as_deref()
    }

    /// The same read, for a read that cannot go on without it.
    pub(super) fn log_read(&self) -> Result<&[Event], super::Refused> {
        if let Some(log) = self.log() {
            return Ok(log);
        }
        // The first read failed; a second one names why, or says it was passing.
        Err(match self.store.read_all() {
            Err(why) => super::hitch(why),
            Ok(_) => super::Refused::Tool(
                "Tisty could not read its log a moment ago; read the task again.".into(),
            ),
        })
    }

    fn story_of(&self, task: &Task) -> Option<Story> {
        Some(story::story(self.log()?, task.id))
    }

    fn own_story(&self) -> Option<&Story> {
        self.story.get_or_init(|| self.story_of(self.task)).as_ref()
    }

    fn counted(&self, task: &Task, story: &Story) -> Corrected {
        let mut kinds = BTreeMap::new();
        for kind in story.corrections() {
            *kinds.entry(kind).or_insert(0) += 1;
        }
        let owns_page = task_docs::owner(self.state, task.id) == task.id;
        let page_versions = task_docs::of(self.state, task.id)
            .filter(|_| owns_page)
            .map_or(0, |kept| {
                history::kept_earlier(self.paths.data(), &kept.file).len()
            });
        Corrected {
            kinds,
            notes_replaced: notes_replaced(task),
            page_versions,
        }
    }

    /// What a step's line says it went through: its words changed, or it was open again.
    pub(super) fn step_corrected(&self, step: StepId) -> Vec<&'static str> {
        let Some(story) = self.own_story() else {
            return Vec::new();
        };
        let mut said = Vec::new();
        for kind in story
            .on(Some(step))
            .filter_map(correction)
            .filter(|kind| matches!(kind, Correction::Reworded | Correction::Reopened))
        {
            let word = kind.key();
            if !said.contains(&word) {
                said.push(word);
            }
        }
        said
    }

    /// The line after the steps, there only when something was set right: no line, no correction.
    /// A mother adds its parts' total, and who wrote on it and, apart, on them. Each part's own count
    /// comes back too, for its line, so its trail is read once for both.
    pub(super) fn corrections(&self, lines: &[PartLine]) -> (Told, BTreeMap<TaskId, Counted>) {
        let mut told = Told::new();
        let mut each = BTreeMap::new();
        let Some(story) = self.own_story() else {
            told.text.push_str(
                "\n\nIts trail could not be read, so what was set right on it is not counted here.",
            );
            told.whole.insert("corrections_unread".into(), json!(true));
            return (told, each);
        };
        let own = self.counted(self.task, story);
        let tally = |story: &Story, by: &mut BTreeMap<String, usize>| {
            for page in &story.pages {
                let who = super::whose(
                    self.state,
                    &page.by,
                    page.via.as_deref(),
                    page.at,
                    self.store.device(),
                )
                .unwrap_or_else(|| "you".to_string());
                *by.entry(who).or_insert(0) += 1;
            }
        };
        let mut by: BTreeMap<String, usize> = BTreeMap::new();
        let mut parts_by: BTreeMap<String, usize> = BTreeMap::new();
        tally(story, &mut by);
        let mut parts_total = Counted::default();
        let mut parts_corrected = 0;
        for line in lines {
            let Some(part) = self.story_of(line.part) else {
                continue;
            };
            tally(&part, &mut parts_by);
            let n = self.counted(line.part, &part).counted();
            each.insert(line.part.id, n);
            if n.any() {
                parts_total.add(n);
                parts_corrected += 1;
            }
        }
        if own.counted().any() {
            told.text.push_str(&format!(
                "\n\nCorrected: {}. {}.",
                own.said().join(", "),
                own.listed_by().join("; ")
            ));
            told.whole.insert("corrections".into(), own.kept());
        }
        if parts_total.any() {
            told.text.push_str(&format!(
                "\nIts parts: {} over {parts_corrected} part(s); each part's line counts its own.",
                parts_total.said()
            ));
            let mut kept = json!({});
            parts_total.put(&mut kept, "parts_");
            if let Value::Object(kept) = kept {
                told.whole.extend(kept);
            }
        }
        let own = most_first(by);
        let parts = most_first(parts_by);
        let said = match (own.is_empty(), parts.is_empty()) {
            (true, true) => None,
            (false, true) => Some(said_by(&own)),
            (true, false) => Some(format!("its parts: {}", said_by(&parts))),
            (false, false) => Some(format!("{}; its parts: {}", said_by(&own), said_by(&parts))),
        };
        if let Some(said) = said {
            told.text.push_str(&format!("\nWritten by: {said}."));
        }
        for (key, most) in [("by", own), ("parts_by", parts)] {
            if !most.is_empty() {
                told.whole.insert(
                    key.into(),
                    Value::Object(most.into_iter().map(|(who, n)| (who, json!(n))).collect()),
                );
            }
        }
        (told, each)
    }
}

fn most_first(by: BTreeMap<String, usize>) -> Vec<(String, usize)> {
    let mut most: Vec<(String, usize)> = by.into_iter().collect();
    most.sort_by(|one, other| other.1.cmp(&one.1).then(one.0.cmp(&other.0)));
    most
}

fn said_by(most: &[(String, usize)]) -> String {
    most.iter()
        .map(|(who, n)| format!("{who} {n}"))
        .collect::<Vec<_>>()
        .join(", ")
}
