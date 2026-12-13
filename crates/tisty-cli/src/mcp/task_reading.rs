use serde_json::{Value, json};
use tisty_core::model::{LogEntry, LogId, StepId};

use super::{Refused, when};

const NOTES_SHOWN: usize = 10;
const NOTES_AT_LEAST: usize = 3;
const JOURNAL_SHOWN_UP_TO: usize = 3_000;
const NOTE_CLIPPED_AT: usize = 1_000;
// Asked by count, a note comes as whole as `note` lets one be written.
const NOTE_ASKED_UP_TO: usize = super::task_notes::NOTE_AT_MOST;
// Asked by count, the notes come whole and newest first up to this much; the older ones are named by id.
const NOTES_ASKED_AT_MOST: usize = 40_000;
// Asked all, they come whole up to the length a document reads whole; past it, one line each.
const NOTES_WHOLE_UP_TO: usize = super::WHOLE_UP_TO;
// `chars` raises what a task read holds up to this much.
pub(super) const ASKED_AT_MOST: usize = 40_000;
// A note's first line, as an outline or a replaced note names it.
const OUTLINE_LINE_UP_TO: usize = 120;
// What naming one note costs beside its words: its date, id, hand and step.
const NOTE_NAMED_IN: usize = 80;
// And on its outline line, its size too.
const OUTLINED_IN: usize = 30;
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
    step: Option<String>,
    key: bool,
    replaced: bool,
}

/// How a note is named beside its words: who wrote it, the step it is on, and whether it is marked.
#[derive(Default)]
pub(super) struct Label {
    pub(super) by: Option<String>,
    pub(super) step: Option<String>,
    pub(super) key: bool,
}

/// What a read asked of the notes: the latest by count, or all of them within a budget, from the
/// oldest on when it asks for them in parts.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Asked {
    Latest(u64),
    All { at_most: usize, from: Option<usize> },
}

// How the notes a window holds are told.
#[derive(Clone, Copy, PartialEq)]
enum Mode {
    // Unasked: what still holds after the state, each note cut.
    Standing,
    Latest,
    // Every note whole, since together they fit.
    Whole,
    // One line each, since they do not.
    Outline {
        left: usize,
        chars: usize,
        at_most: usize,
    },
    // Whole, in parts from the oldest.
    Part {
        from: usize,
        next: Option<usize>,
        of: usize,
    },
}

pub(super) struct Window<'a> {
    notes: Vec<Shown<'a>>,
    earlier: usize,
    past_cap: Vec<&'a LogEntry>,
    hid: bool,
    mode: Mode,
    stated: bool,
}

/// The budget of a task read: `chars` when it asks one, up to `ASKED_AT_MOST`.
pub(super) fn budget(args: &Value) -> usize {
    args.get("chars")
        .and_then(Value::as_u64)
        .map_or(NOTES_WHOLE_UP_TO, |asked| {
            (asked as usize).min(ASKED_AT_MOST)
        })
}

pub(super) fn widened(args: &Value) -> Result<Option<Asked>, Refused> {
    match args.get("notes") {
        None | Some(Value::Null) => Ok(None),
        Some(said) => match said.as_u64() {
            Some(0) => {
                let paged = args.get("chars").is_some() || args.get("cursor").is_some();
                let from = args.get("cursor").and_then(Value::as_u64).unwrap_or(0) as usize;
                Ok(Some(Asked::All {
                    at_most: budget(args),
                    from: paged.then_some(from),
                }))
            }
            Some(latest) => Ok(Some(Asked::Latest(latest))),
            None => Err(Refused::Tool(format!(
                "`notes` is how many of the latest journal notes to bring, or 0 for all of them, \
                 not {said}."
            ))),
        },
    }
}

/// What these notes weigh as `notes: 0` brings them: each note's words, a replaced one by its
/// first line. The index tells it and the outline repeats it, so both say one number.
pub(super) fn weight(journal: &[&LogEntry]) -> usize {
    let replaced: std::collections::BTreeSet<LogId> =
        journal.iter().filter_map(|one| one.replaces).collect();
    journal
        .iter()
        .map(|one| match replaced.contains(&one.id) {
            true => tisty_core::mother::first_line_of(&one.body)
                .chars()
                .count()
                .min(OUTLINE_LINE_UP_TO),
            false => one.body.chars().count(),
        })
        .sum()
}

pub(super) fn window<'a>(
    journal: &[&'a LogEntry],
    widened: Option<Asked>,
    stated_at: Option<jiff::Timestamp>,
    kept_here: impl Fn(&str) -> String,
    label: impl Fn(&LogEntry) -> Label,
) -> Window<'a> {
    let replaced: std::collections::BTreeSet<LogId> =
        journal.iter().filter_map(|one| one.replaces).collect();
    if let Some(Asked::All { at_most, from }) = widened {
        return all(journal, &replaced, (at_most, from), kept_here, label);
    }
    // Asked by count, the latest; unasked, what still holds after the state.
    let held: Vec<&'a LogEntry> = match widened {
        Some(Asked::Latest(latest)) => {
            journal[journal.len().saturating_sub(latest as usize)..].to_vec()
        }
        _ => {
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
                Some(_) => clipped(&kept, NOTE_ASKED_UP_TO),
            };
            let label = label(one);
            Shown {
                one,
                kept,
                cut,
                by: label.by,
                step: label.step,
                key: label.key,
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
        mode: match widened {
            None => Mode::Standing,
            Some(_) => Mode::Latest,
        },
        stated: stated_at.is_some(),
    }
}

// Every note, as `notes: 0` asks: whole while they fit, else one line each, or whole in parts.
fn all<'a>(
    journal: &[&'a LogEntry],
    replaced: &std::collections::BTreeSet<LogId>,
    (at_most, from): (usize, Option<usize>),
    kept_here: impl Fn(&str) -> String,
    label: impl Fn(&LogEntry) -> Label,
) -> Window<'a> {
    let mut hid = false;
    let mut shown: Vec<Shown<'a>> = journal
        .iter()
        .map(|one| {
            let masked = kept_here(&one.body);
            hid |= masked != one.body;
            let replaced = replaced.contains(&one.id);
            // The note that replaced it tells its words now, so the old ones are not paid twice.
            let (kept, cut) = match replaced {
                true => clipped(
                    &tisty_core::mother::first_line_of(&masked),
                    OUTLINE_LINE_UP_TO,
                ),
                false => (masked, false),
            };
            let label = label(one);
            Shown {
                one,
                kept,
                cut,
                by: label.by,
                step: label.step,
                key: label.key,
                replaced,
            }
        })
        .collect();
    let of = shown.len();
    let weighed = |one: &Shown| NOTE_NAMED_IN + one.kept.chars().count();
    let chars = weight(journal);
    let mode = match from {
        None if chars <= at_most => Mode::Whole,
        None => {
            for one in &mut shown {
                let first = tisty_core::mother::first_line_of(&one.kept);
                (one.kept, one.cut) = clipped(&first, OUTLINE_LINE_UP_TO);
            }
            // The newest lines that fit, so a journal of hundreds of notes still answers in one read.
            let mut spent = 0;
            let mut taken = 0;
            for one in shown.iter().rev() {
                let size = weighed(one) + OUTLINED_IN;
                if taken > 0 && spent + size > at_most {
                    break;
                }
                spent += size;
                taken += 1;
            }
            shown.drain(..of - taken);
            Mode::Outline {
                left: of - taken,
                chars,
                at_most,
            }
        }
        Some(from) => {
            let from = from.min(of);
            let mut spent = 0;
            let mut end = from;
            while end < of {
                let size = weighed(&shown[end]);
                if end > from && spent + size > at_most {
                    break;
                }
                spent += size;
                end += 1;
            }
            shown.truncate(end);
            shown.drain(..from);
            Mode::Part {
                from,
                next: (end < of).then_some(end),
                of,
            }
        }
    };
    Window {
        notes: shown,
        earlier: 0,
        past_cap: Vec::new(),
        hid,
        mode,
        stated: false,
    }
}

impl Window<'_> {
    pub(super) fn holds(&self, note: LogId) -> bool {
        !matches!(self.mode, Mode::Outline { .. })
            && self.notes.iter().any(|shown| shown.one.id == note)
    }

    fn line(&self, shown: &Shown) -> Value {
        let mut note = json!({
            "id": shown.one.id.to_string(),
            "at": when(shown.one.at),
        });
        match self.mode {
            Mode::Outline { .. } => {
                note["line"] = json!(shown.kept);
                note["chars"] = json!(shown.one.body.chars().count());
            }
            _ => note["body"] = json!(shown.kept),
        }
        if let Some(by) = &shown.by {
            note["by"] = json!(by);
        }
        if let Some(step) = &shown.step {
            note["step"] = json!(step);
        }
        if shown.key {
            note["important"] = json!(true);
        }
        if shown.cut && !matches!(self.mode, Mode::Outline { .. }) {
            note["cut"] = json!(true);
        }
        if let Some(old) = shown.one.replaces {
            note["replaces"] = json!(old.to_string());
        }
        if shown.replaced {
            note["replaced"] = json!(true);
        }
        note
    }

    pub(super) fn structured(&self, whole: &mut Value) {
        if self.notes.is_empty() {
            return;
        }
        let key = match self.mode {
            Mode::Outline { .. } => "journal_outline",
            _ => "journal",
        };
        whole[key] = json!(
            self.notes
                .iter()
                .map(|shown| self.line(shown))
                .collect::<Vec<_>>()
        );
    }

    pub(super) fn counted(&self, whole: &mut Value, unpathed: &str) {
        match self.mode {
            Mode::Outline { left, chars, .. } => {
                whole["journal_notes"] = json!(self.notes.len() + left);
                whole["journal_chars"] = json!(chars);
                if left > 0 {
                    whole["outline_left"] = json!(left);
                }
            }
            Mode::Part { from, next, of } => {
                whole["journal_notes"] = json!(of);
                whole["journal_from"] = json!(from);
                if let Some(next) = next {
                    whole["next"] = json!(next);
                }
            }
            _ => {}
        }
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

    fn about(&self, shown: &Shown) -> String {
        let mut about = vec![when(shown.one.at), format!("note {}", shown.one.id)];
        if let Some(by) = &shown.by {
            about.push(format!("by {by}"));
        }
        if let Some(step) = &shown.step {
            about.push(format!("on step {step}"));
        }
        if shown.key {
            about.push("important".into());
        }
        if shown.replaced {
            about.push(match self.mode {
                Mode::Whole | Mode::Part { .. } => "replaced: its first line".into(),
                _ => "replaced".into(),
            });
        }
        about.join(", ")
    }

    pub(super) fn told(&self, unpathed: &str) -> String {
        let mut told = match self.mode {
            Mode::Outline {
                left,
                chars,
                at_most,
            } => self.outline_told(left, chars, at_most),
            Mode::Part { of, .. } if self.notes.is_empty() => format!(
                "\n\nNo notes from there: the journal holds {of}; `cursor` counts them from the \
                 oldest, 0 first."
            ),
            Mode::Part { from, next, of } => {
                let mut told = format!(
                    "\n\nNotes {} to {} of {of}, whole, from the oldest",
                    from + 1,
                    from + self.notes.len()
                );
                told.push_str(&match next {
                    Some(next) => format!(
                        "; `cursor: {next}` with the same `notes` and `chars` brings the next:"
                    ),
                    None => ", to the last:".into(),
                });
                for shown in &self.notes {
                    told.push_str(&format!("\n\n({}) {}", self.about(shown), shown.kept));
                }
                told
            }
            _ => self.window_told(),
        };
        if self.notes.iter().any(|shown| shown.replaced)
            && matches!(self.mode, Mode::Whole | Mode::Part { .. })
        {
            told.push_str(
                "\n\nA replaced note reads by its first line; `ref` with its id brings it whole.",
            );
        }
        if self.hid {
            told.push_str(&format!("\n\n{unpathed}"));
        }
        told
    }

    fn outline_told(&self, left: usize, chars: usize, at_most: usize) -> String {
        let all = self.notes.len() + left;
        let mut told = format!(
            "\n\nIts {all} notes hold {chars} characters, past the {at_most} a read brings whole, \
             so here is one line each: `ref` with a note's id brings that one whole, and `notes: \
             0` with `chars` (up to {ASKED_AT_MOST}) brings them whole in parts, from the oldest."
        );
        if left > 0 {
            told.push_str(&format!(
                " The {left} oldest are not listed here; `cursor: 0` with `chars` starts with them."
            ));
        }
        for shown in &self.notes {
            told.push_str(&format!(
                "\n- {} «{}» ({} characters)",
                self.about(shown),
                shown.kept,
                shown.one.body.chars().count()
            ));
        }
        told
    }

    fn window_told(&self) -> String {
        let asked = self.mode != Mode::Standing;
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
            told.push_str(&match self.stated && !asked {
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
            told.push_str(&format!("\n\n({}) {}", self.about(shown), shown.kept));
        }
        let past_the_cap = self
            .notes
            .iter()
            .any(|shown| shown.cut && shown.one.body.chars().count() > NOTE_ASKED_UP_TO);
        if self.notes.iter().any(|shown| shown.cut) {
            told.push_str(&match (asked, past_the_cap) {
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
