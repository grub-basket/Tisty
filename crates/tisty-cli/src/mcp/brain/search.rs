use serde_json::{Value, json};
use tisty_core::model::{DateSpec, ListId, Task, TaskId};
use tisty_core::{Paths, State};

use tisty_core::docs::Sighting;
use tisty_core::view::Scope;

use super::super::asked::{how_many, text};
use super::super::dropped;
use super::super::jsonrpc::{mirrored, told};
use super::super::looking::{
    UNPATHED, brief, how_it_ended, kept_here, placed, standing, standing_of,
};
use super::super::mistaken::no_document_called;
use super::super::unpathing::{PATH_MARK, fenced_in};
use super::super::{
    Refused, alike, already, doc_named, hitch, lists, named_doc, opened, said, scoped,
};
use super::ranking::{Ranked, newest_paper_line, newest_said, ranked};
use super::tally::{Tally, what_to_try};

pub(in crate::mcp) fn found(paths: &Paths, args: &Value) -> Result<Value, Refused> {
    let (state, _) = opened(paths)?;
    let today = jiff::ZonedDateTime::now().date();

    if let Some(source) = text(args, "source") {
        if text(args, "query").is_some() {
            return Err(Refused::Tool(
                "`workspace_search` takes a `source` or a `query`, not both: one checks whether \
                 this exact source already has a task, the other searches. Send one."
                    .into(),
            ));
        }
        return Ok(filed_from(&state, &source, today));
    }

    if let Some(which) = text(args, "doc") {
        return inside_a_doc(paths, &state, &which, args);
    }

    let sifted = Sifted::asked(args, &state)?;
    let query = text(args, "query");
    if query.is_none() && sifted.none() {
        return Err(Refused::Tool(
            "`workspace_search` searches with words in `query`, or filters with `due`, `for`, \
             `tag`, `list`, `by_agent`, `said_done`, `part_of`, `from_source`, `date_from`, or \
             `date_to`; these came empty."
                .into(),
        ));
    }
    let scope = scoped(args)?;
    let most = how_many(args, FOUND_BY_DEFAULT, FOUND_AT_MOST);
    let with_lines = args.get("lines").and_then(Value::as_bool) != Some(false);
    let terms = query
        .as_deref()
        .map(tisty_core::text::terms)
        .unwrap_or_default();
    let past = args.get("after").and_then(Value::as_u64).unwrap_or(0) as usize;
    let within = match text(args, "folder") {
        Some(said) => Some(super::super::folder_found(&state, &said)?),
        None => None,
    };
    let docs_too = sifted.none() || sifted.only_tag();
    let here = match docs_too {
        true => papers_here(&state, scope, within, sifted.tag.as_deref()),
        false => Here::new(),
    };

    // Counting what it cannot see would still say the thing exists.
    let keeps = |one: &Task| scope.keeps(one) && !one.folded() && sifted.keeps(one, &state);
    let paper_kept = |file: &str| docs_too && here.contains_key(file);
    let Ranked {
        tasks: hits,
        lined,
        papers: seen,
        every_word,
        at_least,
        under_half,
    } = match &query {
        Some(query) => ranked(paths, &state, query, scope, &keeps, &paper_kept),
        None => {
            let mut all: Vec<&Task> = state.tasks.values().filter(|one| keeps(one)).collect();
            in_their_order(
                &mut all,
                text(args, "scope").is_none(),
                sifted.due.is_some(),
            );
            Ranked {
                tasks: all,
                lined: Default::default(),
                papers: tagged_papers(&state, &here, sifted.only_tag()),
                every_word: true,
                at_least: None,
                under_half: None,
            }
        }
    };
    let all = hits.len();
    let tally = query.is_none().then(|| {
        // What `said_done` false sets aside is still counted, so the person's confirmations are not lost.
        let left_out = match sifted.said_done {
            Some(false) => sifted_but_said(&state, &sifted, scope),
            _ => 0,
        };
        Tally::of(&hits, left_out, today)
    });
    let hits: Vec<&Task> = hits.into_iter().skip(past).take(most).collect();
    let mut hid = false;
    let wheres = wheres_of(&hits, &lined, &terms, with_lines, &mut hid);
    let found: Vec<Value> = hits
        .iter()
        .zip(&wheres)
        .map(|(task, said)| {
            let mut one = brief(task, &state, today);
            if let Some(said) = said {
                said.put(&mut one);
            }
            one
        })
        .collect();
    let (papers, papers_all) = papers_matching(&seen, &here, past, most);
    let papers: Vec<Value> = papers
        .into_iter()
        .map(|mut one| {
            let shown = match with_lines && !said(&one, "line").is_empty() {
                true => {
                    let line = newest_paper_line(
                        paths,
                        &state,
                        said(&one, "doc"),
                        &terms,
                        Some(said(&one, "line")),
                    )
                    .unwrap_or_default();
                    let (shown, unpathed) = quoted(&line, kept_here(&line), &terms);
                    hid |= unpathed;
                    shown
                }
                false => String::new(),
            };
            one["line"] = json!(shown);
            one
        })
        .collect();
    let mut lines: Vec<String> = hits
        .iter()
        .zip(&wheres)
        .map(|(task, said)| match said {
            Some(said) => format!(
                "{:?} {} ({}) [{}]\n  {}: {}",
                task.title,
                placed(&state, task),
                standing_said(task, today),
                task.id,
                said.label(),
                said.line
            ),
            None => format!(
                "{:?} {} ({}) [{}]",
                task.title,
                placed(&state, task),
                standing_said(task, today),
                task.id
            ),
        })
        .collect();
    lines.extend(papers.iter().map(|one| {
        let put_away = if one["archived"] == json!(true) {
            ", put away"
        } else {
            ""
        };
        let what = match one["page_of"].as_str() {
            Some(up) => format!("a page of {}", super::super::doc_titled(&state, up)),
            None => "document".into(),
        };
        let marked = match one["marked"].as_str() {
            Some(how) => format!(", marked as {how}, waiting for the person"),
            None => String::new(),
        };
        let line = match said(one, "line") {
            "" => String::new(),
            line => format!("\n  line: {line}"),
        };
        format!(
            "{:?} ({what}{put_away}{marked}) [{}]{line}",
            said(one, "title"),
            said(one, "doc")
        )
    }));
    let asked = super::super::quoting::clip(&query.clone().unwrap_or_else(|| sifted.said()));
    if hid {
        lines.push(UNPATHED.to_string());
    }
    let reaches = wheres.iter().flatten().any(Where::reaches);
    if reaches {
        lines.push(REACH.to_string());
    }
    let mut whole = json!({
        "matches": found,
        "total": all,
        "docs": papers,
        "docsTotal": papers_all,
    });
    short_of_every_word(&mut lines, &mut whole, every_word, at_least, under_half);
    if let Some(tally) = tally.filter(|one| one.worth_saying(found.len())) {
        whole["counts"] = tally.counts();
        lines.insert(0, tally.told());
    }
    let let_go = match &query {
        Some(query) if sifted.none() && past == 0 && !matches!(scope, Scope::Open) => {
            dropped::matching(&state, query)
        }
        _ => Vec::new(),
    };
    if !let_go.is_empty() {
        let cards: Vec<Value> = let_go
            .iter()
            .take(dropped::SHOWN_AT_MOST)
            .map(|task| dropped::card(&state, task))
            .collect();
        lines.push(DECIDED_NOT_TO_DO.to_string());
        lines.extend(cards.iter().map(|card| {
            format!(
                "  {} [{}]",
                dropped::told(card),
                card["id"].as_str().unwrap_or_default()
            )
        }));
        whole["dropped"] = json!(cards);
    }
    if all == 0 && papers_all == 0 {
        for (key, hint) in found_nothing(&state, &sifted, scope, query.is_none()) {
            whole[key] = json!(hint);
            lines.push(hint);
        }
    }
    paged(
        &mut lines,
        &mut whole,
        Page {
            past,
            most,
            shown: (found.len(), papers.len()),
            of: (all, papers_all),
        },
    );
    if hid {
        whole["unpathed"] = json!(UNPATHED);
    }
    if reaches {
        whole["reach"] = json!(REACH);
    }
    super::super::each::said_once(&mut whole, &["matches", "docs"]);
    Ok(mirrored(
        format!(
            "{all} task(s) and {papers_all} document(s) match {asked:?}; showing {} and {}.
{}",
            found.len(),
            papers.len(),
            lines.join(
                "
"
            )
        ),
        whole,
    ))
}
// Short of every word, the answer says how many each hit still holds, or that the few it held were not enough.
fn short_of_every_word(
    lines: &mut Vec<String>,
    whole: &mut Value,
    every_word: bool,
    at_least: Option<(usize, usize)>,
    under_half: Option<usize>,
) {
    if !every_word {
        whole["every_word"] = json!(false);
        lines.insert(
            0,
            match at_least {
                Some((least, of)) if of >= 3 => format!(
                    "{NOT_EVERY_WORD} Each holds at least {} of the {of}.",
                    least.min(of - 1)
                ),
                _ => NOT_EVERY_WORD.to_string(),
            },
        );
    }
    if let Some(of) = under_half {
        whole["under_half"] = json!(true);
        lines.push(format!(
            "Some hold a word or two, but fewer than half of the {of}: drop the words that are \
             not needed, or search them apart."
        ));
    }
}

struct Page {
    past: usize,
    most: usize,
    shown: (usize, usize),
    of: (usize, usize),
}

// `after` skips tasks and documents alike, so each side says what is left and where an emptied one went.
fn paged(lines: &mut Vec<String>, whole: &mut Value, page: Page) {
    let Page {
        past,
        most,
        shown: (tasks, docs),
        of: (all, papers_all),
    } = page;
    let next = past + most;
    let on = match (past + tasks < all, past + docs < papers_all) {
        (true, true) => Some(format!(
            "`after` {next} brings the next of the {all} tasks and {papers_all} documents."
        )),
        (true, false) => Some(format!(
            "`after` {next} brings the next of the {all} tasks."
        )),
        (false, true) => Some(format!(
            "`after` {next} brings the next of the {papers_all} documents."
        )),
        (false, false) => None,
    };
    if let Some(on) = on {
        lines.push(on.clone());
        whole["next"] = json!(on);
    }
    let behind = |shown: usize, of: usize, what: &str| {
        (past > 0 && shown == 0 && of > 0)
            .then(|| format!("The {of} {what} matching came on the pages before `after` {past}."))
    };
    if tasks > 0 || docs > 0 {
        lines.extend(behind(tasks, all, "task(s)"));
        lines.extend(behind(docs, papers_all, "document(s)"));
    } else if past > 0 && (all > 0 || papers_all > 0) {
        whole["past_end"] = json!(true);
        lines.push(format!(
            "Nothing past {past}: {all} task(s) and {papers_all} document(s) match, so `after` \
             goes below that."
        ));
    }
}

// What to try when nothing matched, and, asked what is due, how wide that window is.
fn found_nothing(
    state: &State,
    sifted: &Sifted,
    scope: Scope,
    no_query: bool,
) -> Vec<(&'static str, String)> {
    let anywhere = |one: &&Task| !one.folded() && sifted.keeps(one, state);
    let beyond = no_query.then(|| state.tasks.values().filter(anywhere).count());
    let tried = what_to_try(state, scope, beyond, sifted.tag.as_deref());
    let window = sifted.due.map(|(how, _)| due_window(how));
    [("try", tried), ("window", window)]
        .into_iter()
        .filter_map(|(key, hint)| Some((key, hint?)))
        .collect()
}

fn filed_from(state: &State, source: &str, today: jiff::civil::Date) -> Value {
    let filed = already(state, source);
    if let Some(id) = filed.filter(|id| state.is_erased(*id)) {
        return told(
            "Already proposed from that source, and erased since: the person let it go. A \
             new task from this source takes `again`, and only if they want it back."
                .into(),
            json!({ "found": { "id": id.to_string(), "erased": true } }),
        );
    }
    if let Some(task) = filed
        .and_then(|id| state.tasks.get(&id))
        .filter(|one| one.hidden)
    {
        return told(
            format!(
                "Already proposed from that source, and the person put it out of sight. {}",
                super::super::chores::out_of_sight_again(task)
            ),
            json!({ "found": { "hidden": true } }),
        );
    }
    if filed
        .and_then(|id| state.tasks.get(&id))
        .is_some_and(Task::is_dropped)
    {
        return told(
            format!(
                "{} A new task from this source takes `again`, and only if they want it \
                 back.",
                super::super::chores::LET_GO
            ),
            json!({ "found": { "let_go": true } }),
        );
    }
    let held = filed.and_then(|id| state.tasks.get(&id));
    told(
        match held {
            Some(task) if !task.is_open() => format!(
                "Already proposed from that source, and closed since ({}): {:?}. {}; a new \
                 task from this source takes `again`.",
                standing(task),
                task.title,
                how_it_ended(task)
            ),
            Some(task) => format!(
                "Already proposed from that source: {:?}.{}",
                task.title,
                super::super::chores::said_done_way_out(task)
            ),
            None => "Nothing here came from that source.".into(),
        },
        json!({ "found": held.map(|task| brief(task, state, today)) }),
    )
}

enum Held {
    Inbox,
    In(Vec<ListId>, String),
}

impl Held {
    fn called(state: &State, said: &str) -> Result<Self, Refused> {
        if lists::is_the_inbox(state, said) {
            return Ok(Self::Inbox);
        }
        let all = lists::called(state, said).map_err(|why| {
            Refused::Tool(format!(
                "{why} `list` «{}» brings the tasks in no list.",
                lists::inbox_named(state)
            ))
        })?;
        Ok(Self::In(
            all.iter().map(|one| one.id).collect(),
            all[0].name.clone(),
        ))
    }

    fn named(&self) -> &str {
        match self {
            Self::Inbox => "the inbox",
            Self::In(_, name) => name,
        }
    }

    fn holds(&self, task: &Task) -> bool {
        match self {
            Self::Inbox => task.list.is_none(),
            Self::In(all, _) => task.list.is_some_and(|at| all.contains(&at)),
        }
    }
}

struct Sifted {
    due: Option<(tisty_core::standing::Standing, jiff::civil::Date)>,
    for_person: Option<bool>,
    tag: Option<String>,
    list: Option<Held>,
    by_agent: Option<bool>,
    said_done: Option<bool>,
    part_of: Option<TaskId>,
    from_source: Option<String>,
    from: Option<jiff::civil::Date>,
    to: Option<jiff::civil::Date>,
}

pub(super) fn inside_a_doc(
    paths: &Paths,
    state: &State,
    which: &str,
    args: &Value,
) -> Result<Value, Refused> {
    let Some(query) = text(args, "query") else {
        return Err(Refused::Tool(
            "looking inside a document needs a `query` to look for.".into(),
        ));
    };
    // A hidden task's words stay out of sight here as they do in `read`.
    let seen = state
        .docs
        .values()
        .find(|one| one.file == which)
        .filter(|one| state.doc_in_sight(one));
    if seen.is_none() {
        return Err(Refused::Tool(no_document_called(state, which)));
    }
    let named = doc_named(state, which);
    let body = tisty_core::docs::read(&paths.docs(), which).map_err(hitch)?;
    let most = how_many(args, FOUND_BY_DEFAULT, FOUND_AT_MOST);
    let past = args.get("after").and_then(Value::as_u64).unwrap_or(0) as usize;

    let terms = tisty_core::text::terms(&query);
    if terms.is_empty() {
        return Err(Refused::Tool(
            "looking inside a document needs a `query` with a word in it.".into(),
        ));
    }
    let lines: Vec<&str> = body.lines().collect();
    let mut longer = 0usize;
    let at: Vec<usize> = lines
        .iter()
        .enumerate()
        .filter(|(_, one)| {
            let flat = tisty_core::text::folded(one);
            let held = terms.iter().all(|term| holds(&flat, term));
            longer += usize::from(!held && terms.iter().all(|term| flat.contains(term.as_str())));
            held
        })
        .map(|(n, _)| n)
        .collect();
    let all = at.len();

    let outline = tisty_core::docs::outlined(&body);
    let section_of = |line: usize| {
        outline
            .iter()
            .rev()
            .find(|one| one.line <= line && line <= one.to)
            .map(|one| json!({ "at": one.at, "title": one.title }))
    };
    let reach = args
        .get("around")
        .and_then(Value::as_u64)
        .map_or(AROUND_A_HIT, |asked| (asked as usize).min(AROUND_AT_MOST));
    let shown: Vec<usize> = at.iter().copied().skip(past).take(most).collect();
    let mut room = 0usize;
    let found: Vec<Value> = neighbourhoods(&shown, reach, lines.len())
        .into_iter()
        .map(|(n, around)| {
            let mut hit = serde_json::Map::new();
            hit.insert("line".into(), json!(n + 1));
            hit.insert(
                "text".into(),
                json!(tisty_core::docs::cut_around(
                    lines[n].to_string(),
                    &terms,
                    HIT_AT_MOST
                )),
            );
            if around
                .clone()
                .any(|at| at != n && !lines[at].trim().is_empty())
            {
                let around: Vec<String> = around
                    .map(|at| match at == n {
                        true => format!("(line {})", n + 1),
                        false => tisty_core::view::clipped(lines[at]),
                    })
                    .collect();
                hit.insert("around".into(), json!(around.join("\n")));
            }
            if let Some(section) = section_of(n + 1) {
                hit.insert("section".into(), section);
            }
            Value::Object(hit)
        })
        .take_while(|one| {
            let first = room == 0;
            room += said(one, "text").chars().count() + said(one, "around").chars().count();
            first || room <= super::super::WHOLE_UP_TO
        })
        .collect();

    let cited = super::super::quoting::clip(&query);
    let whole_names = match longer {
        0 => String::new(),
        many => format!(
            "\n{many} more line(s) hold it only inside a longer name: a word with a digit or `_` \
             is matched whole."
        ),
    };
    let next = (past + found.len() < all).then(|| {
        format!(
            "`after` {} brings the next of the {all} lines; or narrow the words, or read on \
             with `workspace_read` `from` a line.",
            past + found.len()
        )
    });
    let said = match all {
        0 => format!("Nothing in {named} says {cited:?}.{whole_names}"),
        _ if found.is_empty() => format!(
            "{all} line(s) of {named} say {cited:?}; nothing past {past}, so `after` goes below \
             {all}.{whole_names}"
        ),
        _ => {
            format!(
                "{all} line(s) of {named} say {cited:?}; showing {}.\n{}{}",
                found.len(),
                found
                    .iter()
                    .map(|one| {
                        let head = match one["section"].is_object() {
                            true => format!(
                                "line {} (section {}, {}) — {}",
                                one["line"],
                                one["section"]["at"],
                                said(&one["section"], "title"),
                                said(one, "text")
                            ),
                            false => format!("line {} — {}", one["line"], said(one, "text")),
                        };
                        match said(one, "around") {
                            "" => head,
                            around => format!("{head}\n  around it:\n{}", indented(around)),
                        }
                    })
                    .collect::<Vec<_>>()
                    .join("\n"),
                next.as_ref()
                    .map_or_else(String::new, |on| format!("\n{on}"))
            ) + &whole_names
        }
    };
    let mut kept = json!({
        "doc": which,
        "lines": found,
        "total": all,
        "print": tisty_core::attach::printed(body.as_bytes()),
    });
    if longer > 0 {
        kept["longer"] = json!(longer);
    }
    if let Some(on) = next {
        kept["next"] = json!(on);
    }
    if all > 0 && found.is_empty() {
        kept["past_end"] = json!(true);
    }
    super::super::each::said_once(&mut kept, &["lines"]);
    Ok(mirrored(said, kept))
}
const AROUND_A_HIT: usize = 1;
const AROUND_AT_MOST: usize = 10;
const HIT_AT_MOST: usize = 1_000;
const FOUND_BY_DEFAULT: u64 = 10;
const FOUND_AT_MOST: u64 = 100;
const LINE_FOUND_AT_MOST: usize = 120;
const NOT_EVERY_WORD: &str =
    "No task or document holds every word, so these hold the most of them.";
const DECIDED_NOT_TO_DO: &str = "Decided not to do, or dropped by an agent — each says which; \
propose them again only if the person asks:";

// A name such as `PYPI_TOKEN_14` is sought whole, so it does not find `PYPI_TOKEN_140`; plain words still find their plurals.
fn holds(flat: &str, term: &str) -> bool {
    if !term.chars().any(|one| one.is_numeric() || one == '_') {
        return flat.contains(term);
    }
    flat.char_indices().any(|(at, _)| {
        flat[at..].starts_with(term)
            && flat[at + term.len()..]
                .chars()
                .next()
                .is_none_or(|next| !next.is_alphanumeric())
    })
}

// Paths go before the cut, so none is left half shown; a word that was only in one is sought at its mark.
fn quoted(line: &str, kept: String, by: &[String]) -> (String, bool) {
    let unpathed = kept != line;
    let lost = unpathed && {
        let flat = tisty_core::text::folded(&kept);
        !by.iter().any(|term| flat.contains(term.as_str()))
    };
    let shown = match lost {
        true => tisty_core::docs::cut_around(kept, &[PATH_MARK.to_string()], LINE_FOUND_AT_MOST),
        false => tisty_core::docs::cut_around(kept, by, LINE_FOUND_AT_MOST),
    };
    let marked = unpathed && shown.contains(PATH_MARK);
    (shown, marked)
}

// A line two hits share is shown once, with the earlier of them, so hits close together do not pay for it twice.
fn neighbourhoods(
    hits: &[usize],
    reach: usize,
    lines: usize,
) -> Vec<(usize, std::ops::RangeInclusive<usize>)> {
    let mut free_from = 0;
    hits.iter()
        .enumerate()
        .map(|(nth, &hit)| {
            let first = hit.saturating_sub(reach).max(free_from);
            let reached = (hit + reach).min(lines.saturating_sub(1));
            let last = hits
                .get(nth + 1)
                .map_or(reached, |next| reached.min(next - 1));
            free_from = last + 1;
            (hit, first..=last)
        })
        .collect()
}

fn indented(lines: &str) -> String {
    lines
        .lines()
        .map(|line| format!("    {line}"))
        .collect::<Vec<_>>()
        .join("\n")
}
const REACH: &str = "A line found in a note names it by its `note` id, and a step's line or a \
     note on a step names that step's `ref`: `workspace_read` with the task and that `ref` (or the \
     `note` id as the `ref`) opens just it, instead of its index and every step.";

/// Where a task's line was found: the note it sits in and the step, so one read reaches it.
struct Where {
    kind: &'static str,
    line: String,
    note: Option<String>,
    step: Option<String>,
}

impl Where {
    fn at(kind: &'static str) -> Self {
        Self {
            kind,
            line: String::new(),
            note: None,
            step: None,
        }
    }

    // A `ref` opens a note or a step only on a task kept in layers; read whole, it holds them all,
    // so neither is named there.
    fn of(task: &Task, said: &super::ranking::Said) -> Self {
        let layered = task.read_in_layers();
        let refs = super::super::layer_refs::Refs::of(task);
        Self {
            kind: said.kind,
            line: String::new(),
            note: said.note.filter(|_| layered).map(|id| id.to_string()),
            step: said
                .step
                .filter(|_| layered)
                .map(|id| refs.of_id(id))
                .filter(|one| !one.is_empty()),
        }
    }

    fn reaches(&self) -> bool {
        self.note.is_some() || self.step.is_some()
    }

    fn label(&self) -> String {
        let mut said = self.kind.to_string();
        let mut at: Vec<String> = Vec::new();
        if let Some(note) = &self.note {
            at.push(format!("note {note}"));
        }
        if let Some(step) = &self.step {
            at.push(format!("`ref` {step}"));
        }
        if !at.is_empty() {
            said.push_str(&format!(" ({})", at.join(", ")));
        }
        said
    }

    fn put(&self, one: &mut Value) {
        one["in"] = json!(self.kind);
        one["line"] = json!(self.line);
        if let Some(note) = &self.note {
            one["note"] = json!(note);
        }
        if let Some(step) = &self.step {
            one["ref"] = json!(step);
        }
    }
}

fn wheres_of(
    hits: &[&Task],
    lined: &std::collections::HashMap<TaskId, String>,
    terms: &[String],
    with_lines: bool,
    hid: &mut bool,
) -> Vec<Option<Where>> {
    hits.iter()
        .map(|task| {
            if !with_lines {
                return None;
            }
            let (whereabouts, (shown, unpathed)) = match lined.get(&task.id) {
                Some(line) => (Where::at("document"), quoted(line, kept_here(line), terms)),
                None => {
                    let said = newest_said(task, terms)?;
                    let kept = kept_where(task, said.kind, &said.line);
                    let by = tisty_core::view::unnamed(task, terms);
                    (Where::of(task, &said), quoted(&said.line, kept, &by))
                }
            };
            *hid |= unpathed;
            Some(Where {
                line: shown,
                ..whereabouts
            })
        })
        .collect()
}

/// A line `brain` quotes is read as it sits where it came from: inside a fence it is an example.
fn kept_where(task: &Task, kind: &str, line: &str) -> String {
    let fenced = match kind {
        "journal" => task.journal().any(|one| fenced_in(&one.body, line)),
        "description" => task
            .description
            .as_deref()
            .is_some_and(|body| fenced_in(body, line)),
        _ => false,
    };
    if fenced {
        line.to_string()
    } else {
        kept_here(line)
    }
}

type Here = std::collections::HashMap<String, (bool, Option<String>, Option<String>)>;

fn papers_here(
    state: &State,
    scope: tisty_core::view::Scope,
    within: Option<tisty_core::model::FolderId>,
    tag: Option<&str>,
) -> Here {
    let inside = |one: &tisty_core::model::Kept| {
        within.is_none_or(|at| {
            one.folder
                .is_some_and(|it| it == at || super::super::placing::beneath(state, it, at))
        })
    };
    let tagged = |one: &tisty_core::model::Kept| {
        tag.is_none_or(|want| one.tags.iter().any(|it| it.as_str().to_lowercase() == want))
    };
    state
        .papers()
        .filter(|one| state.doc_kept_by(scope, one) && inside(one) && tagged(one))
        .map(|one| {
            let marked = one
                .flagged
                .as_ref()
                .filter(|_| !state.held_away(one))
                .map(|how| {
                    super::super::papers::flagging::reason_said(
                        state,
                        how.reason.as_deref(),
                        how.instead.as_deref(),
                    )
                });
            (
                one.file.clone(),
                (
                    state.held_away(one),
                    one.page_of.and_then(|up| named_doc(state, up)),
                    marked,
                ),
            )
        })
        .collect()
}

fn tagged_papers(state: &State, here: &Here, tagged: bool) -> Vec<Sighting> {
    if !tagged {
        return Vec::new();
    }
    let mut all: Vec<Sighting> = state
        .papers()
        .filter(|one| here.contains_key(&one.file))
        .map(|one| Sighting {
            id: one.file.clone(),
            title: one.title.clone().unwrap_or_default(),
            line: String::new(),
        })
        .collect();
    all.sort_by(|one, other| one.title.cmp(&other.title).then(one.id.cmp(&other.id)));
    all
}

// What was marked old waits for the person, so it comes after whatever still holds.
fn papers_matching(
    seen: &[Sighting],
    here: &Here,
    past: usize,
    most: usize,
) -> (Vec<Value>, usize) {
    let mut seen: Vec<&Sighting> = seen
        .iter()
        .filter(|one| here.contains_key(&one.id))
        .collect();
    seen.sort_by_key(|one| here.get(&one.id).is_some_and(|(_, _, how)| how.is_some()));
    let all = seen.len();
    let shown = seen
        .into_iter()
        .skip(past)
        .take(most)
        .map(|one| {
            let (archived, page_of, marked) =
                here.get(&one.id).cloned().unwrap_or((false, None, None));
            let mut hit = json!({
                "doc": one.id,
                "title": one.title,
                "line": one.line,
                "page_of": page_of,
                "archived": archived,
                "flagged": marked.is_some(),
            });
            if let Some(how) = marked {
                hit["marked"] = json!(how);
            }
            hit
        })
        .collect();
    (shown, all)
}

pub(super) fn sightings(paths: &Paths, query: &str) -> Vec<tisty_core::docs::Sighting> {
    let held = tisty_core::cache::Cache::open(paths.cache()).ok().flatten();
    tisty_core::docs::sighted(&paths.docs(), held.as_ref(), query, usize::MAX, |_| true)
        .unwrap_or_else(|| {
            tisty_core::docs::Corpus::default()
                .searching(&paths.docs(), query, usize::MAX, |_| true)
        })
}

// Asked what is due, the day that binds comes first: the deadline, else the planned day; on the same day, what moved last comes first, so a task just made is not left on a later page.
fn in_their_order(all: &mut [&Task], open_first: bool, by_due: bool) {
    all.sort_by_cached_key(|one| {
        let after_the_open = open_first && !one.is_open();
        let owed = one
            .deadline
            .as_ref()
            .filter(|_| by_due)
            .or(one.date.as_ref());
        (
            after_the_open,
            owed.map(|d| d.date()),
            std::cmp::Reverse(super::project::last_moved(one)),
            one.id,
        )
    });
}

fn due_asked(
    args: &Value,
) -> Result<Option<(tisty_core::standing::Standing, jiff::civil::Date)>, Refused> {
    use tisty_core::standing::Standing;
    let how = match text(args, "due").as_deref() {
        None => return Ok(None),
        Some("overdue") => Standing::Overdue,
        Some("today") => Standing::Today,
        Some("soon") => Standing::DueSoon,
        Some(other) => {
            return Err(Refused::Tool(format!(
                "`due` is overdue, today or soon, not {other:?}."
            )));
        }
    };
    Ok(Some((how, jiff::ZonedDateTime::now().date())))
}

impl Sifted {
    fn asked(args: &Value, state: &State) -> Result<Self, Refused> {
        let on = |key: &str, label: &str| -> Result<Option<jiff::civil::Date>, Refused> {
            let Some(said) = text(args, key) else {
                return Ok(None);
            };
            said.parse::<jiff::civil::Date>().map(Some).map_err(|_| {
                Refused::Tool(format!(
                    "`{label}` has to be a plain date like 2026-08-31, not {said:?}."
                ))
            })
        };
        Ok(Self {
            due: due_asked(args)?,
            for_person: match text(args, "for").as_deref() {
                None => None,
                Some("person") => Some(true),
                Some("agent") => Some(false),
                Some(other) => {
                    return Err(Refused::Tool(format!(
                        "`for` is \"agent\" or \"person\", not {other:?}."
                    )));
                }
            },
            tag: text(args, "tag").map(|one| one.trim_start_matches('#').to_lowercase()),
            list: match text(args, "list") {
                None => None,
                Some(said) => Some(Held::called(state, &said)?),
            },
            by_agent: args.get("by_agent").and_then(Value::as_bool),
            said_done: args.get("said_done").and_then(Value::as_bool),
            part_of: match text(args, "part_of") {
                None => None,
                Some(said) => Some(said.parse::<TaskId>().map_err(|_| {
                    Refused::Tool(format!(
                        "`part_of` takes a task id, and {said:?} is not one."
                    ))
                })?),
            },
            from_source: text(args, "from_source").map(|one| alike(&one)),
            from: on("from", "date_from")?,
            to: on("to", "date_to")?,
        })
    }

    fn none(&self) -> bool {
        self.due.is_none()
            && self.for_person.is_none()
            && self.tag.is_none()
            && self.list.is_none()
            && self.by_agent.is_none()
            && self.said_done.is_none()
            && self.part_of.is_none()
            && self.from_source.is_none()
            && self.from.is_none()
            && self.to.is_none()
    }

    fn only_tag(&self) -> bool {
        self.tag.is_some()
            && self.list.is_none()
            && self.by_agent.is_none()
            && self.said_done.is_none()
            && self.part_of.is_none()
            && self.from_source.is_none()
            && self.from.is_none()
            && self.to.is_none()
    }

    fn said(&self) -> String {
        let mut all = Vec::new();
        if let Some((how, _)) = self.due {
            all.push(match how {
                tisty_core::standing::Standing::Today => "due today".to_string(),
                tisty_core::standing::Standing::DueSoon => "due soon".to_string(),
                _ => "past their day".to_string(),
            });
        }
        match self.for_person {
            Some(true) => all.push("the person's".into()),
            Some(false) => all.push("an agent's".into()),
            None => {}
        }
        if let Some(one) = &self.tag {
            all.push(format!("#{one}"));
        }
        if let Some(one) = &self.list {
            all.push(format!("in {}", one.named()));
        }
        match self.by_agent {
            Some(true) => all.push("created by an agent".into()),
            Some(false) => all.push("written by the person".into()),
            None => {}
        }
        match self.said_done {
            Some(true) => all.push("already said done".into()),
            Some(false) => all.push("not said done yet".into()),
            None => {}
        }
        if let Some(one) = &self.part_of {
            all.push(format!("parts of {one}"));
        }
        if let Some(one) = &self.from_source {
            all.push(format!("out of {one}"));
        }
        if let (Some(from), Some(to)) = (self.from, self.to) {
            all.push(format!("{from} to {to}"));
        } else if let Some(from) = self.from {
            all.push(format!("from {from}"));
        } else if let Some(to) = self.to {
            all.push(format!("up to {to}"));
        }
        all.join(", ")
    }

    fn keeps(&self, task: &Task, state: &State) -> bool {
        // What an agent said done is still past its day for the person until they confirm it, so `due` keeps it, marked.
        let said = task.resolved.is_some() && task.is_open();
        self.said_done.is_none_or(|want| said == want) && self.keeps_but_for_the_word(task, state)
    }

    fn keeps_but_for_the_word(&self, task: &Task, state: &State) -> bool {
        if let Some((want, today)) = self.due
            && !due_as_asked(task, want, today)
        {
            return false;
        }
        if self.for_person.is_some_and(|want| task.for_person != want) {
            return false;
        }
        if let Some(want) = &self.tag
            && !task
                .tags
                .iter()
                .any(|one| one.as_str().to_lowercase() == *want)
        {
            return false;
        }
        if self.list.as_ref().is_some_and(|want| !want.holds(task)) {
            return false;
        }
        if let Some(want) = self.by_agent {
            let by = task
                .created_by
                .as_ref()
                .is_some_and(|who| state.assistants.contains(who));
            if by != want {
                return false;
            }
        }
        if let Some(want) = self.part_of
            && task.part_of != Some(want)
        {
            return false;
        }
        if let Some(want) = &self.from_source {
            let came = task.source.as_deref().map(alike);
            if !came.is_some_and(|one| one.starts_with(want.as_str())) {
                return false;
            }
        }
        if self.from.is_some() || self.to.is_some() {
            let days: Vec<jiff::civil::Date> = [task.date.as_ref(), task.deadline.as_ref()]
                .into_iter()
                .flatten()
                .map(|one| one.date())
                .collect();
            if days.is_empty() {
                return false;
            }
            let within = days.iter().any(|one| {
                self.from.is_none_or(|first| *one >= first)
                    && self.to.is_none_or(|last| *one <= last)
            });
            if !within {
                return false;
            }
        }
        true
    }
}

// A deadline today stands as due soon, and a day today under a far deadline as underway; asked for today, both are, never what is overdue.
fn due_as_asked(
    task: &Task,
    want: tisty_core::standing::Standing,
    today: jiff::civil::Date,
) -> bool {
    use tisty_core::standing::Standing;
    let Some(how) = standing_of(task, today) else {
        return false;
    };
    let on_the_day = |day: Option<&DateSpec>| day.is_some_and(|one| one.date() == today);
    how == want
        || (want == Standing::Overdue && how == Standing::Late)
        || (want == Standing::Today
            && how != Standing::Overdue
            && (on_the_day(task.date.as_ref()) || on_the_day(task.deadline.as_ref())))
}

// Nothing due is read as a broken filter unless the answer says how wide the filter is.
fn due_window(how: tisty_core::standing::Standing) -> String {
    use tisty_core::standing::{DUE_SOON_DAYS, Standing};
    let what = match how {
        Standing::Today => "`today` is a day or a deadline that falls today".to_string(),
        Standing::DueSoon => format!("`soon` is a deadline within {DUE_SOON_DAYS} days"),
        _ => "`overdue` is a deadline already past, or a day already past on a task with no \
              deadline"
            .to_string(),
    };
    format!("{what}; for a wider window send `date_from` and `date_to`.")
}

// A reader of the text alone still learns what presses and when, not only what `structuredContent` says.
fn standing_said(task: &Task, today: jiff::civil::Date) -> String {
    let status = match task.resolved.as_ref().filter(|_| task.is_open()) {
        Some(word) => format!(
            "{}, said {} and waiting for the person",
            standing(task),
            super::super::chores::marked_as(word)
        ),
        None => standing(task),
    };
    let Some(how) = standing_of(task, today).and_then(|how| match due_today(task, how, today) {
        true => Some("due today".to_string()),
        false => json!(how).as_str().map(|one| one.replace('_', " ")),
    }) else {
        return status;
    };
    let on = |said: &str, day: Option<&DateSpec>| {
        day.map_or_else(String::new, |one| format!(", {said}{}", one.date()))
    };
    format!(
        "{status}, {how}{}{}",
        on("", task.date.as_ref()),
        on("due ", task.deadline.as_ref())
    )
}

/// The core reads a deadline today as due soon; asked what is due, it reads as due today.
pub(super) fn due_today(
    task: &Task,
    how: tisty_core::standing::Standing,
    today: jiff::civil::Date,
) -> bool {
    how == tisty_core::standing::Standing::DueSoon
        && task
            .deadline
            .as_ref()
            .is_some_and(|one| one.date() == today)
}

fn sifted_but_said(state: &State, sifted: &Sifted, scope: Scope) -> usize {
    state
        .tasks
        .values()
        .filter(|one| one.is_open() && scope.keeps(one) && !one.folded())
        .filter(|one| one.resolved.is_some() && sifted.keeps_but_for_the_word(one, state))
        .count()
}
