use serde_json::Value;
use tisty_core::Pen;
use tisty_core::event::{ListAdd, Op};
use tisty_core::{Paths, State};
use ulid::Ulid;

use super::asked::text;
use super::{Refused, hitch, opened};

pub(super) fn asked(args: &Value) -> Result<bool, Refused> {
    match args.get("new_list") {
        None | Some(Value::Null) | Some(Value::Bool(false)) => Ok(false),
        Some(Value::Bool(true)) if text(args, "list").is_some() => Ok(true),
        Some(Value::Bool(true)) => Err(Refused::Tool(
            "`new_list` makes the list named in `list`, and none came. Nothing was written.".into(),
        )),
        Some(other) => Err(Refused::Tool(format!(
            "`new_list` is true or false, not {other}. Nothing was written."
        ))),
    }
}

/// A new list is made only under a name no list here already reads as, so a slip does not split one.
pub(super) fn not_alike(state: &State, name: &str) -> Result<(), Refused> {
    let wanted = tisty_core::text::folded(name.trim().trim_start_matches('@').trim());
    if wanted.is_empty() {
        return Err(Refused::Tool(
            "a list needs a name. Nothing was written.".into(),
        ));
    }
    let near = state
        .lists
        .values()
        .filter(|one| !one.archived)
        .find(|one| {
            let kept = tisty_core::text::folded(&one.name);
            kept != wanted && alike(&kept, &wanted)
        });
    match near {
        Some(one) => Err(Refused::Tool(format!(
            "{name:?} reads too close to the list {:?}, so no list was made and nothing was \
             written. Use that one, or ask the person for a name of its own.",
            one.name
        ))),
        None => Ok(()),
    }
}

pub(super) fn exists(state: &State, name: &str) -> bool {
    !state.list_called(name).is_empty()
}

pub(super) fn made_if_asked(paths: &Paths, args: &Value) -> Result<Option<String>, Refused> {
    if !asked(args)? {
        return Ok(None);
    }
    let name = text(args, "list").unwrap_or_default().trim().to_string();
    let (state, mut store) = opened(paths)?;
    if exists(&state, &name) {
        return Ok(None);
    }
    not_alike(&state, &name)?;
    store
        .write_one(Op::ListAdd {
            id: Ulid::generate(),
            d: ListAdd {
                name: name.clone(),
                order: state.next_list_order(),
                color: None,
            },
        })
        .map_err(hitch)?;
    Ok(Some(name))
}

fn alike(one: &str, other: &str) -> bool {
    let (a, b) = (one.chars().count(), other.chars().count());
    let shorter = a.min(b);
    let near = a.abs_diff(b) <= 2;
    (near && (one.contains(other) || other.contains(one)))
        || (shorter >= 4 && apart(one, other) <= 1 + shorter / 6)
}

fn apart(one: &str, other: &str) -> usize {
    let other: Vec<char> = other.chars().collect();
    let mut row: Vec<usize> = (0..=other.len()).collect();
    for (i, a) in one.chars().enumerate() {
        let mut last = row[0];
        row[0] = i + 1;
        for (j, b) in other.iter().enumerate() {
            let kept = row[j + 1];
            row[j + 1] = (last + usize::from(a != *b))
                .min(row[j] + 1)
                .min(row[j + 1] + 1);
            last = kept;
        }
    }
    row[other.len()]
}
