use serde_json::{Value, json};

use tisty_core::beside::{Carried, written_as_code};
use tisty_core::{Op, Paths, State, Store};
use ulid::Ulid;

use super::super::asked::text;
use super::super::jsonrpc::told;
use super::super::mistaken::no_document_called;
use super::super::sectioned;
use super::super::{
    Refused, UNSETTLED, WHOLE_UP_TO, by_how_much, doc_named, doc_titled, folder_named,
    for_the_person, grew, hitch, left_loose, link_for_the_person, loose_words, named_doc,
    named_twice, opened, retold, room_for_a_notice, trail, twice_words, up_named, when, with_echo,
    wrapped, written_name, written_title, wrote,
};

// What the answer carries is what a reading back would bring, so it says so and saves the call.
const READ_BACK_NOT_NEEDED: &str = " Its title, place and print are here: no need to read it back.";

pub(in crate::mcp) fn write_doc(paths: &Paths, args: &Value) -> Result<Value, Refused> {
    match text(args, "translation_of") {
        Some(of) if text(args, "doc").is_none() => {
            super::tongues::translation_written(paths, args, &of)
        }
        _ => written_doc(paths, args, None),
    }
}

/// An import has judged the subject already, and the files it copied are told with the document.
pub(super) fn written_doc(
    paths: &Paths,
    args: &Value,
    imported: Option<Vec<Op>>,
) -> Result<Value, Refused> {
    let Some(body) = text(args, "body") else {
        return Err(Refused::Tool("a document needs a `body`.".into()));
    };
    let body = tisty_core::speaking::turned(&body);
    let (state, mut store) = opened(paths)?;

    keeps(&body)?;
    if tisty_core::agents::Card::of(&body).is_some() {
        return Err(Refused::Tool(
            "a body with an `agent:` line is an assistant's own file, which only the person makes, \
             in AGENTS. Write it without that line, or tell the person what the file should say."
                .into(),
        ));
    }

    let body = match warned(paths, &body).and_then(|notice| warned_into("", &body, &notice)) {
        Some(made) => made,
        None => body,
    };

    if let Some(which) = text(args, "doc") {
        if !super::compacting::compacting(args) {
            keeps_enough(paths, &state, &which, &body, args)?;
        }
        let mut first = None;
        if let Some(kept) = super::super::mistaken::named_document(&state, &which) {
            super::super::agents_kept::left_out(&state, kept)?;
            first = super::compacting::correcting(paths, kept, args);
            if first.is_none() {
                super::compacting::released(&state, kept, args, &mut store)?;
            }
        }
        if super::compacting::compacting(args) {
            return super::compacting::compacted(
                paths, args, &state, &mut store, &which, &body, first,
            );
        }
        return over_again(paths, args, &state, &mut store, &which, &body);
    }
    super::compacting::not_alone(args)?;
    if text(args, "print").is_some() {
        return Err(Refused::Tool(
            "`print` says which body you mean to replace, so it needs the `doc` it belongs to. Without one, `doc_create` writes a new document."
                .into(),
        ));
    }

    let (folder, page_of) = where_it_lands(paths, &state, args)?;
    super::super::diary::may_start(&body)?;
    if super::super::ideas::is_sheet(&body) {
        let placed = folder.is_some() || page_of.is_some();
        super::super::ideas::sheet_may_start(paths, &state, placed)?;
    }
    if imported.is_none() {
        super::compacting::subject_free(&state, args, &body)?;
    }
    let by = super::super::writing(paths);
    let made = tisty_core::docs::create_by(&paths.docs(), &by, store.device(), &body).map_err(|e| match e {
        tisty_core::Error::DocumentTooBig { limit, .. } => Refused::Tool(format!(
            "that body is past the {limit} bytes Tisty can open. Send a shorter document, or split it into pages."
        )),
        other => hitch(other),
    })?;
    let order = tisty_core::order::last_of(
        state
            .docs
            .values()
            .filter(|one| one.page_of == page_of && (page_of.is_some() || one.folder == folder))
            .map(|one| one.order.as_str()),
    );
    let id = Ulid::generate();
    let add = Op::DocAdd {
        id,
        d: tisty_core::event::DocAdd {
            step_of: None,
            wrote: None,
            guest: false,
            sown: false,
            made: None,
            by: state.signed.alias.clone(),
            file: made.id.clone(),
            order,
            said: Some(tisty_core::event::Said::of(&body)),
            folder,
            page_of,
            task_of: None,
            edited: None,
        },
    };
    let added = match imported {
        Some(mut ops) => {
            ops.push(add);
            store.append_batch(ops).map(|_| ())
        }
        None => store.append(add).map(|_| ()),
    };
    if let Err(e) = added
        && !wrote(&mut store, id)
    {
        let _ = tisty_core::docs::remove(&paths.docs(), &made.id);
        tisty_core::history::forget(paths.data(), &made.id);
        return Err(hitch(e));
    }

    let mut named_there = None;
    if let Some(up) = page_of
        .and_then(|up| state.docs.get(&up))
        .map(|up| up.file.clone())
    {
        let said = tisty_core::docs::name_at_end(
            &paths.docs(),
            &crate::mcp::writing(paths),
            &up,
            &[made.id.as_str()],
        );
        if let Ok(tisty_core::docs::Naming::Wrote { whole, .. }) = &said {
            // The page and its card are already written; refusing now would have a retry write
            // both a second time, and where they sit settles by itself on the next write or open.
            if let Ok(events) = store.read_all() {
                let _ = retold(&tisty_core::State::replay(&events), &mut store, &up, whole);
            }
        }
        named_there = said.ok();
    }
    let named_there = named_there.unwrap_or(tisty_core::docs::Naming::Nothing);

    let where_at = folder.map(|at| trail(&state, at));
    let under = page_of.and_then(|up| named_doc(&state, up));
    let held_by = page_of.and_then(|up| up_named(&state, up));
    Ok(told(
        format!(
            "{}{READ_BACK_NOT_NEEDED}",
            match (&held_by, &where_at) {
                (Some(named), _)
                    if matches!(named_there, tisty_core::docs::Naming::Wrote { .. }) =>
                {
                    format!(
                        "Wrote the document {:?}, a page of {named}, and named it at the end of that \
                     document. Where a page is named is where it sits. [{}]",
                        made.title, made.id
                    )
                }
                (Some(named), _) => format!(
                    "Wrote the document {:?} [{}], a page of {named}, but no line naming it was \
                 written, so it is loose: {}. Name it with `doc_organize` (`action: \"add_page\"`) once that is dealt with.",
                    made.title,
                    made.id,
                    match named_there {
                        tisty_core::docs::Naming::Fenced =>
                            "that document ends inside a fence, and a line in code is not a way in",
                        tisty_core::docs::Naming::WouldRename =>
                            "that document says nothing a title could come from yet, so the line \
                         would have become its title",
                        _ => "that document could not be read back",
                    }
                ),
                (None, Some(named)) => format!(
                    "Wrote the document {:?} in the folder {named}. [{}]",
                    made.title, made.id
                ),
                (None, None) => format!(
                    "Wrote the document {:?}.{} [{}]",
                    made.title,
                    match super::super::ideas::is_sheet(&body) {
                        true => String::new(),
                        false => super::super::placing::loose_doc(&state, &made.title, &body),
                    },
                    made.id
                ),
            }
        ),
        json!({
            "for_the_person": match (under.as_deref(), &where_at) {
                (Some(up), _) => format!(
                    "the document {:?}, a page of {}",
                    made.title,
                    doc_titled(&state, up)
                ),
                (None, Some(named)) => format!("the document {:?}, in the folder {named}", made.title),
                (None, None) => format!("the document {:?}, outside any folder", made.title),
            },
            "link_for_the_person": tisty_core::address::linked(
                &made.title,
                &tisty_core::address::of_placed(&state, folder, page_of, Some(&made.title), &made.id),
            ),
            "doc": made.id,
            "title": made.title,
            "folder": where_at,
            "page_of": under,
            "print": tisty_core::docs::read(&paths.docs(), &made.id)
                .map(|one| tisty_core::attach::printed(one.as_bytes()))
                .unwrap_or_default(),
        }),
    ))
}

/// Every write keeps what the document said before it, and until now nothing could reach it.
/// Restoring keeps the body it replaces in turn, so this undoes itself when it was the wrong call.
pub(in crate::mcp) fn restore_doc(paths: &Paths, args: &Value) -> Result<Value, Refused> {
    let Some(which) = text(args, "doc") else {
        return Err(Refused::Tool(
            "going back needs the `doc` name of the document to put back.".into(),
        ));
    };
    let (which, a_task_s) = super::compacting::page_to_restore(paths, &which)?;
    let version = text(args, "version");
    if version.is_none()
        && a_task_s
        && let Some(slot) = tisty_core::docs::read_notes_before(paths.data(), &which)
        && let Ok(now) = tisty_core::docs::read(&paths.docs(), &which)
        && let Some(body) = tisty_core::assistant_notes::swapped(&now, &slot.after, &slot.before)
        && !super::versions::undoes_a_going_back(paths, &which, &now)
            .is_some_and(|back| super::compacting::only_the_notes(&now, &back.body).is_ok())
    {
        return notes_put_back(paths, &which, &slot, &now, &body);
    }
    let (state, mut store) = opened(paths)?;
    let kept = match a_task_s {
        true => state.docs.values().find(|one| one.file == which),
        false => super::super::mistaken::named_document(&state, &which),
    };
    let Some(kept) = kept else {
        return Err(Refused::Missing(
            super::super::mistaken::no_document_called(&state, &which),
        ));
    };
    super::super::agents_kept::left_out(&state, kept)?;
    let named = doc_named(&state, &which);
    let past = match &version {
        Some(asked) => Some(super::versions::kept_here(
            paths, &state, &store, kept, asked,
        )?),
        None => None,
    };
    let (was, left) = match &past {
        Some(one) => (one.body.clone(), None),
        None => match tisty_core::history::back(paths.data(), &which) {
            Some(tisty_core::history::Before { body, left }) => (body, left),
            None => {
                return Err(Refused::Tool(format!(
                    "nothing is kept beside {named} to go back to. Only a write that replaced a \
                     body is held, and adding to the end — `doc_edit` (`mode: \"append\"`), or a \
                     file kept with `file_transfer` (`action: \"attach\"`) — replaces nothing."
                )));
            }
        },
    };
    let now = tisty_core::docs::read(&paths.docs(), &which).map_err(hitch)?;
    // Going back keeps the task the document goes with today.
    let was = match a_task_s {
        true => was,
        false => tisty_core::task_docs::with_task_kept(&now, &was),
    };
    let toggling =
        past.is_none() && super::versions::undoes_a_going_back(paths, &which, &now).is_some();
    if a_task_s {
        super::compacting::only_the_notes(&now, &was).map_err(|refused| {
            match (&past, toggling) {
                (Some(_), _) => Refused::Tool(format!(
                    "going back by a task's id reaches only the assistant's notes, and that \
                     version differs elsewhere too — its steps, or the person's words. Nothing \
                     was changed. To take the whole page back, steps and all, send its own name, \
                     `{which}`, as `doc`."
                )),
                (None, true) => Refused::Tool(format!(
                    "the page was last moved between two of its versions whole, steps and all, by \
                     its own name, and a task's id reaches only the assistant's notes. Nothing \
                     was changed. Move it back and forth by that name: `doc_edit` (`mode: \
                     \"restore\"`) with `{which}` as `doc`."
                )),
                (None, false) => refused,
            }
        })?;
    }
    if tisty_core::docs::unchanged(&now, &was) {
        return Err(Refused::Tool(match &past {
            Some(one) => format!(
                "{named} already says what version {} says, so there is nothing to go back to.",
                one.short()
            ),
            None => format!(
                "{named} already says what is kept beside it, so there is nothing to go back to."
            ),
        }));
    }
    if past.is_some() {
        super::compacting::not_while_awaiting(&state, kept)?;
    }
    // Adding to the end keeps nothing, and neither does the window's own save. Either one leaves
    // the kept body further back than one step, and putting it back would take their writing too.
    let print = tisty_core::attach::printed(now.as_bytes());
    let more = past.is_none() && left.as_deref() != Some(print.as_str());
    let asked = args
        .get("even_if_more")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    if more && !asked {
        return Err(Refused::Tool(format!(
            "{named} has been written since the body kept beside it was set aside, so going \
             back would undo that writing as well and not only the one write. Nothing was \
             changed. Read it and edit the part that is wrong instead — or send \
             `even_if_more` to go back over all of it, which is itself kept and can be undone \
             the same way."
        )));
    }

    super::super::ideas::brings_back_no_idea(&state, &which, &now, &was)?;
    let mut said = over_again(
        paths,
        &json!({ "print": print }),
        &state,
        &mut store,
        &which,
        &was,
    )?;
    if let Some(one) = &past {
        let whole = tisty_core::docs::read(&paths.docs(), &which).unwrap_or_default();
        if now == whole {
            return Err(Refused::Tool(format!(
                "{named} already says what version {} says, with the lines naming its pages, so \
                 nothing was changed.",
                one.short()
            )));
        }
        if super::task_pages::page_named("doc_edit", args).is_none() {
            super::versions::went_back(paths, &which, &now, &whole);
        }
    }
    if kept
        .compacted
        .as_ref()
        .is_some_and(|one| one.undone_by(&now, &was))
        && let Err(e) = store.append(Op::DocUncompacted { id: kept.id })
    {
        tisty_core::witness::warn(
            tisty_core::witness::channel::DOOR,
            "a document went back past its compaction but the mark stayed",
            &[("code", tisty_core::witness::Fact::Code(e.coded()))],
        );
    }
    if past.is_none()
        && !toggling
        && kept.compacted.is_none()
        && let Some(mark) = compaction_put_back(&store, kept.id, &was)
        && let Err(e) = store.append(mark)
    {
        tisty_core::witness::warn(
            tisty_core::witness::channel::DOOR,
            "a compaction came back but its mark could not be kept",
            &[("code", tisty_core::witness::Fact::Code(e.coded()))],
        );
    }
    if more {
        if let Some(text) = said["content"][0]["text"].as_str() {
            said["content"][0]["text"] = json!(format!(
                "{text} That went back over writing done since, which was what `even_if_more` \
                 asked for: what it wrote over is kept in turn, so calling this again puts it \
                 back."
            ));
        }
        said["structuredContent"]["over_more_than_one_write"] = json!(true);
    }
    if let Some(one) = &past {
        let went = " It went back over everything written since: what it wrote over is kept in \
                    turn, so `doc_edit` (`mode: \"restore\"`) without `version` puts it back.";
        for at in ["/content/0/text", "/structuredContent/said"] {
            if let Some(Value::String(text)) = said.pointer_mut(at) {
                text.push_str(went);
            }
        }
        let mut back_to = serde_json::Map::new();
        one.row.told_into(&mut back_to);
        said["structuredContent"]["went_back_to"] = Value::Object(back_to);
    }
    let whole = tisty_core::docs::read(&paths.docs(), &which).unwrap_or_default();
    let undone = super::versions::writes_oldest_first(&state, &store, kept.id)
        .into_iter()
        .rev()
        .find(|one| one.print.as_deref() == Some(print.as_str()));
    let write = match &undone {
        Some(one) => format!(
            "{} of {}",
            match &one.by_another {
                Some(by) => format!("the write by {by}"),
                None => "your write".to_string(),
            },
            when(one.at)
        ),
        None => "its last write".to_string(),
    };
    let opening = match (&past, toggling) {
        (Some(one), _) => format!("Went back to version {} of {named}", one.short()),
        (None, true) => {
            format!("Went back to what {named} said before {write}, itself a going back")
        }
        (None, false) => format!("Went back to what {named} said before {write}"),
    };
    went_back_said(
        &mut said,
        &format!("{opening}, {}.", by_how_much(&now, &whole)),
    );
    if past.is_none() {
        said["structuredContent"]["undid"] = json!({
            "by": undone.as_ref().map(|one| one.by_another.clone().unwrap_or_else(|| "you".into())),
            "written": undone.as_ref().map(|one| when(one.at)),
        });
    }
    Ok(said)
}

// What over_again says first is that it wrote the body again, which tells nothing of where it went.
fn went_back_said(said: &mut Value, opening: &str) {
    for at in ["/content/0/text", "/structuredContent/said"] {
        if let Some(Value::String(text)) = said.pointer_mut(at)
            && let Some((_, rest)) = text.split_once(" again, whole.")
        {
            *text = format!("{opening}{rest}");
        }
    }
}

// Going back over an undone compaction brings it back to wait for the person, unless they kept it.
fn compaction_put_back(store: &Store, id: tisty_core::model::DocId, body: &str) -> Option<Op> {
    let print = tisty_core::attach::printed(body.as_bytes());
    let mut last = None;
    let mut written_since = false;
    let mut kept = false;
    for one in store.read_all().ok()? {
        match one.op {
            Op::DocCompacted {
                id: was,
                print,
                before,
            } if was == id => {
                last = Some((print, before));
                written_since = false;
                kept = false;
            }
            Op::DocSaid { id: was, d } if was == id => {
                written_since |= last.as_ref().is_some_and(|(at, _)| d.print != *at);
            }
            Op::DocUncompacted { id: was } if was == id => kept |= !written_since,
            _ => {}
        }
    }
    let (at, before) = last.filter(|_| !kept)?;
    (at.as_deref() == Some(print.as_str())).then_some(Op::DocCompacted {
        id,
        print: at,
        before,
    })
}

fn notes_put_back(
    paths: &Paths,
    which: &str,
    slot: &tisty_core::docs::NotesBefore,
    now: &str,
    body: &str,
) -> Result<Value, Refused> {
    let (state, mut store) = opened(paths)?;
    let task = super::super::page_task(&state, which)
        .map_or_else(|| format!("[{which}]"), |one| format!("{:?}", one.title));
    let print = tisty_core::attach::printed(now.as_bytes());
    let said = over_again(
        paths,
        &json!({ "print": print }),
        &state,
        &mut store,
        which,
        body,
    )?;
    let back = tisty_core::docs::NotesBefore {
        before: slot.after.clone(),
        after: slot.before.clone(),
        undone: !slot.undone,
    };
    tisty_core::docs::keep_notes_before(paths.data(), which, &back).map_err(hitch)?;
    super::super::task_notes::left_as_assistants(paths, which, now, body);
    let mut kept = said["structuredContent"].clone();
    kept["notes_put_back"] = json!(true);
    Ok(told(
        format!(
            "Swapped the assistant's notes on {task}'s page back to what the digest wrote over; \
             the notes added after it, its steps, ticks and the person's words stay as they are. \
             Calling this again swaps the digest back in."
        ),
        kept,
    ))
}

pub(in crate::mcp) fn append_doc(paths: &Paths, args: &Value) -> Result<Value, Refused> {
    let Some(which) = text(args, "doc") else {
        return Err(Refused::Tool(
            "adding to a document needs its `doc` name.".into(),
        ));
    };
    let Some(body) = super::super::asked::body(args, "body") else {
        return Err(Refused::Tool("adding needs `content` to add.".into()));
    };
    let said = body;
    let body = tisty_core::speaking::turned(&said);
    let (state, mut store) = opened(paths)?;
    if let Some(task) = super::super::task_notes::task_named(&state, &which) {
        keeps(&body)?;
        let under = text(args, "under");
        let replace = args
            .get("replace")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let noted = super::super::task_notes::noted_on_page(
            paths,
            &state,
            &mut store,
            task,
            &body,
            under.as_deref(),
            (replace, text(args, "print").as_deref()),
        )?;
        let filed = super::super::ideas::filed_off(paths, &state, &mut store, &said, &which);
        return Ok(super::super::ideas::filed_too(noted, filed));
    }
    if args.get("replace").and_then(Value::as_bool) == Some(true) {
        return Err(Refused::Tool(
            "`digest_task_notes` writes the assistant's notes on a task's page again, so it needs \
             a task's id in `doc`. A document's passage is changed with `doc_edit` (`mode: \"patch\"`)."
                .into(),
        ));
    }
    if super::super::ideas::reserved(&which)
        && super::super::mistaken::named_document(&state, &which).is_none()
        && super::super::ideas::sheet(paths, &state).is_none()
    {
        drop(store);
        return super::super::ideas::jotted_on_a_new_sheet(paths, args, &said);
    }
    let Some(kept) = super::super::mistaken::named_document(&state, &which) else {
        return Err(Refused::Tool(no_document_called(&state, &which)));
    };
    super::super::agents_kept::left_out(&state, kept)?;
    let named = doc_named(&state, &which);
    if state.held_away(kept) {
        return Err(super::put_away(&state, kept, &named));
    }
    super::compacting::released(&state, kept, args, &mut store)?;
    if state.shut(kept.id) {
        return Err(Refused::Tool(format!(
            "{named} is locked. The person shut it so nothing writes in it — not the \
             window, not you. Ask them to unlock it if it truly has to change."
        )));
    }
    let before = tisty_core::docs::read(&paths.docs(), &which).unwrap_or_default();
    if super::super::ideas::is_sheet(&before) {
        return super::super::ideas::jotted_on(paths, &state, &mut store, kept, &said, args);
    }
    if super::super::diary::in_the_diary(paths, &state, &which) {
        return super::super::diary::written_on_day(paths, &state, &mut store, kept, &body, args);
    }
    keeps(&body)?;

    let body = match warned(paths, &body).and_then(|notice| warned_into(&before, &body, &notice)) {
        Some(made) => made,
        None => body,
    };

    let under = text(args, "under");
    let mut why = None;
    let whole = match &under {
        None => tisty_core::docs::append(&paths.docs(), &crate::mcp::writing(paths), &which, &body),
        Some(under) => {
            tisty_core::docs::amend(&paths.docs(), &crate::mcp::writing(paths), &which, |was| {
                match under_a_heading(was, under, &body) {
                    Ok(whole) if tisty_core::docs::speaks(was).is_ok() => {
                        match tisty_core::docs::speaks(&whole) {
                            Ok(()) => Some(whole),
                            Err(unsaid) => {
                                why = Some(not_spoken(unsaid, &whole));
                                None
                            }
                        }
                    }
                    Ok(whole) => Some(whole),
                    Err(said) => {
                        why = Some(said);
                        None
                    }
                }
            })
            .map(|made| made.unwrap_or_default())
        }
    }
    .map_err(|e| match e {
        tisty_core::Error::DocumentTooBig { limit, .. } => Refused::Tool(format!(
            "that would take the document past the {limit} bytes Tisty can open. Write a new \
             document instead of growing this one."
        )),
        other => hitch(other),
    })?;
    if let Some(said) = why {
        return Err(Refused::Tool(said));
    }

    // The text is already written: refusing here would have a dutiful retry add it twice.
    let settled = retold(&state, &mut store, &which, &whole).is_ok();
    let anew = super::named_anew(paths, &state, &mut store, &which, &whole);
    let twice = named_twice(&state, &which, &whole);
    let filed = super::super::ideas::filed_off(paths, &state, &mut store, &said, &which);

    Ok(told(
        format!(
            "Added {} {}, {}. Nothing that was there changed.{}{}{}{}",
            match &under {
                Some(under) => format!("under {under:?} in"),
                None => "to the end of".into(),
            },
            written_name(&state, &which, &whole),
            by_how_much(&before, &whole),
            twice_words(&state, &twice) + &anew,
            filed.as_ref().map_or("", |one| one.said.as_str()),
            if settled { "" } else { UNSETTLED },
            wrapped(&body)
        ),
        with_echo(
            {
                let mut kept = json!({
                    "for_the_person": for_the_person(&state, &which, &written_title(&state, &which, &whole)),
                    "link_for_the_person": link_for_the_person(&state, &which, &written_title(&state, &which, &whole)),
                    "doc": which,
                    "title": written_title(&state, &which, &whole),
                    "chars": whole.chars().count(),
                    "lines": whole.lines().count(),
                    "grew": grew(&before, &whole),
                    "print": tisty_core::attach::printed(whole.as_bytes()),
                });
                if let Some(one) = &filed {
                    kept["idea_filed"] = json!(one.off);
                }
                kept
            },
            args,
            &before,
            &whole,
        ),
    ))
}

pub(super) fn over_again(
    paths: &Paths,
    args: &Value,
    state: &tisty_core::State,
    store: &mut tisty_core::Store,
    which: &str,
    body: &str,
) -> Result<Value, Refused> {
    let Some(kept) = super::super::mistaken::named_document(state, which) else {
        return Err(Refused::Tool(no_document_called(state, which)));
    };
    let called = doc_named(state, which);
    if state.held_away(kept) {
        return Err(super::put_away(state, kept, &called));
    }
    if state.shut(kept.id) {
        return Err(Refused::Tool(format!(
            "{called} is locked. The person shut it so nothing writes in it — not the \
             window, not you. Ask them to unlock it if it truly has to change."
        )));
    }
    if text(args, "folder").is_some() || text(args, "page_of").is_some() {
        return Err(Refused::Tool(format!(
            "replacing the body of {called} does not move it. `doc_organize` (`action: \"file\"`) \
             puts a document in a folder and `action: \"add_page\"` makes it a page."
        )));
    }
    let Some(print) = text(args, "print") else {
        return Err(Refused::Tool(format!(
            "replacing the body of {called} needs the `print` you read it at, which `workspace_read` \
             hands back beside the text. Read it, then send that print with the new body."
        )));
    };
    let print = super::widened_print(paths, which, &print);

    let named = tisty_core::refs::papers(body);
    // A compaction leaves out on purpose the pages it marked; only unmarked ones keep a line.
    let compacting = super::compacting::compacting(args);
    let loose: Vec<&tisty_core::model::Kept> = state
        .pages_of(kept.id)
        .into_iter()
        .filter(|one| !named.contains(&one.file))
        .filter(|one| !(compacting && one.flagged.is_some()))
        .collect();
    let walled_off = tisty_core::docs::ends_fenced(body);
    let adrift: Vec<String> = match walled_off {
        true => loose.iter().map(|one| one.file.clone()).collect(),
        false => Vec::new(),
    };
    let loose: Vec<&tisty_core::model::Kept> = match walled_off {
        true => Vec::new(),
        false => loose,
    };
    let body = &match loose.is_empty() {
        true => body.to_string(),
        false => {
            let cards = loose
                .iter()
                .map(|one| {
                    let title = tisty_core::docs::read(&paths.docs(), &one.file)
                        .map(|body| tisty_core::docs::titled(&body))
                        .unwrap_or_default();
                    tisty_core::refs::card(&one.file, &title)
                })
                .collect::<Vec<_>>()
                .join(
                    "
",
                );
            format!(
                "{}

{cards}
",
                body.trim_end()
            )
        }
    };
    let kept_back: Vec<String> = loose.iter().map(|one| one.file.clone()).collect();
    let was = tisty_core::docs::read(&paths.docs(), which).unwrap_or_default();
    super::super::ideas::keeps_every_idea(state, which, &was, body)?;
    super::super::diary::body_kept(&was, body)?;

    let made = tisty_core::docs::rewrite(
        &paths.docs(),
        &crate::mcp::writing(paths),
        which,
        body,
        &print,
    )
    .map_err(hitch)?;
    match made {
        tisty_core::docs::Rewrite::Moved => Err(Refused::Tool({
            let now = tisty_core::docs::read(&paths.docs(), which).unwrap_or_default();
            let shown = match now.chars().count() > WHOLE_UP_TO {
                true => format!(
                    "what is in it now:

{}",
                    said_outline(&now)
                ),
                false => format!(
                    "what it says now:

{now}"
                ),
            };
            format!(
                "{called} does not read as it did when you took that print — the person, or another agent, wrote in it since. Nothing was changed, and nothing of theirs was lost. Here is {shown}

print: {}",
                tisty_core::attach::printed(now.as_bytes())
            )
        })),
        tisty_core::docs::Rewrite::Made { whole, .. } => {
            let settled = retold(state, store, which, &whole).is_ok();
            let anew = super::named_anew(paths, state, store, which, &whole);
            let twice = named_twice(state, which, &whole);
            Ok(told(
                format!(
                    "Wrote {} again, whole. {}{}{}{}{}",
                    written_name(state, which, &whole),
                    "What it said before is kept in its history on this machine: \
                     `doc_edit` (`mode: \"restore\"`) puts it back.",
                    twice_words(state, &twice) + &anew,
                    match kept_back.is_empty() {
                        true => String::new(),
                        false => format!(
                            " The body you sent named none of {}, which are pages of it, so their lines were put back at the end rather than left with nothing pointing at them. Move them with `doc_edit` (`mode: \"patch\"`) if they belong somewhere else.",
                            kept_back.join(", ")
                        ),
                    },
                    match walled_off {
                        false => String::new(),
                        true => format!(
                            " It ends inside a fence, so a line naming a page would have been written as code rather than as a way in: {} are pages of it that nothing now names. Close the fence and write those lines where they belong.",
                            adrift.join(", ")
                        ),
                    },
                    if settled { "" } else { UNSETTLED }
                ),
                json!({
                "for_the_person": for_the_person(state, which, &written_title(state, which, &whole)),
                "link_for_the_person": link_for_the_person(state, which, &written_title(state, which, &whole)),
                "doc": which,
                "title": written_title(state, which, &whole),
                "chars": whole.chars().count(),
                "lines": whole.lines().count(),
                "print": tisty_core::attach::printed(whole.as_bytes()),
                "pages_kept_back": kept_back,
                }),
            ))
        }
    }
}

const SHORTER_BY_AT_LEAST: usize = 200;

// A rewrite keeps one step back, and a later write takes that too: dropping most of a body is compact's.
fn keeps_enough(
    paths: &Paths,
    state: &State,
    which: &str,
    body: &str,
    args: &Value,
) -> Result<(), Refused> {
    if args.get("even_if_shorter").and_then(Value::as_bool) == Some(true) {
        return Ok(());
    }
    let Some(kept) = super::super::mistaken::named_document(state, which) else {
        return Ok(());
    };
    let Ok(was) = tisty_core::docs::read(&paths.docs(), &kept.file) else {
        return Ok(());
    };
    let now = tisty_core::attach::printed(was.as_bytes());
    if !text(args, "print").is_some_and(|said| super::same_print(&said, &now)) {
        return Ok(());
    }
    let (before, after) = (was.chars().count(), body.chars().count());
    let halved = after * 2 < before && before - after >= SHORTER_BY_AT_LEAST;
    let lost = super::compacting::links_lost(state, kept, &was, body);
    if !halved && lost.is_empty() {
        return Ok(());
    }
    let named = doc_named(state, which);
    Err(Refused::Tool(format!(
        "that rewrite would leave {named} with {after} of its {before} characters{}, so nothing \
         was written. Its history keeps only one step back, so a rewrite that drops more than half \
         the text or any link is refused. If the person asked to cut it down, send the same call \
         with `even_if_shorter: true`; to shorten it keeping every link, `mode: \"compact\"`; to \
         change one part, `mode: \"patch\"`.",
        match lost.is_empty() {
            true => String::new(),
            false => format!(" and without these links: {}", lost.join(", ")),
        }
    )))
}

fn warned(paths: &Paths, body: &str) -> Option<String> {
    let told = tisty_core::agent::secrets_in(body.as_bytes());
    if told.is_empty() {
        return None;
    }
    let lang = crate::i18n::Lang::detect(
        tisty_core::Config::load_or_init(paths)
            .ok()
            .and_then(|one| one.locale)
            .as_deref(),
    );
    let mut named: Vec<&str> = Vec::new();
    for one in told.iter().map(|one| one.named.as_str()) {
        let one = &one[..one.len().min(A_NAME_AT_MOST)];
        if !one.is_empty() && !named.contains(&one) {
            named.push(one);
        }
    }
    let over = named.len().saturating_sub(NAMES_IN_A_WARNING);
    named.truncate(NAMES_IN_A_WARNING);
    let what = match (named.is_empty(), over) {
        (true, _) => lang.get("secret-a-key").to_string(),
        (false, 0) => named.join(", "),
        (false, more) => format!("{} +{more}", named.join(", ")),
    };
    Some(format!(
        "> [!CAUTION]\n> {}",
        lang.fill("secret-warning", &[("what", &what)])
    ))
}

fn warned_into(before: &str, body: &str, notice: &str) -> Option<String> {
    if already_warned(before) || already_warned(body) {
        return None;
    }
    let whole = format!("{before}{body}");
    let code = written_as_code(&whole);
    let inside = |at: usize| code.get(before.len() + at).copied().unwrap_or(false);

    let at = room_for_a_notice(body);
    let at = match inside(at) {
        false => at,
        true => body.len(),
    };
    if inside(at) || inside(at.saturating_sub(1)) {
        return None;
    }
    let made = put_in(body, at, notice);
    let made = match tisty_core::docs::titled(&made) == tisty_core::docs::titled(body) {
        true => made,
        false => put_in(body, body.len(), notice),
    };
    tisty_core::docs::speaks(&made).is_ok().then_some(made)
}

/// Every reason a new document is turned away, worked out before anything is written or copied:
/// a folder that does not exist must not be paid for with an orphan on disk.
pub(super) fn where_it_lands(
    paths: &Paths,
    state: &State,
    args: &Value,
) -> Result<
    (
        Option<tisty_core::model::FolderId>,
        Option<tisty_core::model::DocId>,
    ),
    Refused,
> {
    let folder = match text(args, "folder") {
        Some(said) => Some(folder_named(state, &said)?),
        None => None,
    };
    let page_of = match text(args, "page_of") {
        None => None,
        Some(said) => {
            let Some(up) = super::super::mistaken::named_document(state, &said) else {
                return Err(Refused::Tool(no_document_called(state, &said)));
            };
            let named = doc_named(state, &said);
            if up.page_of.is_some() {
                return Err(Refused::Tool(format!(
                    "{named} is a page itself, and a page holds no pages. Name the document it \
                     belongs to."
                )));
            }
            let places = tisty_core::places::Places::read(&paths.docs(), state);
            if let Err(ruled) = places.of_doc(state, up).takes_pages() {
                return Err(super::super::placed::refused(state, &said, ruled));
            }
            if state.held_away(up) {
                return Err(super::put_away(state, up, &named));
            }
            super::compacting::awaiting(state, up)?;
            if state.shut(up.id) {
                return Err(Refused::Tool(format!(
                    "{named} is locked, and hanging a page off it writes the line that names \
                     it in its body. Ask the person to unlock it first."
                )));
            }
            Some(up.id)
        }
    };
    Ok(match page_of.and_then(|up| state.docs.get(&up)) {
        Some(up) => (up.folder, page_of),
        None => (folder, page_of),
    })
}

/// Added under a heading means at the end of what that heading holds, not just below its line.
fn under_a_heading(was: &str, under: &str, body: &str) -> Result<String, String> {
    let all = tisty_core::docs::headings(was);
    let hit = tisty_core::docs::sections_titled(was, under);

    let at = match hit.as_slice() {
        [one] => *one,
        [] => {
            return Err(match all.is_empty() {
                true => format!(
                    "this document has no headings at all, so there is no {under:?} to add under. \
                     Leave `under` out and it goes at the end."
                ),
                false => format!(
                    "no heading here reads {under:?}. These do:\n\n{}",
                    said_outline(was)
                ),
            });
        }
        many => {
            return Err(format!(
                "{} headings read {under:?}, and Tisty will not choose for you: lines {}. Name a \
                 `section` with `doc_edit` (`mode: \"patch\"`) instead.",
                many.len(),
                many.iter()
                    .map(|at| all[*at].0.to_string())
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
    };

    let (_, to) =
        tisty_core::docs::section_lines(was, at).ok_or("that heading went missing".to_string())?;
    let last = was.lines().count().max(1);
    let held = tisty_core::docs::lines_between(was, 1, to);
    let rest = tisty_core::docs::lines_between(was, to + 1, last);
    if !holds_together(was, &held, &rest) {
        return Err(
            "that heading could not be cut out cleanly, so nothing was added. Read the document \
             again and add under a heading its card from `workspace_read` (`view: \"card\"`) names."
                .to_string(),
        );
    }
    let ending = match was.contains("\r\n") {
        true => "\r\n",
        false => "\n",
    };
    let body = body
        .trim_end_matches('\n')
        .replace("\r\n", "\n")
        .replace('\n', ending);
    let list_goes_on = held
        .lines()
        .rev()
        .find(|one| !one.trim().is_empty())
        .is_some_and(an_item)
        && body
            .lines()
            .find(|one| !one.trim().is_empty())
            .is_some_and(an_item);
    match list_goes_on {
        true => Ok(format!(
            "{}{ending}{body}{ending}{rest}",
            held.trim_end_matches(['\r', '\n'])
        )),
        false => Ok(format!("{held}{ending}{body}{ending}{rest}")),
    }
}

/// The table, numbered from 1, a passage sits inside without taking all of it.
pub(super) fn in_a_table(body: &str, start: usize, end: usize) -> Option<usize> {
    let end = start + body.get(start..end).map_or(0, |one| one.trim_end().len());
    tisty_markdown::grid::shown(body)
        .iter()
        .position(|table| {
            let whole_end = table.at.start + body[table.at.clone()].trim_end().len();
            let inside = start >= table.at.start && end <= table.at.end;
            let all_of_it = start <= table.at.start && end >= whole_end;
            inside && !all_of_it
        })
        .map(|at| at + 1)
}

pub(super) fn a_table_s_cells(named: &str, nth: usize) -> Refused {
    Refused::Tool(format!(
        "that passage is inside table {nth} of {named}, so nothing was changed. A table's cells \
         and rows change with `doc_edit_table` (`set`, `add_row`, `remove_row`, `rename_column` \
         and the rest), which names them by row and column, so a row someone else just wrote is \
         not written over. To replace the whole table, name all of it."
    ))
}

fn heading_level(line: &str) -> Option<usize> {
    let marks = line.chars().take_while(|mark| *mark == '#').count();
    ((1..=6).contains(&marks) && line[marks..].starts_with([' ', '\t'])).then_some(marks)
}

// Only a heading as high as the section's own takes its place; a deeper one goes under it.
pub(in crate::mcp) fn takes_the_heading_s_place(new: &str, heading: &str) -> bool {
    let own = heading_level(heading).unwrap_or(1);
    new.lines()
        .find(|one| !one.trim().is_empty())
        .and_then(heading_level)
        .is_some_and(|level| level <= own)
}

enum Placed {
    Lines(usize, usize),
    Section {
        at: usize,
        was: String,
        now: String,
        lines: (usize, usize),
    },
}

impl Placed {
    fn said(&self) -> String {
        match self {
            Self::Lines(from, to) => format!("lines {from} to {to}"),
            Self::Section {
                at,
                was,
                now,
                lines: (from, to),
            } => match was == now {
                true => format!("what sits under \"{was}\" (section {at}, lines {from} to {to})"),
                false => format!(
                    "section {at} (lines {from} to {to}, its heading renamed \"{was}\" to \"{now}\")"
                ),
            },
        }
    }

    fn shown(&self) -> Option<Value> {
        let Self::Section { at, was, now, .. } = self else {
            return None;
        };
        Some(match was == now {
            true => json!({ "at": at, "title": now }),
            false => json!({ "at": at, "title": now, "was": was }),
        })
    }
}

fn first_title(new: &str) -> Option<String> {
    let line = new.lines().find(|one| !one.trim().is_empty())?;
    let marks = heading_level(line)?;
    Some(line[marks..].trim().to_string())
}

fn an_item(line: &str) -> bool {
    let line = line.trim_start();
    if ["- ", "* ", "+ "].iter().any(|mark| line.starts_with(mark)) {
        return true;
    }
    let digits = line.chars().take_while(char::is_ascii_digit).count();
    digits > 0 && (line[digits..].starts_with(". ") || line[digits..].starts_with(") "))
}

pub(super) fn where_over(body: &str, old: &str) -> Vec<usize> {
    let first = match old.lines().find(|one| !one.trim().is_empty()) {
        Some(one) => one,
        None => return Vec::new(),
    };
    body.lines()
        .enumerate()
        .filter(|(_, line)| line.contains(first))
        .map(|(n, _)| n + 1)
        .collect()
}

/// An edit that names where rather than what has no text to anchor on, so the print stands in.
pub(super) fn in_its_place(
    paths: &Paths,
    state: &State,
    store: &mut Store,
    which: &str,
    args: &Value,
    new: &str,
) -> Result<Value, Refused> {
    let named = doc_named(state, which);
    let Some(print) = text(args, "print") else {
        return Err(Refused::Tool(
            "an edit that names a place rather than a passage needs the `print` the document read \
             at, since there is no text to recognise it by. Its card from `workspace_read` \
             (`view: \"card\"`) hands it back."
                .into(),
        ));
    };
    let body = tisty_core::docs::read(&paths.docs(), which).map_err(hitch)?;
    let print = super::widened_print(paths, which, &print);
    let last = body.lines().count().max(1);
    let section = sectioned::asked(&body, args)?;
    if let Some(section) = &section
        && !section.by_title
        && super::super::held_prints::moved_under(which, &print)
    {
        return Err(sectioned::moved_under_you(&named, section));
    }

    let (from, to) = match &section {
        Some(section) => tisty_core::docs::section_lines(&body, section.at)
            .ok_or_else(|| Refused::Tool(format!("{named} has no section {}.", section.at)))?,
        None => {
            let from = args
                .get("from")
                .and_then(Value::as_u64)
                .map(|one| one as usize)
                .unwrap_or(1)
                .max(1);
            let to = args
                .get("to")
                .and_then(Value::as_u64)
                .map(|one| one as usize)
                .unwrap_or(last)
                .min(last);
            if from > to {
                return Err(super::super::nothing_between(from, to, last));
            }
            (from, to)
        }
    };

    if from <= 1 && to >= last {
        return Err(Refused::Tool(format!(
            "that names the whole of {named}, which `doc_edit` (`mode: \"patch\"`) will not take: \
             a passage it cannot tell from the document is a rewrite wearing an edit's clothes. \
             Nothing was changed. Name the part that differs, or replace the body with `doc_edit` \
             (`mode: \"rewrite\"`)."
        )));
    }

    // `edit_doc` already turned it into Tisty's words, or kept it as sent inside a fence.
    let new = new.replace('\r', "");
    let tail = match new.is_empty() || new.ends_with('\n') {
        true => new,
        false => format!("{new}\n"),
    };
    let even_if_shorter = args.get("even_if_shorter").and_then(Value::as_bool) == Some(true);
    if let Some(section) = &section
        && !even_if_shorter
    {
        let gone = sectioned::taken_out(&body, from, to, &tail);
        if !gone.is_empty() {
            return Err(sectioned::takes_them_out(&named, section, &gone));
        }
    }
    // A section's heading, and the blank lines under it, stay unless what is sent brings a heading.
    let said: Vec<&str> = body.lines().collect();
    let heading = said.get(from - 1).copied().unwrap_or_default();
    let retitled = takes_the_heading_s_place(&tail, heading);
    let place = match &section {
        Some(section) => Placed::Section {
            at: section.at,
            was: section.title.clone(),
            now: match retitled {
                true => first_title(&tail).unwrap_or_else(|| section.title.clone()),
                false => section.title.clone(),
            },
            lines: (from, to),
        },
        None => Placed::Lines(from, to),
    };
    let from = match section.is_some() && !retitled {
        true => (from + 1..=to)
            .find(|at| !said[at - 1].trim().is_empty())
            .unwrap_or(to + 1),
        false => from,
    };
    let (head, rest) = (
        tisty_core::docs::lines_between(&body, 1, from - 1),
        tisty_core::docs::lines_between(&body, to + 1, last),
    );
    if !holds_together(&body, &head, &rest) {
        return Err(Refused::Tool(format!(
            "lines {from} to {to} could not be cut out of {named} cleanly, so nothing was \
             written. Read it again and name the passage."
        )));
    }
    if let Some(nth) = in_a_table(&body, head.len(), body.len() - rest.len()) {
        return Err(a_table_s_cells(&named, nth));
    }
    let whole = format!("{head}{tail}{rest}");

    still_speaks(&body, &whole)?;
    super::super::ideas::keeps_every_idea(state, which, &body, &whole)?;
    super::super::diary::body_kept(&body, &whole)?;

    match tisty_core::docs::rewrite(
        &paths.docs(),
        &crate::mcp::writing(paths),
        which,
        &whole,
        &print,
    )
    .map_err(hitch)?
    {
        tisty_core::docs::Rewrite::Moved => Err(Refused::Tool(format!(
            "{named} does not read as it did when you took that print, so line {from} is no \
             longer where you left it and nothing was changed. Ask `workspace_read` (`view: \
             \"card\"`) for its card, where the passage sits now."
        ))),
        tisty_core::docs::Rewrite::Made { whole, .. } => {
            let loose = left_loose(state, which, &body, &whole);
            let twice = named_twice(state, which, &whole);
            let settled = retold(state, store, which, &whole).is_ok();
            let anew = super::named_anew(paths, state, store, which, &whole);
            let mut kept = json!({
                "for_the_person": for_the_person(state, which, &written_title(state, which, &whole)),
                "link_for_the_person": link_for_the_person(state, which, &written_title(state, which, &whole)),
                "doc": which,
                "title": written_title(state, which, &whole),
                "chars": whole.chars().count(),
                "lines": whole.lines().count(),
                "grew": grew(&body, &whole),
                "loose": loose,
                "print": tisty_core::attach::printed(whole.as_bytes()),
            });
            if let Some(section) = place.shown() {
                kept["section"] = section;
            }
            Ok(told(
                format!(
                    "Changed {} of {}. What it was is kept in its history \
                     on this machine: `doc_edit` (`mode: \"restore\"`) puts it back.{}{}{}",
                    place.said(),
                    written_name(state, which, &whole),
                    loose_words(state, &loose),
                    twice_words(state, &twice) + &anew,
                    if settled { "" } else { UNSETTLED }
                ),
                with_echo(kept, args, &body, &whole),
            ))
        }
    }
}

pub(super) fn beside_the_file(
    paths: &Paths,
    from: &std::path::Path,
    body: &str,
) -> (String, Carried) {
    let mut reach = |at: &std::path::Path| {
        tisty_core::agent::may_reach(at, paths)
            .map_err(|_| "it is not somewhere an assistant may take files from".to_string())
    };
    tisty_core::beside::brought(
        paths,
        from,
        body,
        &mut tisty_core::beside::Way {
            reach: &mut reach,
            outside: ", or bring the file in on its own afterwards with `file_transfer` (`action: \"attach\"`)",
            notes: true,
            came: tisty_core::attach::Via::Imported,
        },
    )
}

pub(super) fn said_of(written: &Value) -> String {
    written["content"][0]["text"]
        .as_str()
        .unwrap_or_default()
        .to_string()
}

const NAMES_IN_A_WARNING: usize = 6;

const A_NAME_AT_MOST: usize = 40;

fn already_warned(body: &str) -> bool {
    body.lines().any(|one| {
        one.trim_start()
            .trim_start_matches('>')
            .trim_start()
            .starts_with("[!CAUTION]")
    })
}

fn put_in(body: &str, at: usize, notice: &str) -> String {
    let (head, tail) = body.split_at(at);
    let head = head.trim_end_matches('\n');
    let tail = tail.trim_start_matches('\n');
    match (head.is_empty(), tail.is_empty()) {
        (true, true) => notice.to_string(),
        (true, false) => format!("{notice}\n\n{tail}"),
        (false, true) => format!("{head}\n\n{notice}\n"),
        (false, false) => format!("{head}\n\n{notice}\n\n{tail}"),
    }
}

/// The head and the tail of a splice are cut from the same document, so together they can never
/// be longer than it was. They were, once, and the document came back with a second copy of itself
/// pasted behind the edit.
fn holds_together(body: &str, head: &str, tail: &str) -> bool {
    head.len() + tail.len() <= body.len()
}

/// The outline as a person would read it aloud, not as JSON.
fn said_outline(body: &str) -> String {
    tisty_core::docs::outlined(body)
        .iter()
        .map(|one| {
            format!(
                "{}{}  ·  lines {}-{}, {} chars",
                "  ".repeat(one.level - 1),
                one.title,
                one.line,
                one.to,
                one.chars
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// A fragment that speaks can still open or close a fence and leave the rest of the page unsaid.
pub(super) fn still_speaks(before: &str, after: &str) -> Result<(), Refused> {
    if tisty_core::docs::speaks(before).is_ok() {
        tisty_core::docs::speaks(after)
            .map_err(|unsaid| Refused::Tool(not_spoken(unsaid, after)))?;
    }
    if tisty_core::docs::widgets_hold(before).is_ok() {
        tisty_core::docs::widgets_hold(after)
            .map_err(|wrong| Refused::Tool(not_a_widget(&wrong)))?;
    }
    Ok(())
}

pub(in crate::mcp) fn keeps(body: &str) -> Result<(), Refused> {
    tisty_core::docs::speaks(body).map_err(|unsaid| Refused::Tool(not_spoken(unsaid, body)))?;
    tisty_core::docs::widgets_hold(body).map_err(|wrong| Refused::Tool(not_a_widget(&wrong)))
}

pub(super) fn not_a_widget(wrong: &str) -> String {
    format!(
        "A widget holds only HTML and CSS, with nothing that runs and nothing from elsewhere, and this one holds {wrong}, so nothing was written. Take that out: nothing a document holds ever runs."
    )
}

// An icon Tisty does not draw is named, with the names nearest to it, before the language is told.
fn unknown_icons_said(body: &str) -> String {
    use tisty_core::model::icon;
    tisty_core::docs::unknown_icons(body)
        .iter()
        .map(
            |name| match icon::near(name, icon::NEAR_AT_MOST).as_slice() {
                [] => format!("No icon is called `{name}`. "),
                near => format!("No icon is called `{name}`; near it: {}. ", near.join(", ")),
            },
        )
        .collect()
}

pub(super) fn not_spoken(unsaid: &str, body: &str) -> String {
    format!(
        "{}Tisty does not keep {unsaid} in its own words, so nothing was written. Send Tisty markdown: headings, lists, emphasis, links inline or by reference, footnotes, tables (aligned columns and all), fenced code with its language, and GitHub alerts written as a quote that opens with [!NOTE], [!TIP], [!IMPORTANT], [!WARNING] or [!CAUTION]. Underline is ++words++; a pen is ==words==, or ==words=={{green}} for another colour of the palette (red, orange, amber, green, teal, blue, indigo, purple, pink, brown, gray); an icon is ::name:: or ::name hue::, named as `workspace_help` (`kind: \"markdown\"`, `topic: \"icons/<family or word>\"`) lists them; an attachment is named by its stamped name. An older Tisty's <u>, <mark> and icon span are turned into these on their way in; any other tag is refused. Maths goes between $ or $$, or in a fence saying `math`. A fence carries its language and, if you want, a name: ```rust title=\"src/walk.rs\", and the same for `mermaid`, `math` and `widget`, which the window draws with that name above them. A `widget` holds only HTML and CSS, fixed: no script, no handler, no link, button or form, and nothing from an address; it is drawn in the window's colours, and its classes `grid`, `stat`, `card`, `head`, `badge`, `list` and `box` already look like Tisty. An `.html` file attached to a document is a file like any other, shown as a card: nothing a document holds ever runs.",
        unknown_icons_said(body)
    )
}

#[cfg(test)]
#[path = "writing_test.rs"]
mod tests;
