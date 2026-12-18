use std::collections::BTreeMap;
use std::sync::Mutex;

use serde_json::{Value, json};
use tisty_core::Paths;

use super::asked::text;
use tisty_core::api::documents::attach;
use tisty_core::api::documents::docs;
use tisty_core::api::tasks::task_docs;

// One server can carry several conversations, so a print is lent only while the read is fresh.
static HELD: Mutex<BTreeMap<String, Held>> = Mutex::new(BTreeMap::new());

static OUTLINE_BEFORE: Mutex<Option<(String, Vec<String>)>> = Mutex::new(None);

// What reads brought of a document's own words, by line, so a digest knows the notes it replaces were seen.
static BROUGHT: Mutex<BTreeMap<String, Brought>> = Mutex::new(BTreeMap::new());

const FRESH_FOR_SECONDS: i64 = 15 * 60;

const SLICED: [&str; 6] = ["section", "from", "to", "chars", "cursor", "version"];

#[derive(Clone)]
struct Brought {
    print: String,
    whole: bool,
    lines: usize,
    spans: Vec<(usize, usize)>,
    at: jiff::Timestamp,
}

/// How much of a page this conversation read as it stands now.
pub(super) enum Read {
    /// Read whole at this print, which is the page's print now.
    Whole(String),
    /// Read in parts at the page's print now, with these runs of lines still unread.
    Partly(Vec<(usize, usize)>),
    /// Read, but written since, or too long ago to count.
    Before,
    Never,
}

#[derive(Clone)]
struct Held {
    print: String,
    at: jiff::Timestamp,
    moved: bool,
}

pub(super) fn filled(paths: &Paths, name: &str, mut args: Value) -> Value {
    if !needs_print(name, &args) || args.get("print").is_some() {
        return args;
    }
    if digest(name, &args) {
        if let Some(print) = text(&args, "doc")
            .and_then(|task| task_page(paths, &task))
            .and_then(|(file, now)| match read_of(&file, &now) {
                Read::Whole(print) => Some(print),
                _ => None,
            })
        {
            args["print"] = json!(print);
            super::read_as::note(
                "no `print` as the one of your last whole read of the task's page, untouched since"
                    .into(),
            );
        }
        return args;
    }
    let Some(doc) = text(&args, "doc") else {
        return args;
    };
    let Some(held) = HELD.lock().ok().and_then(|all| all.get(&doc).cloned()) else {
        return args;
    };
    if jiff::Timestamp::now().as_second() - held.at.as_second() > FRESH_FOR_SECONDS {
        return args;
    }
    if now_of(paths, &doc).as_deref() == Some(held.print.as_str()) {
        args["print"] = json!(held.print);
        super::read_as::note(
            "no `print` as the one of your last whole read or write, untouched since".into(),
        );
    }
    args
}

pub(super) fn before(paths: &Paths, name: &str, args: &Value) {
    let outline = match (name, text(args, "doc")) {
        ("doc_edit", Some(doc)) => outline_of(paths, &doc).map(|titles| (doc, titles)),
        _ => None,
    };
    if let Ok(mut held) = OUTLINE_BEFORE.lock() {
        *held = outline;
    }
}

pub(super) fn seen(paths: &Paths, name: &str, args: &Value, answer: &Value) {
    let shown = &answer["structuredContent"];
    if name == "workspace_read" {
        brought(args, shown);
    }
    if name == "workspace_read"
        && (text(args, "view").as_deref() == Some("card") || shown.get("outline").is_some())
        && let Some(doc) = text(args, "doc")
    {
        outline_read(&doc);
    }
    let Some(print) = shown["print"].as_str().filter(|one| one.len() == 64) else {
        return;
    };
    let doc = match name {
        "doc_create" => shown["doc"].as_str().map(str::to_string),
        "doc_edit" | "doc_edit_table" => text(args, "doc"),
        "workspace_read" if read_whole(args, shown) => text(args, "doc"),
        _ => None,
    };
    let Some(doc) = doc else {
        return;
    };
    let written = matches!(name, "doc_edit" | "doc_edit_table");
    let moved = written && (outline_moved(paths, &doc) || moved_before(&doc));
    if let Ok(mut all) = HELD.lock() {
        let at = jiff::Timestamp::now();
        let print = print.to_string();
        all.insert(doc, Held { print, at, moved });
    }
}

pub(super) fn outline_read(doc: &str) {
    if let Ok(mut all) = HELD.lock()
        && let Some(held) = all.get_mut(doc)
    {
        held.moved = false;
    }
}

fn moved_before(doc: &str) -> bool {
    HELD.lock()
        .ok()
        .is_some_and(|all| all.get(doc).is_some_and(|held| held.moved))
}

pub(super) fn moved_under(doc: &str, print: &str) -> bool {
    HELD.lock().ok().is_some_and(|all| {
        all.get(doc)
            .is_some_and(|held| held.moved && super::papers::same_print(print, &held.print))
    })
}

// A heading renamed in place keeps every number where it was; one added, gone or moved does not.
fn outline_moved(paths: &Paths, doc: &str) -> bool {
    let Some((was_of, was)) = OUTLINE_BEFORE.lock().ok().and_then(|mut held| held.take()) else {
        return false;
    };
    let Some(now) = outline_of(paths, doc).filter(|_| was_of == doc) else {
        return false;
    };
    let differ = was.iter().zip(&now).filter(|(a, b)| a != b).count();
    was.len() != now.len() || differ > 1
}

fn outline_of(paths: &Paths, doc: &str) -> Option<Vec<String>> {
    let body = docs::read(&paths.docs(), doc)
        .ok()
        .or_else(|| body_of(paths, doc))?;
    let titles = docs::headings(&body).into_iter();
    Some(
        titles
            .map(|(_, level, title)| format!("{level} {title}"))
            .collect(),
    )
}

fn read_whole(args: &Value, shown: &Value) -> bool {
    let view = text(args, "view");
    matches!(view.as_deref(), None | Some("content") | Some("markdown"))
        && SLICED.iter().all(|key| args.get(*key).is_none())
        && shown.get("outline").is_none()
        && shown.get("next").is_none()
}

fn needs_print(name: &str, args: &Value) -> bool {
    match (name, text(args, "mode").as_deref()) {
        ("doc_edit", Some("rewrite" | "compact" | "digest_task_notes")) => true,
        ("doc_edit", Some("patch")) => args.get("section").is_some() || args.get("from").is_some(),
        _ => false,
    }
}

fn now_of(paths: &Paths, doc: &str) -> Option<String> {
    body_of(paths, doc).map(|body| attach::printed(body.as_bytes()))
}

fn body_of(paths: &Paths, doc: &str) -> Option<String> {
    let (state, _) = super::opened(paths).ok()?;
    let kept = super::mistaken::named_document(&state, doc)?;
    docs::read(&paths.docs(), &kept.file).ok()
}

fn digest(name: &str, args: &Value) -> bool {
    name == "doc_edit" && text(args, "mode").as_deref() == Some("digest_task_notes")
}

// A digest names the task, and the notes it replaces are on the page that task writes in.
fn task_page(paths: &Paths, task: &str) -> Option<(String, String)> {
    let (state, _) = super::opened(paths).ok()?;
    let id = super::task_notes::task_named(&state, task)?;
    let owner = task_docs::owner(&state, id);
    let file = task_docs::of(&state, owner)?.file.clone();
    let body = docs::read(&paths.docs(), &file).ok()?;
    Some((file, attach::printed(body.as_bytes())))
}

// Only an answer that carried the words counts: a print alone, or `unchanged`, says nothing was read.
fn brought(args: &Value, shown: &Value) {
    let other = ["version", "marks", "as"]
        .iter()
        .any(|key| args.get(*key).is_some());
    if other || !matches!(text(args, "view").as_deref(), None | Some("content")) {
        return;
    }
    let page = &shown["document"];
    if let (Some(file), Some(_), Some(print)) = (
        page["file"].as_str(),
        page["body"].as_str(),
        page["print"].as_str(),
    ) {
        cover(file, print, None);
    }
    let (Some(doc), Some(print), Some(_), Some(from), Some(to)) = (
        shown["doc"].as_str(),
        shown["print"].as_str(),
        shown["body"].as_str(),
        shown["from"].as_u64(),
        shown["to"].as_u64(),
    ) else {
        return;
    };
    let lines = shown["lines"].as_u64().unwrap_or(0).max(1) as usize;
    // A part is cut only inside one line longer than any read holds: that is all of it a read brings.
    cover(doc, print, Some((lines, from as usize, to as usize)));
}

fn cover(doc: &str, print: &str, part: Option<(usize, usize, usize)>) {
    let Ok(mut all) = BROUGHT.lock() else {
        return;
    };
    let at = jiff::Timestamp::now();
    let one = all.entry(doc.to_string()).or_insert_with(|| Brought {
        print: print.to_string(),
        whole: false,
        lines: 0,
        spans: Vec::new(),
        at,
    });
    if one.print != print {
        *one = Brought {
            print: print.to_string(),
            whole: false,
            lines: 0,
            spans: Vec::new(),
            at,
        };
    }
    one.at = at;
    match part {
        None => one.whole = true,
        Some((lines, from, to)) => {
            one.lines = lines;
            if from <= to {
                one.spans.push((from, to));
            }
            if unread(&one.spans, lines).is_empty() {
                one.whole = true;
            }
        }
    }
}

/// What this conversation read of a page whose print is `now`.
pub(super) fn read_of(doc: &str, now: &str) -> Read {
    let Some(one) = BROUGHT.lock().ok().and_then(|all| all.get(doc).cloned()) else {
        return Read::Never;
    };
    let fresh = jiff::Timestamp::now().as_second() - one.at.as_second() <= FRESH_FOR_SECONDS;
    match (fresh && one.print == now, one.whole) {
        (false, _) => Read::Before,
        (true, true) => Read::Whole(one.print),
        (true, false) => Read::Partly(unread(&one.spans, one.lines.max(1))),
    }
}

// The runs of lines between 1 and `lines` that no part read reached.
fn unread(spans: &[(usize, usize)], lines: usize) -> Vec<(usize, usize)> {
    let mut sorted = spans.to_vec();
    sorted.sort_unstable();
    let mut gaps = Vec::new();
    let mut next = 1;
    for (from, to) in sorted {
        if from > next {
            gaps.push((next, from - 1));
        }
        next = next.max(to + 1);
    }
    if next <= lines {
        gaps.push((next, lines));
    }
    gaps.retain(|(from, _)| *from <= lines);
    gaps.iter_mut().for_each(|gap| gap.1 = gap.1.min(lines));
    gaps
}
