use serde_json::{Value, json};
use tisty_core::Pen;
use tisty_core::api::documents::diary::Opening;
use tisty_core::model::Kept;
use tisty_core::{Paths, State, Store, api::documents::diary};

use super::asked::text;
use super::jsonrpc::told;
use super::{Refused, UNSETTLED, doc_named, hitch, retold};
use tisty_core::api::documents::attach;
use tisty_core::api::documents::docs;
use tisty_core::api::syncing::agents;
use tisty_core::api::tasks::assistant_notes;

fn says_diary(body: &str) -> bool {
    tisty_markdown::front::diary(body)
}

pub(super) fn may_start(body: &str) -> Result<(), Refused> {
    match says_diary(body) {
        true => Err(started_by_the_person()),
        false => Ok(()),
    }
}

pub(super) fn body_kept(before: &str, after: &str) -> Result<(), Refused> {
    if !says_diary(before) && says_diary(after) {
        return Err(started_by_the_person());
    }
    agent_line_kept(before, after)
}

// An `agent:` line added or changed anywhere would make an assistant's file, which only the person makes in AGENTS.
fn agent_line_kept(before: &str, after: &str) -> Result<(), Refused> {
    let address = |body: &str| agents::Card::of(body).map(|card| (card.address(), card.computer));
    let after_card = address(after);
    match after_card.is_some() && after_card != address(before) {
        true => Err(Refused::Tool(
            "an `agent:` line makes an assistant's own file, which only the person makes, in \
             AGENTS. Leave that line as it was. Nothing was written."
                .into(),
        )),
        false => Ok(()),
    }
}

fn started_by_the_person() -> Refused {
    Refused::Tool(
        "`diary: on` makes the person's diary, and only the person starts one, from the window. \
         Leave that line out. Nothing was written."
            .into(),
    )
}

const LEFT_ALONE: [&str; 6] = [
    "doc_create",
    "doc_edit",
    "doc_edit_table",
    "doc_organize",
    "doc_annotate",
    "file_transfer",
];

// One door for every change but adding to a day, so no tool can rewrite what the person wrote.
pub(super) fn left_alone(paths: &Paths, name: &str, args: &Value) -> Result<(), Refused> {
    let allowed = (name == "doc_edit" && text(args, "mode").as_deref() == Some("append"))
        || (name == "file_transfer" && text(args, "action").as_deref() == Some("export_doc"));
    if !LEFT_ALONE.contains(&name) || allowed {
        return Ok(());
    }
    let named = every_name(args);
    if named.is_empty() {
        return Ok(());
    }
    let state = tisty_core::cache::summarised(&paths.store(), paths.cache()).map_err(hitch)?;
    if !state.diary_open {
        return Ok(());
    }
    match named.iter().find(|file| in_the_diary(paths, &state, file)) {
        Some(file) => Err(Refused::Tool(format!(
            "{} is the person's diary, and its words are theirs: nothing in it is rewritten, \
             moved, marked, summed up or put away. Add to a day with `doc_edit` (`mode: \"append\"`, \
             `under` that day as YYYY-MM-DD, or none for today), and only when they ask. Nothing was written.",
            doc_named(&state, file)
        ))),
        None => Ok(()),
    }
}

// A tool names a document under more than one key, alone or in a list, so the door reads them all.
fn every_name(args: &Value) -> Vec<&str> {
    let Some(given) = args.as_object() else {
        return Vec::new();
    };
    given
        .values()
        .flat_map(|one| match one {
            Value::Array(many) => many.iter().filter_map(Value::as_str).collect(),
            other => other.as_str().into_iter().collect::<Vec<_>>(),
        })
        .map(str::trim)
        .filter(|said| !said.is_empty())
        .collect()
}

pub(super) fn in_the_diary(paths: &Paths, state: &State, file: &str) -> bool {
    state
        .docs
        .values()
        .find(|one| one.file == file)
        .is_some_and(|kept| diary::holds(&paths.docs(), state, kept))
}

// `under` names the day to add to, today or one gone by; without it, today.
fn day_asked(
    paths: &Paths,
    state: &State,
    named: &str,
    under: Option<&str>,
    today: jiff::civil::Date,
) -> Result<jiff::civil::Date, Refused> {
    let Some(asked) = under else {
        return Ok(today);
    };
    let Ok(day) = asked.parse::<jiff::civil::Date>() else {
        return Err(Refused::Tool(format!(
            "{named} is the person's diary, where you only ever add at the end of a day, signed. \
             `under` takes only that day, as YYYY-MM-DD, today or one gone by; leave it out for \
             today. {asked:?} is not a day. Nothing was written."
        )));
    };
    if day > today {
        return Err(Refused::Tool(format!(
            "{day} has not come yet: the diary takes today or a day gone by. Nothing was written."
        )));
    }
    let this_month = (day.year(), day.month()) == (today.year(), today.month());
    let paged = diary::book_of(&paths.docs(), state, day.year())
        .and_then(|book| diary::page_of(state, book.id, day.month()))
        .is_some();
    if !this_month && !paged {
        return Err(Refused::Tool(format!(
            "{named} has no page for the month of {day}, and only the person adds one for a month \
             gone by. Add it to today instead, saying which day it tells of. Nothing was written."
        )));
    }
    Ok(day)
}

pub(super) fn written_on_day(
    paths: &Paths,
    state: &State,
    store: &mut Store,
    kept: &Kept,
    said: &str,
    args: &Value,
) -> Result<Value, Refused> {
    let named = doc_named(state, &kept.file);
    let now = jiff::ZonedDateTime::now();
    // An empty `under` is a day left out by mistake, not a wish for today.
    let under = args.get("under").and_then(Value::as_str).map(str::trim);
    let on = day_asked(paths, state, &named, under, now.date())?;
    let said = said.trim();
    if said.is_empty() {
        return Err(Refused::Tool("adding needs words in `content`.".into()));
    }
    super::papers::writing::keeps(said)?;
    let config = tisty_core::Config::load_or_init(paths).map_err(hitch)?;
    let words = diary::words_for(&tisty_core::model::spoken(config.locale.as_deref()));
    let who = super::task_notes::assistant();
    let signed = assistant_notes::signed_by(&who, &now, said);

    let root = paths.docs();
    let device = store.device().clone();
    let writer = super::writing(paths);
    let maker = diary::Maker {
        root: &root,
        device: &device,
        by: None,
        writer: &writer,
    };
    let opening = match diary::opened(&maker, state, on, words).map_err(hitch)? {
        diary::Opened::Ready(opening) if !state.bolted(&opening.page) => opening,
        diary::Opened::Ready(Opening { book, .. }) | diary::Opened::Locked { book } => {
            return Err(Refused::Tool(format!(
                "{} is locked or put away: the person shut it so nothing writes in it. Nothing \
                 was written.",
                doc_named(state, &book)
            )));
        }
        diary::Opened::Waiting { .. } => {
            return Err(Refused::Tool(format!(
                "The person's diary waits until every one of their computers runs Tisty {} or \
                 later. Nothing was written.",
                diary::SINCE
            )));
        }
    };
    if !opening.ops.is_empty() {
        store.write_batch(opening.ops.clone()).map_err(hitch)?;
    }
    let state = State::replay(&store.read_all().map_err(hitch)?);
    let mut settled = true;
    if let Some(whole) =
        diary::named(&root, &crate::mcp::writing(paths), &opening).map_err(hitch)?
    {
        settled &= retold(&state, store, &opening.book, &whole).is_ok();
    }
    let whole = docs::amend(&root, &crate::mcp::writing(paths), &opening.page, |was| {
        Some(diary::written_on(was, on, words, &signed))
    })
    .map_err(hitch)?
    .unwrap_or_default();
    settled &= retold(&state, store, &opening.page, &whole).is_ok();
    let day = diary::day_title(on, words);
    Ok(told(
        format!(
            "Added to the end of «{day}» in {}, signed as {who}. Nothing the person wrote \
             changed.{}",
            doc_named(&state, &opening.page),
            if settled { "" } else { UNSETTLED }
        ),
        json!({
            "doc": opening.page,
            "day": day,
            "print": attach::printed(whole.as_bytes()),
        }),
    ))
}
