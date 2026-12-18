use serde_json::{Value, json};
use tisty_core::model::Step;

use super::super::task_reading::{Window, clipped};
use super::super::{looking::kept_here, named, when};
use super::{Reading, Told};
use crate::mcp::layer_refs::Refs;
use tisty_core::api::tasks::mother;

const DELIVERED_UP_TO: usize = 1_000;
const LISTED_UP_TO: usize = 10;
const WHY_UP_TO: usize = 200;

fn left_open(prs: usize, branches: usize, issues: usize) -> Option<String> {
    let mut said = Vec::new();
    if prs > 0 {
        said.push(format!("{prs} PR(s)"));
    }
    if branches > 0 {
        said.push(format!("{branches} branch(es) with no PR"));
    }
    if issues > 0 {
        said.push(format!("{issues} issue(s) or pending item(s)"));
    }
    (!said.is_empty()).then(|| said.join(" and "))
}

impl Reading<'_> {
    pub(super) fn turns(&self, told: &mut Told) {
        let Some(turns) = mother::turns(self.state, self.task) else {
            return;
        };
        let mut kept = json!({
            "at": turns.at,
            "of": turns.of,
            "kept": turns.kept,
            "skipped": turns.skipped,
            "dropped": turns.dropped,
            "streak": turns.streak,
        });
        let mut said = format!(
            "\n\nTurn {} of {} of this routine: {} kept, {} skipped, {} dropped; a streak of {}.",
            turns.at, turns.of, turns.kept, turns.skipped, turns.dropped, turns.streak
        );
        if let Some(before) = &turns.previous {
            let mut previous = json!({
                "id": before.id.to_string(),
                "status": before.status,
                "steps": format!("{}/{}", before.done, before.of),
            });
            let closed = before
                .closed
                .map(|at| format!(" {}", when(at)))
                .unwrap_or_default();
            said.push_str(&format!(
                " The turn before, {}{closed}, ticked {} of {} steps.",
                named(before.status),
                before.done,
                before.of
            ));
            if let Some(at) = before.closed {
                previous["closed"] = json!(when(at));
            }
            if let Some(open) = left_open(before.open_prs, before.open_branches, before.open_issues)
            {
                previous["open_prs"] = json!(before.open_prs);
                if before.open_branches > 0 {
                    previous["open_branches"] = json!(before.open_branches);
                }
                previous["open_issues"] = json!(before.open_issues);
                said.push_str(&format!(
                    " It left {open} open: `workspace_read` with its id {} lists them.",
                    before.id
                ));
            }
            kept["previous"] = previous;
        }
        told.text.push_str(&said);
        told.whole.insert("turns".into(), kept);
    }

    fn listed(&self, refs: &Refs, steps: &[&Step], why: bool) -> (String, Value, usize) {
        let shown: Vec<&&Step> = steps.iter().take(LISTED_UP_TO).collect();
        let said: Vec<String> = shown
            .iter()
            .map(|one| {
                let why = one
                    .dropped
                    .as_ref()
                    .filter(|_| why)
                    .map(|dropped| format!(" ({})", clipped(&kept_here(&dropped.why), WHY_UP_TO).0))
                    .unwrap_or_default();
                format!("{} {:?}{why}", refs.of_id(one.id), one.text)
            })
            .collect();
        let kept = shown
            .iter()
            .map(|one| {
                let mut line = json!({ "ref": refs.of_id(one.id), "text": one.text });
                if let Some(dropped) = one.dropped.as_ref().filter(|_| why) {
                    line["why"] = json!(clipped(&kept_here(&dropped.why), WHY_UP_TO).0);
                }
                line
            })
            .collect::<Vec<_>>();
        let more = steps.len().saturating_sub(LISTED_UP_TO);
        let more_said = match more {
            0 => String::new(),
            n => format!(" and {n} more"),
        };
        (format!("{}{more_said}", said.join(", ")), json!(kept), more)
    }

    pub(super) fn finished(&self, refs: &Refs, notes: &Window, told: &mut Told) {
        let Some(finished) = mother::finished(self.task) else {
            return;
        };
        let mut kept = json!({});
        let closed = finished
            .closed
            .map(|at| format!(", closed {}", when(at)))
            .unwrap_or_default();
        let mut said = format!("\n\nWork finished{closed}:");
        if let Some(at) = finished.closed {
            kept["closed"] = json!(when(at));
        }
        if let Some(word) = finished.word {
            let mut delivered = json!({ "id": word.id.to_string(), "at": when(word.at) });
            if self.wants("journal") && notes.holds(word.id) {
                said.push_str(&format!(
                    "\nDelivered: its note of {}, among the notes below.",
                    when(word.at)
                ));
            } else {
                let (body, cut) = clipped(&kept_here(word.body.trim()), DELIVERED_UP_TO);
                said.push_str(&format!(
                    "\nDelivered ({}): {body}{}",
                    when(word.at),
                    if cut {
                        format!(" (cut; `ref` {:?} brings it whole)", word.id.to_string())
                    } else {
                        String::new()
                    }
                ));
                delivered["body"] = json!(body);
                if cut {
                    delivered["cut"] = json!(true);
                }
            }
            kept["delivered"] = delivered;
        }
        if finished.pr.is_some() || finished.branch.is_some() {
            let mut line = String::from("\nClosed with");
            if let Some(pr) = finished.pr {
                kept["pr"] = json!(pr);
                line.push_str(&format!(" pull request {pr}"));
            }
            if let Some(branch) = finished.branch {
                kept["branch"] = json!(branch);
                line.push_str(&format!(" on branch {branch}"));
            }
            said.push_str(&line);
            said.push('.');
        }
        let steps = finished.steps;
        if steps.all > 0 || steps.discarded > 0 {
            kept["steps"] = json!(format!("{}/{}", steps.done, steps.all));
            said.push_str(&format!("\nSteps: {} of {} done", steps.done, steps.all));
            if !finished.unticked.is_empty() {
                let (line, list, more) = self.listed(refs, &finished.unticked, false);
                kept["unticked"] = list;
                if more > 0 {
                    kept["unticked_left"] = json!(more);
                }
                said.push_str(&format!("; unticked at close: {line}"));
            }
            if !finished.discarded.is_empty() {
                let (line, list, more) = self.listed(refs, &finished.discarded, true);
                kept["discarded"] = list;
                if more > 0 {
                    kept["discarded_left"] = json!(more);
                }
                said.push_str(&format!("; discarded: {line}"));
            }
            said.push('.');
        }
        if let Some(open) = left_open(
            finished.open_prs,
            finished.open_branches,
            finished.open_issues,
        ) {
            kept["left_open"] = json!({ "prs": finished.open_prs, "issues": finished.open_issues });
            if finished.open_branches > 0 {
                kept["left_open"]["branches"] = json!(finished.open_branches);
            }
            said.push_str(&format!("\nLeft open at close: {open}."));
        }
        told.text.push_str(&said);
        told.whole.insert("finished".into(), kept);
    }
}
