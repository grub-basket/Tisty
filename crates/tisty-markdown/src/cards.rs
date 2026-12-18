use std::collections::HashMap;
use std::fmt::Write as _;
use std::ops::Range;

use crate::inline::escaped;
use crate::ranges::{Nearby, outside};
use crate::{Block, Kind, Mark};

pub struct Words {
    pub kind_doc: &'static str,
    pub untitled: &'static str,
    pub itself: &'static str,
    pub gone_doc: &'static str,
    pub here: &'static str,
    pub away: &'static str,
    pub gone: &'static str,
    pub page_of: &'static str,
    pub more: &'static str,
    pub kind_task: &'static str,
    pub task_away: &'static str,
    pub finish: &'static str,
    pub parts: &'static str,
    pub steps: &'static str,
    pub waiting: &'static str,
    pub done: &'static str,
    pub dropped: &'static str,
    pub due: &'static str,
    pub closed_on: &'static str,
}

include!(concat!(env!("OUT_DIR"), "/locales.rs"));

type Said = &'static [(&'static str, &'static str, &'static str)];

fn said(table: Said, key: &str) -> &'static str {
    table
        .binary_search_by_key(&key, |(one, _, _)| one)
        .map_or("", |at| table[at].1)
}

fn words_of(table: Said) -> Words {
    let say = |key: &str| said(table, &format!("markdown.cards.{key}"));
    Words {
        kind_doc: say("kindDoc"),
        untitled: say("untitled"),
        itself: say("itself"),
        gone_doc: say("goneDoc"),
        here: say("here"),
        away: say("away"),
        gone: say("gone"),
        page_of: say("pageOf"),
        more: say("more"),
        kind_task: say("kindTask"),
        task_away: say("taskAway"),
        finish: say("finish"),
        parts: say("parts"),
        steps: say("steps"),
        waiting: say("waiting"),
        done: say("done"),
        dropped: say("dropped"),
        due: say("due"),
        closed_on: say("closedOn"),
    }
}

/// The words of a language, or of the nearest one that has them: `es-CL` reads as `es`, and a language
/// with none reads as English. Each language's table is already resolved along that chain by the build.
pub fn words(spoken: &str) -> &'static Words {
    static MADE: std::sync::OnceLock<Vec<(&'static str, &'static Words)>> =
        std::sync::OnceLock::new();
    let made = MADE.get_or_init(|| {
        LOCALES
            .iter()
            .map(|(code, _, table)| (*code, &*Box::leak(Box::new(words_of(table)))))
            .collect()
    });
    crate::nearest(made, spoken).map_or(made[0].1, |one| one)
}

const PAGE: &str = r#"<path d="M6 22a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h8a2.4 2.4 0 0 1 1.704.706l3.588 3.588A2.4 2.4 0 0 1 20 8v12a2 2 0 0 1-2 2z" /> <path d="M14 2v5a1 1 0 0 0 1 1h5" /> <path d="M10 9H8" /> <path d="M16 13H8" /> <path d="M16 17H8" />"#;
const BOOK: &str = r#"<path d="M12 5v16" /> <path d="M20.001 19A2 2 0 0022 17V5a2 2 0 00-1.999-2L16 3.002A5 5 0 0012 5a5 5 0 00-4-2H4a2 2 0 00-2 2v12a2 2 0 001.999 2H8a5 5 0 014 2 5 5 0 014-2z" />"#;
const ARCHIVE: &str = r#"<rect width="20" height="5" x="2" y="3" rx="1" /> <path d="M4 8v11a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8" /> <path d="M10 12h4" />"#;
const TODO: &str = r#"<circle cx="12" cy="12" r="10" />"#;
const DONE: &str = r#"<circle cx="12" cy="12" r="10" /> <path d="m9 12 2 2 4-4" />"#;

fn glyph(paths: &str) -> String {
    format!(r#"<svg class="glyph" viewBox="0 0 24 24" aria-hidden="true">{paths}</svg>"#)
}

fn filled(said: &str, name: &str, other: &str) -> String {
    said.replace("{{name}}", name).replace("{{other}}", other)
}

fn piece(kind: &str, said: &str) -> String {
    format!(r#"<span class="{kind}">{said}</span>"#)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Paper {
    Doc { title: String },
    Page { title: String, at: usize, of: usize },
    Away { title: String },
    Itself { title: String },
    Gone,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocCard {
    pub file: String,
    pub words: String,
    pub paper: Paper,
    pub blurb: String,
    pub more: bool,
}

impl DocCard {
    // An example names a document no store holds, so it is drawn by the words it was written with.
    pub fn example(file: &str, words: &str) -> Self {
        Self {
            file: file.to_string(),
            words: words.to_string(),
            paper: Paper::Doc {
                title: words.to_string(),
            },
            blurb: String::new(),
            more: false,
        }
    }
}

const BLURB_UNITS: usize = 160;

fn spanless(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut rest = line;
    while let Some(at) = rest.find("::") {
        out.push_str(&rest[..at]);
        let after = &rest[at + 2..];
        let name = after
            .find(|c: char| !(c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'))
            .unwrap_or(after.len());
        let style = after[name..]
            .strip_prefix(' ')
            .map(|more| {
                more.find(|c: char| !c.is_ascii_lowercase())
                    .unwrap_or(more.len())
            })
            .filter(|letters| *letters > 0)
            .map_or(0, |letters| letters + 1);
        if name > 0 && after[name + style..].starts_with("::") {
            out.push(':');
            out.push_str(&after[..name]);
            out.push(':');
            rest = &after[name + style + 2..];
        } else {
            out.push(':');
            rest = &rest[at + 1..];
        }
    }
    out.push_str(rest);
    out
}

fn unlinked(line: &str) -> String {
    let bytes = line.as_bytes();
    let escaped = escapes(bytes);
    let squares = pairs(bytes, &escaped, b'[', b']');
    let rounds = pairs(bytes, &escaped, b'(', b')');
    let mut out = String::with_capacity(line.len());
    let mut jumps: Vec<(usize, usize)> = Vec::new();
    let mut from = 0;
    let mut at = 0;
    while at < bytes.len() {
        if let Some(&(close, next)) = jumps.last()
            && close <= at
        {
            jumps.pop();
            out.push_str(&line[from..close.max(from)]);
            at = next.max(at);
            from = at;
            continue;
        }
        let found = (bytes[at] == b'[' && !escaped[at])
            .then(|| link(bytes, &squares, &rounds, at))
            .flatten();
        let Some((close, next)) = found else {
            at += 1;
            continue;
        };
        let pictured = at > 0 && bytes[at - 1] == b'!' && !escaped[at - 1];
        out.push_str(&line[from..at - usize::from(pictured)]);
        match pictured {
            true => at = next,
            false => {
                jumps.push((close, next));
                at += 1;
            }
        }
        from = at;
    }
    out.push_str(&line[from..]);
    out
}

fn escapes(bytes: &[u8]) -> Vec<bool> {
    let mut escaped = vec![false; bytes.len()];
    let mut at = 0;
    while at < bytes.len() {
        if bytes[at] == b'\\' && at + 1 < bytes.len() {
            escaped[at + 1] = true;
            at += 2;
        } else {
            at += 1;
        }
    }
    escaped
}

fn pairs(bytes: &[u8], escaped: &[bool], opens: u8, shuts: u8) -> HashMap<usize, usize> {
    let mut matched = HashMap::new();
    let mut open = Vec::new();
    for (at, &one) in bytes.iter().enumerate() {
        if escaped[at] {
            continue;
        }
        if one == opens {
            open.push(at);
        } else if one == shuts
            && let Some(start) = open.pop()
        {
            matched.insert(start, at);
        }
    }
    matched
}

fn link(
    bytes: &[u8],
    squares: &HashMap<usize, usize>,
    rounds: &HashMap<usize, usize>,
    open: usize,
) -> Option<(usize, usize)> {
    let close = *squares.get(&open)?;
    let after = close + 1;
    let end = match bytes.get(after)? {
        b'(' => *rounds.get(&after)?,
        b'[' => *squares.get(&after)?,
        _ => return None,
    };
    Some((close, end + 1))
}

fn shown(line: &str) -> String {
    let doc = crate::read_with_maths(line);
    let text = doc.text();
    let mut marks = Vec::new();
    let mut put = Vec::new();
    walled(doc.blocks(), text, &mut marks, &mut put);
    if marks.is_empty() {
        return text.to_string();
    }
    put.sort_by_key(|(at, _)| *at);
    let mut put = put.into_iter().peekable();
    let whole = 0..text.len();
    let marks = Nearby::merged(marks);
    let mut out = String::with_capacity(text.len());
    for piece in outside(whole.clone(), marks.near(&whole)) {
        while let Some((_, said)) = put.next_if(|(at, _)| *at < piece.start) {
            out.push_str(&said);
        }
        out.push_str(&text[piece]);
    }
    put.for_each(|(_, said)| out.push_str(&said));
    out
}

fn walled(
    blocks: &[Block],
    text: &str,
    marks: &mut Vec<Range<usize>>,
    put: &mut Vec<(usize, String)>,
) {
    for block in blocks {
        let held = Nearby::merged(
            block
                .spans
                .iter()
                .filter(|one| !crate::inline::holds(&one.mark))
                .map(|one| one.at.clone())
                .collect(),
        );
        for span in block
            .spans
            .iter()
            .filter(|one| crate::inline::holds(&one.mark))
        {
            marks.extend(outside(span.at.clone(), held.near(&span.at)));
        }
        marks.extend(crate::inline::walls(&block.spans, text));
        for span in &block.spans {
            let said = &text[span.at.clone()];
            let read = match span.mark {
                Mark::Math => {
                    let fence = said.len() - said.trim_start_matches('$').len();
                    (fence > 0 && said.len() >= fence * 2)
                        .then(|| crate::spoken::spoken(&said[fence..said.len() - fence]))
                }
                Mark::Code { celled } => Some(crate::inline::code_words(said, celled)),
                _ => None,
            };
            if let Some(read) = read {
                marks.push(span.at.clone());
                put.push((span.at.start, read));
            }
        }
        walled(&block.inner, text, marks, put);
    }
}

pub fn blurb(body: &str) -> String {
    let body = body.trim_start_matches('\u{feff}');
    let mut past = crate::front::span(body).map_or(0, |at| at.end);
    let titled = crate::front::title(&body[..past]).is_some();
    if crate::front::carded(&body[..past]) {
        past += crate::front::span(&body[past..]).map_or(0, |at| at.end);
    }
    let rest = &body[past..];
    let read = &rest[..floor(rest, BLURB_READ)];
    let found = unworded(read);
    let within = |ranges: &[Range<usize>], at: usize| ranges.iter().any(|one| one.contains(&at));
    let mut at = 0;
    let lines = read
        .split('\n')
        .map(|line| {
            let start = at;
            at += line.len() + 1;
            (start, line)
        })
        .skip_while(|(_, line)| line.trim().is_empty())
        .skip(usize::from(!titled))
        .filter(|(start, _)| !within(&found.silent, *start));
    let mut said: Vec<String> = Vec::new();
    let mut gathered = 0;
    for (start, line) in lines {
        if gathered > BLURB_UNITS {
            break;
        }
        let line = if within(&found.tabled, start) {
            celled(line)
        } else if within(&found.called, start) {
            uncalled(line).to_string()
        } else {
            line.to_string()
        };
        let flat = crate::reading::unescaped(
            spanless(&shown(&unlinked(&line)))
                .trim_start_matches(|c: char| "#>*+-".contains(c) || c.is_whitespace())
                .trim(),
        );
        if flat.is_empty() {
            continue;
        }
        gathered += flat.encode_utf16().count() + 3;
        said.push(flat);
    }
    let joined = said.join(" · ");
    let mut units = 0;
    joined
        .chars()
        .take_while(|c| {
            units += c.len_utf16();
            units <= BLURB_UNITS
        })
        .collect()
}

// Enough of a page to fill a blurb, read as blocks so a fence, a formula or a table never shows its marks.
const BLURB_READ: usize = 8 * 1024;

// A line is never cut, so a long one reads as it did whole.
fn floor(said: &str, most: usize) -> usize {
    let from = most.min(said.len());
    said.as_bytes()[from..]
        .iter()
        .position(|one| *one == b'\n')
        .map_or(said.len(), |end| from + end)
}

#[derive(Default)]
struct Unworded {
    silent: Vec<Range<usize>>,
    tabled: Vec<Range<usize>>,
    called: Vec<Range<usize>>,
}

// Where blocks that are no words sit, and where tables and callouts do.
fn unworded(said: &str) -> Unworded {
    fn walk(blocks: &[Block], said: &str, found: &mut Unworded) {
        for block in blocks {
            if matches!(block.kind, Kind::Callout(_)) {
                found.called.push(block.at.clone());
            }
            match block.kind {
                Kind::Code { .. }
                | Kind::Html
                | Kind::Front
                | Kind::Rule
                | Kind::Definition { .. } => {
                    found.silent.push(block.at.clone());
                }
                Kind::Table { .. } => found.tabled.push(block.at.clone()),
                _ => {
                    found.silent.extend(
                        block
                            .spans
                            .iter()
                            .filter(|one| one.mark == Mark::Math && one.at.len() > 1)
                            .filter(|one| said[one.at.clone()].contains('\n'))
                            .map(|one| one.at.clone()),
                    );
                    walk(&block.inner, said, found);
                }
            }
        }
    }
    let doc = crate::read_with_maths(said);
    let mut found = Unworded::default();
    walk(doc.blocks(), doc.text(), &mut found);
    found
}

fn celled(line: &str) -> String {
    let line = line.trim_start_matches(|one: char| one == '>' || one.is_whitespace());
    if line.chars().all(|one| "|-: ".contains(one)) {
        return String::new();
    }
    let mut cells = vec![String::new()];
    for one in line.chars() {
        let last = cells.last_mut().expect("a cell");
        match last.strip_suffix('\\') {
            Some(kept) if one == '|' => *last = format!("{kept}|"),
            _ if one == '|' => cells.push(String::new()),
            _ => last.push(one),
        }
    }
    cells
        .iter()
        .map(|one| one.trim())
        .filter(|one| !one.is_empty())
        .collect::<Vec<_>>()
        .join(" · ")
}

// A callout's kind, `> [!TIP]`, is drawn as its badge and never as words.
fn uncalled(line: &str) -> &str {
    let bare = line.trim_start_matches(|one: char| one == '>' || one.is_whitespace());
    let Some(rest) = bare.strip_prefix("[!") else {
        return line;
    };
    match rest.split_once(']') {
        Some((kind, after))
            if !kind.is_empty() && kind.chars().all(|one| one.is_ascii_alphabetic()) =>
        {
            after.trim_start_matches(['-', '+'])
        }
        _ => line,
    }
}

pub fn doc_card(card: &DocCard, words: &Words) -> String {
    let titled = |title: &str| {
        let title = title.trim();
        escaped(if title.is_empty() {
            words.untitled
        } else {
            title
        })
    };
    let (kind, paths, name, chip) = match &card.paper {
        Paper::Doc { title } => ("doc", PAGE, titled(title), piece("kind", words.kind_doc)),
        Paper::Page { title, at, of } => {
            let said = filled(words.page_of, &at.to_string(), &of.to_string());
            ("page", BOOK, titled(title), piece("chip", &said))
        }
        Paper::Away { title } => (
            "away",
            ARCHIVE,
            titled(title),
            piece("chip away", words.away),
        ),
        Paper::Itself { title } => ("self", PAGE, titled(title), piece("chip here", words.here)),
        Paper::Gone => (
            "gone",
            PAGE,
            titled(&card.words),
            piece("chip gone", words.gone),
        ),
    };
    let open = !matches!(card.paper, Paper::Itself { .. } | Paper::Gone);
    let file = escaped(&card.file);
    let blurb = match card.paper {
        Paper::Itself { .. } => words.itself.to_string(),
        Paper::Gone => words.gone_doc.to_string(),
        _ => escaped(&card.blurb),
    };
    let mut out = format!(r#"<span class="doc-card is-{kind}" contenteditable="false""#);
    if open {
        let _ = write!(out, r#" tabindex="0" role="link" data-doc="{file}""#);
    }
    let _ = write!(
        out,
        r#"><span class="card-tile">{}</span>{}{}<span class="card-meta">{chip}"#,
        glyph(paths),
        piece("card-name", &name),
        piece("card-blurb", &blurb),
    );
    if card.more {
        let _ = write!(
            out,
            r#"<button type="button" class="card-more" data-asked="more" data-target="{}{file}" aria-label="{more}" title="{more}">⋯</button>"#,
            crate::refs::DOC,
            more = words.more,
        );
    }
    if open {
        out.push_str(&piece("card-go", "›"));
    }
    out.push_str("</span></span>");
    out
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Standing {
    Open,
    Done,
    Dropped,
}

// The window words a day in its own calendar, so a card's dates read as every other date it shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct When {
    pub at: String,
    pub timed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    pub id: String,
    pub text: String,
    pub done: bool,
    /// An agent's word on an open task, waiting for the person to confirm it.
    pub said: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    pub title: String,
    pub standing: Standing,
    pub list: Option<String>,
    pub date: Option<When>,
    pub deadline: Option<When>,
    pub closed: Option<String>,
    pub steps: Vec<Step>,
    pub parts: Option<(usize, usize)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskCard {
    pub id: String,
    pub words: String,
    pub task: Option<Task>,
    pub acting: bool,
}

pub fn step_html(text: &str) -> String {
    let html = crate::html(&crate::read(text));
    let html = html.trim();
    let inline = html
        .strip_prefix("<p")
        .and_then(|rest| rest.split_once('>'))
        .and_then(|(_, inner)| inner.strip_suffix("</p>"))
        .filter(|inner| !inner.contains("<p"));
    inline.unwrap_or(html).to_string()
}

fn timed(when: &When, says: &str) -> String {
    let clock = if when.timed { " data-timed" } else { "" };
    format!(
        r#"<time datetime="{}" data-say="{says}"{clock}></time>"#,
        escaped(&when.at)
    )
}

fn about(task: &Task, words: &Words) -> String {
    let mut said: Vec<String> = task.list.as_deref().map(escaped).into_iter().collect();
    match task.standing {
        Standing::Open => {
            said.extend(task.date.as_ref().map(|one| timed(one, "when")));
            said.extend(
                task.deadline
                    .as_ref()
                    .map(|one| filled(words.due, &timed(one, "when"), "")),
            );
        }
        Standing::Done | Standing::Dropped => said.extend(task.closed.as_ref().map(|at| {
            let day = timed(
                &When {
                    at: at.clone(),
                    timed: false,
                },
                "day",
            );
            filled(words.closed_on, &day, "")
        })),
    }
    said.join(" · ")
}

fn asked(kind: &str, id: &str, label: &str) -> String {
    format!(
        r#"<button type="button" data-asked="{kind}" data-task="{id}" aria-label="{}""#,
        escaped(label)
    )
}

fn chips(task: &Task, id: &str, words: &Words) -> String {
    let mut out = String::new();
    if let Some((closed, all)) = task.parts {
        out.push_str(&piece(
            "chip",
            &filled(words.parts, &closed.to_string(), &all.to_string()),
        ));
    }
    if !task.steps.is_empty() {
        let done = task.steps.iter().filter(|one| one.done).count();
        let waiting = task
            .steps
            .iter()
            .filter(|one| one.said && !one.done)
            .count();
        let mut said = filled(
            words.steps,
            &done.to_string(),
            &task.steps.len().to_string(),
        );
        if waiting > 0 {
            said.push_str(" · ");
            said.push_str(&filled(words.waiting, &waiting.to_string(), ""));
        }
        let _ = write!(
            out,
            r#"{} class="chip card-unfold" aria-expanded="false">{said}</button>"#,
            asked("taskSteps", id, &said)
        );
    }
    match task.standing {
        Standing::Open => {}
        Standing::Done => out.push_str(&piece("chip here", words.done)),
        Standing::Dropped => out.push_str(&piece("chip here", words.dropped)),
    }
    if out.is_empty() {
        out = piece("kind", words.kind_task);
    }
    out
}

fn steps(task: &Task, id: &str, ticking: bool) -> String {
    let mut out = String::from(r#"<span class="card-steps">"#);
    for step in &task.steps {
        let row = if step.done {
            "card-step is-done"
        } else {
            "card-step"
        };
        let ticked = if ticking {
            format!(
                r#"{} class="card-step-box" data-step="{}" role="checkbox" aria-checked="{}"></button>"#,
                asked("taskStep", id, &crate::reading::plain(&step.text)),
                escaped(&step.id),
                step.done
            )
        } else {
            piece("card-step-box", "")
        };
        let _ = write!(
            out,
            r#"<span class="{row}">{ticked}<span class="card-step-words">{}</span></span>"#,
            step_html(&step.text)
        );
    }
    out.push_str("</span>");
    out
}

pub fn task_card(card: &TaskCard, words: &Words) -> String {
    let id = escaped(&card.id);
    let Some(task) = &card.task else {
        return format!(
            r#"<span class="doc-card is-task is-gone" contenteditable="false" data-task="{id}"><span class="card-tile">{}</span>{}{}<span class="card-meta"></span></span>"#,
            glyph(TODO),
            piece("card-name", &escaped(&card.words)),
            piece("card-blurb", words.task_away),
        );
    };
    let open = matches!(task.standing, Standing::Open);
    let ticking = open && card.acting;
    let tile = if ticking {
        format!(
            r#"{} class="card-check" title="{finish}">{}</button>"#,
            asked("taskDone", &id, words.finish),
            glyph(TODO),
            finish = words.finish,
        )
    } else {
        glyph(if open { TODO } else { DONE })
    };
    let mut out = format!(
        r#"<span class="doc-card is-task is-{}" contenteditable="false" tabindex="0" role="link" data-task="{id}"><span class="card-tile">{tile}</span>{}{}<span class="card-meta">{}{}</span>"#,
        if open { "open" } else { "closed" },
        piece("card-name", &escaped(&task.title)),
        piece("card-blurb", &about(task, words)),
        chips(task, &id, words),
        piece("card-go", "›"),
    );
    if !task.steps.is_empty() {
        out.push_str(&steps(task, &id, ticking));
    }
    out.push_str("</span>");
    out
}

#[cfg(test)]
#[path = "cards_test.rs"]
mod tests;
