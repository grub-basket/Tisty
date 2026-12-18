//! A full read of a task kept in layers: its index, the pages of its steps by use and its trail,
//! within a budget.

use serde_json::{Map, Value, json};
use tisty_core::api::tasks::up_next::Ahead;
use tisty_core::model::{Step, StepStage};

use super::super::Refused;
use super::super::layer_refs::Refs;
use super::super::task_reading::{ASKED_AT_MOST, Asked};
use super::super::task_trail::{Kept, Trail};
use super::{EVERYTHING, FULL_TAIL, PAGES_LEFT_NAMED, Reading, Shown, TRAIL_AT_LEAST, Told};
use tisty_core::api::tasks::up_next;

// What a full read brings first, when not all of it fits: the step up next, those under way, those
// marked or with a record open, then the rest in their order.
fn page_rank(reading: &Reading, ahead: Option<tisty_core::model::StepId>, step: &Step) -> u8 {
    let open_record = reading
        .task
        .records
        .iter()
        .any(|one| one.step == Some(step.id) && one.stage.open());
    match () {
        _ if ahead == Some(step.id) => 0,
        _ if reading.task.stage_of(step) == StepStage::Doing => 1,
        _ if reading.task.important(step.id).is_some() || open_record => 2,
        _ => 3,
    }
}

/// The index with every step, then the pages of the steps by use and the trail, within `budget`:
/// a page that does not fit is named with its `ref` and weight, and the trail keeps its latest.
pub(super) fn full(
    reading: &Reading,
    refs: &Refs,
    widened: Option<Asked>,
    budget: usize,
) -> Result<Told, Refused> {
    let first = Shown {
        budget: Some(budget),
        ..EVERYTHING
    };
    let mut told = reading.index(
        refs,
        widened,
        first,
        budget.saturating_sub(TRAIL_AT_LEAST + FULL_TAIL),
    );
    let ahead = up_next::up_next(reading.state, reading.task).and_then(|one| match one.what {
        Ahead::Step(id) => Some(id),
        Ahead::Part(_) => None,
    });
    let mut kept: Vec<&Step> = reading
        .task
        .steps
        .iter()
        .filter(|step| reading.task.step_kept(step.id))
        .collect();
    kept.sort_by_key(|step| page_rank(reading, ahead, step));
    let every = matches!(widened, Some(Asked::All { .. }));
    let mut pages = Vec::new();
    let mut left = Vec::new();
    // Weighed as the index is, by the larger of its two forms, so each page counts once.
    let mut spent = told.size();
    for step in kept {
        let page = reading.step_detail(refs, step, None, !every);
        let size = page.size() + "\n\n— Step ".len();
        if spent + size + TRAIL_AT_LEAST + FULL_TAIL > budget {
            left.push((step, size));
            continue;
        }
        spent += size;
        told.text.push_str(&format!("\n\n— Step {}", page.text));
        pages.push(Value::Object(page.whole));
    }
    if !pages.is_empty() {
        told.whole.insert("pages".into(), json!(pages));
    }
    if !left.is_empty() {
        let named: Vec<Value> = left
            .iter()
            .take(PAGES_LEFT_NAMED)
            .map(|(step, size)| {
                json!({
                    "ref": refs.of_id(step.id),
                    "chars": size,
                    "notes": reading.notes_on(Some(step.id)).len(),
                })
            })
            .collect();
        let said: Vec<String> = named
            .iter()
            .map(|one| {
                format!(
                    "{} ({} chars)",
                    one["ref"].as_str().unwrap_or(""),
                    one["chars"]
                )
            })
            .collect();
        let more = match left.len().saturating_sub(PAGES_LEFT_NAMED) {
            0 => String::new(),
            n => format!(" and {n} more"),
        };
        let wider = match budget < ASKED_AT_MOST {
            true => format!(", and `chars` up to {ASKED_AT_MOST} brings more at once"),
            false => String::new(),
        };
        let line = format!(
            "\n\n{} step page(s) past the {budget} characters this read holds: `ref` brings each{wider}: {}{more}.",
            left.len(),
            said.join(", ")
        );
        spent += line.chars().count() + json!(named).to_string().chars().count();
        told.text.push_str(&line);
        told.whole.insert("pages_left".into(), json!(named));
        if left.len() > PAGES_LEFT_NAMED {
            told.whole.insert(
                "pages_left_more".into(),
                json!(left.len() - PAGES_LEFT_NAMED),
            );
        }
    }
    let room = budget.saturating_sub(spent + FULL_TAIL);
    if room < TRAIL_AT_LEAST / 3 {
        told.text
            .push_str("\n\nIts trail did not fit beside the rest: `view: \"trail\"` brings it.");
        told.whole.insert("trail_left".into(), json!(true));
        return Ok(told);
    }
    let log = reading.log_read()?;
    let trail = Trail::kept(
        reading.state,
        log,
        reading.task,
        reading.store.device(),
        0,
        Kept::within(room),
    );
    let mut held = Value::Object(Map::new());
    trail.put(&mut held);
    if let Value::Object(held) = held {
        told.whole.extend(held);
    }
    told.text.push_str(&trail.told());
    Ok(told)
}
