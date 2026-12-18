//! The records of a task kept in layers: its pull requests, issues and pending items in the index,
//! one of them read by its ref, and the PRs linked beside its parts.

use serde_json::{Value, json};
use tisty_core::model::{Record, RecordKind, RecordStage};

use super::super::layer_refs::{Refs, kind_word};
use super::super::looking::kept_here;
use super::super::saying::git_label;
use super::super::when;
use super::{Reading, Shown, Told, listed_by, record_label, record_stage};
use tisty_core::api::tasks::record_link;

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

// A failed PR is the first thing to look at; what is merged or set aside goes last.
pub(super) fn record_rank(stage: RecordStage) -> u8 {
    match stage {
        RecordStage::Failed => 0,
        RecordStage::Open => 1,
        RecordStage::Fixed => 2,
        RecordStage::Solved => 3,
        RecordStage::Merged => 4,
        RecordStage::Discarded => 5,
    }
}

impl Reading<'_> {
    pub(super) fn record_line(&self, refs: &Refs, record: &Record, why: bool) -> (String, Value) {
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

    pub(super) fn record_detail(&self, refs: &Refs, record: &Record) -> (String, Value) {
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
        let by = self.who(&record.by, record.via.as_deref(), record.at);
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

    pub(super) fn records_of(&self, kind: impl Fn(RecordKind) -> bool) -> Vec<&Record> {
        let mut all: Vec<&Record> = self
            .task
            .records
            .iter()
            .filter(|one| kind(one.kind))
            .collect();
        all.sort_by_key(|one| (record_rank(one.stage), one.at));
        all
    }

    pub(super) fn records_part(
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

    pub(super) fn linked_part(&self, shown: Shown, told: &mut Told) {
        let linked = record_link::linked_prs_in_pages(self.state, &self.paths.docs(), self.task);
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

    pub(super) fn records_parts(&self, refs: &Refs, shown: Shown, told: &mut Told) {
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

    pub(super) fn record_read(&self, refs: &Refs, record: &Record) -> Told {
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
