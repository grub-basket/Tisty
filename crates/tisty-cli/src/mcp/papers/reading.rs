use serde_json::{Value, json};

use super::{pointed_from, reachable_or};
use tisty_core::docs::Heading;
use tisty_core::{Paths, State, Store};

use super::super::asked::strings;
use super::super::asked::text;
use super::super::jsonrpc::{mirrored, told};
use super::super::mistaken::{no_document_by_that_id, no_document_called};
use super::super::{
    A_GIST_IN_A_LINE, A_SUMMARY_IN_A_LIST, NEWEST_SHOWN, Part, Refused, Spot, card_alone,
    card_moved, carried_off, doc_named, gist_of, gist_told, hitch, line_of, named_all, named_doc,
    opened, part_asked, retold, said, shortened, trail, up_named, when,
};

// A task the person put out of sight keeps its words out of sight too, as `read` does.
pub(in crate::mcp) fn in_sight(
    state: &State,
    kept: &tisty_core::model::Kept,
    which: &str,
) -> Result<(), Refused> {
    match state.doc_in_sight(kept) {
        true => Ok(()),
        false => Err(Refused::Missing(no_document_called(state, which))),
    }
}

pub(in crate::mcp) fn export_doc(paths: &Paths, args: &Value) -> Result<Value, Refused> {
    if let Some(task) = text(args, "task") {
        if text(args, "doc").is_some() {
            return Err(Refused::Tool(
                "exporting takes a `doc` or a `task`, not both: one folder is written for one of them."
                    .into(),
            ));
        }
        return super::super::note_files::export_task(paths, args, &task);
    }
    let Some(which) = text(args, "doc") else {
        return Err(Refused::Tool(
            "exporting needs the `doc` to take out, or a `task` to take out its page and the files on its notes."
                .into(),
        ));
    };
    let Some(said) = text(args, "into") else {
        return Err(Refused::Tool(
            "exporting needs a `path` folder on this machine to leave the files in.".into(),
        ));
    };
    let (state, _) = opened(paths)?;
    let Some(kept) = state.docs.values().find(|one| one.file == which) else {
        return Err(Refused::Missing(no_document_called(&state, &which)));
    };
    in_sight(&state, kept, &which)?;
    let into = destination(paths, &said)?;
    let (taken, pages) = laid_out(paths, &state, &which, kept, &into)?;

    Ok(told(
        format!(
            "Took {} out to {} — its cover, {} page(s) and {} file(s) beside them{}{}. Nothing here changed: an export is a copy.",
            doc_named(&state, &which),
            into.display(),
            pages.len(),
            taken.files,
            match taken.missed {
                0 => String::new(),
                many => format!(", and {many} page(s) could not be read, so they are not there"),
            },
            match taken.left.len() {
                0 => String::new(),
                many => format!(
                    ", and {many} file(s) it points at are not in the store, so they did not come along: {}",
                    taken.left.join(", ")
                ),
            }
        ),
        json!({
            "doc": which,
            "into": into.display().to_string(),
            "pages_out": pages.len(),
            "files": taken.files,
            "missed": taken.missed,
            "left_behind": taken.left,
            "pages": pages,
        }),
    ))
}

pub(in crate::mcp) fn destination(
    paths: &Paths,
    said: &str,
) -> Result<std::path::PathBuf, Refused> {
    let asked = std::path::Path::new(said);
    let into = reachable_or(paths, said, asked, "leave files")?;
    if !into.is_dir() {
        return Err(Refused::Tool(format!(
            "{said:?} is not a folder. Name one that exists, and the files are left inside it."
        )));
    }
    if tisty_core::agents::inside_an_assistant(&into) {
        return Err(Refused::Tool(format!(
            "{said:?} is inside an assistant's own folder, which only the Agents folder writes. \
             Name a folder outside it."
        )));
    }
    Ok(into)
}

pub(in crate::mcp) fn synced_place(paths: &Paths) -> Result<Option<std::path::PathBuf>, Refused> {
    Ok(tisty_carrier::place_of(
        tisty_core::Config::load_or_init(paths)
            .map_err(hitch)?
            .sync
            .as_ref(),
    ))
}

pub(in crate::mcp) fn laid_out(
    paths: &Paths,
    state: &State,
    which: &str,
    kept: &tisty_core::model::Kept,
    into: &std::path::Path,
) -> Result<(tisty_core::docs::Taken, Vec<String>), Refused> {
    let body = match kept.task_of {
        Some(_) => tisty_core::docs::read(&paths.docs(), which).map_err(hitch)?,
        None => tisty_core::docs::read(&paths.docs(), which).unwrap_or_default(),
    };
    let pages: Vec<String> = state
        .pages_read(kept.id, &body)
        .iter()
        .map(|one| one.file.clone())
        .collect();
    let beside = synced_place(paths)?;
    // A task's page goes out with its properties written, under the task's own name.
    let task = kept.task_of.and_then(|_| {
        let owner = tisty_core::task_docs::behind(state).get(which).copied()?;
        state.tasks.get(&owner)
    });
    let masked = |text: &str| super::super::masking::masked(state, text);
    let taken = match task {
        Some(task) => {
            let list = task
                .list
                .and_then(|at| state.lists.get(&at))
                .map(|one| one.name.as_str());
            let dressed = tisty_core::task_front::dressed(&body, task, list);
            tisty_core::docs::laid_out_from(
                paths.data(),
                which,
                &dressed,
                &pages,
                into,
                &tisty_core::docs::TakenOut {
                    called: Some(&tisty_core::docs::spelled(&task.title)),
                    also: beside.as_deref(),
                    shown: &masked,
                },
            )
        }
        None => tisty_core::docs::laid_out_from(
            paths.data(),
            which,
            &state.keyed(which, &body),
            &pages,
            into,
            &tisty_core::docs::TakenOut {
                called: None,
                also: beside.as_deref(),
                shown: &masked,
            },
        ),
    }
    .map_err(hitch)?;
    Ok((taken, pages))
}

pub(in crate::mcp) fn walked(
    paths: &Paths,
    state: &State,
    which: &str,
    at: usize,
) -> Result<Value, Refused> {
    let Some(kept) = state.docs.values().find(|one| one.file == which) else {
        return Err(Refused::Missing(no_document_called(state, which)));
    };
    in_sight(state, kept, which)?;
    let held = tisty_core::cache::Cache::open(paths.cache()).ok().flatten();
    let Some(card) = tisty_core::docs::card_of(&paths.docs(), held.as_ref(), which) else {
        return Err(super::still_arriving(state, which));
    };
    let Some(head) = card.outline.iter().find(|one| one.at == at) else {
        return Err(Refused::Tool(format!(
            "{} has no heading at {at}: its card numbers them from 0 to {}.",
            doc_named(state, which),
            card.outline.len().saturating_sub(1)
        )));
    };
    let under: Vec<Heading> = card
        .outline
        .iter()
        .filter(|one| one.line >= head.line && one.to <= head.to)
        .cloned()
        .collect();
    let mut kept_of = serde_json::Map::new();
    kept_of.insert("doc".into(), json!(which));
    kept_of.insert("print".into(), json!(card.print));
    let (outline, left) = outline_into(&under, &mut kept_of);
    let shown = outline_said(&outline, head.level);
    Ok(mirrored(format!("{shown}{left}"), Value::Object(kept_of)))
}

pub(in crate::mcp) fn outlined(
    paths: &Paths,
    state: &State,
    which: &str,
    base: Option<&tisty_core::links::Brain>,
) -> Result<Value, Refused> {
    let which = which.to_string();
    let Some(kept) = state.docs.values().find(|one| one.file == which) else {
        return Err(Refused::Missing(no_document_called(state, &which)));
    };
    in_sight(state, kept, &which)?;
    let held = tisty_core::cache::Cache::open(paths.cache()).ok().flatten();
    let Some(card) = tisty_core::docs::card_of(&paths.docs(), held.as_ref(), &which) else {
        return Err(super::still_arriving(state, &which));
    };
    let whole = tisty_core::docs::read(&paths.docs(), &which).unwrap_or_default();
    let pages = state.pages_read(kept.id, &whole);
    let told_of = tisty_core::refs::papers(&whole);
    let names: Vec<String> = pages.iter().map(|one| one.file.clone()).collect();
    let cards = tisty_core::docs::cards_of(&paths.docs(), held.as_ref(), &names);
    let rows: Vec<Value> = pages
        .iter()
        .map(|one| {
            let mut row = serde_json::Map::new();
            row.insert("doc".into(), json!(one.file));
            row.insert("by".into(), json!(super::alike::by(state, one)));
            if let Some(card) = cards.get(&one.file) {
                row.insert("title".into(), json!(card.title));
                row.insert("words".into(), json!(card.words));
                if !card.outline.is_empty() {
                    row.insert("sections".into(), json!(card.outline.len()));
                }
                if !card.keywords.is_empty() {
                    row.insert("about".into(), json!(card.keywords));
                }
                if let Some(said) = gist_of(paths, state, held.as_ref(), one, &card.print) {
                    row.insert("gist".into(), shortened(said));
                }
            }
            if state.held_away(one) {
                row.insert("archived".into(), json!(true));
            }
            if one.archived {
                row.insert("apart".into(), json!(true));
            }
            let marked = one.flagged.is_some() && !state.held_away(one);
            if marked {
                row.insert("flagged".into(), json!(true));
            }
            if !told_of.contains(&one.file) && !marked {
                row.insert("loose".into(), json!(true));
            }
            Value::Object(row)
        })
        .collect();

    let pointing = pointed_from(paths, state, &which, base);
    // A page marked old waits to be deleted, so it is no sign the document wants compacting.
    let page_cards: Vec<(&str, &tisty_core::docs::Card)> = pages
        .iter()
        .filter(|one| one.flagged.is_none() || state.held_away(one))
        .filter_map(|one| cards.get(&one.file).map(|card| (one.file.as_str(), card)))
        .collect();
    let alike = super::alike::alike(state, kept, &pages);
    let repeated = super::alike::repeated((which.as_str(), &card), &page_cards);
    let bodies: Vec<(&str, String)> = std::iter::once((which.as_str(), whole.clone()))
        .chain(pages.iter().map(|one| {
            (
                one.file.as_str(),
                tisty_core::docs::read(&paths.docs(), &one.file).unwrap_or_default(),
            )
        }))
        .collect();
    let dead = super::alike::dead(paths, state, &bodies);
    let mislabeled = super::alike::mislabeled(&whole, &page_cards);
    let mut kept_of = serde_json::Map::new();
    kept_of.insert("doc".into(), json!(which));
    kept_of.insert(
        "title".into(),
        json!(super::super::title_of(state, &which, card.title.clone())),
    );
    kept_of.insert("by".into(), json!(super::alike::by(state, kept)));
    if !alike.is_empty() {
        kept_of.insert("alike".into(), json!(alike));
    }
    if !repeated.is_empty() {
        kept_of.insert("repeated".into(), json!(repeated));
    }
    if !dead.is_empty() {
        kept_of.insert("dead".into(), json!(dead));
    }
    if !mislabeled.is_empty() {
        kept_of.insert("mislabeled".into(), json!(mislabeled));
    }
    kept_of.insert("chars".into(), json!(card.chars));
    kept_of.insert("lines".into(), json!(card.lines));
    kept_of.insert("words".into(), json!(card.words));
    kept_of.insert("print".into(), json!(card.print));
    let (outline, left) = outline_into(&card.outline, &mut kept_of);
    if !pointing.is_empty() {
        kept_of.insert("pointed_at".into(), json!(pointing));
    }
    if !card.keywords.is_empty() {
        kept_of.insert("about".into(), json!(card.keywords));
    }
    if card.pictures > 0 {
        kept_of.insert("pictures".into(), json!(card.pictures));
    }
    if card.links > 0 {
        kept_of.insert("links".into(), json!(card.links));
    }
    if let Some(said) = gist_of(paths, state, held.as_ref(), kept, &card.print) {
        kept_of.insert("gist".into(), json!(said));
    }
    if let Some(up) = kept.page_of.and_then(|up| named_doc(state, up)) {
        kept_of.insert("page_of".into(), json!(up));
    }
    super::tongues::tongued_into(state, kept, &mut kept_of);
    if !rows.is_empty() {
        kept_of.insert("pages".into(), json!(rows));
    }
    if state.held_away(kept) {
        kept_of.insert("archived".into(), json!(true));
    }
    if state.shut(kept.id) {
        kept_of.insert("locked".into(), json!(true));
    }

    let mut shown = outline_said(&outline, 1);
    if shown.is_empty() {
        shown = format!(
            "{} holds no headings — {} words in all.",
            super::super::named_as(state, &which, &card.title),
            card.words
        );
    }
    shown.push_str(&left);
    if !rows.is_empty() {
        shown.push_str(&pages_told(&rows));
    }
    if let Some(told) = kept_of
        .get("gist")
        .map(|one| gist_told(one, usize::MAX, A_SUMMARY_IN_A_LIST))
        .filter(|one| !one.is_empty())
    {
        shown.push_str(&format!("\n\n{told}"));
    }
    if !alike.is_empty() {
        shown.push_str(&format!(
            "\n\nElsewhere under the same subject: {}.",
            alike
                .iter()
                .map(|one| format!(
                    "{} [{}], like {:?}",
                    one["title"],
                    said(one, "doc"),
                    said(one, "like")
                ))
                .collect::<Vec<_>>()
                .join("; ")
        ));
    }
    if !repeated.is_empty() {
        shown.push_str(&format!(
            "\n\nHeadings written in more than one page: {}.",
            repeated
                .iter()
                .map(|one| format!(
                    "{} ({})",
                    one["heading"],
                    one["in"].as_array().map_or(0, Vec::len)
                ))
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    shown.push_str(&super::alike::told_dead(&dead));
    shown.push_str(&super::alike::told_mislabeled(&mislabeled));
    if !pointing.is_empty() {
        let few: Vec<String> = pointing.iter().take(NEWEST_SHOWN).cloned().collect();
        shown.push_str(&format!(
            "\n\nPointing at it: {}{}. Putting it away leaves those pointing into the archive.",
            named_all(state, &few),
            match pointing.len() > few.len() {
                true => format!(" and {} more", pointing.len() - few.len()),
                false => String::new(),
            }
        ));
    }
    Ok(mirrored(shown, Value::Object(kept_of)))
}

fn pages_told(rows: &[Value]) -> String {
    let mut shown = String::new();
    let away = rows
        .iter()
        .filter(|row| row["apart"] == json!(true))
        .count();
    let marked = rows
        .iter()
        .filter(|row| row["flagged"] == json!(true))
        .count();
    let adrift = rows
        .iter()
        .filter(|row| row["loose"] == json!(true))
        .count();
    shown.push_str(&format!(
        "\n\nPages, in the order they are read ({}{}{}{}):",
        rows.len(),
        match away {
            0 => String::new(),
            _ => format!(", {away} of them put away on their own"),
        },
        match marked {
            0 => String::new(),
            _ => format!(", {marked} an agent gave up for old"),
        },
        match adrift {
            0 => String::new(),
            _ => format!(", {adrift} no line in the document names"),
        }
    ));
    let waiting: Vec<String> = rows
        .iter()
        .filter(|row| row["flagged"] == json!(true) && row["archived"] != json!(true))
        .map(|row| format!("{} — {}", said(row, "doc"), said(row, "title")))
        .collect();
    for row in rows
        .iter()
        .filter(|row| row["flagged"] != json!(true) || row["archived"] == json!(true))
    {
        let holds = match (row["words"].as_u64(), row["sections"].as_u64()) {
            (Some(words), Some(sections)) => format!(" ({words} words, {sections} sections)"),
            (Some(words), None) => format!(" ({words} words)"),
            _ => String::new(),
        };
        let state_of = match (row["archived"] == json!(true), row["apart"] == json!(true)) {
            (true, true) => " — in the archive on its own, read-only",
            (true, false) => " — in the archive with the document, read-only",
            (false, _) => "",
        };
        let adrift = match row["loose"] == json!(true) {
            true => " — loose: no line names it, so the window gives it no place",
            false => "",
        };
        let gist = match row
            .get("gist")
            .map(|one| gist_told(one, A_GIST_IN_A_LINE, A_GIST_IN_A_LINE))
        {
            Some(told) if !told.is_empty() => format!("\n  · {told}"),
            _ => String::new(),
        };
        shown.push_str(&format!(
            "\n  {} — {}{holds}{state_of}{adrift}{gist}",
            said(row, "doc"),
            said(row, "title")
        ));
    }
    if !waiting.is_empty() {
        shown.push_str(&format!(
            "\n  Marked old by an agent and waiting for the person to delete, put away or unmark: {}.",
            waiting.join("; ")
        ));
    }
    shown
}

// A task read in layers no longer brings its page, so its page read alone ticks its boxes as the task's read did,
// adding no line, so the lines it numbers are the stored file's.
fn boxes_as_its_steps(
    state: &tisty_core::State,
    kept: &tisty_core::model::Kept,
    which: &str,
    body: String,
) -> String {
    let task = kept
        .task_of
        .and_then(|_| tisty_core::task_docs::behind(state).get(which).copied())
        .and_then(|owner| state.tasks.get(&owner))
        .filter(|task| task.read_in_layers());
    match task {
        Some(task) => tisty_core::stages::ticked_in_place(task, &body),
        None => body,
    }
}

pub(in crate::mcp) fn read_doc(paths: &Paths, args: &Value) -> Result<Value, Refused> {
    let Some(which) = text(args, "doc") else {
        return Err(Refused::Tool(
            "reading a document needs its `doc` name.".into(),
        ));
    };
    let past = super::versions::Asked::of(args)?;
    let (state, store) = opened(paths)?;
    let which = match past {
        Some(_) => super::versions::page_or_doc(&state, &which)?,
        None => which,
    };
    let Some(kept) = state.docs.values().find(|one| one.file == which) else {
        return Err(Refused::Missing(no_document_called(&state, &which)));
    };
    in_sight(&state, kept, &which)?;
    if past.is_some() {
        super::versions::not_the_diary(paths, &state, kept)?;
    }
    match past {
        Some(super::versions::Asked::List) => {
            return super::versions::listed(paths, &state, &store, kept, args);
        }
        Some(super::versions::Asked::One(asked)) => {
            return super::versions::read(paths, &state, &store, kept, &asked, args);
        }
        None => {}
    }
    let folder = kept.folder.map(|at| trail(&state, at));
    let body = tisty_core::docs::read(&paths.docs(), &which).map_err(hitch)?;
    let print = tisty_core::attach::printed(body.as_bytes());
    let body = boxes_as_its_steps(&state, kept, &which, body);
    let held = text(args, "print").filter(|_| !carried_on(args));
    let pages: Vec<String> = state
        .pages_read(kept.id, &body)
        .iter()
        .map(|one| one.file.clone())
        .collect();
    let away = state.held_away(kept);

    let mut kept_of = serde_json::Map::new();
    kept_of.insert("doc".into(), json!(which));
    kept_of.insert(
        "title".into(),
        json!(super::super::written_title(&state, &which, &body)),
    );
    kept_of.insert("chars".into(), json!(body.chars().count()));
    kept_of.insert("lines".into(), json!(body.lines().count()));
    kept_of.insert("print".into(), json!(print));
    if let Some(folder) = folder {
        kept_of.insert("folder".into(), json!(folder));
    }
    if let Some(up) = kept.page_of.and_then(|up| named_doc(&state, up)) {
        kept_of.insert("page_of".into(), json!(up));
    }
    super::tongues::tongued_into(&state, kept, &mut kept_of);
    if !pages.is_empty() {
        kept_of.insert("pages".into(), json!(pages));
        let held = state.pages_read(kept.id, &body);
        let told_of = tisty_core::refs::papers(&body);
        let adrift: Vec<String> = held
            .iter()
            .filter(|one| !told_of.contains(&one.file))
            .map(|one| one.file.clone())
            .collect();
        if !adrift.is_empty() {
            kept_of.insert("pages_loose".into(), json!(adrift));
        }
        let shelved: Vec<String> = held
            .iter()
            .filter(|one| one.archived)
            .map(|one| one.file.clone())
            .collect();
        if !shelved.is_empty() {
            kept_of.insert("pages_archived".into(), json!(shelved));
        }
        let marked: Vec<String> = held
            .iter()
            .filter(|one| one.flagged.is_some() && !state.held_away(one))
            .map(|one| one.file.clone())
            .collect();
        if !marked.is_empty() {
            kept_of.insert("pages_flagged".into(), json!(marked));
        }
    }
    if away {
        kept_of.insert("archived".into(), json!(true));
    }
    if state.shut(kept.id) {
        kept_of.insert("locked".into(), json!(true));
    }
    if let Some(mark) = &kept.flagged {
        kept_of.insert(
            "flagged".into(),
            json!({
                "at": mark.at.to_string(),
                "said": mark.body,
                "reason": mark.reason,
                "instead": mark.instead,
            }),
        );
    }
    if let Some(done) = &kept.compacted {
        kept_of.insert(
            "compacted".into(),
            json!({ "at": done.at.to_string(), "via": done.via }),
        );
    }

    let standing = match (away, kept.flagged.as_ref()) {
        (true, _) => Some(away_words(&state, kept)),
        (false, Some(mark)) => Some(format!(
            "An assistant marked this as one that has had its day on {}: {}",
            when(mark.at),
            mark.body
        )),
        (false, None) => None,
    };
    let stale = held
        .as_deref()
        .is_some_and(|one| !super::same_print(one, &print));
    if held.is_some() && !stale && !asks_a_part(args) {
        return Ok(unchanged(&state, kept, &which, &body, &print, standing));
    }
    if stale {
        kept_of.insert("changed".into(), json!(true));
    }
    if super::outward::asked(args)? {
        let named = match super::super::written_title(&state, &which, &body).is_empty() {
            true => "This document".to_string(),
            false => super::super::written_name(&state, &which, &body),
        };
        return super::outward::carried(&body, &named, standing, &pages, kept_of);
    }
    let warned = match &standing {
        Some(standing) => {
            kept_of.insert("notice".into(), json!(standing));
            format!("({standing})\n\n")
        }
        None => String::new(),
    };
    let warned = match stale {
        true => format!(
            "{warned}(It was written since the print you sent, so here it is as it reads now.)\n\n"
        ),
        false => warned,
    };
    let warned = match state.proposals.get(&kept.id) {
        Some(waiting) => {
            kept_of.insert("proposal".into(), super::super::proposing::shown(waiting));
            format!("{warned}({})\n\n", super::super::proposing::WAITS)
        }
        None => warned,
    };
    let warned = match super::super::proposing::other_computer(paths, &state, kept)? {
        Some(computer) => {
            kept_of.insert("of_computer".into(), json!(computer));
            kept_of.insert("read_as".into(), json!(super::super::proposing::ELSEWHERE));
            format!("{warned}({})\n\n", super::super::proposing::ELSEWHERE)
        }
        None => warned,
    };
    let warned = match super::super::ideas::is_sheet(&body) {
        true => format!(
            "{warned}{}\n\n",
            super::super::ideas::about_sheet(kept, &body, &mut kept_of)
        ),
        false => warned,
    };
    if super::highlights::asked(args)? {
        let title = super::super::written_title(&state, &which, &body);
        let named = super::super::named_as(&state, &which, &title);
        return super::highlights::answered(
            &body,
            args,
            &named,
            &warned,
            kept_of,
            kept.task_of.is_some(),
        );
    }

    by_parts(
        Reading {
            body: &body,
            title: super::super::written_title(&state, &which, &body),
            warned,
            past: false,
        },
        args,
        kept_of,
    )
}

pub(super) struct Reading<'a> {
    pub body: &'a str,
    pub title: String,
    pub warned: String,
    /// A version kept from before: nothing edits it, and each part asks for it by `version` again.
    pub past: bool,
}

pub(super) fn by_parts(
    reading: Reading,
    args: &Value,
    mut kept_of: serde_json::Map<String, Value>,
) -> Result<Value, Refused> {
    let Reading {
        body,
        title,
        warned,
        past,
    } = reading;
    match part_asked(body, args)? {
        Part::PastEnd { from, last } => {
            kept_of.insert("body".into(), json!(""));
            kept_of.insert("from".into(), json!(from));
            kept_of.insert("past_end".into(), json!(true));
            kept_of.insert("last".into(), json!(last));
            kept_of.insert("whole".into(), json!(false));
            let said =
                format!("The page ends at line {last}, so there is nothing from line {from} on.");
            kept_of.insert("said".into(), json!(said));
            Ok(mirrored(format!("{warned}{said}"), Value::Object(kept_of)))
        }
        Part::Outline => {
            kept_of.insert("whole".into(), json!(false));
            let all = tisty_core::docs::outlined(body);
            let (held, left) = outline_into(&all, &mut kept_of);
            let shown = match held.is_empty() {
                true => {
                    "It has no headings, so it reads only by lines or by characters.".to_string()
                }
                false => format!(
                    "Its outline, each heading with the `at` that `section` takes:\n\n{}",
                    outline_said(&held, 1)
                ),
            };
            let how = match past {
                true => {
                    "Ask for a part with `section`, with `from` and `to`, or with `chars`, \
                     sending `version` again."
                }
                false => {
                    "Ask for a part with `section`, with `from` and `to`, or with `chars`. To \
                     change a passage, `doc_edit` (`mode: \"patch\"`) takes the words to replace \
                     and the ones to put there: reading it whole to send it back whole costs many \
                     times more, and risks writing over what the person did meanwhile."
                }
            };
            let size = format!(
                "This one holds {} characters, so here is what is in it rather than the whole of it.",
                body.chars().count()
            );
            kept_of.insert("said".into(), json!(format!("{size} {how}")));
            Ok(mirrored(
                format!("{warned}{title}\n\n{size} {shown}{left}\n\n{how}"),
                Value::Object(kept_of),
            ))
        }
        Part::Held {
            body: part,
            from,
            to,
            next,
            cut,
        } => {
            kept_of.insert("body".into(), json!(part));
            kept_of.insert("from".into(), json!(from));
            kept_of.insert("to".into(), json!(to));
            let mut more = String::new();
            if cut {
                kept_of.insert("cut".into(), json!(true));
                kept_of.insert("whole".into(), json!(false));
                more = format!(
                    "\n\n(Line {to} runs past what one read holds, so it ends cut where the … \
                     stands{}.)",
                    match past {
                        true => "",
                        false =>
                            ": change it with `doc_edit` (`mode: \"patch\"`) by the words you see",
                    }
                );
            }
            if let Some(next) = next {
                kept_of.insert("next".into(), json!(next));
                kept_of.insert("whole".into(), json!(false));
                more += &match (past, kept_of.contains_key("brainstorm")) {
                    (true, _) => format!(
                        "\n\n(More from line {next}: `workspace_read` with this `version` and \
                         `from` {next}.)"
                    ),
                    (false, true) => format!(
                        "\n\n(More ideas from line {next}: `workspace_read` with `chars`, `cursor` \
                         {next} and this `print`.)"
                    ),
                    (false, false) => {
                        format!("\n\n(More from line {next}: `workspace_read` with `from` {next}.)")
                    }
                };
            }
            more += &section_over_lines(args, &mut kept_of);
            Ok(mirrored(
                format!("{warned}{part}{more}"),
                Value::Object(kept_of),
            ))
        }
    }
}

fn section_over_lines(args: &Value, kept_of: &mut serde_json::Map<String, Value>) -> String {
    let aside: Vec<&str> = ["from", "to"]
        .into_iter()
        .filter(|key| args.get(*key).is_some_and(|one| !one.is_null()))
        .collect();
    if args.get("section").is_none_or(Value::is_null) || aside.is_empty() {
        return String::new();
    }
    kept_of.insert("left_aside".into(), json!(aside));
    format!(
        "\n\n(`section` names this part, so {} {} left aside. To read by lines, send `from` and \
         `to` without `section`.)",
        aside
            .iter()
            .map(|key| format!("`{key}`"))
            .collect::<Vec<_>>()
            .join(" and "),
        match aside.len() {
            1 => "was",
            _ => "were",
        }
    )
}

fn unchanged(
    state: &State,
    kept: &tisty_core::model::Kept,
    which: &str,
    body: &str,
    print: &str,
    standing: Option<String>,
) -> Value {
    let since = kept
        .wrote
        .map(|at| format!(", {}", when(at)))
        .unwrap_or_default();
    let title = super::super::written_title(state, which, body);
    let mut said = json!({ "doc": which, "title": title, "print": print, "unchanged": true });
    let notice = match standing {
        Some(standing) => {
            said["notice"] = json!(standing);
            format!(" ({standing})")
        }
        None => String::new(),
    };
    told(
        format!(
            "{} reads as it did at that print: unchanged since it was last written{since}.{notice} \
             If you do not hold its text, read it again without `print`.",
            super::super::named_as(state, which, &title)
        ),
        said,
    )
}

// Only a read of the whole is known to be what the agent holds; a part may be one it never read.
fn asks_a_part(args: &Value) -> bool {
    ["section", "from", "to", "chars", "cursor", "marks", "as"]
        .iter()
        .any(|key| args.get(*key).is_some())
}

fn carried_on(args: &Value) -> bool {
    args.get("chars").is_some() && args.get("cursor").and_then(Value::as_u64).unwrap_or(1) > 1
}

pub(super) fn left_named(
    paths: &Paths,
    state: &State,
    moving: &[(String, tisty_core::model::DocId)],
    up: Option<tisty_core::model::DocId>,
) -> Vec<(String, String)> {
    let up = match up {
        Some(one) => one,
        None => return Vec::new(),
    };
    moving
        .iter()
        .filter_map(|(which, id)| {
            let was = state.docs.get(id)?.page_of?;
            if was == up {
                return None;
            }
            let parent = state.docs.get(&was)?;
            let body = tisty_core::docs::read(&paths.docs(), &parent.file).ok()?;
            tisty_core::refs::papers(&body)
                .contains(which)
                .then(|| (parent.file.clone(), which.clone()))
        })
        .collect()
}

pub(super) fn in_this_order(paths: &Paths, args: &Value) -> Result<Value, Refused> {
    let order = strings(args, "order")?;
    if let Some(also) = ["doc", "after", "before", "at"]
        .into_iter()
        .find(|key| args.get(*key).is_some_and(|one| !one.is_null()))
    {
        let shown = match also {
            "doc" => "docs",
            "at" => "position",
            other => other,
        };
        return Err(Refused::Tool(format!(
            "`order` says where every page it names goes, so it takes no `{shown}`: one call \
             says an order, another puts one page somewhere. Send them apart."
        )));
    }
    if order.len() < 2 {
        return Err(Refused::Tool(format!(
            "`order` is the pages in the order they are to be read, and {} names no order at \
             all. Two or more, or nothing to do.",
            match order.len() {
                0 => "an empty list",
                _ => "one page",
            }
        )));
    }
    let mut seen = std::collections::BTreeSet::new();
    if let Some(twice) = order.iter().find(|one| !seen.insert((*one).clone())) {
        return Err(Refused::Tool(format!(
            "`order` names {twice:?} twice, and a page is read in one place. Send it once."
        )));
    }
    let Some(said) = text(args, "page_of") else {
        return Err(Refused::Tool(
            "`order` says how the pages of one document are read, so it needs `parent`.".into(),
        ));
    };
    let (state, mut store) = opened(paths)?;
    let Some(up) = super::super::mistaken::named_document(&state, &said) else {
        return Err(Refused::Tool(no_document_by_that_id(&state, &said)));
    };
    if state.shut(up.id) {
        return Err(Refused::Tool(format!(
            "{said} is locked, and ordering its pages writes in it. Ask the person to unlock it \
             first."
        )));
    }
    if state.held_away(up) {
        return Err(super::put_away(&state, up, &doc_named(&state, &said)));
    }
    let over = up.id;
    ordered(paths, &state, &mut store, over, &order)?;
    Ok(told(
        format!(
            "Read in that order now, in {}: {}. What it said before is kept in its history \
             on this machine: `doc_edit` (`mode: \"restore\"`) puts it back.",
            doc_named(&state, &said),
            named_all(&state, &order)
        ),
        json!({ "doc": order, "page_of": said }),
    ))
}

/// Hanging says where a page belongs, and a page nothing names has no place to be read in, so the
/// lines of the ones that have none are written together rather than one write each.
pub(super) fn named_at_end(
    paths: &Paths,
    state: &State,
    store: &mut Store,
    up: tisty_core::model::DocId,
    which: &[String],
) -> Result<(Vec<String>, bool), Refused> {
    let Some(parent) = state.docs.get(&up) else {
        return Ok((Vec::new(), false));
    };
    let held: Vec<&str> = which.iter().map(String::as_str).collect();
    match tisty_core::docs::name_at_end(
        &paths.docs(),
        &crate::mcp::writing(paths),
        &parent.file,
        &held,
    )
    .map_err(hitch)?
    {
        // Hanging gives the page a key of its own, and where it is read comes from the text. A
        // book that already names it has nothing written in it, so nothing would bring the two
        // back together unless the settling runs anyway.
        tisty_core::docs::Naming::Nothing => {
            if let Ok(body) = tisty_core::docs::read(&paths.docs(), &parent.file) {
                retold(state, store, &parent.file, &body)?;
            }
            Ok((Vec::new(), false))
        }
        tisty_core::docs::Naming::Fenced => Ok((Vec::new(), true)),
        tisty_core::docs::Naming::WouldRename => Err(Refused::Tool(format!(
            "a line at the end of {} would become the first thing it says, and a document takes \
             its title from that, so it would be renamed. Write something above it first.",
            doc_named(state, &parent.file)
        ))),
        tisty_core::docs::Naming::Wrote { named, whole } => {
            retold(state, store, &parent.file, &whole)?;
            Ok((named, false))
        }
    }
}

pub(super) fn where_said(state: &State, spot: Spot) -> String {
    match spot.anchor() {
        Some(one) => format!("{} {}", spot.said(), doc_named(state, one)),
        None => spot.said().to_string(),
    }
}

pub(super) fn beside_ready(
    paths: &Paths,
    state: &State,
    up: tisty_core::model::DocId,
    which: &str,
    spot: Spot,
) -> Result<(), Refused> {
    let Some(parent) = state.docs.get(&up) else {
        return Err(Refused::Tool(
            "the document that holds this page is not here any more.".into(),
        ));
    };
    let body = tisty_core::docs::read(&paths.docs(), &parent.file).map_err(hitch)?;
    let held: Vec<String> = body.lines().map(str::to_string).collect();
    if let Some(at) = line_of(&held, which)
        && !card_alone(&held[at], which)
    {
        return Err(carried_off(state, &parent.file, which, at, &held[at]));
    }

    let Some(anchor) = spot.anchor() else {
        return Ok(());
    };

    let Some(mark) = super::super::mistaken::named_document(state, anchor) else {
        return Err(Refused::Tool(no_document_by_that_id(state, anchor)));
    };
    if mark.page_of != Some(up) {
        return Err(Refused::Tool(format!(
            "{} is not a page of {}, so it says nothing about where this one goes. \
             Its card from `workspace_read` (`view: \"card\"`) lists the pages in the order they \
             are read, and says which of them no line names.",
            doc_named(state, anchor),
            doc_named(state, &parent.file)
        )));
    }
    if mark.file == which {
        return Err(Refused::Tool(
            "a page cannot be placed before or after itself. Name another page of the same \
             document, or send `position` as \"first\" or \"last\"."
                .into(),
        ));
    }
    let Some(sits) = line_of(&held, anchor) else {
        return Err(Refused::Tool(format!(
            "{} is a page of {}, but no line in it names {}, so there is nothing to place this \
             one beside. Send `position` as \"first\" or \"last\" instead, and the line is written \
             without an anchor.",
            doc_named(state, anchor),
            doc_named(state, &parent.file),
            doc_named(state, anchor)
        )));
    };
    if !card_alone(&held[sits], anchor) {
        return Err(Refused::Tool(format!(
            "line {} of {} names {} in the middle of something else: {:?}. A page is placed \
             beside a line that names one page and nothing more, so that writing beside it \
             cannot break what that line is part of. Name a page whose line stands on its own.",
            sits + 1,
            doc_named(state, &parent.file),
            doc_named(state, anchor),
            held[sits].trim()
        )));
    }
    let _ = sits;
    Ok(())
}

fn away_words(state: &State, kept: &tisty_core::model::Kept) -> String {
    if state.closed_with_its_task(kept) {
        return "This is the page of a closed task, put away with it".to_string();
    }
    match (
        kept.archived,
        kept.page_of.and_then(|up| up_named(state, up)),
    ) {
        (true, Some(up)) => format!("This page is put away on its own, inside {up}"),
        (true, None) => "This document is put away".to_string(),
        (false, Some(up)) => format!("This page is in the archive with {up}, which holds it"),
        (false, None) => {
            "This document is in the archive with the folder that holds it".to_string()
        }
    }
}

const OUTLINE_AT_MOST: usize = 120;

// A dated log grows a heading a day, and an outline of every one costs more than the log.
fn outline_held(all: &[Heading]) -> (Vec<&Heading>, usize) {
    let upto =
        |level: usize| -> Vec<&Heading> { all.iter().filter(|one| one.level <= level).collect() };
    let top = all.iter().map(|one| one.level).min().unwrap_or(1);
    let deepest = (top..=6)
        .rev()
        .find(|level| upto(*level).len() <= OUTLINE_AT_MOST);
    let held = match deepest {
        Some(6) => upto(6),
        Some(level) => {
            // Every chapter stays, and the room left shows the first and last of the level under them.
            let mut held = upto(level);
            let under: Vec<&Heading> = all.iter().filter(|one| one.level == level + 1).collect();
            held.extend(ends_of(under, OUTLINE_AT_MOST - held.len()));
            held.sort_by_key(|one| one.line);
            held
        }
        None => ends_of(upto(top), OUTLINE_AT_MOST),
    };
    let left = all.len() - held.len();
    (held, left)
}

fn ends_of(many: Vec<&Heading>, room: usize) -> Vec<&Heading> {
    if many.len() <= room {
        return many;
    }
    let head = room / 2;
    let tail = &many[many.len() - (room - head)..];
    many[..head].iter().chain(tail).copied().collect()
}

fn outline_said(held: &[&Heading], top: usize) -> String {
    held.iter()
        .map(|one| {
            format!(
                "{}{} (at {})  ·  lines {}-{}, {} chars",
                "  ".repeat(one.level.saturating_sub(top)),
                one.title,
                one.at,
                one.line,
                one.to,
                one.chars
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn outline_into<'a>(
    all: &'a [Heading],
    into: &mut serde_json::Map<String, Value>,
) -> (Vec<&'a Heading>, String) {
    let (held, left) = outline_held(all);
    into.insert("outline".into(), json!(held));
    if left > 0 {
        into.insert("outline_left".into(), json!(left));
    }
    let said = match left {
        0 => String::new(),
        n => format!(
            "\n\n{n} more headings, deeper or in between, are left out: read a stretch with \
             `from` and `to`, or a `section` by its `at`."
        ),
    };
    (held, said)
}

pub(super) fn placed(
    paths: &Paths,
    state: &State,
    store: &mut Store,
    up: tisty_core::model::DocId,
    which: &str,
    spot: Spot,
) -> Result<(), Refused> {
    let Some(parent) = state.docs.get(&up) else {
        return Err(Refused::Tool(
            "the document that holds this page is not here any more.".into(),
        ));
    };
    let body = tisty_core::docs::read(&paths.docs(), &parent.file).map_err(hitch)?;
    let print = tisty_core::attach::printed(body.as_bytes());
    let title = tisty_core::docs::read(&paths.docs(), which)
        .map(|one| tisty_core::docs::titled(&one))
        .unwrap_or_default();
    if let Some(said) = card_moved(&body, which, &title, spot)
        && tisty_core::docs::titled(&said) != tisty_core::docs::titled(&body)
    {
        return Err(Refused::Tool(format!(
            "putting it there would make its line the first thing {} says, and a document takes \
             its title from what it says first, so {} would be renamed. Put this page after \
             another one instead.",
            doc_named(state, &parent.file),
            doc_named(state, &parent.file)
        )));
    }
    let Some(whole) = card_moved(&body, which, &title, spot) else {
        return Err(Refused::Tool(format!(
            "no line of {} names {} any more, so there was nowhere to put this one.",
            doc_named(state, &parent.file),
            doc_named(state, spot.anchor().unwrap_or_default())
        )));
    };
    match tisty_core::docs::rewrite(
        &paths.docs(),
        &crate::mcp::writing(paths),
        &parent.file,
        &whole,
        &print,
    )
    .map_err(hitch)?
    {
        tisty_core::docs::Rewrite::Moved => Err(Refused::Tool(format!(
            "{} was written by somebody else in the same moment, so its line was left where it \
             was. Read it again and say where the page goes.",
            doc_named(state, &parent.file)
        ))),
        tisty_core::docs::Rewrite::Made { whole, .. } => {
            retold(state, store, &parent.file, &whole)?;
            Ok(())
        }
    }
}

fn ordered(
    paths: &Paths,
    state: &State,
    store: &mut Store,
    up: tisty_core::model::DocId,
    order: &[String],
) -> Result<(), Refused> {
    let Some(parent) = state.docs.get(&up) else {
        return Err(Refused::Tool(
            "the document that holds these pages is not here any more.".into(),
        ));
    };
    let body = tisty_core::docs::read(&paths.docs(), &parent.file).map_err(hitch)?;
    let held: Vec<String> = body.lines().map(str::to_string).collect();
    for id in order {
        let Some(page) = state.docs.values().find(|one| one.file == *id) else {
            return Err(Refused::Tool(no_document_by_that_id(state, id)));
        };
        if page.page_of != Some(up) {
            return Err(Refused::Tool(format!(
                "{} is not a page of {}, so it has no place in its order. Hang it there \
                 first with `doc_organize` (`action: \"add_page\"`, `parent`), then say the order.",
                doc_named(state, id),
                doc_named(state, &parent.file)
            )));
        }
        let Some(at) = line_of(&held, id) else {
            return Err(Refused::Tool(format!(
                "no line of {} names {}, so there is no place of its own to move it between. \
                 Give it one with `after`, `before` or `position`, and then order them.",
                doc_named(state, &parent.file),
                doc_named(state, id)
            )));
        };
        if !card_alone(&held[at], id) {
            return Err(carried_off(state, &parent.file, id, at, &held[at]));
        }
    }
    let print = tisty_core::attach::printed(body.as_bytes());
    let Some(whole) = cards_ordered(&body, order) else {
        return Err(Refused::Tool(
            "the lines naming those pages are not all there to move between. Ask \
             `workspace_read` (`view: \"card\"`) with `doc` which pages this document names, and \
             order those."
                .to_string(),
        ));
    };
    if renamed(&body, &whole) {
        return Err(Refused::Tool(format!(
            "that order would make another page's line the first thing {} says, and a document \
             takes its title from that, so it would be renamed. Write something above them \
             first.",
            doc_named(state, &parent.file)
        )));
    }
    match tisty_core::docs::rewrite(
        &paths.docs(),
        &crate::mcp::writing(paths),
        &parent.file,
        &whole,
        &print,
    )
    .map_err(hitch)?
    {
        tisty_core::docs::Rewrite::Moved => Err(Refused::Tool(format!(
            "{} was written by somebody else in the same moment, so nothing was reordered. Read \
             it again and say the order.",
            doc_named(state, &parent.file)
        ))),
        tisty_core::docs::Rewrite::Made { whole, .. } => {
            retold(state, store, &parent.file, &whole)?;
            Ok(())
        }
    }
}

fn renamed(was: &str, now: &str) -> bool {
    tisty_core::docs::titled(was) != tisty_core::docs::titled(now)
}

fn cards_ordered(body: &str, order: &[String]) -> Option<String> {
    let ending = match body.contains("\r\n") {
        true => "\r\n",
        false => "\n",
    };
    let mut lines: Vec<String> = body.lines().map(str::to_string).collect();
    let mut slots: Vec<usize> = Vec::with_capacity(order.len());
    for id in order {
        let at = line_of(&lines, id)?;
        if !card_alone(&lines[at], id) {
            return None;
        }
        slots.push(at);
    }
    let held: Vec<String> = slots.iter().map(|at| lines[*at].clone()).collect();
    let mut places = slots;
    places.sort_unstable();
    for (place, line) in places.iter().zip(&held) {
        lines[*place] = line.clone();
    }
    let mut out = lines.join(ending);
    if !out.ends_with('\n') {
        out.push_str(ending);
    }
    Some(out)
}
