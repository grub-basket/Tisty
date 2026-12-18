//! What a task's index names so its pages need not be read to find it: the key notes of its parts
//! on a mother, and what its own page weighs and holds worth reading first.

use serde_json::{Value, json};
use tisty_core::model::{LogEntry, Task};

use super::super::looking::kept_here;
use super::super::task_reading::clipped;
use super::super::when;
use super::{KEY_NOTE_UP_TO, Reading, Shown, Told};
use tisty_core::api::documents::docs;
use tisty_core::api::tasks::mother;

impl Reading<'_> {
    /// The key notes of its parts, newest first, each told by its part: what a reader of the
    /// mother would otherwise open every part to find.
    pub(super) fn parts_key_notes(&self) -> Vec<(String, Value)> {
        let mut all: Vec<(jiff::Timestamp, String, Value)> = Vec::new();
        for part in mother::parts_of(self.state, self.task.id) {
            for note in mother::key_notes(part) {
                let Some(marked) = part.important(note.id) else {
                    continue;
                };
                let by = self.who(&marked.by, marked.via.as_deref(), marked.at);
                let (said, mut kept) = key_note(part, note, marked, by);
                kept["part"] = json!(part.id.to_string());
                all.push((marked.at, format!("\n- part {} · {said}", part.id), kept));
            }
        }
        all.sort_by_key(|(at, _, _)| std::cmp::Reverse(*at));
        all.into_iter()
            .map(|(_, said, kept)| (said, kept))
            .collect()
    }

    pub(super) fn parts_key_part(&self, keys: &[(String, Value)], shown: Shown, told: &mut Told) {
        if keys.is_empty() {
            return;
        }
        let listed = keys.len().min(shown.part_keys);
        let left = keys.len() - listed;
        if listed > 0 {
            told.text.push_str("\n\nKey notes of its parts:");
            for (said, _) in &keys[..listed] {
                told.text.push_str(said);
            }
            told.text.push_str(
                "\n(`workspace_read` with the part's id and a note's id as `ref` opens it whole.)",
            );
            told.whole.insert(
                "parts_key_notes".into(),
                json!(
                    keys[..listed]
                        .iter()
                        .map(|(_, kept)| kept)
                        .collect::<Vec<_>>()
                ),
            );
        }
        if left > 0 {
            told.text.push_str(&format!(
                "\n({left} key note(s) of its parts not listed here; each part's index lists its own.)"
            ));
            told.whole
                .insert("parts_key_notes_left".into(), json!(left));
        }
    }
}

/// A marked note by its first line and id; one replaced since is told by the note that replaced
/// it, so the index never names words that no longer stand.
pub(super) fn key_note(
    task: &Task,
    note: &LogEntry,
    marked: &tisty_core::model::Marked,
    by: Option<String>,
) -> (String, Value) {
    let mut now = note;
    while let Some(newer) = task.journal().find(|one| one.replaces == Some(now.id)) {
        now = newer;
    }
    let line = kept_here(&mother::first_line_of(&now.body));
    let (line, _) = clipped(&line, KEY_NOTE_UP_TO);
    let mut kept = json!({ "note": now.id.to_string(), "text": line, "at": when(marked.at) });
    let mut about = vec![when(marked.at)];
    if let Some(by) = by {
        about.push(format!("by {by}"));
        kept["by"] = json!(by);
    }
    if now.id != note.id {
        about.push(format!("replaced; it marked note {}", note.id));
        kept["replaced"] = json!(note.id.to_string());
    }
    let told = format!("note {} «{line}» ({})", now.id, about.join(", "));
    (told, kept)
}

// What the task's page weighs and holds worth reading first, and the short ways to it, so its
// page is opened for what it says rather than read whole to find it.
pub(super) fn page_weighed(
    file: &str,
    body: &str,
    weighed: Option<&docs::PageMarks>,
    document: &mut Value,
) -> String {
    let chars = body.chars().count();
    document["chars"] = json!(chars);
    let mut held = vec![format!("{chars} characters")];
    let mut marked = 0;
    if let Some(weighed) = weighed {
        let entries: usize = weighed.entries.values().sum();
        if entries > 0 {
            document["entries"] = json!(weighed.entries);
            let named = match entries {
                1 => "signed entry",
                _ => "signed entries",
            };
            held.push(format!(
                "{entries} {named} ({})",
                weighed
                    .entries
                    .iter()
                    .map(|(by, count)| format!("{count} by {by}"))
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
        marked = weighed.marks.len() + weighed.labels.len();
        if !weighed.marks.is_empty() {
            document["marks"] = json!(weighed.marks.len());
            held.push(format!("{} marked passage(s)", weighed.marks.len()));
        }
        if !weighed.labels.is_empty() {
            document["labels"] = json!(weighed.labels.len());
            held.push(format!("{} labelled line(s)", weighed.labels.len()));
        }
    }
    let marks = match marked {
        0 => String::new(),
        _ => "`view: \"marks\"` with that `doc` brings what is marked and labelled; ".into(),
    };
    let whole = match chars > super::super::WHOLE_UP_TO {
        true => format!("its outline, past {}", super::super::WHOLE_UP_TO),
        false => "it whole".into(),
    };
    format!(
        "\n\nIts page is {file:?}, {}: {marks}`workspace_search` with that `doc` and a `query` \
         finds a line; `workspace_read` with that `doc` brings {whole}.",
        held.join(", ")
    )
}
