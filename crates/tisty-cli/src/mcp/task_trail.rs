use serde_json::{Value, json};
use tisty_core::model::{StepId, Task, TaskId};
use tisty_core::story::{Chapter, Page};
use tisty_core::{Event, Paths, State};

use super::asked::{how_many, text};
use super::jsonrpc::mirrored;
use super::layer_refs::{Held, Refs};
use super::looking::{UNPATHED, gone, kept_here, named_task};
use super::resuming::whose;
use super::task_reading::clipped;
use super::{Refused, hitch, opened, when};

const TRAIL_SHOWN: usize = 40;
const TRAIL_SAID_UP_TO: usize = 300;
// A step's own trail closes its `ref` read: its latest entries, as many as fit.
const STEP_TRAIL_SHOWN: usize = 15;
const STEP_TRAIL_AT_MOST: usize = 2_000;
#[path = "trail_said.rs"]
mod said;

const TASK_READ_ONLY: [&str; 3] = ["full", "fields", "notes"];
// The parts an empty corrections read on a mother names, with their count; the rest are counted.
const PARTS_CORRECTED_NAMED: usize = 5;

pub(super) struct Trail {
    pub(super) pages: Vec<Value>,
    pub(super) earlier: usize,
    later: usize,
    told: Vec<String>,
    hid: bool,
    on: On,
}

// Where a trail is read: its pointer to the entries left out names what brings them there.
#[derive(Clone, Copy, PartialEq)]
enum On {
    Task,
    Step,
    StepPage,
}

// A link written before keys were refused may still carry one before its host; the trail never repeats it.
fn unnamed(kept: &mut serde_json::Map<String, Value>) {
    if let Some(Value::String(url)) = kept.get_mut("url") {
        *url = said::bare(url);
    }
    for change in kept
        .get_mut("changes")
        .and_then(Value::as_array_mut)
        .into_iter()
        .flatten()
    {
        if change.get("field").and_then(Value::as_str) != Some("url") {
            continue;
        }
        for side in ["from", "to"] {
            if let Some(Value::String(url)) = change.get_mut(side) {
                *url = said::bare(url);
            }
        }
    }
}

// One trail entry, in both forms; on a step's own trail it leaves the step unnamed.
fn entry(
    state: &State,
    page: &Page,
    me: &tisty_core::DeviceId,
    on: Option<StepId>,
    notes: bool,
    named: &impl Fn(ulid::Ulid) -> Option<String>,
) -> Option<(Value, String, bool)> {
    let who = whose(state, &page.by, page.via.as_deref(), me).unwrap_or_else(|| "you".to_string());
    let Ok(Value::Object(mut kept)) = serde_json::to_value(page) else {
        return None;
    };
    kept.remove("by");
    kept.remove("via");
    if on.is_some() && page.step == on {
        kept.remove("step");
    }
    unnamed(&mut kept);
    // A note left out of a step's page trail stays only for the stage it moved, its words read above.
    let unworded = !notes && is_note(&page.chapter);
    if unworded {
        kept.remove("body");
    }
    let step = page.step.filter(|one| on != Some(*one)).and_then(named);
    let record = page.record.and_then(named);
    if let Some(one) = &step {
        kept.insert("step".into(), json!(one));
    }
    if let Some(one) = &record {
        kept.insert("record".into(), json!(one));
    }
    let mut cut = false;
    let mut hid = false;
    // What a record told again changed is clipped and unpathed like the rest of the entry.
    let mut changed = match kept.remove("changes") {
        Some(Value::Array(all)) => Some(all),
        Some(_) | None => None,
    };
    let nested = changed
        .iter_mut()
        .flatten()
        .filter_map(Value::as_object_mut)
        .flat_map(|one| one.values_mut());
    for one in kept.values_mut().chain(nested) {
        if let Value::String(said) = one {
            let unpathed = kept_here(said);
            hid |= unpathed != *said;
            let (shown, was_cut) = clipped(&unpathed, TRAIL_SAID_UP_TO);
            cut |= was_cut;
            *said = shown;
        }
    }
    if let Some(all) = changed {
        kept.insert("changes".into(), Value::Array(all));
    }
    if cut {
        kept.insert("cut".into(), json!(true));
    }
    kept.insert("at".into(), json!(when(page.at)));
    // A chapter that folded later writing in says when that writing ended.
    let until = match page.until {
        Some(until) => {
            kept.insert("until".into(), json!(when(until)));
            format!(" (until {})", when(until))
        }
        None => String::new(),
    };
    kept.insert("by".into(), json!(who));
    let told = match unworded {
        true => "left a note".to_string(),
        false => said::said(state, &page.chapter),
    };
    let (sentence, sentence_cut) = clipped(
        &kept_here(&told)
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" "),
        TRAIL_SAID_UP_TO,
    );
    let at = match (&record, &step) {
        (Some(one), _) | (None, Some(one)) => format!("{one} "),
        (None, None) => String::new(),
    };
    let now = match page.stage {
        Some(stage) if !said::moves_its_step(&page.chapter) => match &step {
            Some(one) => format!(" ({one} now {})", said::stage_said(stage)),
            None if on.is_some() => format!(" (now {})", said::stage_said(stage)),
            None => String::new(),
        },
        _ => String::new(),
    };
    let cut = match cut || sentence_cut {
        true => " (cut)",
        false => "",
    };
    let undoing = match page.undoing {
        true => "undid: ",
        false => "",
    };
    let line = format!(
        "({}, {who}) {at}{undoing}{sentence}{until}{now}{cut}",
        when(page.at)
    );
    Some((Value::Object(kept), line, hid))
}

fn is_note(chapter: &Chapter) -> bool {
    matches!(chapter, Chapter::Wrote { .. } | Chapter::Rewrote { .. })
}

/// Which of a task's trail a read holds: all of it, or one step's own.
#[derive(Clone, Copy)]
pub(super) struct Kept {
    step: Option<StepId>,
    notes: bool,
    shown: usize,
    at_most: Option<usize>,
    corrections: bool,
}

impl Kept {
    pub(super) const WHOLE: Kept = Kept {
        step: None,
        notes: true,
        shown: TRAIL_SHOWN,
        at_most: None,
        corrections: false,
    };

    /// A step's trail as its `ref` read closes: its notes are read above it, so a note stays
    /// only when it moved the step's stage, and without its words.
    pub(super) fn under_its_page(step: StepId) -> Self {
        Self {
            step: Some(step),
            notes: false,
            shown: STEP_TRAIL_SHOWN,
            at_most: Some(STEP_TRAIL_AT_MOST),
            corrections: false,
        }
    }

    fn of_step(step: StepId) -> Self {
        Self {
            step: Some(step),
            ..Self::WHOLE
        }
    }

    fn holds(&self, page: &Page) -> bool {
        self.step.is_none_or(|one| page.step == Some(one))
            && (self.notes || !is_note(&page.chapter) || page.stage.is_some())
            && (!self.corrections || tisty_core::story::correction(page).is_some())
    }
}

impl Trail {
    pub(super) fn of(
        state: &State,
        log: &[Event],
        task: &Task,
        me: &tisty_core::DeviceId,
        later: usize,
    ) -> Self {
        Self::kept(state, log, task, me, later, Kept::WHOLE)
    }

    pub(super) fn kept(
        state: &State,
        log: &[Event],
        task: &Task,
        me: &tisty_core::DeviceId,
        later: usize,
        kept: Kept,
    ) -> Self {
        let story = tisty_core::story::story(log, task.id);
        let held: Vec<&Page> = story.pages.iter().filter(|one| kept.holds(one)).collect();
        let end = held.len().saturating_sub(later);
        let refs = Refs::of(task);
        let named = |id: ulid::Ulid| Some(refs.of_id(id)).filter(|one| !one.is_empty());
        let mut pages = Vec::new();
        let mut told = Vec::new();
        let mut hid = false;
        let mut spent = 0;
        let mut earlier = end;
        while earlier > 0 && pages.len() < kept.shown {
            let page = held[earlier - 1];
            let Some((entry, line, hidden)) = entry(state, page, me, kept.step, kept.notes, &named)
            else {
                earlier -= 1;
                continue;
            };
            // As a read is weighed: the larger of its two forms.
            let size = line.chars().count().max(entry.to_string().chars().count());
            if kept
                .at_most
                .is_some_and(|at_most| !pages.is_empty() && spent + size > at_most)
            {
                break;
            }
            spent += size;
            hid |= hidden;
            pages.push(entry);
            told.push(line);
            earlier -= 1;
        }
        pages.reverse();
        told.reverse();
        Self {
            pages,
            earlier,
            later: later.min(held.len()),
            told,
            hid,
            on: match (kept.step, kept.notes) {
                (None, _) => On::Task,
                (Some(_), true) => On::Step,
                (Some(_), false) => On::StepPage,
            },
        }
    }

    fn cursor_before(&self) -> usize {
        self.later + self.pages.len()
    }

    pub(super) fn put(&self, whole: &mut Value) {
        if !self.pages.is_empty() {
            whole["trail"] = json!(self.pages);
        }
        if self.earlier > 0 {
            whole["trail_earlier"] = json!(self.earlier);
            // Its notes are left out of a step's page trail, so no cursor counts the same entries.
            if self.on != On::StepPage {
                whole["trail_cursor"] = json!(self.cursor_before());
            }
        }
        if self.later > 0 {
            whole["trail_later"] = json!(self.later);
        }
        if self.hid {
            whole["unpathed"] = json!(UNPATHED);
        }
    }

    pub(super) fn size(&self) -> usize {
        let mut held = Value::Object(serde_json::Map::new());
        self.put(&mut held);
        self.told().chars().count() + held.to_string().chars().count()
    }

    pub(super) fn told(&self) -> String {
        if self.pages.is_empty() && self.later > 0 {
            return format!(
                "\n\nIts trail holds {} change(s), none before those.",
                self.later
            );
        }
        if self.pages.is_empty() {
            return "\n\nIts trail holds nothing yet.".to_string();
        }
        let earlier = match (self.earlier, self.on) {
            (0, _) => String::new(),
            (n, On::Task) => format!(
                " ({n} earlier left out: `view: \"trail\"` with `cursor: {}` brings the ones before)",
                self.cursor_before()
            ),
            (n, On::Step) => format!(
                " ({n} earlier left out: `view: \"trail\"` with this `ref` and `cursor: {}` brings the ones before)",
                self.cursor_before()
            ),
            (n, On::StepPage) => format!(
                " ({n} earlier left out: `view: \"trail\"` with this `ref` brings them, its notes too)"
            ),
        };
        let latest = match self.later {
            0 => format!("latest {}", self.pages.len()),
            n => format!("{} before the latest {n}", self.pages.len()),
        };
        let hid = match self.hid {
            true => format!("\n{UNPATHED}"),
            false => String::new(),
        };
        format!(
            "\n\nIts trail, {latest}{earlier}:\n{}{hid}",
            self.told.join("\n")
        )
    }
}

/// A mother's index counts its parts' corrections beside its own, so an empty read of its trail
/// names the parts that have some, each with what its own read lists.
fn parts_corrected(state: &State, log: &[Event], task: &Task, whole: &mut Value) -> String {
    let corrected: Vec<(&Task, usize)> = tisty_core::mother::parts_of(state, task.id)
        .into_iter()
        .map(|part| {
            let n = tisty_core::story::story(log, part.id).corrections().count();
            (part, n)
        })
        .filter(|(_, n)| *n > 0)
        .collect();
    if corrected.is_empty() {
        return String::new();
    }
    let all: usize = corrected.iter().map(|(_, n)| n).sum();
    let named: Vec<String> = corrected
        .iter()
        .take(PARTS_CORRECTED_NAMED)
        .map(|(part, n)| format!("part {} {:?} {n}", part.id, part.title))
        .collect();
    let left = corrected.len().saturating_sub(PARTS_CORRECTED_NAMED);
    let more = match left {
        0 => String::new(),
        n => format!(" and {n} more part(s)"),
    };
    whole["parts_corrections"] = json!(all);
    whole["parts_corrected"] = json!(
        corrected
            .iter()
            .take(PARTS_CORRECTED_NAMED)
            .map(|(part, n)| json!({
                "part": part.id.to_string(),
                "title": part.title,
                "corrections": n,
            }))
            .collect::<Vec<_>>()
    );
    if left > 0 {
        whole["parts_corrected_left"] = json!(left);
    }
    format!(
        "\nIts parts hold {all} correction(s) on their own trails: {}{more}. \
         `view: \"trail\"` with a part's id and `only: \"corrections\"` lists its own.",
        named.join(", ")
    )
}

pub(super) fn read(paths: &Paths, args: &Value) -> Result<Value, Refused> {
    let Some(said) = text(args, "task") else {
        let doc = match args.get("doc").is_some() {
            true => " A document's history is `view: \"versions\"`.",
            false => "",
        };
        return Err(Refused::Tool(format!(
            "`view: \"trail\"` is a task's history: send its `task` id.{doc}"
        )));
    };
    if let Some(stray) = TASK_READ_ONLY.iter().find(|key| args.get(**key).is_some()) {
        return Err(Refused::Tool(format!(
            "`{stray}` shapes a task's own read, not its trail: send it without `view`."
        )));
    }
    let (state, store) = opened(paths)?;
    let held = said
        .parse::<TaskId>()
        .ok()
        .and_then(|id| state.tasks.get(&id));
    let Some(task) = held.filter(|one| !one.folded()) else {
        return Err(match held.filter(|one| one.hidden && !one.is_dropped()) {
            Some(_) => Refused::Tool(format!(
                "no task here has the id {said}. Look it up again with `workspace_search`."
            )),
            None => gone(&state, &said),
        });
    };
    let later = match args.get("cursor") {
        None => 0,
        Some(said) => said
            .as_u64()
            .and_then(|one| usize::try_from(one).ok())
            .ok_or_else(|| {
                Refused::Tool(
                    "`cursor` on a trail is how many of its latest changes to skip, a whole \
                     number: the trail names the one to send."
                        .into(),
                )
            })?,
    };
    let refs = Refs::of(task);
    let step = match text(args, "ref") {
        None => None,
        Some(said) => match refs.find(task, &said) {
            Some(Held::Step(one)) => Some(one),
            Some(Held::Record(_) | Held::Note(_)) => {
                return Err(Refused::Tool(format!(
                    "{said:?} is a record: its history is on its step's trail, or on the task's without `ref`."
                )));
            }
            None => {
                let part = tisty_core::mother::parts_of(&state, task.id)
                    .into_iter()
                    .find(|part| Refs::of(part).find(part, &said).is_some());
                return Err(Refused::Tool(match part {
                    Some(part) => format!(
                        "{said:?} is on its part {}: `view: \"trail\"` with that part's id and this `ref` brings its trail.",
                        named_task(&state, part)
                    ),
                    None => format!(
                        "no step of {} goes by the ref {said:?}; its index lists each with its `ref`.",
                        named_task(&state, task)
                    ),
                }));
            }
        },
    };
    let corrections = match text(args, "only").as_deref() {
        None => false,
        Some("corrections") => true,
        Some(other) => {
            return Err(Refused::Tool(format!(
                "`only` takes \"corrections\" alone, not {:?}: it keeps the entries that set \
                 something right.",
                super::quoting::clip(other)
            )));
        }
    };
    let log = store.read_all().map_err(hitch)?;
    // `limit` takes the latest that many, and `cursor` the ones before them, a page at a time.
    let kept = Kept {
        corrections,
        shown: how_many(args, TRAIL_SHOWN as u64, TRAIL_SHOWN as u64),
        ..step.map_or(Kept::WHOLE, |one| Kept::of_step(one.id))
    };
    let trail = Trail::kept(&state, &log, task, store.device(), later, kept);
    let mut whole = json!({ "id": task.id.to_string(), "title": task.title });
    let mut head = named_task(&state, task);
    if let Some(one) = step {
        let shown = refs.of_id(one.id);
        whole["ref"] = json!(shown);
        whole["text"] = json!(one.text);
        head = format!("On {head}: {shown} {:?}", one.text);
    }
    trail.put(&mut whole);
    if corrections {
        whole["only"] = json!("corrections");
        if trail.pages.is_empty() && trail.earlier == 0 && later == 0 {
            whole["corrections"] = json!(0);
            let parts = match step {
                None => parts_corrected(&state, &log, task, &mut whole),
                Some(_) => String::new(),
            };
            return Ok(mirrored(
                format!(
                    "{head}\n\nNo corrections on its trail: nothing there was reworded, reopened, \
                     discarded, removed, failed, undone or taken back. Replaced notes are read with `notes`, \
                     a page's versions with `view: \"versions\"`.{parts}"
                ),
                whole,
            ));
        }
        head.push_str(" — its corrections only");
    }
    Ok(mirrored(format!("{head}{}", trail.told()), whole))
}
