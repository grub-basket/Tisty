use serde_json::{Value, json};
use tisty_core::Pen;
use tisty_core::model::{FLAG_REASONS, Kept, TaskId, reason_points_elsewhere};
use tisty_core::{Op, State};

use super::super::asked::text;
use super::super::jsonrpc::told;
use super::super::mistaken::named_task;
use super::super::{Refused, doc_named, hitch, named_all, opened, speaking_through};
use super::{many_docs, said_docs};

pub(in crate::mcp) fn flag_doc(paths: &tisty_core::Paths, args: &Value) -> Result<Value, Refused> {
    let (many, listed) = many_docs(args, "mark")?;
    let Some(body) = text(args, "body") else {
        return Err(Refused::Tool(
            "marking a document needs a `body`: what makes it old and how you know. Without it \
             the person has only your word and nothing to weigh it against."
                .into(),
        ));
    };
    let reason = match text(args, "reason") {
        Some(said) if FLAG_REASONS.contains(&said.as_str()) => Some(said),
        Some(said) => {
            return Err(Refused::Tool(format!(
                "`reason` is one of {} — not {said:?}.",
                FLAG_REASONS.join(", ")
            )));
        }
        None => {
            return Err(Refused::Tool(format!(
                "marking a document needs a `reason`, one of {}: why it is old, in a word the \
                 person can sort by. Send it with the `body` and the `docs`; `duplicate_of`, \
                 `moved` and `superseded` also need `instead`. Nothing was marked.",
                FLAG_REASONS.join(", ")
            )));
        }
    };
    if many
        .iter()
        .any(|one| super::super::ideas::names_an_idea(one))
    {
        return super::super::ideas::flag_ideas(paths, args, &many, listed, body, reason);
    }
    let (state, mut store) = opened(paths)?;
    if let Some(sheet) = many
        .iter()
        .find(|one| super::super::ideas::sheet_named(paths, &state, one).is_some())
    {
        return Err(super::super::ideas::whole_sheet_refused(&state, sheet));
    }
    let instead = instead_of(&state, args, reason.as_deref(), &many)?;

    let mut marking: Vec<(&Kept, &str)> = Vec::new();
    let mut already: Vec<String> = Vec::new();
    for which in &many {
        let Some(kept) = super::super::mistaken::named_document(&state, which) else {
            return Err(Refused::Tool(match named_task(&state, which) {
                Some(task) if !task.is_open() => format!(
                    "{which:?} is the task {:?}, not a document, and it is closed already: the \
                     archive keeps it, and erasing it is the person's. Nothing was marked.",
                    task.title
                ),
                Some(task) => format!(
                    "{which:?} is the task {:?}, not a document, and closing a task is the \
                     person's: `task_resolve` (`outcome: \"not_doing\"`) tells them why it should \
                     not be done. Nothing was marked.",
                    task.title
                ),
                None => format!(
                    "no document here is called {which:?}. `workspace_search` with a `query` finds \
                     one; nothing was marked."
                ),
            }));
        };
        super::super::agents_kept::left_out(&state, kept)?;
        if state.held_away(kept) {
            return Err(Refused::Tool(format!(
                "{} is already in the archive, so it is out of the way. Nothing was marked.",
                doc_named(&state, which)
            )));
        }
        match &kept.flagged {
            Some(_) => already.push(which.clone()),
            None => marking.push((kept, which)),
        }
    }
    let at = jiff::Timestamp::now();
    let me = store.device().clone();
    let ops: Vec<Op> = marking
        .iter()
        .map(|(kept, _)| Op::DocFlag {
            id: kept.id,
            d: tisty_core::event::Flag::new(body.clone())
                .said_by(at, me.clone())
                .through(speaking_through())
                .because(reason.clone(), instead.clone()),
        })
        .collect();
    if !ops.is_empty() {
        store.write_batch(ops).map_err(hitch)?;
    }

    let marked: Vec<String> = marking
        .iter()
        .map(|(_, which)| (*which).to_string())
        .collect();
    let skipped = match already.is_empty() {
        true => String::new(),
        false => format!(
            " Already marked and waiting for the person, so left as they were: {}.",
            named_all(&state, &already)
        ),
    };
    let (tongues, pointing) = left_behind(paths, &state, &marked);
    let mut said = match marked.is_empty() {
        true => format!("Nothing new was marked.{skipped}"),
        false => format!(
            "Marked {} as {}. Untouched, it still reads the same: the person sees the mark when \
             they open it, and deleting, archiving or taking the mark off are theirs{}.{skipped}",
            named_all(&state, &marked),
            reason_said(&state, reason.as_deref(), instead.as_deref()),
            match marked.len() {
                1 => "",
                _ => " — one click settles the set",
            }
        ),
    };
    if !tongues.is_empty() {
        said.push_str(&format!(
            " Its other languages stay unmarked and would be left alone once it goes: {}. Mark \
             them with the same reason, or carry what they say into the document that stays.",
            named_all(&state, &tongues)
        ));
    }
    if !pointing.is_empty() {
        said.push_str(&format!(
            " These still link to it and would point nowhere once it goes: {}. Change those \
             links to the document that holds it now.",
            named_all(&state, &pointing)
        ));
    }
    let mut kept = json!({
        "doc": said_docs(&marked, listed),
        "flagged": !marked.is_empty(),
        "reason": reason,
        "instead": instead,
        "skipped": already,
    });
    if !tongues.is_empty() {
        kept["languages_left"] = json!(tongues);
    }
    if !pointing.is_empty() {
        kept["pointed_at_by"] = json!(pointing);
    }
    Ok(told(said, kept))
}

// Deleting a document takes it alone: its other languages and the links to it stay behind.
fn left_behind(
    paths: &tisty_core::Paths,
    state: &State,
    marked: &[String],
) -> (Vec<String>, Vec<String>) {
    let roots: Vec<tisty_core::model::DocId> = state
        .docs
        .values()
        .filter(|one| marked.contains(&one.file))
        .map(|one| one.translation_of.unwrap_or(one.id))
        .collect();
    let tongues = state
        .docs
        .values()
        .filter(|one| roots.contains(&one.translation_of.unwrap_or(one.id)))
        .filter(|one| one.flagged.is_none() && !marked.contains(&one.file))
        .map(|one| one.file.clone())
        .collect();
    let base = super::super::brain::base(paths);
    let mut pointing: Vec<String> = marked
        .iter()
        .flat_map(|one| super::pointed_from(paths, state, one, base.as_ref()))
        .filter(|one| !marked.contains(one))
        .collect();
    pointing.sort();
    pointing.dedup();
    (tongues, pointing)
}

pub(in crate::mcp) fn instead_of(
    state: &State,
    args: &Value,
    reason: Option<&str>,
    many: &[String],
) -> Result<Option<String>, Refused> {
    let Some(instead) = text(args, "instead") else {
        return match reason.is_some_and(reason_points_elsewhere) {
            true => Err(Refused::Tool(format!(
                "a document marked {} points at what holds it now: send `instead`, the id of \
                 that document or task.",
                reason.unwrap_or_default()
            ))),
            false => Ok(None),
        };
    };
    if many.contains(&instead) {
        return Err(Refused::Tool(
            "`instead` names one of the documents being marked; it has to be what holds them \
             now."
                .into(),
        ));
    }
    let doc = super::super::mistaken::named_document(state, &instead);
    let task = instead
        .parse::<TaskId>()
        .ok()
        .and_then(|id| state.tasks.get(&id))
        .filter(|one| !one.hidden);
    // What a mark points at has to be able to hold what moved, or deleting the mark loses it.
    if doc.is_some_and(|one| one.flagged.is_some() || state.held_away(one)) {
        return Err(Refused::Tool(
            "`instead` names a document that is marked or put away itself; point at the one \
             that stays."
                .into(),
        ));
    }
    if task.is_some_and(|one| !one.is_open()) {
        return Err(Refused::Tool(
            "`instead` names a closed task, which takes nothing more; point at an open task, or \
             mark the document `obsolete` if nothing in it needs keeping."
                .into(),
        ));
    }
    match doc.is_some() || task.is_some() {
        true => Ok(Some(instead)),
        false => Err(Refused::Tool(format!(
            "`instead` is {instead:?}, and no document or task here has that id. \
             `workspace_search` gives them."
        ))),
    }
}

pub(in crate::mcp) fn reason_said(
    state: &State,
    reason: Option<&str>,
    instead: Option<&str>,
) -> String {
    let there = instead.map(|one| match one.parse::<TaskId>() {
        Ok(id) => state
            .tasks
            .get(&id)
            .filter(|task| !task.hidden)
            .map_or_else(
                || one.to_string(),
                |task| format!("the task {:?}", task.title),
            ),
        Err(_) => match super::super::mistaken::named_document(state, one) {
            Some(_) => doc_named(state, one),
            None => one.to_string(),
        },
    });
    let there = there.unwrap_or_default();
    match reason {
        Some("duplicate_of") => format!("a duplicate of {there}"),
        Some("moved") => format!("moved to {there}"),
        Some("superseded") => format!("replaced by {there}"),
        Some("wrong") => "wrong".into(),
        Some("obsolete") => "obsolete".into(),
        Some("scratch") => "a scratch".into(),
        _ => "having had its day".into(),
    }
}
