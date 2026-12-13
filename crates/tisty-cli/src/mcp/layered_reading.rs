use serde_json::{Map, Value, json};
use tisty_core::model::{LogEntry, Record, RecordKind, RecordStage, Step, StepStage, Task};
use tisty_core::up_next::{Ahead, InLine};
use tisty_core::{Paths, State, Store};

use super::layer_refs::{Held, Refs};
use super::looking::{UNPATHED, facts_line, kept_here, named_task};
use super::resuming::whose;
use super::saying::git_label;
use super::task_reading::{
    ASKED_AT_MOST, Asked, Label, Notes, Window, budget, clipped, weight, widened, window,
};
use super::task_state::Stated;
use super::task_trail::{Kept, Trail};
use super::{Refused, hitch, when};

#[path = "layered_corrections.rs"]
mod corrections;
#[path = "layered_finished.rs"]
mod finished;
#[path = "layered_full.rs"]
mod full;
#[path = "layered_keys.rs"]
mod keys;
#[path = "layered_parts.rs"]
mod parts;

const INDEX_AT_MOST: usize = 8_000;
// Open steps first, then the open parts with nothing to alert, share these lines.
const OPEN_STEPS_SHOWN: usize = 25;
const OPEN_STEPS_AT_LEAST: usize = 5;
const OPEN_RECORDS_SHOWN: usize = 25;
const OPEN_RECORDS_AT_LEAST: usize = 5;
const IMPORTANT_SHOWN: usize = 25;
const PART_KEYS_SHOWN: usize = 10;
const PART_KEYS_NARROW: usize = 3;
const DONE_WHEN_SHOWN_UP_TO: usize = 1_000;
const DESCRIPTION_SHOWN_UP_TO: usize = 1_000;
/// Beside a step up next that is ticked: an alert on it raised it again.
const TICKED: &str = " (ticked)";
/// The title of the record an alert names beside «Up next».
const RAISED_TITLE_SHOWN_UP_TO: usize = 80;
const STEP_PAGE_WHOLE_UP_TO: usize = 12_000;
// A full read keeps this much for the trail, whatever the pages take.
const TRAIL_AT_LEAST: usize = 1_500;
// What closes a full read past its pages and trail, and what the answer adds around it.
const FULL_TAIL: usize = 400;
const PAGES_LEFT_NAMED: usize = 25;
const LATEST_NOTE_AT_MOST: usize = 1_000;
const DIGEST_IN_INDEX: usize = 1_500;
const CLOSED_RECORDS_WHEN_FINISHED: usize = 10;
const LINKED_SHOWN: usize = 10;
const LINKED_AT_LEAST: usize = 3;
// A marked note is named by its first line, up to this many characters.
const KEY_NOTE_UP_TO: usize = 200;
// A part's state on its line in the mother: its first line, then narrower, then only `(old)`.
const PART_STATE_UP_TO: usize = 120;
const PART_STATE_NARROW: usize = 60;
// Said in both forms, since some clients hand the agent only the structured one.
const INDEX_FOOT: &str = "This index holds the state, steps and records (`prs`, `issues`): `ref` opens a step, record or note, and \
                          `view: \"trail\"` the history.";

pub(super) struct Reading<'a> {
    pub(super) paths: &'a Paths,
    pub(super) state: &'a State,
    pub(super) store: &'a Store,
    pub(super) task: &'a Task,
    pub(super) brief: Value,
    pub(super) asked: &'a [String],
    /// The log and the task's own trail, read once and only when a read needs them.
    pub(super) log: std::cell::OnceCell<Option<Vec<tisty_core::Event>>>,
    pub(super) story: std::cell::OnceCell<Option<tisty_core::story::Story>>,
}

pub(super) fn step_stage(stage: StepStage) -> &'static str {
    match stage {
        StepStage::Todo => "todo",
        StepStage::Doing => "doing",
        StepStage::Done => "done",
        StepStage::Said => "said",
        StepStage::Discarded => "discarded",
    }
}

pub(super) fn record_stage(stage: RecordStage) -> &'static str {
    match stage {
        RecordStage::Open => "open",
        RecordStage::Failed => "failed",
        RecordStage::Fixed => "fixed",
        RecordStage::Merged => "merged",
        RecordStage::Solved => "solved",
        RecordStage::Discarded => "discarded",
    }
}

// A pull request with no link yet is a branch: its stage shows, and so does that no PR is open.
pub(super) fn record_label(record: &Record) -> String {
    match (record.is_branch(), record.stage) {
        (true, RecordStage::Open) => "branch, no PR".to_string(),
        (true, stage) => format!("{}, branch, no PR", record_stage(stage)),
        // A fixed PR read alone looks closed; it is the failed one, passing again and still open.
        (false, RecordStage::Fixed) => "fixed (failed before, open)".to_string(),
        (false, stage) => record_stage(stage).to_string(),
    }
}

// A branch is not an open PR: each counts apart on its step.
fn counted_as(key: &str, one: &Record) -> bool {
    match key {
        "prs" => one.kind == RecordKind::Pr && !one.is_branch(),
        "branches" => one.is_branch(),
        "issues" => one.kind == RecordKind::Issue,
        _ => one.kind == RecordKind::Pending,
    }
}

// Branches with no pull request yet are counted apart, so an open PR is one that has its link.
fn counted(all: &[&Record], heading: &str, told: &mut Told) -> String {
    let open = |of: &[&&Record]| of.iter().filter(|one| one.stage.open()).count();
    let (branches, rest): (Vec<&&Record>, Vec<&&Record>) =
        all.iter().partition(|one| one.is_branch());
    let prs = format!("{heading}, {} open of {}", open(&rest), rest.len());
    if branches.is_empty() {
        return format!("\n\n{prs}:");
    }
    told.whole
        .insert("branches_open".into(), json!(open(&branches)));
    let apart = format!(
        "branches with no pull request yet, {} open of {}",
        open(&branches),
        branches.len()
    );
    match rest.is_empty() {
        true => format!("\n\n{heading}: {apart}:"),
        false => format!("\n\n{prs}; {apart}:"),
    }
}

fn kind_word(kind: RecordKind) -> &'static str {
    match kind {
        RecordKind::Pr => "pr",
        RecordKind::Issue => "issue",
        RecordKind::Pending => "pending",
    }
}

// A failed PR is the first thing to look at; what is merged or set aside goes last.
fn record_rank(stage: RecordStage) -> u8 {
    match stage {
        RecordStage::Failed => 0,
        RecordStage::Open => 1,
        RecordStage::Fixed => 2,
        RecordStage::Solved => 3,
        RecordStage::Merged => 4,
        RecordStage::Discarded => 5,
    }
}

#[derive(Clone, Copy)]
struct Shown {
    done: bool,
    discarded: bool,
    closed_records: usize,
    linked: usize,
    open_steps: usize,
    open_records: usize,
    open_parts: usize,
    closed_parts: bool,
    every_step: bool,
    latest_note: bool,
    digest_up_to: usize,
    why: bool,
    part_next: bool,
    part_state_up_to: usize,
    // The budget of a full read, so what it leaves out says how to bring more; none on an index.
    budget: Option<usize>,
    // The key notes of its parts the mother names, before the rest are counted.
    part_keys: usize,
}

const EVERYTHING: Shown = Shown {
    done: true,
    discarded: true,
    closed_records: usize::MAX,
    linked: usize::MAX,
    open_steps: usize::MAX,
    open_records: usize::MAX,
    open_parts: usize::MAX,
    closed_parts: true,
    every_step: true,
    latest_note: true,
    digest_up_to: super::task_reading::DIGEST_SHOWN_UP_TO,
    why: true,
    part_next: true,
    part_state_up_to: PART_STATE_UP_TO,
    budget: None,
    part_keys: usize::MAX,
};

// Where what a read leaves out is listed: the full read on an index, more `chars` on a full one.
fn listed_by(shown: Shown, them: &str) -> String {
    match shown.budget {
        None => format!("`full: true` lists {them}"),
        Some(at) if at < ASKED_AT_MOST => {
            format!("`full: true` with `chars` up to {ASKED_AT_MOST} lists more")
        }
        Some(_) => "past what one read holds".into(),
    }
}

// Cut in this order until the index fits: done steps, discarded ones, closed records, the latest
// note, the digest down to its first part, linked PRs, the parts' next steps, their states down to
// a shorter line and then to `(old)` alone, open parts with no alert, open steps, open records.
fn narrower(shown: Shown) -> Option<Shown> {
    match shown {
        Shown { done: true, .. } => Some(Shown {
            done: false,
            ..shown
        }),
        Shown {
            discarded: true, ..
        } => Some(Shown {
            discarded: false,
            ..shown
        }),
        Shown { closed_records, .. } if closed_records > 0 => Some(Shown {
            closed_records: 0,
            ..shown
        }),
        Shown {
            latest_note: true, ..
        } => Some(Shown {
            latest_note: false,
            ..shown
        }),
        Shown { digest_up_to, .. } if digest_up_to > DIGEST_IN_INDEX => Some(Shown {
            digest_up_to: DIGEST_IN_INDEX,
            ..shown
        }),
        Shown { linked, .. } if linked > LINKED_AT_LEAST => Some(Shown {
            linked: LINKED_AT_LEAST,
            ..shown
        }),
        Shown {
            part_next: true, ..
        } => Some(Shown {
            part_next: false,
            ..shown
        }),
        Shown {
            part_state_up_to, ..
        } if part_state_up_to > PART_STATE_NARROW => Some(Shown {
            part_state_up_to: PART_STATE_NARROW,
            ..shown
        }),
        Shown {
            part_state_up_to, ..
        } if part_state_up_to > 0 => Some(Shown {
            part_state_up_to: 0,
            ..shown
        }),
        // The key notes of its parts go narrower before the quiet parts do.
        Shown { part_keys, .. } if part_keys > PART_KEYS_NARROW => Some(Shown {
            part_keys: PART_KEYS_NARROW,
            ..shown
        }),
        Shown { part_keys, .. } if part_keys > 0 => Some(Shown {
            part_keys: 0,
            ..shown
        }),
        Shown { open_parts, .. } if open_parts > 0 => Some(Shown {
            open_parts: open_parts.min(OPEN_STEPS_SHOWN).saturating_sub(5),
            ..shown
        }),
        Shown { open_steps, .. } if open_steps > OPEN_STEPS_AT_LEAST => Some(Shown {
            open_steps: open_steps
                .min(OPEN_STEPS_SHOWN)
                .saturating_sub(5)
                .max(OPEN_STEPS_AT_LEAST),
            ..shown
        }),
        Shown { open_records, .. } if open_records > OPEN_RECORDS_AT_LEAST => Some(Shown {
            open_records: open_records
                .min(OPEN_RECORDS_SHOWN)
                .saturating_sub(5)
                .max(OPEN_RECORDS_AT_LEAST),
            ..shown
        }),
        _ => None,
    }
}

#[derive(Clone)]
struct Told {
    text: String,
    whole: Map<String, Value>,
}

impl Told {
    fn new() -> Self {
        Self {
            text: String::new(),
            whole: Map::new(),
        }
    }

    fn size(&self) -> usize {
        self.text.chars().count().max(
            Value::Object(self.whole.clone())
                .to_string()
                .chars()
                .count(),
        )
    }
}

impl Reading<'_> {
    fn wants(&self, key: &str) -> bool {
        self.asked.is_empty() || self.asked.iter().any(|one| one == key)
    }

    fn named(&self, key: &str) -> bool {
        self.asked.iter().any(|one| one == key)
    }

    fn who(&self, by: &tisty_core::DeviceId, via: Option<&str>) -> Option<String> {
        whose(self.state, by, via, self.store.device())
    }

    fn page_body(&self) -> Option<(String, String)> {
        let owner = tisty_core::task_docs::owner(self.state, self.task.id);
        let kept = tisty_core::task_docs::of(self.state, owner)?;
        let body = tisty_core::docs::read(&self.paths.docs(), &kept.file).ok()?;
        Some((kept.file.clone(), body))
    }

    // A step handed on leaves its notes and records here, still naming it: they read as the task's.
    fn on_a_step(
        &self,
        step: Option<tisty_core::model::StepId>,
    ) -> Option<tisty_core::model::StepId> {
        step.filter(|one| self.task.step(*one).is_some())
    }

    fn notes_on(&self, step: Option<tisty_core::model::StepId>) -> Vec<&LogEntry> {
        self.task
            .journal()
            .filter(|one| self.on_a_step(one.step) == step)
            .collect()
    }

    /// `steps` names the step each note is on, where notes of several steps read together.
    fn notes_window<'n>(
        &self,
        notes: &[&'n LogEntry],
        widened: Option<Asked>,
        after: Option<jiff::Timestamp>,
        steps: bool,
    ) -> Window<'n> {
        let refs = Refs::of(self.task);
        window(notes, widened, after, kept_here, |one| Label {
            by: one
                .by
                .as_ref()
                .and_then(|by| self.who(by, one.via.as_deref())),
            step: self
                .on_a_step(one.step)
                .filter(|_| steps)
                .map(|step| refs.of_id(step)),
            key: self.task.important(one.id).is_some(),
        })
    }

    /// The notes' weights the index tells, so a reader picks `notes: 0` or `full` knowing the cost.
    fn foot(&self) -> (String, Value) {
        let on_task = self.notes_on(None);
        let all: Vec<&LogEntry> = self.task.journal().collect();
        let on_steps = all.len() - on_task.len();
        let chars = weight(&all);
        let notes = match (on_task.len(), on_steps) {
            (0, 0) => "It has no notes yet.".to_string(),
            (task, 0) => format!("Its notes: {task} on the task, {chars} characters"),
            (0, steps) => format!("Its notes: {steps} on its steps, {chars} characters"),
            (task, steps) => {
                format!(
                    "Its notes: {task} on the task and {steps} on its steps, {chars} characters"
                )
            }
        };
        let notes = match all.is_empty() {
            true => notes,
            false => format!(
                "{notes}; `notes: 0` brings them whole up to {}, past that one line each.",
                super::WHOLE_UP_TO
            ),
        };
        let said = format!(
            "{INDEX_FOOT} {notes} `full: true` adds each step's page and the trail, in {} \
             characters unless `chars` asks up to {ASKED_AT_MOST}.",
            super::WHOLE_UP_TO
        );
        let weights = json!({ "notes": on_task.len(), "on_steps": on_steps, "notes_chars": chars });
        (said, weights)
    }

    fn open_records(&self, step: &Step, which: impl Fn(&Record) -> bool) -> usize {
        self.task
            .records
            .iter()
            .filter(|one| one.step == Some(step.id) && which(one) && one.stage.open())
            .count()
    }

    fn step_line(&self, refs: &Refs, step: &Step) -> (String, Value) {
        let stage = self.task.stage_of(step);
        let mut kept =
            json!({ "ref": refs.of_id(step.id), "text": step.text, "stage": step_stage(stage) });
        let mut told = format!(
            "\n- {} [{}] {}",
            refs.of_id(step.id),
            step_stage(stage),
            step.text
        );
        if let Some(dropped) = &step.dropped {
            let why = kept_here(&dropped.why);
            told.push_str(&format!(" — discarded: {why}"));
            kept["why"] = json!(why);
        }
        if step.done && step.by_agent {
            kept["by_agent"] = json!(true);
            told.push_str(" (ticked by an agent)");
        }
        if self.task.important(step.id).is_some() {
            kept["important"] = json!(true);
            told.push_str(" (important)");
        }
        let corrected = self.step_corrected(step.id);
        if !corrected.is_empty() {
            told.push_str(&format!(" ({})", corrected.join(", ")));
            kept["corrected"] = json!(corrected);
        }
        if step.open() {
            self.step_pr_marks(step, &mut told, &mut kept);
        }
        let mut counts = Vec::new();
        for (key, word) in [
            ("prs", "open PR(s)"),
            ("branches", "branch(es) with no PR"),
            ("issues", "open issue(s)"),
            ("pending", "pending item(s)"),
        ] {
            let open = self.open_records(step, |one| counted_as(key, one));
            if open > 0 {
                kept[key] = json!(open);
                counts.push(format!("{open} {word}"));
            }
        }
        let on_it = self.notes_on(Some(step.id));
        let notes = on_it.len();
        if notes > 0 {
            kept["notes"] = json!(notes);
            counts.push(format!("{notes} note(s)"));
        }
        let key = on_it
            .iter()
            .filter(|one| self.task.important(one.id).is_some())
            .count();
        if key > 0 {
            kept["key"] = json!(key);
            counts.push(format!("{key} key"));
        }
        if step.paged {
            kept["page"] = json!(true);
        }
        if !counts.is_empty() {
            told.push_str(&format!("; {}", counts.join(", ")));
        }
        (told, kept)
    }

    // An open step whose PRs all closed, or whose words name a PR no record holds, says so: what
    // it asks may be done already, or its PR is missing from the task.
    fn step_pr_marks(&self, step: &Step, told: &mut String, kept: &mut Value) {
        let prs: Vec<&Record> = self
            .task
            .records
            .iter()
            .filter(|one| one.step == Some(step.id) && one.kind == RecordKind::Pr)
            .filter(|one| !one.is_branch())
            .collect();
        if !prs.is_empty() && prs.iter().all(|one| !one.stage.open()) {
            let all = |stage: RecordStage| prs.iter().all(|one| one.stage == stage);
            let (word, said) = match (all(RecordStage::Merged), all(RecordStage::Discarded)) {
                (true, _) => ("merged", "its PR merged"),
                (_, true) => ("discarded", "its PR discarded"),
                _ => ("closed", "its PRs merged or discarded"),
            };
            told.push_str(&format!(" ({said})"));
            kept["prs_closed"] = json!(word);
        }
        let held: Vec<u64> = self
            .task
            .records
            .iter()
            .filter(|one| one.kind == RecordKind::Pr)
            .filter_map(|one| {
                one.url
                    .as_deref()
                    .and_then(tisty_core::record_link::pull_number)
            })
            .collect();
        let unrecorded: Vec<u64> = tisty_core::record_link::pulls_named(&step.text)
            .into_iter()
            .filter(|number| !held.contains(number))
            .collect();
        if !unrecorded.is_empty() {
            let named: Vec<String> = unrecorded.iter().map(|one| format!("PR #{one}")).collect();
            told.push_str(&format!(
                " (names {} with no record: file it with `task_note` `record` on this step)",
                named.join(", ")
            ));
            kept["unrecorded_prs"] = json!(unrecorded);
        }
    }

    fn record_line(&self, refs: &Refs, record: &Record, why: bool) -> (String, Value) {
        let mut kept = json!({
            "ref": refs.of_id(record.id),
            "title": record.title,
            "stage": record_stage(record.stage),
        });
        if record.kind == RecordKind::Pending {
            kept["kind"] = json!("pending");
        }
        if record.is_branch() {
            kept["published"] = json!("branch");
        }
        let step = self.on_a_step(record.step).map(|one| refs.of_id(one));
        if let Some(step) = &step {
            kept["step"] = json!(step);
        }
        for (key, one) in [
            ("url", &record.url),
            ("repo", &record.repo),
            ("branch", &record.branch),
        ] {
            if let Some(one) = one {
                kept[key] = json!(one);
            }
        }
        let shown_why = record.why.as_deref().filter(|_| why).map(kept_here);
        if let Some(said) = &shown_why {
            kept["why"] = json!(said);
        }
        if self.task.important(record.id).is_some() {
            kept["important"] = json!(true);
        }
        let mut told = format!(
            "\n- {} [{}] {}",
            refs.of_id(record.id),
            record_label(record),
            record.title
        );
        match (&record.url, &record.branch) {
            (Some(url), _) => told.push_str(&format!(" — {url}")),
            (None, Some(branch)) if record.kind == RecordKind::Pr => {
                told.push_str(&format!(" — branch `{branch}`"));
            }
            _ => {}
        }
        if let Some(step) = &step {
            told.push_str(&format!(" (step {step})"));
        }
        if let Some(said) = &shown_why {
            told.push_str(&format!(": {said}"));
        }
        if self.task.important(record.id).is_some() {
            told.push_str(" (important)");
        }
        (told, kept)
    }

    fn record_detail(&self, refs: &Refs, record: &Record) -> (String, Value) {
        let (mut told, mut kept) = self.record_line(refs, record, true);
        kept["kind"] = json!(kind_word(record.kind));
        kept["at"] = json!(when(record.at));
        if let Some(commit) = &record.commit {
            kept["commit"] = json!(commit);
            told.push_str(&format!("\n  commit {commit}"));
        }
        if let Some(repo) = &record.repo {
            told.push_str(&format!("\n  repo {repo}"));
        }
        if let Some(branch) = &record.branch {
            told.push_str(&format!("\n  branch {branch}"));
        }
        let by = self.who(&record.by, record.via.as_deref());
        if let Some(by) = &by {
            kept["by"] = json!(by);
        }
        told.push_str(&format!(
            "\n  {} {}{}",
            kind_word(record.kind),
            when(record.at),
            by.map(|by| format!(", by {by}")).unwrap_or_default()
        ));
        (told, kept)
    }

    fn records_of(&self, kind: impl Fn(RecordKind) -> bool) -> Vec<&Record> {
        let mut all: Vec<&Record> = self
            .task
            .records
            .iter()
            .filter(|one| kind(one.kind))
            .collect();
        all.sort_by_key(|one| (record_rank(one.stage), one.at));
        all
    }

    fn important(&self, refs: &Refs) -> Vec<(String, Value)> {
        let mut marks: Vec<_> = self.task.marks.iter().collect();
        marks.sort_by_key(|(_, marked)| std::cmp::Reverse(marked.at));
        marks
            .into_iter()
            .filter_map(|(target, marked)| {
                let by = self.who(&marked.by, marked.via.as_deref());
                if let Some(note) = super::layer_refs::note(self.task, &target.to_string()) {
                    let (said, kept) = keys::key_note(self.task, note, marked, by);
                    return Some((format!("\n- {said}"), kept));
                }
                let named = match refs.find(self.task, &refs.of_id(*target))? {
                    Held::Step(one) => one.text.clone(),
                    Held::Record(one) => one.title.clone(),
                    Held::Note(_) => return None,
                };
                let mut kept =
                    json!({ "ref": refs.of_id(*target), "text": named, "at": when(marked.at) });
                if let Some(by) = &by {
                    kept["by"] = json!(by);
                }
                let told = format!(
                    "\n- {} {named} ({}{})",
                    refs.of_id(*target),
                    when(marked.at),
                    by.map(|by| format!(", by {by}")).unwrap_or_default()
                );
                Some((told, kept))
            })
            .collect()
    }

    fn steps_part(&self, refs: &Refs, shown: Shown, told: &mut Told) -> usize {
        let count = self.task.step_count();
        let mut left = Map::new();
        let mut lines = Vec::new();
        let mut text = String::new();
        let mut open_shown = 0;
        let mut open_left = 0;
        for step in &self.task.steps {
            let stage = self.task.stage_of(step);
            let listed = match stage {
                StepStage::Done => shown.done,
                StepStage::Discarded => shown.discarded,
                _ if open_shown < shown.open_steps => {
                    open_shown += 1;
                    true
                }
                _ => {
                    open_left += 1;
                    false
                }
            };
            if listed {
                let (said, kept) = self.step_line(refs, step);
                text.push_str(&said);
                lines.push(kept);
            }
        }
        let done_left = if shown.done { 0 } else { count.done };
        let discarded_left = if shown.discarded { 0 } else { count.discarded };
        for (key, n) in [
            ("done", done_left),
            ("discarded", discarded_left),
            ("open", open_left),
        ] {
            if n > 0 {
                left.insert(key.into(), json!(n));
            }
        }
        let discarded = match count.discarded {
            0 => String::new(),
            n => format!(", {n} discarded"),
        };
        told.text.push_str(&format!(
            "\n\nSteps, {} of {} done{discarded}; `ref` opens one:",
            count.done, count.all
        ));
        told.text.push_str(&text);
        if !left.is_empty() {
            let named: Vec<String> = left.iter().map(|(key, n)| format!("{n} {key}")).collect();
            told.text.push_str(&format!(
                "\n({} not listed here; {}.)",
                named.join(", "),
                listed_by(shown, "every step")
            ));
            told.whole.insert("steps_left".into(), Value::Object(left));
        }
        told.whole.insert("steps".into(), json!(lines));
        open_shown
    }

    fn records_part(
        &self,
        refs: &Refs,
        shown: Shown,
        told: &mut Told,
        key: &str,
        heading: &str,
        kind: impl Fn(RecordKind) -> bool,
    ) {
        let all = self.records_of(kind);
        if all.is_empty() {
            return;
        }
        let mut lines = Vec::new();
        let mut text = counted(&all, heading, told);
        let mut closed_left = 0;
        let mut open_left = 0;
        let mut open_shown = 0;
        let mut closed_shown = 0;
        let mut git = git_label::Reader::new(self.paths);
        let mut git_read = false;
        for record in &all {
            if !record.stage.open() {
                if closed_shown >= shown.closed_records {
                    closed_left += 1;
                    continue;
                }
                closed_shown += 1;
            }
            if record.stage.open() {
                if open_shown >= shown.open_records {
                    open_left += 1;
                    continue;
                }
                open_shown += 1;
            }
            let (mut said, mut kept) = self.record_line(refs, record, shown.why);
            git_read |= git.on_line(record, &mut said, &mut kept);
            text.push_str(&said);
            lines.push(kept);
        }
        if git_read {
            text.push_str(&format!("\n(Git labels read {}.)", git_label::AS_OF));
        }
        if closed_left > 0 {
            text.push_str(&format!(
                "\n({closed_left} merged, solved or discarded not listed; {}.)",
                listed_by(shown, "them")
            ));
            told.whole
                .insert(format!("{key}_closed"), json!(closed_left));
        }
        if open_left > 0 {
            text.push_str(&format!(
                "\n({open_left} more open not listed; {}.)",
                listed_by(shown, "them")
            ));
            told.whole
                .insert(format!("{key}_open_left"), json!(open_left));
        }
        told.text.push_str(&text);
        told.whole.insert(key.into(), json!(lines));
    }

    fn linked_part(&self, shown: Shown, told: &mut Told) {
        let linked = tisty_core::record_link::linked_prs_beside_parts(self.state, self.task);
        if linked.is_empty() {
            return;
        }
        let recorded = self
            .task
            .records
            .iter()
            .any(|one| one.kind == RecordKind::Pr && !one.is_branch());
        told.text.push_str(&match recorded {
            true => format!(
                "\nLinked in its notes, {} with no stage recorded:",
                linked.len()
            ),
            false => format!(
                "\n\nPull requests, {} linked in its notes with no stage recorded:",
                linked.len()
            ),
        });
        let listed = linked.len().min(shown.linked);
        for one in &linked[..listed] {
            told.text
                .push_str(&format!("\n- {}#{} — {}", one.repo, one.number, one.url));
        }
        if listed < linked.len() {
            let left = linked.len() - listed;
            told.text.push_str(&format!(
                "\n({left} more linked not listed; {}.)",
                listed_by(shown, "them")
            ));
            told.whole.insert("prs_linked_left".into(), json!(left));
        }
        told.text.push_str(
            "\n(`task_note` with `record` and its `url` records one, with its stage and step.)",
        );
        told.whole
            .insert("prs_linked".into(), json!(&linked[..listed]));
    }

    fn records_parts(&self, refs: &Refs, shown: Shown, told: &mut Told) {
        if self.wants("prs") {
            self.records_part(refs, shown, told, "prs", "Pull requests", |kind| {
                kind == RecordKind::Pr
            });
        }
        if self.wants("prs") {
            self.linked_part(shown, told);
        }
        if self.wants("issues") {
            self.records_part(
                refs,
                shown,
                told,
                "issues",
                "Issues and pending items",
                |kind| kind != RecordKind::Pr,
            );
        }
    }

    fn head(
        &self,
        refs: &Refs,
        widened: Option<Asked>,
        ahead: Option<InLine>,
        page: Option<&(String, String)>,
        lines: &[tisty_core::mother::PartLine],
    ) -> (Told, Told) {
        let mut top = Told::new();
        let mut bottom = Told::new();
        if let Value::Object(brief) = &self.brief {
            top.whole.extend(brief.clone());
        }
        let mut named = named_task(self.state, self.task);
        if !self.task.is_open() {
            let notice = format!(
                "{} — {}: it reads as it ended, and nothing on it changes",
                super::looking::standing(self.task),
                super::looking::how_it_ended(self.task)
            );
            named.push_str(&format!(" ({notice})"));
            top.whole.insert("notice".into(), json!(notice));
        }
        top.text.push_str(&named);
        top.text.push_str(&facts_line(&self.brief));
        if self.wants("up_next")
            && let Some(ahead) = ahead
        {
            self.up_next(refs, ahead, &mut top);
        }
        if self.wants("up_next") {
            self.ready_to_say_done(lines, ahead, &mut top);
        }

        let turned = tisty_core::mother::state_of(self.state, self.task);
        let stated = (self.wants("state") || self.wants("journal"))
            .then(|| Stated::of(self.paths, self.state, self.task, None).in_layers(turned))
            .filter(|_| turned != tisty_core::mother::StateOf::Hidden);
        // Asked for all of them, the notes are the whole journal's, those on its steps too.
        let every = matches!(widened, Some(Asked::All { .. }));
        let task_notes = match every {
            true => self.task.journal().collect(),
            false => self.notes_on(None),
        };
        let after = stated.as_ref().and_then(Stated::after);
        let notes = self.notes_window(&task_notes, widened, after, every);
        if let Some(stated) = stated.as_ref().filter(|_| self.wants("state")) {
            let mut held = Value::Object(Map::new());
            stated.structured(&mut held, &notes);
            if let Some(state) = held.get("state") {
                top.whole.insert("state".into(), state.clone());
            }
            top.text.push_str(&stated.told(&notes));
        }
        if self.wants("state")
            && self.task.is_open()
            && let Some(lead) = super::leading::lead_said(self.paths, self.task.id)
        {
            top.text.push_str(&format!("\nLed by {lead}."));
            if lead != "this session" {
                top.text
                    .push_str(&format!(" {}", super::leading::LED_ELSEWHERE));
            }
            top.whole.insert("lead".into(), json!(lead));
        }
        if self.wants("state") {
            self.parts_closed(lines, &mut top);
        }
        if self.wants("state") {
            self.turns(&mut top);
        }
        if self.wants("description") {
            if let Some(body) = self.task.description.as_deref() {
                let (shown, cut) = match self.named("description") {
                    true => (body.to_string(), false),
                    false => clipped(body, DESCRIPTION_SHOWN_UP_TO),
                };
                top.whole.insert("description".into(), json!(shown));
                top.text.push_str(&format!("\n\n{shown}"));
                if cut {
                    top.whole.insert("description_cut".into(), json!(true));
                    top.text.push_str(
                        "\n(cut; `fields: [\"description\"]` brings the description whole)",
                    );
                }
            }
            if let Some(ready) = page.and_then(|(_, body)| tisty_core::task_docs::ready_when(body))
            {
                let (shown, cut) = match self.named("description") {
                    true => (ready, false),
                    false => clipped(&ready, DONE_WHEN_SHOWN_UP_TO),
                };
                top.text.push_str(&format!("\n\nReady when:\n{shown}"));
                top.whole.insert("done_when".into(), json!(shown));
                if cut {
                    top.whole.insert("done_when_cut".into(), json!(true));
                    top.text
                        .push_str("\n(cut; `fields: [\"description\"]` brings it whole)");
                }
            }
        }
        if self.wants("state") {
            self.finished(refs, &notes, &mut top);
        }
        if self.wants("important") {
            let mut important = self.important(refs);
            let marked = important.len();
            important.truncate(IMPORTANT_SHOWN);
            if marked > IMPORTANT_SHOWN {
                bottom
                    .whole
                    .insert("important_left".into(), json!(marked - IMPORTANT_SHOWN));
            }
            if !important.is_empty() {
                bottom.text.push_str("\n\nMarked important:");
                for (said, _) in &important {
                    bottom.text.push_str(said);
                }
                if important.iter().any(|(_, kept)| kept.get("note").is_some()) {
                    bottom
                        .text
                        .push_str("\n(`ref` with a note's id opens it whole.)");
                }
                bottom.whole.insert(
                    "important".into(),
                    json!(
                        important
                            .into_iter()
                            .map(|(_, kept)| kept)
                            .collect::<Vec<_>>()
                    ),
                );
            }
        }
        if self.wants("journal") {
            let mut held = Value::Object(Map::new());
            notes.structured(&mut held);
            notes.counted(&mut held, UNPATHED);
            if let Value::Object(held) = held {
                bottom.whole.extend(held);
            }
            bottom.text.push_str(&notes.told(UNPATHED));
        }
        if self.wants("kept") && !self.task.references().is_empty() {
            bottom.whole.insert(
                "kept".into(),
                json!(
                    self.task
                        .references()
                        .iter()
                        .map(|one| json!({ "target": one.target, "label": one.label }))
                        .collect::<Vec<_>>()
                ),
            );
        }
        (top, bottom)
    }

    // The page is opened apart, so what its assistant notes hold is told beside its name.
    /// `weighed` is what its page holds worth reading first, read once for every narrowing.
    fn document(
        &self,
        page: Option<&(String, String)>,
        weighed: Option<&tisty_core::docs::PageMarks>,
        shown: Shown,
        told: &mut Told,
    ) {
        let Some((file, body)) = page.filter(|_| self.wants("document")) else {
            return;
        };
        let mut document = json!({
            "file": file,
            "print": tisty_core::attach::printed(body.as_bytes()),
        });
        // Named, the page comes whole while a document would, and as stored, as a `doc` read
        // brings it: a body here counts as the page read whole, which a digest then writes over.
        // Past that its outline, never a cut body.
        if self.named("document") {
            let chars = body.chars().count();
            if chars <= super::WHOLE_UP_TO {
                told.text
                    .push_str(&format!("\n\nIts page, {file:?}:\n{}", body.trim_end()));
                document["body"] = json!(body);
                // The page holds its notes whole, so only the advice to compact them is told beside it.
                let notes = Notes::of(
                    file,
                    body,
                    false,
                    self.task.is_open(),
                    None,
                    (shown.digest_up_to, LATEST_NOTE_AT_MOST),
                    kept_here,
                );
                notes.structured(&mut document);
                told.text.push_str(&notes.told());
                told.whole.insert("document".into(), document);
                return;
            }
            let outline = tisty_core::docs::outlined(body);
            told.text.push_str(&format!(
                "\n\nIts page {file:?} holds {chars} characters, past the {} a read brings whole, \
                 so here are its sections: `workspace_read` with that `doc` and a `section` or \
                 `chars` brings it in parts.\n{}",
                super::WHOLE_UP_TO,
                outline
                    .iter()
                    .map(|one| serde_json::to_string(one).unwrap_or_default())
                    .collect::<Vec<_>>()
                    .join("\n")
            ));
            document["whole"] = json!(false);
            document["outline"] = json!(outline);
        } else {
            told.text
                .push_str(&keys::page_weighed(file, body, weighed, &mut document));
        }
        let digest = tisty_core::docs::read_notes_before(self.paths.data(), file)
            .filter(|slot| !slot.undone)
            .map(|slot| slot.after);
        let mut notes = Notes::of(
            file,
            body,
            true,
            self.task.is_open(),
            digest,
            (shown.digest_up_to, LATEST_NOTE_AT_MOST),
            kept_here,
        );
        if !shown.latest_note {
            notes = notes.without_latest();
        }
        notes.structured(&mut document);
        told.text.push_str(&notes.told());
        told.whole.insert("document".into(), document);
    }

    // A step by its `ref`, or a part by its id with its own step up next, so the mother says where
    // in the part to go on.
    fn ahead_named(&self, refs: &Refs, what: Ahead, why: &str) -> Option<(String, Value)> {
        Some(match what {
            Ahead::Step(id) => {
                let one = self.task.step(id)?;
                let mut kept = json!({ "ref": refs.of_id(id), "text": one.text, "why": why });
                let mut said = format!("{} {:?}", refs.of_id(id), one.text);
                if one.done || one.said {
                    said.push_str(TICKED);
                    kept["ticked"] = json!(true);
                }
                (said, kept)
            }
            Ahead::Part(id) => {
                let part = self.state.tasks.get(&id)?;
                let mut kept = json!({ "part": id.to_string(), "text": part.title, "why": why });
                let mut said = format!("part {id} {:?}", part.title);
                if let Some(step) = tisty_core::up_next::up_next_step(self.state, part) {
                    let at = Refs::of(part).of_id(step.id);
                    said.push_str(&format!(" → step {at} {:?}", step.text));
                    kept["step"] = json!({ "ref": at, "text": step.text });
                    if step.done || step.said {
                        said.push_str(TICKED);
                        kept["step"]["ticked"] = json!(true);
                    }
                }
                (said, kept)
            }
        })
    }

    fn up_next(&self, refs: &Refs, ahead: InLine, told: &mut Told) {
        let mut why = ahead.why.said().to_string();
        let Some((said, mut kept)) = self.ahead_named(refs, ahead.what, &why) else {
            return;
        };
        // The alert names its record, read where it is held: «open issue #N», or its `ref`.
        if let Some((holder, record)) = tisty_core::up_next::raised_by(self.state, self.task, ahead)
        {
            let at = match holder.id == self.task.id {
                true => refs.of_id(record.id),
                false => Refs::of(holder).of_id(record.id),
            };
            let number = record
                .url
                .as_deref()
                .and_then(tisty_core::record_link::read)
                .and_then(|link| link.number);
            let (title, _) = clipped(record.title.trim(), RAISED_TITLE_SHOWN_UP_TO);
            why.push_str(&match number {
                Some(number) => format!(" #{number} {title:?}"),
                None => format!(" {at} {title:?}"),
            });
            if record.step.is_none_or(|step| holder.step(step).is_none()) {
                why.push_str(", on no step of it");
            }
            kept["raised_by"] = json!({ "ref": at, "title": record.title, "number": number });
        }
        let after = match ahead.why {
            tisty_core::up_next::Why::SayDone => {
                ": every step of it is ticked and nothing is left on it; say it done with \
                 `task_resolve`"
            }
            _ => "",
        };
        told.text
            .push_str(&format!("\n\nUp next: {said} ({why}){after}"));
        told.whole.insert("up_next".into(), kept);
        self.last_worked(refs, told);
    }

    // Only when what moved last is not what is up next, so the two never read as one answer.
    fn last_worked(&self, refs: &Refs, told: &mut Told) {
        let Some((one, at)) = tisty_core::up_next::last_worked(self.state, self.task) else {
            return;
        };
        let Some((said, mut kept)) = self.ahead_named(refs, one.what, one.why.said()) else {
            return;
        };
        let at = when(at);
        told.text
            .push_str(&format!("\nLast worked: {said} (moved {at})"));
        kept["at"] = json!(at);
        told.whole.insert("last_worked".into(), kept);
    }

    /// The index narrowed until it fits `at_most`.
    fn index(&self, refs: &Refs, widened: Option<Asked>, first: Shown, at_most: usize) -> Told {
        let ahead = tisty_core::up_next::up_next(self.state, self.task);
        let page = self.page_body();
        let part_keys = match self.wants("important") {
            true => self.parts_key_notes(),
            false => Vec::new(),
        };
        let weighed = page
            .as_ref()
            .filter(|_| self.wants("document"))
            .map(|(_, body)| tisty_core::docs::page_marks(body));
        let lines = tisty_core::mother::part_lines(self.state, self.task.id);
        let (top, bottom) = self.head(refs, widened, ahead, page.as_ref(), &lines);
        let named_part = ahead.and_then(|one| match one.what {
            Ahead::Part(id) => Some(id),
            Ahead::Step(_) => None,
        });
        // Each part's trail is read once: for the mother's line and for its own.
        let (mut corrected, fixed) = match self.wants("corrections") || self.wants("parts") {
            true => self.corrections(&lines),
            false => (Told::new(), Default::default()),
        };
        if !self.wants("corrections") {
            corrected = Told::new();
        }
        let more = match self.wants("parts") {
            true => self.parts_more(&lines, &fixed, named_part, first.open_parts),
            false => Default::default(),
        };
        let mut shown = first;
        loop {
            let mut told = top.clone();
            let steps_listed = self.task.is_open() || shown.every_step || self.named("steps");
            let open_steps =
                match self.wants("steps") && steps_listed && !self.task.steps.is_empty() {
                    true => self.steps_part(refs, shown, &mut told),
                    false => 0,
                };
            told.text.push_str(&corrected.text);
            told.whole.extend(corrected.whole.clone());
            if self.wants("parts") {
                // The parts share the room the steps leave, and narrowing them narrows it too.
                let room = match shown.open_steps {
                    usize::MAX => usize::MAX,
                    _ => OPEN_STEPS_SHOWN.saturating_sub(open_steps),
                }
                .min(shown.open_parts);
                let parts_shown = Shown {
                    closed_parts: shown.closed_parts || self.named("parts"),
                    ..shown
                };
                self.parts(&lines, &more, named_part, parts_shown, room, &mut told);
            }
            if self.wants("important") {
                self.parts_key_part(&part_keys, shown, &mut told);
            }
            self.records_parts(refs, shown, &mut told);
            told.text.push_str(&bottom.text);
            told.whole.extend(bottom.whole.clone());
            self.document(page.as_ref(), weighed.as_ref(), shown, &mut told);
            match narrower(shown) {
                Some(next) if told.size() > at_most => shown = next,
                _ => return told,
            }
        }
    }

    /// `noted` is whether its notes come with it; a full read asked for every note already holds them.
    fn step_detail(&self, refs: &Refs, step: &Step, widened: Option<Asked>, noted: bool) -> Told {
        let mut told = Told::new();
        let (line, mut kept) = self.step_line(refs, step);
        told.text
            .push_str(line.trim_start_matches('\n').trim_start_matches("- "));
        if let Some(dropped) = &step.dropped {
            let by = self.who(&dropped.by, dropped.via.as_deref());
            kept["discarded"] = json!(when(dropped.at));
            if let Some(by) = by {
                kept["discarded_by"] = json!(by);
            }
        }
        let held = self.state.step_page(self.task.id, step.id);
        if held.is_none()
            && self.task.is_open()
            && let Some(file) =
                tisty_core::step_pages::step_page_named(self.state, self.task.id, step.id)
        {
            told.text.push_str(&format!(
                "\n\nIt has no page yet: `doc_edit` (`mode: \"append\"`) with `doc` {file:?} makes it."
            ));
            kept["page"] = json!({ "file": file, "made": false });
        }
        if let Some(page) = held
            && let Ok(body) = tisty_core::docs::read(&self.paths.docs(), &page.file)
        {
            let print = tisty_core::attach::printed(body.as_bytes());
            match body.chars().count() > STEP_PAGE_WHOLE_UP_TO {
                false => {
                    kept["page"] = json!({ "file": page.file, "body": body, "print": print });
                    told.text
                        .push_str(&format!("\n\nIts page:\n{}", body.trim_end()));
                }
                true => {
                    let outline = tisty_core::docs::outlined(&body);
                    told.text.push_str(&format!(
                        "\n\nIts page holds {} characters, so here are its sections rather than \
                         the whole of it: `workspace_read` with `doc` {:?} and a `section` brings one.\n{}",
                        body.chars().count(),
                        page.file,
                        outline
                            .iter()
                            .map(|one| serde_json::to_string(one).unwrap_or_default())
                            .collect::<Vec<_>>()
                            .join("\n")
                    ));
                    kept["page"] = json!({ "file": page.file, "whole": false, "outline": outline, "print": print });
                }
            }
        }
        let records: Vec<&Record> = self
            .records_of(|_| true)
            .into_iter()
            .filter(|one| one.step == Some(step.id))
            .collect();
        if !records.is_empty() {
            told.text.push_str("\n\nIts records:");
            let mut lines = Vec::new();
            for record in records {
                let (said, one) = self.record_detail(refs, record);
                told.text.push_str(&said);
                lines.push(one);
            }
            kept["records"] = json!(lines);
        }
        let notes = self.notes_on(Some(step.id));
        if noted {
            let window = self.notes_window(&notes, widened, None, false);
            let mut held = Value::Object(Map::new());
            window.structured(&mut held);
            window.counted(&mut held, UNPATHED);
            if let Value::Object(held) = held {
                for (key, one) in held {
                    kept[key] = one;
                }
            }
            told.text.push_str(&window.told(UNPATHED));
        } else if !notes.is_empty() {
            told.text
                .push_str("\n\nIts notes read above, among every note of the task.");
        }
        if let Value::Object(kept) = kept {
            told.whole = kept;
        }
        told
    }

    // Only a step read by its `ref`: a full read already brings the task's whole trail.
    fn step_trail(&self, step: &Step, told: &mut Told) -> Result<(), Refused> {
        let log = self.log_read()?;
        let kept = Kept::under_its_page(step.id);
        let trail = Trail::kept(self.state, log, self.task, self.store.device(), 0, kept);
        if trail.pages.is_empty() {
            return Ok(());
        }
        let mut held = Value::Object(Map::new());
        trail.put(&mut held);
        if let Value::Object(held) = held {
            told.whole.extend(held);
        }
        told.text.push_str(&trail.told());
        Ok(())
    }

    /// One journal note, whole, however long it is: the index cuts notes, and this is the way
    /// back to one without bringing every later note along.
    fn note_read(&self, refs: &Refs, note: &LogEntry) -> Told {
        let body = kept_here(&note.body);
        let mut told = Told::new();
        let mut kept = json!({
            "note": note.id.to_string(),
            "at": when(note.at),
            "body": body,
        });
        let mut about = vec![when(note.at)];
        if let Some(by) = note
            .by
            .as_ref()
            .and_then(|by| self.who(by, note.via.as_deref()))
        {
            about.push(format!("by {by}"));
            kept["by"] = json!(by);
        }
        if let Some(step) = self.on_a_step(note.step) {
            about.push(format!("on step {}", refs.of_id(step)));
            kept["step"] = json!(refs.of_id(step));
        }
        if let Some(old) = note.replaces {
            about.push(format!("replaces note {old}"));
            kept["replaces"] = json!(old.to_string());
        }
        if self.task.replaced().contains(&note.id) {
            about.push("replaced since".into());
            kept["replaced"] = json!(true);
        }
        told.text.push_str(&format!(
            "note {} ({}):\n{}",
            note.id,
            about.join(", "),
            body
        ));
        if body != note.body {
            told.text.push_str(&format!("\n\n{UNPATHED}"));
            kept["unpathed"] = json!(UNPATHED);
        }
        if let Value::Object(kept) = kept {
            told.whole = kept;
        }
        told
    }

    fn record_read(&self, refs: &Refs, record: &Record) -> Told {
        let (mut said, mut kept) = self.record_detail(refs, record);
        if git_label::Reader::new(self.paths).on_line(record, &mut said, &mut kept) {
            said.push_str(&format!(" ({})", git_label::AS_OF));
        }
        let mut told = Told::new();
        told.text
            .push_str(said.trim_start_matches('\n').trim_start_matches("- "));
        if let Value::Object(kept) = kept {
            told.whole = kept;
        }
        told
    }
}

fn index_shown(task: &Task) -> Shown {
    let finished = !task.is_open();
    Shown {
        open_steps: OPEN_STEPS_SHOWN,
        open_records: OPEN_RECORDS_SHOWN,
        open_parts: OPEN_STEPS_SHOWN,
        closed_parts: finished,
        every_step: false,
        closed_records: match finished {
            true => CLOSED_RECORDS_WHEN_FINISHED,
            false => usize::MAX,
        },
        linked: LINKED_SHOWN,
        why: false,
        part_keys: PART_KEYS_SHOWN,
        ..EVERYTHING
    }
}

pub(super) enum Wanted<'s> {
    Index,
    Full,
    Ref(&'s str),
}

pub(super) fn read(
    reading: &Reading,
    args: &Value,
    asked: Wanted,
) -> Result<(String, Value), Refused> {
    let refs = Refs::of(reading.task);
    let widened = widened(args)?;
    let told = match asked {
        // Who picked `fields` already reads the index: the foot comes only when asked, as `said`.
        Wanted::Index if !footed(reading.asked) => {
            reading.index(&refs, widened, index_shown(reading.task), INDEX_AT_MOST)
        }
        Wanted::Index => {
            let (foot, weights) = reading.foot();
            // The foot rides in both forms, the weights in the structured one: the room is what is left.
            let room = INDEX_AT_MOST
                .saturating_sub(foot.chars().count() + weights.to_string().chars().count() + 24);
            let mut told = reading.index(&refs, widened, index_shown(reading.task), room);
            told.text.push_str(&format!("\n\n{foot}"));
            told.whole.insert("said".into(), json!(foot));
            told.whole.insert("weights".into(), weights);
            told
        }
        Wanted::Full => full::full(reading, &refs, widened, budget(args))?,
        Wanted::Ref(said) => {
            let mut told = match refs.find(reading.task, said) {
                Some(Held::Step(step)) => {
                    let mut told = reading.step_detail(&refs, step, widened, true);
                    reading.step_trail(step, &mut told)?;
                    told
                }
                Some(Held::Record(record)) => reading.record_read(&refs, record),
                Some(Held::Note(one)) => reading.note_read(&refs, one),
                None if let Some(one) = super::layer_refs::note(reading.task, said) => {
                    reading.note_read(&refs, one)
                }
                None if let Some(part) = part_holding(reading, said) => {
                    return Err(Refused::Tool(format!(
                        "{said:?} is on its part {}: `workspace_read` with that part's id and \
                         this `ref` opens it.",
                        named_task(reading.state, part)
                    )));
                }
                None => {
                    let said = super::quoting::clip(said);
                    return Err(Refused::Tool(format!(
                        "no step, record or note of {} goes by the ref {said:?}; its index lists \
                         each step and record with its `ref`, and each note with its id.",
                        named_task(reading.state, reading.task)
                    )));
                }
            };
            told.text = format!(
                "On {}: {}",
                named_task(reading.state, reading.task),
                told.text
            );
            told.whole
                .insert("id".into(), json!(reading.task.id.to_string()));
            told
        }
    };
    Ok((told.text, Value::Object(told.whole)))
}

fn part_holding<'a>(reading: &Reading<'a>, said: &str) -> Option<&'a Task> {
    tisty_core::mother::parts_of(reading.state, reading.task.id)
        .into_iter()
        .find(|part| {
            Refs::of(part).find(part, said).is_some()
                || super::layer_refs::note(part, said).is_some()
        })
}

fn footed(asked: &[String]) -> bool {
    asked.is_empty() || asked.iter().any(|one| one == "said")
}

#[cfg(test)]
#[path = "layered_reading_test.rs"]
mod tests;
