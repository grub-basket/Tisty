use serde_json::{Value, json};
use tisty_core::model::{LogEntry, LogId, StepId};

use super::{Refused, when};

const NOTES_SHOWN: usize = 10;
const NOTES_AT_LEAST: usize = 3;
const JOURNAL_SHOWN_UP_TO: usize = 3_000;
const NOTE_CLIPPED_AT: usize = 1_000;
// Asked by count, a note comes as whole as `note` lets one be written.
const NOTE_ASKED_UP_TO: usize = super::task_notes::NOTE_AT_MOST;
// Asked for, the notes come whole and newest first up to this much; the older ones are named by id.
const NOTES_ASKED_AT_MOST: usize = 40_000;
const PAST_CAP_NAMED: usize = 100;
// A task's page is read at every pickup, so it comes whole only while it is short.
const PAGE_WHOLE_UP_TO: usize = 4_000;
pub(super) const NOTES_TO_COMPACT: usize = 8_000;
const LATEST_NOTE_AT_MOST: usize = 3_000;
// The digest is the task's state, so it arrives whole, with room for its signature.
pub(super) const DIGEST_SHOWN_UP_TO: usize = super::task_notes::DIGEST_AT_MOST + 200;

pub(super) struct Page {
    pub(super) file: String,
    pub(super) body: String,
    pub(super) boxed: Vec<StepId>,
    outlined: bool,
    notes: Notes,
}

/// What the assistant's notes on a page add beside it: the digest that opens them, the latest
/// one, and whether they ask to be compacted.
pub(super) struct Notes {
    digest: Option<(String, bool)>,
    latest: Option<(String, bool)>,
    held: usize,
    yours: bool,
    latest_most: usize,
    file: String,
    by: std::collections::BTreeMap<String, usize>,
    in_parts: bool,
}

impl Notes {
    /// `apart` is whether the page's own body stays out of the answer, so its notes are told beside it.
    pub(super) fn of(
        file: &str,
        body: &str,
        apart: bool,
        yours: bool,
        digest: Option<String>,
        (digest_most, latest_most): (usize, usize),
        mask: impl Fn(&str) -> String,
    ) -> Self {
        let notes = tisty_core::assistant_notes::section(body);
        let held = notes.map_or(0, |words| words.trim().chars().count());
        let mut by = std::collections::BTreeMap::new();
        notes
            .map(tisty_core::assistant_notes::signed)
            .unwrap_or_default()
            .into_iter()
            .for_each(|hand| *by.entry(hand).or_default() += 1);
        let shown = notes.filter(|_| apart);
        let heading = digest.filter(|said| {
            !said.trim().is_empty()
                && shown.is_some_and(|words| words.trim_start().starts_with(said.trim()))
        });
        let latest = shown
            .and_then(tisty_core::assistant_notes::latest)
            .filter(|one| heading.as_deref().is_none_or(|said| said.trim() != *one))
            .map(|one| clipped(&mask(one), latest_most));
        Self {
            digest: heading.map(|said| clipped(&mask(said.trim()), digest_most)),
            latest,
            held,
            yours,
            latest_most,
            file: file.to_string(),
            by,
            in_parts: body.chars().count() > super::WHOLE_UP_TO,
        }
    }

    fn wants_compacting(&self) -> bool {
        self.yours && self.held > NOTES_TO_COMPACT
    }

    pub(super) fn without_latest(mut self) -> Self {
        self.latest = None;
        self
    }

    pub(super) fn structured(&self, kept: &mut Value) {
        if let Some((said, cut)) = &self.digest {
            kept["digest"] = json!(said);
            if *cut {
                kept["digest_cut"] = json!(true);
            }
        }
        if let Some((said, _)) = &self.latest {
            kept["latest_note"] = json!(said);
        }
        if self.wants_compacting() {
            kept["notes_to_compact"] = json!(self.held);
            kept["notes_by"] = json!(self.by);
        }
    }

    pub(super) fn told(&self) -> String {
        let mut told = String::new();
        if let Some((said, cut)) = &self.digest {
            told.push_str("\n\nThe digest that opens the assistant's notes:\n");
            told.push_str(said);
            if *cut {
                told.push_str("\n(cut; the section brings it whole)");
            }
        }
        if let Some((said, cut)) = &self.latest {
            told.push_str("\n\nThe latest of the assistant's notes on it:\n");
            told.push_str(said);
            if *cut {
                told.push_str(&format!(
                    "\n(cut at {} characters; the section brings it whole)",
                    self.latest_most
                ));
            }
        }
        if self.wants_compacting() {
            let entries: usize = self.by.values().sum();
            let hands = match entries {
                0 => String::new(),
                _ => format!(
                    " in {entries} dated entries ({})",
                    self.by
                        .iter()
                        .map(|(hand, count)| format!("{count} by {hand}"))
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            };
            let parts = match self.in_parts {
                true => ", in parts by `chars` and each `cursor` with its `print`",
                false => "",
            };
            told.push_str(&format!(
                "\n\nThe assistant's notes on it hold {} characters{hands}: compact them when you leave off, as `workspace_help` (`kind: \
                 \"rules\"`, `topic: \"tasks/page\"`) says. A digest writes over all of them, so \
                 it waits until `workspace_read` with `doc` {:?} brought the page whole{parts}.",
                self.held, self.file
            ));
        }
        told
    }
}

impl Page {
    /// `digest` is what the last digest wrote, as kept on this machine to undo it.
    pub(super) fn new(
        file: String,
        body: String,
        boxed: Vec<StepId>,
        yours: bool,
        digest: Option<String>,
    ) -> Self {
        let outlined = body.chars().count() > PAGE_WHOLE_UP_TO;
        let notes = Notes::of(
            &file,
            &body,
            outlined,
            yours,
            digest,
            (DIGEST_SHOWN_UP_TO, LATEST_NOTE_AT_MOST),
            str::to_string,
        );
        Self {
            file,
            body,
            boxed,
            outlined,
            notes,
        }
    }

    /// The page as the answer shows it whole, so what it holds need not be said again beside it.
    pub(super) fn whole(&self) -> Option<&Self> {
        (!self.outlined).then_some(self)
    }

    pub(super) fn structured(&self) -> Value {
        let mut kept = match self.outlined {
            false => json!({ "file": self.file, "body": self.body }),
            true => json!({
                "file": self.file,
                "whole": false,
                "outline": tisty_core::docs::outlined(&self.body),
            }),
        };
        self.notes.structured(&mut kept);
        kept
    }

    pub(super) fn told(&self) -> String {
        let mut told = match self.outlined {
            false => format!("\n\nIts page:\n{}", self.body.trim_end()),
            true => format!(
                "\n\nIts page holds {} characters, so here are its sections rather than the whole \
                 of it: `workspace_read` with `doc` {:?} and a `section` brings one.\n{}",
                self.body.chars().count(),
                self.file,
                tisty_core::docs::outlined(&self.body)
                    .iter()
                    .map(|one| serde_json::to_string(one).unwrap_or_default())
                    .collect::<Vec<_>>()
                    .join("\n")
            ),
        };
        told.push_str(&self.notes.told());
        told
    }
}

pub(super) struct Shown<'a> {
    one: &'a LogEntry,
    kept: String,
    cut: bool,
    by: Option<String>,
    replaced: bool,
}

pub(super) struct Window<'a> {
    notes: Vec<Shown<'a>>,
    earlier: usize,
    past_cap: Vec<&'a LogEntry>,
    hid: bool,
    asked: bool,
    stated: bool,
}

pub(super) fn widened(args: &Value) -> Result<Option<u64>, Refused> {
    let full = args.get("full").and_then(Value::as_bool).unwrap_or(false);
    match args.get("notes") {
        None | Some(Value::Null) if full => Ok(Some(u64::MAX)),
        None | Some(Value::Null) => Ok(None),
        Some(said) => said.as_u64().map(Some).ok_or_else(|| {
            Refused::Tool(format!(
                "`notes` is how many of the latest journal notes to bring, or 0 for all of them, \
                 not {said}."
            ))
        }),
    }
}

pub(super) fn window<'a>(
    journal: &[&'a LogEntry],
    widened: Option<u64>,
    stated_at: Option<jiff::Timestamp>,
    kept_here: impl Fn(&str) -> String,
    by: impl Fn(&LogEntry) -> Option<String>,
) -> Window<'a> {
    let replaced: std::collections::BTreeSet<LogId> =
        journal.iter().filter_map(|one| one.replaces).collect();
    // Asked for, the log comes whole and in order; unasked, what still holds after the state.
    let held: Vec<&'a LogEntry> = match widened {
        Some(0) => journal.to_vec(),
        Some(latest) => journal[journal.len().saturating_sub(latest as usize)..].to_vec(),
        None => {
            let standing: Vec<&'a LogEntry> = journal
                .iter()
                .filter(|one| !replaced.contains(&one.id))
                .filter(|one| stated_at.is_none_or(|at| one.at > at))
                .copied()
                .collect();
            standing[standing.len() - within_the_window(&standing)..].to_vec()
        }
    };
    let mut hid = false;
    let mut notes: Vec<Shown<'a>> = held
        .into_iter()
        .map(|one| {
            let kept = kept_here(&one.body);
            hid |= kept != one.body;
            let (kept, cut) = match widened {
                None => clipped(&kept, NOTE_CLIPPED_AT),
                Some(0) => (kept, false),
                Some(_) => clipped(&kept, NOTE_ASKED_UP_TO),
            };
            Shown {
                one,
                kept,
                cut,
                by: by(one),
                replaced: replaced.contains(&one.id),
            }
        })
        .collect();
    let past_cap: Vec<&'a LogEntry> = match widened {
        Some(_) => {
            let kept = within_the_cap(&notes);
            notes
                .drain(..notes.len() - kept)
                .map(|shown| shown.one)
                .collect()
        }
        None => Vec::new(),
    };
    Window {
        earlier: journal.len() - notes.len(),
        notes,
        past_cap,
        hid,
        asked: widened.is_some(),
        stated: stated_at.is_some(),
    }
}

impl Window<'_> {
    pub(super) fn holds(&self, note: LogId) -> bool {
        self.notes.iter().any(|shown| shown.one.id == note)
    }

    pub(super) fn structured(&self, whole: &mut Value) {
        if self.notes.is_empty() {
            return;
        }
        whole["journal"] = json!(
            self.notes
                .iter()
                .map(|shown| {
                    let mut note = json!({
                        "id": shown.one.id.to_string(),
                        "at": when(shown.one.at),
                        "body": shown.kept,
                    });
                    if let Some(by) = &shown.by {
                        note["by"] = json!(by);
                    }
                    if shown.cut {
                        note["cut"] = json!(true);
                    }
                    if let Some(old) = shown.one.replaces {
                        note["replaces"] = json!(old.to_string());
                    }
                    if shown.replaced {
                        note["replaced"] = json!(true);
                    }
                    note
                })
                .collect::<Vec<_>>()
        );
    }

    pub(super) fn counted(&self, whole: &mut Value, unpathed: &str) {
        if self.earlier > 0 {
            whole["earlier"] = json!(self.earlier);
        }
        if !self.past_cap.is_empty() {
            whole["past_cap"] = json!(
                self.past_cap
                    .iter()
                    .rev()
                    .take(PAST_CAP_NAMED)
                    .map(|one| json!({ "id": one.id.to_string(), "at": when(one.at) }))
                    .collect::<Vec<_>>()
            );
            if self.past_cap.len() > PAST_CAP_NAMED {
                whole["past_cap_left"] = json!(self.past_cap.len() - PAST_CAP_NAMED);
            }
        }
        if self.hid {
            whole["unpathed"] = json!(unpathed);
        }
    }

    pub(super) fn told(&self, unpathed: &str) -> String {
        let mut told = String::new();
        if !self.past_cap.is_empty() {
            let named: Vec<String> = self
                .past_cap
                .iter()
                .rev()
                .take(PAST_CAP_NAMED)
                .map(|one| format!("{} ({})", one.id, when(one.at)))
                .collect();
            let left = match self.past_cap.len().saturating_sub(PAST_CAP_NAMED) {
                0 => String::new(),
                n => format!(" and {n} older"),
            };
            told.push_str(&format!(
                "\n\n{} older note(s) past the {NOTES_ASKED_AT_MOST} characters notes are brought \
                 to; `ref` with a note's id brings it whole, newest first: {}{left}.",
                self.past_cap.len(),
                named.join(", ")
            ));
            if self.earlier > self.past_cap.len() {
                told.push_str(&format!(
                    " {} earlier note(s) before them were left out by the count.",
                    self.earlier - self.past_cap.len()
                ));
            }
        } else if self.earlier > 0 && (self.stated || !self.notes.is_empty()) {
            told.push_str(&match self.stated && !self.asked {
                true => format!(
                    "\n\n{} note(s) from before its state, or replaced since, left out; `notes` \
                     with a count brings the latest, 0 all of them.",
                    self.earlier
                ),
                false => format!(
                    "\n\n{} earlier note(s) left out; `notes` 0 brings them all.",
                    self.earlier
                ),
            });
        }
        for shown in &self.notes {
            let by = shown
                .by
                .as_ref()
                .map(|by| format!(", by {by}"))
                .unwrap_or_default();
            let replaced = if shown.replaced { ", replaced" } else { "" };
            told.push_str(&format!(
                "\n\n({}, note {}{by}{replaced}) {}",
                when(shown.one.at),
                shown.one.id,
                shown.kept
            ));
        }
        let past_the_cap = self
            .notes
            .iter()
            .any(|shown| shown.cut && shown.one.body.chars().count() > NOTE_ASKED_UP_TO);
        if self.notes.iter().any(|shown| shown.cut) {
            told.push_str(&match (self.asked, past_the_cap) {
                (false, false) => format!(
                    "\n\nNotes past {NOTE_CLIPPED_AT} characters are cut; `ref` with a note's id \
                     brings that one whole, and `notes` with a count the latest."
                ),
                (false, true) => format!(
                    "\n\nNotes past {NOTE_CLIPPED_AT} characters are cut; `ref` with a note's id \
                     brings that one whole, and `notes` with a count brings the latest up to \
                     {NOTE_ASKED_UP_TO} characters each."
                ),
                (true, _) => format!(
                    "\n\nNotes past {NOTE_ASKED_UP_TO} characters are cut; `ref` with a note's \
                     id brings that one whole."
                ),
            });
        }
        if self.hid {
            told.push_str(&format!("\n\n{unpathed}"));
        }
        told
    }
}

// How many of the newest notes fit the cap, one at least, so an asked read stays one answer.
fn within_the_cap(notes: &[Shown]) -> usize {
    let mut spent = 0;
    let mut taken = 0;
    for shown in notes.iter().rev() {
        let size = shown.kept.chars().count();
        if taken > 0 && spent + size > NOTES_ASKED_AT_MOST {
            break;
        }
        spent += size;
        taken += 1;
    }
    taken
}

// The window is what a pickup pays for, so it is counted in characters as well as notes.
fn within_the_window(journal: &[&LogEntry]) -> usize {
    let mut spent = 0;
    let mut taken = 0;
    for one in journal.iter().rev().take(NOTES_SHOWN) {
        let size = one.body.chars().count().min(NOTE_CLIPPED_AT);
        if taken >= NOTES_AT_LEAST && spent + size > JOURNAL_SHOWN_UP_TO {
            break;
        }
        spent += size;
        taken += 1;
    }
    taken
}

pub(super) fn clipped(said: &str, most: usize) -> (String, bool) {
    match said.chars().count() > most {
        true => (
            format!("{}…", said.chars().take(most).collect::<String>()),
            true,
        ),
        false => (said.to_string(), false),
    }
}
