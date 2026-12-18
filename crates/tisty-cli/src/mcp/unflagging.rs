use serde_json::{Value, json};
use tisty_core::Pen;
use tisty_core::event::Op;
use tisty_core::model::{Flagged, Kept};
use tisty_core::{Paths, State};

use super::asked::strings;
use super::jsonrpc::told;
use super::mistaken::{a_document, named_document};
use super::{Refused, hitch, opened};

/// Only a mark an agent left comes off here; the person's own marks are theirs to lift.
pub(super) fn unflag(paths: &Paths, args: &Value) -> Result<Value, Refused> {
    let docs = strings(args, "docs")?;
    if docs.is_empty() {
        return Err(Refused::Tool(
            "`action: \"unflag\"` needs `docs`, the documents or `sheet#heading` ideas whose \
             mark you left. Nothing changed."
                .into(),
        ));
    }
    let (state, mut store) = opened(paths)?;
    let mut ops = Vec::new();
    let mut lifted = Vec::new();
    for which in &docs {
        let (op, named) = lifted_from(&state, which)?;
        ops.push(op);
        lifted.push(named);
    }
    store.write_batch(ops).map_err(hitch)?;
    Ok(told(
        format!(
            "Took the mark off {}: it reads as before, with nothing waiting on the person.",
            lifted.join(", ")
        ),
        json!({ "docs": docs, "unflagged": true }),
    ))
}

fn lifted_from(state: &State, which: &str) -> Result<(Op, String), Refused> {
    let (doc, heading) = match which.split_once('#') {
        Some((doc, heading)) => (doc.trim(), Some(heading.trim())),
        None => (which.trim(), None),
    };
    let Some(kept) = named_document(state, doc) else {
        return Err(Refused::Tool(format!(
            "no document here is called {doc:?}, so there is no mark to lift. Nothing changed."
        )));
    };
    let named = a_document(kept);
    let Some(heading) = heading else {
        theirs_or_none(state, kept.flagged.as_ref(), &named)?;
        return Ok((Op::DocUnflag { id: kept.id }, named));
    };
    let Some(flagged) = flagged_idea(kept, heading) else {
        return Err(Refused::Tool(format!(
            "no idea headed {heading:?} on {named} carries a mark. Nothing changed."
        )));
    };
    theirs_or_none(state, Some(&flagged.mark), &named)?;
    Ok((
        Op::IdeaUnflag {
            id: kept.id,
            idea: flagged.idea.clone(),
        },
        format!("«{}» on {named}", flagged.idea.text),
    ))
}

fn flagged_idea<'a>(kept: &'a Kept, heading: &str) -> Option<&'a tisty_core::model::FlaggedIdea> {
    let bare = heading.trim_start_matches("[!IDEA]").trim();
    kept.ideas_flagged
        .iter()
        .find(|one| one.idea.heading.trim() == bare)
}

fn theirs_or_none(state: &State, mark: Option<&Flagged>, named: &str) -> Result<(), Refused> {
    match mark {
        None => Err(Refused::Tool(format!(
            "{named} carries no mark to lift. Nothing changed."
        ))),
        Some(mark) if !state.assistants.contains(&mark.by) => Err(Refused::Tool(format!(
            "the mark on {named} is the person's own, so lifting it is theirs. Nothing changed."
        ))),
        Some(_) => Ok(()),
    }
}
