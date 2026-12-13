//! What `task_create` and `task_update` say back about what they wrote or replaced.

use serde_json::{Value, json};
use tisty_core::event::Op;
use tisty_core::model::Tag;

use super::INBOX_TAG;
use super::chores::Drafted;

/// Each part as the answer lists it, and the line naming those whose deadline has already gone.
pub(super) fn parts_told(parts: &[Drafted]) -> (Vec<Value>, String) {
    let mut gone = Vec::new();
    let listed = parts
        .iter()
        .map(|one| {
            let mut told = json!({ "id": one.id.to_string(), "title": one.title });
            if deadline_gone(one).is_some() {
                told["overdue"] = json!(true);
                gone.push(format!("{:?}", one.title));
            }
            told
        })
        .collect();
    let said = match gone.is_empty() {
        true => String::new(),
        false => format!(
            " Past its deadline already, so read as overdue: {}.",
            gone.join(", ")
        ),
    };
    (listed, said)
}

/// A deadline already gone is kept as it was given, and the answer says it reads as overdue.
pub(super) fn deadline_gone(draft: &Drafted) -> Option<String> {
    let today = jiff::ZonedDateTime::now().date();
    draft
        .ops
        .iter()
        .find_map(|op| match op {
            Op::TaskAdd { id, d } if *id == draft.id => d.deadline.as_ref(),
            _ => None,
        })
        .map(tisty_core::DateSpec::date)
        .filter(|due| {
            tisty_core::standing::standing_on(None, Some(*due), today)
                == tisty_core::standing::Standing::Overdue
        })
        .map(|due| due.to_string())
}

/// Every tag the task was filed with, #agent first, then the ones asked for. On the person's
/// task #agent goes unsaid: what is theirs is not told as an agent's.
pub(super) fn tags_said(draft: &Drafted, for_person: bool) -> String {
    let tags: Vec<&str> = draft
        .ops
        .iter()
        .find_map(|op| match op {
            Op::TaskAdd { id, d } if *id == draft.id => Some(&d.tags),
            _ => None,
        })
        .into_iter()
        .flatten()
        .map(Tag::as_str)
        .collect();
    let ours = tags.iter().filter(|one| **one == INBOX_TAG && !for_person);
    ours.chain(tags.iter().filter(|one| **one != INBOX_TAG))
        .map(|one| format!("#{one}"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// How much of a replaced description comes back in `was`: enough to put it back by hand.
const WAS_AT_MOST: usize = 4_000;

/// The description a new one replaced, whole up to [`WAS_AT_MOST`] chars, else cut there and
/// sized, so an agent that overwrote it by mistake can still put it back.
pub(super) fn replaced(had: Option<&str>) -> (String, Value) {
    let Some(had) = had.filter(|one| !one.is_empty()) else {
        return (String::new(), json!({ "description": null }));
    };
    let chars = had.chars().count();
    let said = format!(", replacing {chars} chars");
    match chars > WAS_AT_MOST {
        false => (said, json!({ "description": had })),
        true => (
            format!("{said}; `was` holds its first {WAS_AT_MOST}"),
            json!({
                "description": had.chars().take(WAS_AT_MOST).collect::<String>(),
                "description_chars": chars,
            }),
        ),
    }
}
