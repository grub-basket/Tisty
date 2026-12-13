use serde_json::{Value, json};

use super::writing::{in_its_place, where_over};

use tisty_core::Paths;

use super::super::asked::text;
use super::super::jsonrpc::told;
use super::super::mistaken::no_document_called;
use super::super::spoken::spoken;
use super::super::{
    Refused, UNSETTLED, by_how_much, doc_named, for_the_person, grew, hitch, left_loose,
    link_for_the_person, loose_words, named_twice, nearest, opened, raw, retold, twice_words, when,
    with_echo, wrapped, written_name, written_title,
};

/// The document opened for an edit, refused when it is put away, waits on a compaction or is locked.
pub(super) fn writable(
    paths: &Paths,
    args: &Value,
    which: &str,
) -> Result<(tisty_core::State, tisty_core::Store, String), Refused> {
    let (state, mut store) = opened(paths)?;
    let Some(kept) = super::super::mistaken::named_document(&state, which) else {
        return Err(Refused::Tool(no_document_called(&state, which)));
    };
    super::super::agents_kept::left_out(&state, kept)?;
    let named = doc_named(&state, which);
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
    Ok((state, store, named))
}

// Anchored on the print the edit sent, or else on the assistant's own last write in the document.
fn written_since(
    state: &tisty_core::State,
    store: &tisty_core::Store,
    which: &str,
    args: &Value,
) -> Option<String> {
    let kept = super::super::mistaken::named_document(state, which)?;
    let writes = super::versions::writes_oldest_first(state, store, kept.id);
    let held = text(args, "print");
    let anchor = writes.iter().rposition(|one| match &held {
        Some(said) => one
            .print
            .as_deref()
            .is_some_and(|print| super::same_print(said, print)),
        None => one.by_another.is_none(),
    });
    let after = &writes[anchor.map_or(0, |at| at + 1)..];
    let last = after.iter().rev().find(|one| one.by_another.is_some())?;
    let by = last.by_another.as_deref()?;
    let mut opening = by.chars();
    let opening_by = opening
        .next()
        .map(|first| first.to_uppercase().chain(opening).collect::<String>())
        .unwrap_or_default();
    let named = doc_named(state, which);
    let at = when(last.at);
    Some(match (anchor, held.is_some()) {
        (Some(_), true) => format!(
            "{opening_by} wrote in {named} {at}, after the print you sent, so that line may be their \
             change. Read it again with `workspace_read` and keep what they wrote, rather than \
             sending their line back as your `old`."
        ),
        (Some(_), false) => format!(
            "{opening_by} wrote in {named} {at}, after your last write in it, so that line may be their \
             change. Read it again with `workspace_read` and keep what they wrote, rather than \
             sending their line back as your `old`."
        ),
        (None, _) => format!(
            "The last to write in {named} was {by}, {at}: if that was after you read it, that \
             line may be their change. Read it again with `workspace_read` and keep what they \
             wrote, rather than sending their line back as your `old`."
        ),
    })
}

/// A passage inside a fence is code, and one inside the front matter is the document's own
/// fields: `new` goes in as sent, never read as prose, so a `with_task:` id stays an id.
pub(in crate::mcp) fn edit_doc(paths: &Paths, args: &Value) -> Result<Value, Refused> {
    let body =
        text(args, "doc").and_then(|which| tisty_core::docs::read(&paths.docs(), &which).ok());
    if body.is_some_and(|body| kept_as_sent(&body, args)) {
        return edited(paths, args, None);
    }
    let old_as_kept = old_as_kept(paths, args);
    spoken(paths, "doc_edit", args, "new", |args| {
        edited(paths, args, Some(old_as_kept))
    })
}

fn old_as_kept(paths: &Paths, args: &Value) -> Option<String> {
    let old = raw(args, "old")?;
    let mut changed = Vec::new();
    let arrived = super::super::spoken::said_in_tisty(old, &mut changed);
    let mut asked = json!({ "doc": args.get("doc"), "old": arrived });
    super::super::referencing::link_all(paths, "doc_edit", &mut asked, "old");
    asked["old"]
        .as_str()
        .map(tisty_core::speaking::turned)
        .filter(|kept| kept != old)
}

fn kept_as_sent(body: &str, args: &Value) -> bool {
    in_a_fence(body, args) || in_the_front(body, args)
}

/// The passage sits wholly in one fence's code, and `new` brings no fence mark that would shut it.
fn in_a_fence(body: &str, args: &Value) -> bool {
    let mut fence = tisty_core::docs::fencing();
    if raw(args, "new").is_some_and(|new| new.lines().any(&mut fence)) {
        return false;
    }
    passage(body, args).is_some_and(|(from, to)| tisty_core::docs::fenced_between(body, from, to))
}

/// The passage sits wholly in the front matter, its `---` lines included, and `new` brings as
/// many of those lines as it takes away, so the block still ends where it did.
fn in_the_front(body: &str, args: &Value) -> bool {
    let Some(front) = tisty_markdown::front::span(body) else {
        return false;
    };
    let Some((from, to)) = passage(body, args) else {
        return false;
    };
    let first = body[..front.start].matches('\n').count() + 1;
    let last = body[..front.end]
        .trim_end_matches(['\r', '\n'])
        .matches('\n')
        .count()
        + 1;
    if from < first || to > last {
        return false;
    }
    let marks = |text: &str| {
        text.lines()
            .filter(|line| matches!(line.trim_end(), "---" | "..."))
            .count()
    };
    let taken: String = body
        .lines()
        .skip(from - 1)
        .take(to + 1 - from)
        .collect::<Vec<_>>()
        .join("\n");
    raw(args, "new").is_some_and(|new| marks(new) == marks(&taken))
}

/// Lines `from` to `to`, counted from 1, that the edit names by `old` found once, or by number.
fn passage(body: &str, args: &Value) -> Option<(usize, usize)> {
    let line = |key| {
        args.get(key)
            .and_then(Value::as_u64)
            .map(|one| one as usize)
    };
    match (raw(args, "old"), line("from"), line("to")) {
        (Some(old), None, None) => {
            let old = old.replace('\r', "");
            let mut found = body.match_indices(old.as_str()).map(|(at, _)| at);
            let (Some(start), None) = (found.next(), found.next()) else {
                return None;
            };
            let from = body[..start].matches('\n').count() + 1;
            Some((
                from,
                from + old.trim_end_matches('\n').matches('\n').count(),
            ))
        }
        (None, Some(from), Some(to)) if from >= 1 && from <= to => Some((from, to)),
        _ => None,
    }
}

fn edited(
    paths: &Paths,
    args: &Value,
    spoken_old: Option<Option<String>>,
) -> Result<Value, Refused> {
    let as_sent = spoken_old.is_none();
    let Some(which) = text(args, "doc") else {
        return Err(Refused::Tool("editing needs the `doc` name.".into()));
    };
    let by_place = args.get("section").is_some() || args.get("from").is_some();
    let Some(new) = raw(args, "new") else {
        return Err(Refused::Tool(
            "an edit needs `content`, what goes there. Send \"\" to take the text out.".into(),
        ));
    };
    let old = match (raw(args, "old"), by_place) {
        (Some(old), false) => old,
        (Some(_), true) => {
            return Err(Refused::Tool(
                "name the passage with `old`, or name where it is with `section` or with `from` \
                 and `to` — not both, since the two could point at different places."
                    .into(),
            ));
        }
        (None, true) => "",
        (None, false) => {
            return Err(Refused::Tool(
                "an edit needs `old`, the text to replace — or `section`, or `from` and `to`, \
                 which name a passage by where it sits. The document's card from `workspace_read` \
                 (`view: \"card\"`) gives both numbers."
                    .into(),
            ));
        }
    };
    let (state, mut store, named) = writable(paths, args, &which)?;
    let new = match as_sent {
        true => new.to_string(),
        false => tisty_core::speaking::turned(new),
    };
    let new = new.as_str();
    if !as_sent {
        super::writing::keeps(new)?;
    }

    if by_place {
        return in_its_place(paths, &state, &mut store, &which, args, new);
    }

    let (old, new) = (&old.replace('\r', ""), &new.replace('\r', ""));
    let before = tisty_core::docs::read(&paths.docs(), &which).unwrap_or_default();
    // The window may have written between the look at the passage and this read.
    if as_sent && !kept_as_sent(&before, args) {
        return Err(Refused::Tool(format!(
            "{named} changed while this edit was on its way, so nothing was written. Read the \
             passage again and send the edit anew."
        )));
    }
    let turned_old = spoken_old
        .flatten()
        .map(|kept| kept.replace('\r', ""))
        .filter(|turned| {
            turned != old
                && !before.contains(old.as_str())
                && before.matches(turned.as_str()).count() == 1
        });
    let old = turned_old.as_ref().unwrap_or(old);
    let (as_old, as_new) = tisty_core::docs::as_written(&before, old, new);
    if before.matches(as_old.as_str()).count() == 1 {
        let after = before.replacen(as_old.as_str(), &as_new, 1);
        if let Some(start) = before.find(as_old.as_str())
            && let Some(nth) = super::in_tables::in_a_table(&before, start, start + as_old.len())
        {
            return Err(super::in_tables::a_table_s_cells(
                &named,
                &super::in_tables::Celled {
                    doc: &which,
                    before: &before,
                    after: &after,
                    nth,
                },
            ));
        }
        super::writing::still_speaks(&before, &after)?;
        super::super::ideas::keeps_every_idea(&state, &which, &before, &after)?;
        super::super::diary::body_kept(&before, &after)?;
    }
    let made = tisty_core::docs::edit(&paths.docs(), &crate::mcp::writing(paths), &which, old, new)
        .map_err(|e| match e {
            tisty_core::Error::DocumentTooBig { limit, .. } => Refused::Tool(format!(
                "that would take the document past the {limit} bytes Tisty can open."
            )),
            other => hitch(other),
        })?;

    match made {
        tisty_core::docs::Change::Missing => Err(Refused::Tool({
            let body = tisty_core::docs::read(&paths.docs(), &which).unwrap_or_default();
            let since = written_since(&state, &store, &which, args);
            match nearest(&body, old) {
                Some((line, near)) => format!(
                    "nothing in {named} reads exactly like that `old`, so nothing was changed. \
                     The nearest it has is line {line}:\n\n{near}\n\n{}{}",
                    since.unwrap_or_else(|| {
                        "If that line changed since you read it, read the document again with \
                         `workspace_read` before you patch it, so a change someone else made is \
                         not written over. If it \
                         is the passage you mean and only your `old` was off, send `old` as it \
                         reads there, or name the place with `section` or `from` and `to`."
                            .to_string()
                    }),
                    match near.trim_start().starts_with('|') {
                        true =>
                            " A line that opens with | is a table's row: its cells change \
                                 with `doc_edit_table` (`action: \"set\"`), by row and column.",
                        false => "",
                    }
                ),
                None => format!(
                    "nothing in {named} reads like that `old`, so nothing was changed. Ask \
                     `workspace_search` (`mode: \"in_doc\"`) with this `doc` and a `query` where \
                     the words are, or `workspace_read` for the part you mean.{}",
                    since.map(|said| format!(" {said}")).unwrap_or_default()
                ),
            }
        })),
        tisty_core::docs::Change::TheLot => Err(Refused::Tool(format!(
            "that `old` is the whole of {named}, which `doc_edit` (`mode: \"patch\"`) will not \
             take: a passage it cannot tell from the document is a rewrite wearing an edit's \
             clothes. Nothing was changed. Edit the passage that differs, or replace the body \
             with `doc_edit` (`mode: \"rewrite\"`), naming {named} and the `print` `workspace_read` \
             gave you."
        ))),
        tisty_core::docs::Change::Twice(many) => Err(Refused::Tool({
            let body = tisty_core::docs::read(&paths.docs(), &which).unwrap_or_default();
            let at = where_over(&body, old);
            format!(
                "that `old` fits {many} places in {named}, and Tisty will not choose for you, \
                 so nothing was changed. It starts on lines {}. Send more of the lines around \
                 the one you mean, or name it with `from` and `to`.",
                at.iter()
                    .map(usize::to_string)
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        })),
        tisty_core::docs::Change::Made { was, whole } => {
            let loose = left_loose(&state, &which, &was, &whole);
            let twice = named_twice(&state, &which, &whole);
            let settled = retold(&state, &mut store, &which, &whole).is_ok();
            let anew = super::named_anew(paths, &state, &mut store, &which, &whole);
            let turned_words = match turned_old.is_some() {
                true => {
                    " Your `old` matched once turned into Tisty's own words, as the document keeps \
                     its links and marks: quote `old` from the document as it reads."
                }
                false => "",
            };
            Ok(told(
                format!(
                    "Changed that passage in {}, {}.{turned_words} What it was is kept in its \
                     history on this machine: `doc_edit` (`mode: \"restore\"`) puts it back.{}{}{}{}",
                    written_name(&state, &which, &whole),
                    by_how_much(&was, &whole),
                    loose_words(&state, &loose),
                    twice_words(&state, &twice) + &anew,
                    if settled { "" } else { UNSETTLED },
                    wrapped(new)
                ),
                with_echo(
                    json!({
                        "for_the_person": for_the_person(&state, &which, &written_title(&state, &which, &whole)),
                        "link_for_the_person": link_for_the_person(&state, &which, &written_title(&state, &which, &whole)),
                        "doc": which,
                        "title": written_title(&state, &which, &whole),
                        "chars": whole.chars().count(),
                        "lines": whole.lines().count(),
                        "grew": grew(&was, &whole),
                        "loose": loose,
                        "print": tisty_core::attach::printed(whole.as_bytes()),
                    }),
                    args,
                    &was,
                    &whole,
                ),
            ))
        }
    }
}
