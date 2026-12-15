//! HTML written into a Markdown file goes through the converter a paste goes through; a link that runs a script keeps its words.

use std::ops::Range;

use tisty_markdown::{Block, Kind, Mark, Span};

use super::tags::{Shape, Tag, only, tags};

type Edits = Vec<(Range<usize>, String)>;

const SAID: &str = "HTML that markdown can say";
const UNSAID: &str = "HTML with nothing markdown can say";

/// Each block of HTML said by `from_html`, and a `<details>` the reader already folded written as the language folds.
pub(super) fn converted(body: &str, said: &mut Vec<&'static str>) -> String {
    let doc = tisty_markdown::read_with_maths(body);
    let mut edits = Edits::new();
    gathered(doc.blocks(), body, &mut edits);
    for (at, one) in &edits {
        let raw = &body[at.clone()];
        let plain = flat(one) == flat(&words(raw)) || one.trim() == coded(raw).trim();
        let what = if plain { UNSAID } else { SAID };
        if !said.contains(&what) {
            said.push(what);
        }
    }
    edited(body, edits)
}

/// A link whose destination runs something arrives as its words, and its definition goes.
pub(super) fn unscripted(body: &str) -> String {
    let doc = tisty_markdown::read_with_maths(body);
    let mut edits = Edits::new();
    scripted(doc.blocks(), body, &mut edits);
    let defined = edits.iter().any(|(_, one)| one.is_empty());
    let made = edited(body, edits);
    match defined && body.ends_with('\n') {
        true => format!("{}\n", made.trim_end_matches('\n')),
        false => made,
    }
}

/// Where the reader finds maths, inline or in a block, read with maths even where this build draws none.
pub(super) fn maths_of(text: &str) -> Vec<Range<usize>> {
    fn walked(blocks: &[Block], out: &mut Vec<Range<usize>>) {
        for block in blocks {
            out.extend(
                block
                    .spans
                    .iter()
                    .filter(|span| span.mark == Mark::Math)
                    .map(|span| span.at.clone()),
            );
            walked(&block.inner, out);
        }
    }
    let mut out = Vec::new();
    walked(tisty_markdown::read_with_maths(text).blocks(), &mut out);
    out.sort_by_key(|one| one.start);
    out
}

/// A line that starts at `from` in its text, cut into what is left as written, code and maths, and the words around them.
pub(super) fn apart<'a>(
    line: &'a str,
    from: usize,
    maths: &[Range<usize>],
) -> Vec<(bool, &'a str)> {
    let mut out = Vec::new();
    for (coded, part) in super::spans(line) {
        if coded {
            out.push((true, part));
            continue;
        }
        let start = from + (part.as_ptr() as usize - line.as_ptr() as usize);
        let end = start + part.len();
        let mut at = 0;
        let first = maths.partition_point(|one| one.end <= start);
        for one in maths[first..].iter().take_while(|one| one.start < end) {
            let (shut_from, shut_to) = (one.start.max(start) - start, one.end.min(end) - start);
            if at < shut_from {
                out.push((false, &part[at..shut_from]));
            }
            if at < shut_to {
                out.push((true, &part[at.max(shut_from)..shut_to]));
            }
            at = at.max(shut_to);
        }
        if at < part.len() {
            out.push((false, &part[at..]));
        }
    }
    out
}

fn edited(text: &str, mut edits: Edits) -> String {
    edits.sort_by_key(|(at, _)| std::cmp::Reverse(at.start));
    let mut out = text.to_string();
    let mut wall = text.len();
    for (at, said) in edits {
        if at.end > wall {
            continue;
        }
        wall = at.start;
        out.replace_range(at, &said);
    }
    out
}

fn gathered(blocks: &[Block], text: &str, edits: &mut Edits) {
    let linked = linked(blocks, text);
    let mut at = 0;
    while at < blocks.len() {
        let block = &blocks[at];
        match &block.kind {
            Kind::Html => {
                let last = at + linked.took[at] - 1;
                let whole = block.at.start..blocks[last].at.end;
                match said_in_markdown(text, whole.clone()) {
                    Some(said) if !said.is_empty() => edits.push((whole, said)),
                    Some(_) if linked.paired[at] || !alone(&text[whole.clone()]) => {
                        edits.push(gone(blocks, at..=last, text, linked.shut[last]));
                    }
                    Some(_) => {
                        let said = coded(&text[whole.clone()]);
                        edits.push((whole, said));
                    }
                    None => {}
                }
                at = last + 1;
                continue;
            }
            Kind::Code { .. } | Kind::Front => {}
            Kind::Details { summary, .. } if text[block.at.clone()].starts_with("<details") => {
                folded(block, summary, text, edits);
                gathered(&block.inner, text, edits);
            }
            _ => gathered(&block.inner, text, edits),
        }
        at += 1;
    }
}

// Sibling blocks of HTML whose elements open in one and shut in another: side by side they are one, apart they wrap what is between.
struct Linked {
    took: Vec<usize>,
    paired: Vec<bool>,
    shut: Vec<bool>,
}

fn linked(blocks: &[Block], text: &str) -> Linked {
    let many = blocks.len();
    let mut reach: Vec<usize> = (0..many).collect();
    let mut wraps = Vec::new();
    let mut open: Vec<(String, usize)> = Vec::new();
    for (at, block) in blocks.iter().enumerate() {
        if block.kind != Kind::Html {
            continue;
        }
        for tag in tags(&text[block.at.clone()]) {
            if tag.opens() {
                open.push((tag.name, at));
            } else if tag.shape == Shape::Close
                && let Some(found) = open.iter().rposition(|(name, _)| *name == tag.name)
            {
                let from = open[found].1;
                open.truncate(found);
                match blocks[from..=at].iter().all(|one| one.kind == Kind::Html) {
                    true => reach[from] = reach[from].max(at),
                    false if super::html::element(&tag.name) => wraps.push((from, at)),
                    false => {}
                }
            }
        }
    }
    let mut took = vec![1; many];
    let mut paired = vec![false; many];
    let mut shut = vec![false; many];
    let mut at = 0;
    while at < many {
        let mut last = reach[at];
        let mut next = at;
        while next <= last {
            last = last.max(reach[next]);
            next += 1;
        }
        took[at] = last - at + 1;
        if last > at {
            (paired[at], paired[last], shut[last]) = (true, true, true);
        }
        at = last + 1;
    }
    // An opening kept as written keeps its closing too, or the closing alone would be told as code.
    for (from, to) in wraps {
        if took[from] > 1 || said_in_markdown(text, blocks[from].at.clone()).is_some() {
            (paired[from], paired[to], shut[to]) = (true, true, true);
        }
    }
    Linked { took, paired, shut }
}

pub(super) fn unwrapped(body: &str) -> Vec<(Range<usize>, Range<usize>)> {
    let doc = tisty_markdown::read_with_maths(body);
    let blocks = doc.blocks();
    let linked = linked(blocks, body);
    blocks
        .iter()
        .enumerate()
        .filter(|(at, block)| {
            linked.paired[*at]
                && said_in_markdown(body, block.at.clone()).is_some_and(|said| said.is_empty())
        })
        .scan(0, |taken, (at, block)| {
            let mut gone = gone(blocks, at..=at, body, linked.shut[at]).0;
            gone.start = gone.start.max(*taken);
            *taken = gone.end;
            Some((block.at.clone(), gone))
        })
        .collect()
}

// A block that says nothing goes with the room between it and a sibling: the one after it, or for a closing tag the one before.
fn gone(
    blocks: &[Block],
    these: std::ops::RangeInclusive<usize>,
    text: &str,
    shuts: bool,
) -> (Range<usize>, String) {
    let whole = blocks[*these.start()].at.start..blocks[*these.end()].at.end;
    let before = these.start().checked_sub(1).map(|one| {
        let end = text[..blocks[one].at.end].trim_end().len();
        end + text[end..].find('\n').map_or(0, |one| one + 1)
    });
    let after = blocks.get(these.end() + 1).map(|one| one.at.start);
    let apart = before.is_none_or(|end| text[end..whole.start].contains('\n'));
    match (before, after) {
        (Some(end), _) if shuts || !apart => (end..whole.end, String::new()),
        (_, Some(start)) => (whole.start..start, String::new()),
        (Some(end), None) => (end..whole.end, String::new()),
        (None, None) => {
            let line = text[..whole.start].rfind('\n').map_or(0, |one| one + 1);
            let led = !text[line..whole.start].trim().is_empty();
            let kept = match led && text[whole.clone()].ends_with('\n') {
                true => "\n",
                false => "",
            };
            (whole, kept.to_string())
        }
    }
}

fn coded(raw: &str) -> String {
    let ends = match raw.ends_with('\n') {
        true => "\n",
        false => "",
    };
    format!("{}{ends}", code(raw.trim()))
}

/// Words said as code: one line, fenced wider than any run of backticks inside.
pub(super) fn code(words: &str) -> String {
    let words = words.replace("\r\n", " ").replace('\n', " ");
    let longest = words
        .split(|one| one != '`')
        .map(str::len)
        .max()
        .unwrap_or_default();
    let fence = "`".repeat(longest + 1);
    let padded = words.starts_with('`')
        || words.ends_with('`')
        || (words.starts_with(' ') && words.ends_with(' ') && !words.trim().is_empty());
    let pad = if padded { " " } else { "" };
    format!("{fence}{pad}{words}{pad}{fence}")
}

fn alone(raw: &str) -> bool {
    let found = tags(raw);
    let [one] = found.as_slice() else {
        return false;
    };
    let rest = format!("{}{}", &raw[..one.at.start], &raw[one.at.end..]);
    (one.opens() || one.shape == Shape::Close) && rest.trim().is_empty()
}

const TAGS: [(&str, &str); 7] = [
    ("b", "**"),
    ("strong", "**"),
    ("i", "*"),
    ("em", "*"),
    ("s", "~~"),
    ("del", "~~"),
    ("strike", "~~"),
];

const BROKEN: &str = "line breaks written as tags";
const PAINTED: &str = "a colour turned into the nearest pen";
const HOLE: &str = "\u{e000}";

enum Piece {
    Said(Range<usize>, String),
    Code(Range<usize>, String),
}

impl Piece {
    fn at(&self) -> &Range<usize> {
        match self {
            Piece::Said(at, _) | Piece::Code(at, _) => at,
        }
    }
}

/// Each tag written among the words, paired by name as the reader found it: in Markdown where the language has a word for it, as code where it has none.
pub(super) fn tags_said(body: &str, said: &mut Vec<&'static str>) -> String {
    let doc = tisty_markdown::read_with_maths(body);
    let mut edits = Edits::new();
    among(doc.blocks(), body, &mut edits, said);
    edited(body, edits)
}

fn among(blocks: &[Block], text: &str, edits: &mut Edits, said: &mut Vec<&'static str>) {
    for (at, block) in blocks.iter().enumerate() {
        let mut noted = Vec::new();
        let lead = carried(text, block.at.start);
        match &block.kind {
            Kind::Code { .. } | Kind::Front => continue,
            Kind::Html => {
                let raw = &text[block.at.clone()];
                if crate::docs::speaks(raw).is_err() {
                    let found: Vec<Tag> = tags(raw)
                        .into_iter()
                        .map(|one| moved(one, block.at.start))
                        .collect();
                    let pieces = pieced(&found, text, &lead, None, &mut noted);
                    edits.extend(rendered(pieces, &[], text));
                }
            }
            _ => {
                let found: Vec<Tag> = block
                    .spans
                    .iter()
                    .filter(|one| one.mark == Mark::Html)
                    .filter_map(|one| {
                        only(&unled_at(text, one.at.clone(), &lead)).map(|tag| Tag {
                            at: one.at.clone(),
                            ..tag
                        })
                    })
                    .collect();
                let pieces = pieced(&found, text, &lead, Some(&block.spans), &mut noted);
                let made = rendered(pieces, &block.spans, text);
                // A paragraph of tags that say nothing goes whole, with the room it stood in, as a block of HTML does.
                match block.kind == Kind::Paragraph && !made.is_empty() && blank(block, &made, text)
                {
                    true => edits.push(gone(blocks, at..=at, text, false)),
                    false => edits.extend(made),
                }
                among(&block.inner, text, edits, said);
            }
        }
        for what in [BROKEN, SAID, PAINTED, UNSAID] {
            if noted.contains(&what) && !said.contains(&what) {
                said.push(what);
            }
        }
    }
}

fn blank(block: &Block, made: &Edits, text: &str) -> bool {
    let from = block.at.start;
    let within = made
        .iter()
        .map(|(at, said)| (at.start - from..at.end - from, said.clone()))
        .collect();
    edited(&text[block.at.clone()], within).trim().is_empty()
}

fn moved(mut tag: Tag, by: usize) -> Tag {
    tag.at = tag.at.start + by..tag.at.end + by;
    tag
}

fn pieced(
    found: &[Tag],
    text: &str,
    lead: &str,
    spans: Option<&[Span]>,
    noted: &mut Vec<&'static str>,
) -> Vec<Piece> {
    let mut partner: Vec<Option<usize>> = vec![None; found.len()];
    let mut open: Vec<usize> = Vec::new();
    for (at, tag) in found.iter().enumerate() {
        if tag.opens() {
            open.push(at);
        } else if tag.shape == Shape::Close
            && let Some(was) = open.iter().rposition(|one| found[*one].name == tag.name)
        {
            (partner[open[was]], partner[at]) = (Some(at), Some(open[was]));
            open.truncate(was);
        }
    }
    let mut out = Vec::new();
    let mut covered = 0;
    for (at, tag) in found.iter().enumerate() {
        if tag.shape == Shape::Other || tag.at.start < covered {
            continue;
        }
        match partner[at] {
            Some(far) if far < at => {}
            Some(far) => {
                let (said, whole) = pair(tag, &found[far], text, lead, spans, noted);
                if whole {
                    covered = found[far].at.end;
                }
                // A link said right after a `!` would be read as a picture, unless that `!` is already escaped.
                let linked =
                    matches!(said.first(), Some(Piece::Said(_, one)) if one.starts_with('['));
                let bang = text[..tag.at.start]
                    .strip_suffix('!')
                    .is_some_and(|before| {
                        before.chars().rev().take_while(|one| *one == '\\').count() % 2 == 0
                    });
                if linked && bang {
                    out.push(Piece::Said(
                        tag.at.start - 1..tag.at.start,
                        "\\!".to_string(),
                    ));
                }
                out.extend(said);
            }
            None => out.extend(lone(tag, text, lead, spans, noted)),
        }
    }
    out
}

// What a pair says, and whether it took the words between its tags with it.
fn pair(
    open: &Tag,
    shut: &Tag,
    text: &str,
    lead: &str,
    spans: Option<&[Span]>,
    noted: &mut Vec<&'static str>,
) -> (Vec<Piece>, bool) {
    let whole = open.at.start..shut.at.end;
    let inside = open.at.end..shut.at.start;
    let said_at = |at: &Range<usize>| unled_at(text, at.clone(), lead);
    let both = |one: String, two: String| {
        vec![
            Piece::Said(open.at.clone(), one),
            Piece::Said(shut.at.clone(), two),
        ]
    };
    if crate::docs::kept(open.inner(text)) {
        return (Vec::new(), false);
    }
    if !super::html::element(&open.name) {
        noted.push(UNSAID);
        let ends = [open, shut].map(|one| Piece::Code(one.at.clone(), said_at(&one.at)));
        return (ends.into(), false);
    }
    if let Some((_, mark)) = TAGS.iter().find(|(name, _)| *name == open.name) {
        // Marks around nothing would be a rule or a fence on a line of their own.
        let mark = match text[inside.clone()].trim().is_empty() {
            true => "",
            false => mark,
        };
        noted.push(if mark.is_empty() { UNSAID } else { SAID });
        return (both(mark.to_string(), mark.to_string()), false);
    }
    let painted = matches!(open.name.as_str(), "span" | "font");
    let worded = spans.is_some_and(|spans| {
        let first = spans.partition_point(|one| one.at.start < inside.start);
        spans[first..]
            .iter()
            .take_while(|one| one.at.start <= inside.end)
            .filter(|one| one.at.end <= inside.end)
            .all(|one| one.mark == Mark::Text)
    });
    if let Some(said) = worded
        .then(|| whole_said(&said_at(&whole), &said_at(&inside)))
        .flatten()
    {
        noted.push(if painted {
            PAINTED
        } else if flat(&said) == flat(&text[inside]) {
            UNSAID
        } else {
            SAID
        });
        let piece = match unfenced_whole(&said) {
            Some(words) => Piece::Code(whole, words),
            None => Piece::Said(whole, said),
        };
        return (vec![piece], true);
    }
    // Code keeps what is written inside it as it stands, Markdown and all.
    if open.name == "code" {
        noted.push(SAID);
        return (vec![Piece::Code(whole, said_at(&inside))], true);
    }
    let (before, after) = match spans {
        Some(_) => wrapped(&said_at(&open.at), &said_at(&shut.at), &open.name).unwrap_or_default(),
        None => Default::default(),
    };
    noted.push(match (painted, before.is_empty() && after.is_empty()) {
        (true, _) => PAINTED,
        (false, false) => SAID,
        (false, true) => UNSAID,
    });
    (both(before, after), false)
}

// A pair with only words between its tags is said whole, as a paste of it would be, while that keeps to one line and escapes nothing.
fn whole_said(whole: &str, inside: &str) -> Option<String> {
    let said = super::html::from_html(whole);
    let said = said.trim_matches('\n');
    let escaped = said.matches('\\').count() > whole.matches('\\').count();
    let lost = said.trim().is_empty() && !inside.trim().is_empty();
    let led = said.starts_with(['#', '>', '|', '-', '*', '+', '='])
        || said.split_once(['.', ')']).is_some_and(|(head, _)| {
            !head.is_empty() && head.chars().all(|one| one.is_ascii_digit())
        });
    (!said.contains('\n') && !escaped && !lost && !led).then(|| said.to_string())
}

// Only a link and a pen keep what they say around words written in Markdown; any other pair leaves just its words.
fn wrapped(open: &str, shut: &str, name: &str) -> Option<(String, String)> {
    if !matches!(name, "a" | "span" | "font" | "ins") {
        return None;
    }
    let said = super::html::from_html(&format!("{open}{HOLE}{shut}"));
    let (before, after) = said.trim_matches('\n').split_once(HOLE)?;
    let plain = |one: &str| !one.contains(['\n', '`', '$', '#']) && !one.contains(HOLE);
    (plain(before) && plain(after)).then(|| (before.to_string(), after.to_string()))
}

fn lone(
    tag: &Tag,
    text: &str,
    lead: &str,
    spans: Option<&[Span]>,
    noted: &mut Vec<&'static str>,
) -> Vec<Piece> {
    if crate::docs::kept(tag.inner(text)) {
        return Vec::new();
    }
    if tag.name == "br" {
        noted.push(BROKEN);
        return vec![Piece::Said(tag.at.clone(), String::new())];
    }
    if tag.name == "img" {
        let said = super::html::from_html(&unled_at(text, tag.at.clone(), lead));
        let said = said.trim();
        if !said.is_empty() && !said.contains('\n') {
            noted.push(SAID);
            return vec![Piece::Said(tag.at.clone(), said.to_string())];
        }
    }
    noted.push(UNSAID);
    let from = match (tag.shape, spans) {
        (Shape::Close, _) | (_, None) => tag.at.start,
        (_, Some(spans)) => word_before(tag.at.start, spans, text),
    };
    vec![Piece::Code(
        from..tag.at.end,
        unled_at(text, from..tag.at.end, lead),
    )]
}

// What is written over lines without the quote marks or the item's room that open each line after the first.
fn unled_at(text: &str, at: Range<usize>, lead: &str) -> String {
    text[at]
        .split_inclusive('\n')
        .enumerate()
        .map(|(n, one)| if n == 0 { one } else { unled(one, lead) })
        .collect()
}

// A tag that opens nothing takes the word it is written against with it into code, as `Vec<T>` is.
fn word_before(at: usize, spans: &[Span], text: &str) -> usize {
    let mut from = at;
    while let Some(words) = spans
        .iter()
        .find(|one| one.mark == Mark::Text && one.at.end == from && one.at.start < from)
    {
        let said = &text[words.at.start..from];
        if let Some((cut, one)) = said
            .char_indices()
            .rev()
            .find(|(_, one)| one.is_whitespace())
        {
            return words.at.start + cut + one.len_utf8();
        }
        from = words.at.start;
    }
    from
}

// Code side by side, and code already written beside it, is one run, said by `code` alone.
fn rendered(mut pieces: Vec<Piece>, spans: &[Span], text: &str) -> Edits {
    let written: Vec<&Span> = spans
        .iter()
        .filter(|one| matches!(one.mark, Mark::Code { .. }))
        .collect();
    // Walked out from each run of code, so a long line of them is read once.
    let by_end: std::collections::HashMap<usize, &Span> =
        written.iter().map(|one| (one.at.end, *one)).collect();
    let by_start: std::collections::HashMap<usize, &Span> =
        written.iter().map(|one| (one.at.start, *one)).collect();
    let mut joined: std::collections::HashSet<usize> = std::collections::HashSet::new();
    let mut waiting: Vec<Range<usize>> = pieces
        .iter()
        .filter(|one| matches!(one, Piece::Code(..)))
        .map(|one| one.at().clone())
        .collect();
    while let Some(at) = waiting.pop() {
        for span in [by_end.get(&at.start), by_start.get(&at.end)]
            .into_iter()
            .flatten()
        {
            if joined.insert(span.at.start) {
                waiting.push(span.at.clone());
                pieces.push(Piece::Code(
                    span.at.clone(),
                    unfenced(&text[span.at.clone()]).to_string(),
                ));
            }
        }
    }
    pieces.sort_by_key(|one| one.at().start);
    let mut out = Edits::new();
    let mut run: Option<(Range<usize>, String)> = None;
    for piece in pieces {
        match piece {
            Piece::Code(at, words) => match &mut run {
                Some((held, said)) if held.end == at.start => {
                    held.end = at.end;
                    said.push_str(&words);
                }
                _ => {
                    out.extend(run.take().map(|(at, words)| (at, code(&words))));
                    run = Some((at, words));
                }
            },
            Piece::Said(at, said) => {
                out.extend(run.take().map(|(at, words)| (at, code(&words))));
                out.push((at, said));
            }
        }
    }
    out.extend(run.map(|(at, words)| (at, code(&words))));
    out
}

fn unfenced(said: &str) -> &str {
    let run = said.len() - said.trim_start_matches('`').len();
    let inner = &said[run..said.len().saturating_sub(run).max(run)];
    match inner.len() >= 2
        && inner.starts_with(' ')
        && inner.ends_with(' ')
        && !inner.trim().is_empty()
    {
        true => &inner[1..inner.len() - 1],
        false => inner,
    }
}

fn unfenced_whole(said: &str) -> Option<String> {
    match super::spans(said).as_slice() {
        [(true, whole)] if *whole == said => Some(unfenced(said).to_string()),
        _ => None,
    }
}

// What opens the block's first line, a quote's `>` or a list item's room, opens every line after it.
fn carried(text: &str, at: usize) -> String {
    let line = text[..at].rfind('\n').map_or(0, |one| one + 1);
    text[line..at]
        .chars()
        .map(|one| if one == '>' { '>' } else { ' ' })
        .collect()
}

fn unled<'a>(line: &'a str, carried: &str) -> &'a str {
    let mut rest = line;
    for want in carried.chars() {
        match rest.strip_prefix(want) {
            Some(after) => rest = after,
            None if want == ' ' => {}
            None => break,
        }
    }
    rest
}

fn said_in_markdown(text: &str, at: Range<usize>) -> Option<String> {
    let carried = carried(text, at.start);
    let raw = &text[at];
    let html: String = raw
        .split_inclusive('\n')
        .enumerate()
        .map(|(n, one)| if n == 0 { one } else { unled(one, &carried) })
        .collect();
    // The converter drops a comment's words, and breaks alone are the breaks' pass to say.
    let lead = html.trim_start();
    let unsaid = lead.starts_with("<!") || lead.starts_with("<?") || broken_only(lead);
    if unsaid || crate::docs::speaks(&html).is_ok() {
        return None;
    }
    // An empty element ahead keeps a title and the line under it from being read as an export's dateline.
    let said = super::breaks::unbroken(&super::html::from_html(&format!("<i></i>{html}")));
    let said = said.trim_matches('\n');
    let dated = tisty_markdown::front::span(said).is_some();
    if dated || (said.trim().is_empty() && !words(&html).trim().is_empty()) {
        return None;
    }
    let mut out = String::with_capacity(said.len());
    for (n, one) in said.split('\n').enumerate() {
        if n > 0 {
            out.push('\n');
            out.push_str(match one.is_empty() {
                true => carried.trim_end(),
                false => &carried,
            });
        }
        out.push_str(one);
    }
    if raw.ends_with('\n') && !out.is_empty() {
        out.push('\n');
    }
    Some(out)
}

fn broken_only(html: &str) -> bool {
    let mut rest = html.trim();
    let mut any = false;
    while let Some(after) = rest.strip_prefix('<') {
        let Some(shut) = after.find('>') else {
            return false;
        };
        if !after[..shut]
            .trim_end_matches('/')
            .trim()
            .eq_ignore_ascii_case("br")
        {
            return false;
        }
        any = true;
        rest = after[shut + 1..].trim_start();
    }
    any && rest.is_empty()
}

fn words(html: &str) -> String {
    let mut words = String::new();
    let mut rest = html;
    while let Some(open) = rest.find('<') {
        words.push_str(&rest[..open]);
        rest = rest[open..]
            .find('>')
            .map_or("", |shut| &rest[open + shut + 1..]);
    }
    words.push_str(rest);
    words
}

fn flat(said: &str) -> String {
    said.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn folded(block: &Block, summary: &str, text: &str, edits: &mut Edits) {
    let carried = carried(text, block.at.start);
    let blank = carried.trim_end();
    let ends = match text[block.at.clone()].ends_with('\n') {
        true => "\n",
        false => "",
    };
    let opener = block.inner.first().map_or(block.at.end, |one| one.at.start);
    let unquoted: String = text[block.at.start..opener]
        .split_inclusive('\n')
        .map(|one| unled(one, &carried))
        .collect();
    let titled = titled(&unquoted);
    let summary = if titled.is_empty() {
        summary
    } else {
        titled.as_str()
    };
    let (Some(first), Some(last)) = (block.inner.first(), block.inner.last()) else {
        let said = format!(":::details {summary}\n{blank}\n{carried}:::{ends}");
        edits.push((block.at.clone(), said));
        return;
    };
    let opened = format!(":::details {summary}\n{blank}\n{carried}");
    edits.push((block.at.start..first.at.start, opened));
    let lead = match text[..last.at.end].ends_with('\n') {
        true => "",
        false => "\n",
    };
    let shut = format!("{lead}{blank}\n{carried}:::{ends}");
    edits.push((last.at.end..block.at.end, shut));
}

fn titled(opener: &str) -> String {
    let Some(open) = opener.find("<summary") else {
        return String::new();
    };
    let rest = &opener[open..];
    let Some(from) = rest.find('>') else {
        return String::new();
    };
    let inside = &rest[from + 1..];
    let inside = &inside[..inside.find("</summary>").unwrap_or(inside.len())];
    flat(&super::html::from_html(inside))
}

fn scripted(blocks: &[Block], text: &str, edits: &mut Edits) {
    for block in blocks {
        match &block.kind {
            Kind::Code { .. } | Kind::Front => continue,
            Kind::Definition { to, .. } if super::marks::scripted_destination(to) => {
                let end = match text[block.at.end..].starts_with('\n') {
                    true => block.at.end + 1,
                    false => block.at.end,
                };
                edits.push((block.at.start..end, String::new()));
                continue;
            }
            _ => {}
        }
        for span in &block.spans {
            if let Mark::Link { to } = &span.mark
                && super::marks::scripted_destination(to)
            {
                edits.push((span.at.clone(), worded(&text[span.at.clone()])));
            }
        }
        scripted(&block.inner, text, edits);
    }
}

// `[words](…)`, `[words][label]` and `<…>` alike: the words between the first brackets, or the address alone.
fn worded(link: &str) -> String {
    if let Some(bare) = link.strip_prefix('<').and_then(|one| one.strip_suffix('>')) {
        return bare.to_string();
    }
    let bytes = link.as_bytes();
    let mut depth = 0usize;
    let mut at = 0;
    while at < bytes.len() {
        match bytes[at] {
            b'\\' => at += 1,
            b'`' => {
                let run = bytes[at..].iter().take_while(|one| **one == b'`').count();
                let shut = super::spans(&link[at..])
                    .into_iter()
                    .next()
                    .filter(|(coded, _)| *coded)
                    .map(|(_, code)| code.len());
                at += shut.unwrap_or(run) - 1;
            }
            b'[' => depth += 1,
            b']' if depth == 1 => return link[1..at].to_string(),
            b']' => depth = depth.saturating_sub(1),
            _ => {}
        }
        at += 1;
    }
    link.to_string()
}
