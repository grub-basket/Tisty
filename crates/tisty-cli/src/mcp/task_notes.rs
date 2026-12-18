use serde_json::{Value, json};
use tisty_core::Pen;
use tisty_core::model::{Task, TaskId};
use tisty_core::{Paths, State, Store};

use super::jsonrpc::{speaking_through, told};
use super::{Refused, hitch};

// The door turns a task's file away before any tool runs, so its page is named here by the task's id.
pub(super) fn task_named(state: &State, which: &str) -> Option<TaskId> {
    which
        .parse::<TaskId>()
        .ok()
        .filter(|id| state.tasks.get(id).is_some_and(|one| !one.hidden))
}

pub(super) fn assistant() -> String {
    speaking_through()
        .map(|client| tisty_core::agent::client_named(&client))
        .unwrap_or_else(|| "assistant".to_string())
}

pub(super) fn noted_on_page(
    paths: &Paths,
    state: &State,
    store: &mut Store,
    id: TaskId,
    body: &str,
    under: Option<&str>,
    (replace, print): (bool, Option<&str>),
) -> Result<Value, Refused> {
    let Some(task) = state.tasks.get(&id) else {
        return Err(Refused::Tool("that task is not here any more.".into()));
    };
    let title = task.title.clone();
    if !task.is_open() {
        return Err(Refused::Tool(format!(
            "{title:?} is closed, and its page is put away with it.{} If other work came \
             back, propose it anew.",
            super::saying::ask_to_reopen(task)
        )));
    }
    let owner = tisty_core::task_docs::owner(state, id);
    if tisty_core::task_docs::of(state, owner).is_some_and(|kept| state.shut(kept.id)) {
        return Err(Refused::Tool(format!(
            "{title:?}'s page is locked. The person shut it so nothing writes in it."
        )));
    }
    let config = tisty_core::Config::load_or_init(paths).map_err(hitch)?;
    let lang = tisty_core::i18n::lang_of(&tisty_core::model::spoken(config.locale.as_deref()));
    let note =
        tisty_core::assistant_notes::signed_by(&assistant(), &jiff::ZonedDateTime::now(), body);
    let page = tisty_core::task_docs::of(state, owner).map(|kept| kept.file.clone());
    let folded = match replace {
        true => folding(
            paths,
            Digest {
                page: page.as_deref(),
                title: &title,
                digest: body,
                note: &note,
                lang,
                print,
            },
        )?,
        false => None,
    };
    if let (Some(was), Some(file)) = (&folded, &page) {
        tisty_core::docs::keep_notes_before(paths.data(), file, &was.slot).map_err(hitch)?;
    }
    let elsewhere = match under {
        Some(_) => {
            " It went under the assistant's notes: a task's page keeps the rest for the person."
        }
        None => "",
    };
    let known = page
        .as_deref()
        .and_then(|file| tisty_core::docs::read_notes_left(paths.data(), file));
    let mut left = None;
    let written = tisty_core::task_docs::noted_beside(paths, store, id, |was, _| {
        let now = match replace {
            true => tisty_core::assistant_notes::rewritten(was, &note, lang),
            false => tisty_core::assistant_notes::noted(was, &note, lang),
        };
        left = tisty_core::assistant_notes::left_by_assistants(was, &now, known.as_deref());
        Some(now)
    });
    if written.is_ok() {
        notes_left(paths, owner, page.as_deref(), left.as_deref());
        let mut kept = json!({ "task": id.to_string(), "title": title, "replaced": replace });
        let page = page.or_else(|| {
            let (now, _) = super::opened(paths).ok()?;
            tisty_core::task_docs::of(&now, owner).map(|kept| kept.file.clone())
        });
        if let Some(file) = &page
            && let Ok(now) = tisty_core::docs::read(&paths.docs(), file)
        {
            kept["doc"] = json!(file);
            kept["print"] = json!(tisty_core::attach::printed(now.as_bytes()));
        }
        let said = match &folded {
            Some(was) => {
                let before = was.slot.before.chars().count();
                kept["before"] = json!(before);
                kept["after"] = json!(note.chars().count());
                kept["folded"] = json!(was.by.len());
                kept["by"] = json!(was.by.iter().collect::<std::collections::BTreeSet<_>>());
                let own = assistant();
                let others = was.by.iter().filter(|hand| **hand != own).count();
                kept["others"] = json!(others);
                let theirs = match others {
                    0 => String::new(),
                    1 => ", one of them through another client".to_string(),
                    n => format!(", {n} of them through another client"),
                };
                format!(
                    "Wrote the assistant's notes on {title:?}'s page again as one digest, from \
                     {before} to {} characters, folding {} dated entries by {}{theirs}; the rest \
                     of the page is as it was. While the digest heads the notes, `doc_edit` \
                     (`mode: \"restore\"`) with the task's id puts back the notes it replaced, \
                     even after later ticks and notes.{elsewhere}",
                    note.chars().count(),
                    was.by.len(),
                    named_hands(&was.by)
                )
            }
            None if replace => format!(
                "There were no assistant's notes on {title:?}'s page yet, so this one opens them.{elsewhere}"
            ),
            None => format!("Added under the assistant's notes on {title:?}'s page.{elsewhere}"),
        };
        return Ok(told(said, kept));
    }
    // A page that cannot take it right now leaves the note in the History, never nowhere.
    let length = note_length(body);
    if length > NOTE_AT_MOST {
        return Err(Refused::Tool(format!(
            "{title:?}'s page could not be written just now, and at {length} characters this \
             is too long for its History, so nothing was written. Try `doc_edit` (`mode: \
             \"append\"`) again in a moment, or keep it in a document of its own with `doc_create`."
        )));
    }
    let zone = jiff::tz::TimeZone::system().iana_name().map(str::to_string);
    let noted = ulid::Ulid::generate();
    let d = tisty_core::event::LogAdd::new(noted, body.trim()).in_zone(zone);
    store
        .write_one(tisty_core::Op::TaskLog { id, d })
        .map_err(hitch)?;
    Ok(told(
        format!(
            "{title:?}'s page could not be written just now, so the note is in its History, \
             signed, instead. Nothing needs doing again."
        ),
        json!({ "task": id.to_string(), "title": title, "in": "history", "note": noted.to_string() }),
    ))
}

pub(super) const DIGEST_AT_MOST: usize = 6_000;
const THEIRS_SHOWN: usize = 5;

struct Folded {
    slot: tisty_core::docs::NotesBefore,
    by: Vec<String>,
}

struct Digest<'a> {
    page: Option<&'a str>,
    title: &'a str,
    digest: &'a str,
    note: &'a str,
    lang: &'a str,
    print: Option<&'a str>,
}

fn folding(paths: &Paths, asked: Digest) -> Result<Option<Folded>, Refused> {
    let Digest {
        page,
        title,
        digest,
        note,
        lang,
        print,
    } = asked;
    let length = digest.trim().chars().count();
    if length > DIGEST_AT_MOST {
        return Err(Refused::Tool(format!(
            "a digest is the state, the decisions, what was ruled out and the references, in at \
             most {DIGEST_AT_MOST} characters, and this one has {length}. Nothing was written. \
             Fold only what still matters; a long analysis goes in the document of the task's \
             parent: one document per parent task, and a page of it for a part only when a \
             complex audit needs one."
        )));
    }
    let Some(file) = page else {
        return Ok(None);
    };
    let Ok(body) = tisty_core::docs::read(&paths.docs(), file) else {
        return Ok(None);
    };
    let Some(words) = tisty_core::assistant_notes::section(&body) else {
        return Ok(None);
    };
    if !words.trim().is_empty() {
        read_first(file, &body, words, (title, print, note.chars().count()))?;
    }
    let left = tisty_core::docs::read_notes_left(paths.data(), file);
    let theirs: Vec<String> = tisty_core::assistant_notes::foreign(words, left.as_deref())
        .into_iter()
        .filter(|line| !digest.contains(line.as_str()))
        .collect();
    if !theirs.is_empty() {
        return Err(Refused::Tool(format!(
            "the assistant's notes on {title:?}'s page hold words no assistant wrote, likely the \
             person's: {}. A digest would write over them, so nothing was written. Carry each of \
             those lines into the digest word for word, or leave the notes as they are and tell \
             the person.",
            quoted(&theirs)
        )));
    }
    let after = tisty_core::assistant_notes::rewritten(&body, note, lang);
    Ok(Some(Folded {
        slot: tisty_core::docs::NotesBefore {
            before: words.to_string(),
            after: tisty_core::assistant_notes::section(&after)
                .unwrap_or_default()
                .to_string(),
            undone: false,
        },
        by: tisty_core::assistant_notes::signed(words),
    }))
}

// The notes a digest writes over are all of them, so they are read whole first: no loss goes unseen.
fn read_first(
    file: &str,
    body: &str,
    words: &str,
    (title, print, after): (&str, Option<&str>, usize),
) -> Result<(), Refused> {
    let now = tisty_core::attach::printed(body.as_bytes());
    let sent_stale = print.is_some_and(|one| !super::papers::same_print(one, &now));
    let read = super::held_prints::read_of(file, &now);
    if !sent_stale && matches!(read, super::held_prints::Read::Whole(_)) {
        return Ok(());
    }
    let why = match (&read, sent_stale, print.is_some()) {
        (_, true, _) => "the page was written since the `print` you sent".to_string(),
        (super::held_prints::Read::Partly(gaps), _, _) => format!(
            "this conversation read only parts of the page as it stands: {} still unread",
            runs(gaps)
        ),
        (super::held_prints::Read::Before, _, _) => {
            "the page was written since this conversation read it, or the read is over 15 \
             minutes old"
                .to_string()
        }
        (_, _, true) => "no read of the page's words is known here for the `print` you sent: \
                         the task's index gives one without them, so a print proves no read"
            .to_string(),
        _ => "this conversation has not read the page whole".to_string(),
    };
    let entries = tisty_core::assistant_notes::signed(words);
    let mut by = std::collections::BTreeMap::<&str, usize>::new();
    entries
        .iter()
        .for_each(|hand| *by.entry(hand.as_str()).or_default() += 1);
    let hands = match entries.len() {
        0 => String::new(),
        n => format!(
            " in {n} dated entries ({})",
            by.iter()
                .map(|(hand, count)| format!("{count} by {hand}"))
                .collect::<Vec<_>>()
                .join(", ")
        ),
    };
    let size = body.chars().count();
    let how = match size > super::WHOLE_UP_TO {
        true => format!(
            ": at {size} characters it comes in parts, so ask with `chars` and follow each `next` \
             as `cursor` with the `print` it came with until none is left, or by `from` and `to`"
        ),
        false => " and no part or `print`: it comes whole".to_string(),
    };
    Err(Refused::Tool(format!(
        "a digest writes over every assistant's notes on {title:?}'s page, and {why}, so nothing \
         was written. They hold {} characters{hands}; this digest would leave {after}. Read \
         the page with `workspace_read` (`doc` {file:?}){how}. Then send the digest again, \
         carrying what still holds from each entry and saying who found it.",
        words.trim().chars().count(),
    )))
}

fn runs(gaps: &[(usize, usize)]) -> String {
    let said: Vec<String> = gaps
        .iter()
        .map(|(from, to)| match from == to {
            true => format!("line {from}"),
            false => format!("lines {from} to {to}"),
        })
        .collect();
    said.join(", ")
}

fn quoted(lines: &[String]) -> String {
    let shown: Vec<String> = lines
        .iter()
        .take(THEIRS_SHOWN)
        .map(|line| format!("«{}»", line.chars().take(120).collect::<String>()))
        .collect();
    match lines.len().saturating_sub(THEIRS_SHOWN) {
        0 => shown.join(", "),
        more => format!("{} and {more} more", shown.join(", ")),
    }
}

// What an assistant left is what tells the person's words from theirs at the next digest.
fn notes_left(paths: &Paths, owner: TaskId, page: Option<&str>, words: Option<&str>) {
    let file = page.map(str::to_string).or_else(|| {
        let (state, _) = super::opened(paths).ok()?;
        tisty_core::task_docs::of(&state, owner).map(|kept| kept.file.clone())
    });
    if let (Some(file), Some(words)) = (file, words) {
        kept_left(paths, &file, words);
    }
}

pub(super) fn left_as_assistants(paths: &Paths, file: &str, was: &str, now: &str) {
    let known = tisty_core::docs::read_notes_left(paths.data(), file);
    if let Some(words) = tisty_core::assistant_notes::left_by_assistants(was, now, known.as_deref())
    {
        kept_left(paths, file, &words);
    }
}

fn kept_left(paths: &Paths, file: &str, words: &str) {
    if let Err(e) = tisty_core::docs::keep_notes_left(paths.data(), file, words) {
        tisty_core::witness::warn(
            tisty_core::witness::channel::DOOR,
            "the notes an assistant left could not be kept aside",
            &[("code", tisty_core::witness::Fact::Code(e.coded()))],
        );
    }
}

fn named_hands(by: &[String]) -> String {
    let hands: std::collections::BTreeSet<&str> = by.iter().map(String::as_str).collect();
    match hands.len() {
        0 => "nobody".to_string(),
        _ => hands.into_iter().collect::<Vec<_>>().join(" and "),
    }
}

pub(super) const NOTE_AT_MOST: usize = 4_000;

pub(super) fn note_length(body: &str) -> usize {
    body.trim().chars().count()
}

// Every pickup reads the latest notes, so a note that runs long is paid for again and again.
pub(super) fn too_long_a_note(
    state: &State,
    task: &Task,
    body: &str,
    rewording: bool,
) -> Option<Refused> {
    let length = note_length(body);
    if length <= NOTE_AT_MOST {
        return None;
    }
    let owner = tisty_core::task_docs::owner(state, task.id);
    let locked = tisty_core::task_docs::of(state, owner).is_some_and(|page| state.shut(page.id));
    let elsewhere = match !locked {
        true => "on the task's page with `doc_edit` (`mode: \"append\"`) and the task's id",
        false => "in a document of its own with `doc_create`",
    };
    Some(Refused::Tool(match rewording {
        false => format!(
            "a journal note says what happened in a line or a paragraph, at most {NOTE_AT_MOST} \
             characters, and this one has {length}. Nothing was noted. Put an analysis, a table \
             or a draft {elsewhere}, then note one line saying where it is."
        ),
        true => format!(
            "a rewritten note may grow only up to {NOTE_AT_MOST} characters, and this one would \
             have {length}. The note was left as it was. Shorten it, or put the long part \
             {elsewhere} and reword the note to one line saying where it is."
        ),
    }))
}
