use tisty_core::State;
use tisty_core::api::tasks::story::{Chapter, RecordChange};
use tisty_core::model::{DateSpec, ListId, RecordKind, RecordStage, Tag};

use super::super::layered_reading::{record_stage, step_stage};
use tisty_core::api::tasks::record_link;

fn day(spec: &Option<DateSpec>) -> String {
    match spec {
        Some(one) if one.has_time => one.at.strftime("%Y-%m-%d %H:%M").to_string(),
        Some(one) => one.at.date().to_string(),
        None => "none".to_string(),
    }
}

fn list(state: &State, at: &Option<ListId>) -> String {
    at.and_then(|id| state.lists.get(&id))
        .map_or_else(|| "the inbox".to_string(), |one| one.name.clone())
}

fn kind(kind: RecordKind) -> &'static str {
    match kind {
        RecordKind::Pr => "pull request",
        RecordKind::Issue => "issue",
        RecordKind::Pending => "pending item",
    }
}

fn tags(all: &[Tag]) -> String {
    all.iter()
        .map(|one| format!("#{}", one.as_str()))
        .collect::<Vec<_>>()
        .join(" ")
}

fn stage(stage: RecordStage) -> &'static str {
    record_stage(stage)
}

fn shown(one: &Option<String>) -> &str {
    one.as_deref().unwrap_or("none")
}

pub(super) fn bare(url: &str) -> String {
    record_link::without_someone(url)
}

fn bare_shown(one: &Option<String>) -> String {
    one.as_deref().map_or_else(|| "none".to_string(), bare)
}

fn change(said: &RecordChange) -> String {
    match said {
        RecordChange::Stage { from, to } => format!("stage {} → {}", stage(*from), stage(*to)),
        RecordChange::Title { from, to } => format!("title {from:?} → {to:?}"),
        RecordChange::Step { .. } => "its step".to_string(),
        RecordChange::Url { from, to } => {
            format!("url {} → {}", bare_shown(from), bare_shown(to))
        }
        RecordChange::Why { to, .. } => format!("why {:?}", shown(to)),
        RecordChange::Repo { from, to } => format!("repo {} → {}", shown(from), shown(to)),
        RecordChange::Branch { from, to } => format!("branch {} → {}", shown(from), shown(to)),
        RecordChange::Commit { from, to } => format!("commit {} → {}", shown(from), shown(to)),
    }
}

/// One trail entry as a sentence: what happened, in words, never the event's own name.
pub(super) fn said(state: &State, chapter: &Chapter) -> String {
    match chapter {
        Chapter::Born { title } => format!("created as {title:?}"),
        Chapter::Retitled { from, to } => format!("renamed {from:?} → {to:?}"),
        Chapter::Dated { from, to } => format!("date {} → {}", day(from), day(to)),
        Chapter::Bounded { from, to } => format!("deadline {} → {}", day(from), day(to)),
        Chapter::Placed { from, to } => format!("priority {} → {}", from.name(), to.name()),
        Chapter::Filed { from, to } => {
            format!("moved from {} to {}", list(state, from), list(state, to))
        }
        Chapter::Tagged { added, gone } => match (added.is_empty(), gone.is_empty()) {
            (false, true) => format!("tagged {}", tags(added)),
            (true, false) => format!("untagged {}", tags(gone)),
            _ => format!("tagged {}, untagged {}", tags(added), tags(gone)),
        },
        Chapter::Cadenced { to: None, .. } => "stopped repeating".to_string(),
        Chapter::Cadenced { .. } => "repeat changed".to_string(),
        Chapter::Described { emptied: true } => "description emptied".to_string(),
        Chapter::Described { emptied: false } => "description written".to_string(),
        Chapter::Wrote { body } => format!("noted: {body}"),
        Chapter::Rewrote { body } => format!("reworded a note: {body}"),
        Chapter::Planned { text } => format!("step added {text:?}"),
        Chapter::Ticked { text } => format!("ticked {text:?}"),
        Chapter::Unticked { text } => format!("unticked {text:?}"),
        Chapter::Reworded { from, to } => format!("step reworded {from:?} → {to:?}"),
        Chapter::Unplanned { text } => format!("step removed {text:?}"),
        Chapter::StepDropped { text, why } => format!("discarded {text:?}: {why}"),
        Chapter::StepUndropped { text } => format!("brought back {text:?}"),
        Chapter::Said { text } => format!("said done {text:?}"),
        Chapter::Unsaid { text } => format!("took back done on {text:?}"),
        Chapter::Recorded {
            kind: what,
            title,
            stage: at,
            url,
            why,
            ..
        } => {
            let named = match (what, url) {
                (RecordKind::Pr, None) => "branch",
                _ => kind(*what),
            };
            let mut said = format!("recorded the {named} {title:?}, {}", stage(*at));
            if let Some(url) = url {
                said.push_str(&format!(", {}", bare(url)));
            }
            if let Some(why) = why {
                said.push_str(&format!(": {why}"));
            }
            said
        }
        Chapter::Unrecorded { kind: what, title } => {
            format!("removed the {} {title:?}", kind(*what))
        }
        Chapter::Restaged {
            kind: what,
            title,
            stage: at,
            changes,
        } => {
            let mut said = format!("{} {title:?} is {}", kind(*what), stage(*at));
            if !changes.is_empty() {
                let all: Vec<String> = changes.iter().map(change).collect();
                said.push_str(&format!(" ({})", all.join("; ")));
            }
            said
        }
        Chapter::Marked { text, on: true } => format!("marked important {text:?}"),
        Chapter::Marked { text, on: false } => format!("no longer important {text:?}"),
        Chapter::SectionAdded { section } => format!("page section added {section:?}"),
        Chapter::SectionRenamed { from, to } => format!("page section renamed {from:?} → {to:?}"),
        Chapter::SectionRemoved { section } => format!("page section removed {section:?}"),
        Chapter::SectionWritten { section } => format!("wrote in the page section {section:?}"),
        Chapter::StepWritten { text } => format!("wrote on the page of step {text:?}"),
        Chapter::Joined { title, .. } => format!("became a part of {title:?}"),
        Chapter::Loosened { title, .. } => format!("stopped being a part of {title:?}"),
        Chapter::PartJoined { title, .. } => format!("part added {title:?}"),
        Chapter::PartLoosened { title, .. } => format!("part taken out {title:?}"),
        Chapter::Closed => "closed as done".to_string(),
        Chapter::Dropped => "dropped".to_string(),
        Chapter::Reopened => "reopened".to_string(),
        Chapter::ReopenAsked => "asked to reopen it".to_string(),
        Chapter::LeftClosed => "left it closed".to_string(),
        Chapter::HandedToPerson => "made it the person's".to_string(),
        Chapter::HandedToAgent => "made it the agent's".to_string(),
        Chapter::OwnerAsked => "asked to take it on".to_string(),
        Chapter::KeptMine => "kept it their own".to_string(),
        Chapter::Converted { .. } => "changed how it reads".to_string(),
        Chapter::Opened => "opened".to_string(),
        Chapter::Shut => "shut".to_string(),
        Chapter::SaidDone => "said it done".to_string(),
        Chapter::SaidNotDoing => "said it is not to be done".to_string(),
        Chapter::Withdrew { drop: false } => "took back the word that it was done".to_string(),
        Chapter::Withdrew { drop: true } => {
            "took back the word that it is not to be done".to_string()
        }
    }
}

pub(super) fn moves_its_step(chapter: &Chapter) -> bool {
    matches!(
        chapter,
        Chapter::Planned { .. }
            | Chapter::Ticked { .. }
            | Chapter::Unticked { .. }
            | Chapter::StepDropped { .. }
            | Chapter::StepUndropped { .. }
            | Chapter::Said { .. }
            | Chapter::Unsaid { .. }
    )
}

pub(super) fn stage_said(stage: tisty_core::model::StepStage) -> &'static str {
    step_stage(stage)
}
