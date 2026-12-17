use std::collections::HashMap;
use std::fmt::Write as _;

use crate::inline::{Told, as_written, escaped, signed_sourced, sourced};
use crate::{Block, Callout, Column, Doc, Holds, Kind, Lean, values};

#[derive(Clone, Copy)]
pub(crate) struct Drawing<'a> {
    pub(crate) anchors: &'a HashMap<usize, String>,
    pub(crate) signers: &'a HashMap<usize, std::ops::Range<usize>>,
    pub(crate) aligned: bool,
    pub(crate) placed: bool,
    pub(crate) title: Option<usize>,
    // What a comparison shows beside its newer self would name the same place twice.
    pub(crate) named: bool,
    pub(crate) told: Told<'a>,
}

// A sibling rule reaching the block past the properties restyles every block of its kind as blocks come and go.
pub(crate) fn titled(blocks: &[Block]) -> Option<usize> {
    let fronts = blocks
        .iter()
        .take_while(|one| matches!(one.kind, Kind::Front))
        .count();
    let words = blocks.get(fronts).filter(|_| fronts > 0)?;
    matches!(words.kind, Kind::Paragraph | Kind::Heading(1..=3)).then_some(words.at.start)
}

/// A paragraph holding only this is a blank line kept where it was written.
pub const BLANK: &str = "&nbsp;";

fn title_class(block: &Block, drawing: &Drawing) -> &'static str {
    if drawing.title == Some(block.at.start) {
        " class=\"title\""
    } else {
        ""
    }
}

pub fn html(doc: &Doc) -> String {
    page_of(doc, false)
}

/// The page an editor writes on: the same html, each piece of words naming the bytes it is written with.
pub fn html_placed(doc: &Doc) -> String {
    page_of(doc, true)
}

fn page_of(doc: &Doc, placed: bool) -> String {
    let anchors = anchors(doc);
    let signers = crate::signed::signers(doc);
    let drawing = Drawing {
        anchors: &anchors,
        signers: &signers,
        aligned: false,
        placed,
        title: titled(doc.blocks()),
        named: true,
        told: Told::default(),
    };
    let mut out = String::new();
    for block in doc.blocks() {
        draw(block, doc.text(), &drawing, &mut out);
    }
    out
}

pub struct Near {
    pub count: usize,
    pub sum: [u32; 2],
    pub drawn: std::ops::Range<usize>,
    pub html: String,
    // A heading's name hangs on those before it, so only one the edit touches can rename those it did not.
    pub heads: Option<[u32; 2]>,
    // A link or a footnote reads by a label written anywhere, so a key that changes one can change any block.
    pub whole: bool,
}

fn summed(numbers: impl IntoIterator<Item = u32>) -> [u32; 2] {
    let mut fnv: u32 = 0x811c_9dc5;
    let mut mixed: u32 = 0x9747_b28c;
    for at in numbers {
        fnv = (fnv ^ at).wrapping_mul(0x0100_0193);
        mixed = (mixed ^ at).wrapping_mul(0x5bd1_e995);
        mixed ^= mixed >> 13;
    }
    [fnv, mixed]
}

/// The page sums the blocks it already shows the same way, so the two meet without every place crossing.
pub fn spans_sum(spans: impl IntoIterator<Item = [usize; 2]>) -> [u32; 2] {
    summed(spans.into_iter().flatten().map(|at| at as u32))
}

pub fn names_sum<'a>(names: impl IntoIterator<Item = &'a str>) -> [u32; 2] {
    summed(names.into_iter().flat_map(|name| {
        let units = name.encode_utf16().map(u32::from);
        std::iter::once(name.encode_utf16().count() as u32).chain(units)
    }))
}

fn touched_heading(blocks: &[Block], from: usize, to: usize) -> bool {
    blocks.iter().any(|one| {
        let heading = matches!(one.kind, Kind::Heading(_));
        (heading && one.at.start <= to && from <= one.at.end)
            || touched_heading(&one.inner, from, to)
    })
}

fn reach(blocks: &[Block], from: usize, to: usize) -> (usize, usize) {
    let first = blocks.partition_point(|one| one.at.end < from);
    (first, blocks.partition_point(|one| one.at.start <= to))
}

pub fn reaches_heading(was: &Doc, at: std::ops::Range<usize>) -> bool {
    let blocks = was.blocks();
    let (first, last) = reach(blocks, at.start, at.end);
    let near = blocks.get(first..last).unwrap_or_default();
    touched_heading(near, at.start, at.end)
}

pub fn placed_near(
    doc: &Doc,
    from: usize,
    to: usize,
    shown: Option<[u32; 2]>,
    reached: bool,
) -> Near {
    let blocks = doc.blocks();
    let (first, last) = reach(blocks, from, to);
    let start = first.saturating_sub(1);
    let end = last + 1;
    // The title past the properties is marked by where it stands, so a key at the top draws it too.
    let end = if start == 0 { end.max(2) } else { end }.min(blocks.len());
    let drawn = start..end;
    let again = blocks.get(drawn.clone()).unwrap_or_default();
    let (anchors, heads) = if reached || touched_heading(again, from, to) {
        let names = names(doc);
        let around = again.first().zip(again.last());
        let around = around.map_or(0..0, |(first, last)| first.at.start..last.at.end);
        let kept = names.iter().filter(|(at, _)| !around.contains(at));
        let heads = names_sum(kept.map(|(_, name)| name.as_str()));
        (names.into_iter().collect(), Some(heads))
    } else {
        (HashMap::new(), None)
    };
    let signers = crate::signed::signers(doc);
    let drawing = Drawing {
        anchors: &anchors,
        signers: &signers,
        aligned: false,
        placed: true,
        title: titled(blocks),
        named: true,
        told: Told::default(),
    };
    let mut html = String::new();
    for block in again {
        draw(block, doc.text(), &drawing, &mut html);
    }
    let kept = blocks[..drawn.start].iter().chain(&blocks[drawn.end..]);
    Near {
        count: blocks.len(),
        sum: spans_sum(kept.map(|one| [one.at.start, one.at.end])),
        drawn,
        html,
        heads,
        whole: shown != Some(doc.labels()),
    }
}

// Cut only between top-level blocks, so each piece is whole HTML that can be laid after the last.
pub fn pieces(doc: &Doc, about: usize) -> Vec<String> {
    let anchors = anchors(doc);
    let signers = crate::signed::signers(doc);
    let drawing = Drawing {
        anchors: &anchors,
        signers: &signers,
        aligned: true,
        placed: false,
        title: titled(doc.blocks()),
        named: true,
        told: Told::default(),
    };
    let mut all = Vec::new();
    let mut out = String::new();
    for block in doc.blocks() {
        draw(block, doc.text(), &drawing, &mut out);
        if out.len() >= about {
            all.push(std::mem::take(&mut out));
        }
    }
    if !out.is_empty() {
        all.push(out);
    }
    all
}

fn names(doc: &Doc) -> Vec<(usize, String)> {
    #[cfg(feature = "outline")]
    return crate::outline(doc)
        .into_iter()
        .map(|head| (head.at.start, head.id))
        .collect();
    #[cfg(not(feature = "outline"))]
    {
        let _ = doc;
        Vec::new()
    }
}

pub(crate) fn anchors(doc: &Doc) -> HashMap<usize, String> {
    names(doc).into_iter().collect()
}

fn front(said: &str, at: &str, own: bool, out: &mut String) {
    // The card is drawn by the agent view above the page, so the page keeps only its place.
    if crate::front::carded(said) {
        let _ = write!(out, "<dl class=\"front agent-card\" {at}></dl>");
        return;
    }
    let fields = crate::front::fields(said);
    // A skill's own properties too long or too many to read as fields are shown as written, never dropped.
    if own && fields.is_empty() {
        let lines: Vec<&str> = said.trim_end().lines().collect();
        let inner = lines
            .get(1..lines.len().saturating_sub(1))
            .unwrap_or_default();
        let _ = write!(
            out,
            "<dl class=\"front agent-own\" {at}><pre>{}</pre></dl>",
            escaped(&inner.join("\n"))
        );
        return;
    }
    let class = match own {
        true => "front agent-own",
        false => "front",
    };
    let _ = write!(out, "<dl class=\"{class}\" {at}>");
    for field in fields {
        let _ = write!(out, "<div><dt>{}</dt><dd>", escaped(&field.key));
        let tagged = crate::front::tagging(&field.key);
        let values: Vec<String> = match tagged {
            true => crate::front::words(&field.values),
            false => field.values.clone(),
        };
        for (n, value) in values.iter().enumerate() {
            let named = tagged
                .then(|| crate::tags::named(value.trim_start_matches('#')))
                .flatten();
            match named {
                Some(name) => {
                    let _ = write!(
                        out,
                        "<span class=\"tag\" data-tag=\"{}\">#{}</span>",
                        escaped(&name),
                        escaped(value.trim_start_matches('#'))
                    );
                }
                None => {
                    if n > 0 {
                        out.push_str("<span class=\"front-sep\">, </span>");
                    }
                    out.push_str(&escaped(value));
                }
            }
        }
        out.push_str("</dd></div>");
    }
    out.push_str("</dl>");
}

pub(crate) fn draw(block: &Block, text: &str, drawing: &Drawing, out: &mut String) {
    draw_as(block, text, drawing, &placed_at(block, None), out);
}

pub(crate) fn placed_at(block: &Block, change: Option<&str>) -> String {
    let (start, end) = (block.at.start, block.at.end);
    match change {
        Some(how) => format!("data-at=\"{start}-{end}\" data-change=\"{how}\""),
        None => format!("data-at=\"{start}-{end}\""),
    }
}

/// What a block that only holds others opens and shuts with.
pub(crate) fn shell(
    block: &Block,
    text: &str,
    drawing: &Drawing,
    at: &str,
) -> Option<(String, &'static str)> {
    Some(match &block.kind {
        Kind::Quote => (format!("<blockquote {at}>"), "</blockquote>"),
        Kind::Callout(kind) => (called(*kind, at, block, text), "</blockquote>"),
        Kind::List { start: None } => (format!("<ul {at}>"), "</ul>"),
        Kind::List { start: Some(1) } => (format!("<ol {at}>"), "</ol>"),
        Kind::List { start: Some(first) } => (format!("<ol start=\"{first}\" {at}>"), "</ol>"),
        Kind::Details { summary, open } => {
            let open = if *open { " open" } else { "" };
            let head = format!(
                "<details{open} {at}><summary>{}</summary>",
                escaped(summary)
            );
            (head, "</details>")
        }
        Kind::Aligned { how } => (format!("<div align=\"{how}\" {at}>"), "</div>"),
        Kind::Note { label } => {
            let id = match drawing.named {
                true => format!(" id=\"fn-{}\"", escaped(&label.to_lowercase())),
                false => String::new(),
            };
            let head = format!(
                "<div class=\"footnote\"{id} {at}><span class=\"fn-label\">{}</span>",
                escaped(label)
            );
            (head, "</div>")
        }
        _ => return None,
    })
}

pub(crate) fn draw_as(block: &Block, text: &str, drawing: &Drawing, at: &str, out: &mut String) {
    if let Some((open, shut)) = shell(block, text, drawing, at) {
        out.push_str(&open);
        for inner in &block.inner {
            draw(inner, text, drawing, out);
        }
        out.push_str(shut);
        return;
    }
    match &block.kind {
        Kind::Heading(level) => {
            let id = drawing
                .anchors
                .get(&block.at.start)
                .map(|id| format!(" id=\"{}\"", escaped(id)));
            let class = title_class(block, drawing);
            let _ = write!(out, "<h{level}{}{class} {at}>", id.unwrap_or_default());
            sourced(&block.spans, text, drawing.placed, drawing.told, out);
            let _ = write!(out, "</h{level}>");
        }
        Kind::Paragraph => {
            let class = match text[block.at.clone()].trim() == BLANK {
                true => " class=\"blank\"",
                false => title_class(block, drawing),
            };
            let _ = write!(out, "<p{class} {at}>");
            let signer = drawing.signers.get(&block.at.start);
            let how = (drawing.placed, drawing.told);
            signed_sourced(&block.spans, text, how, signer, out);
            out.push_str("</p>");
        }
        Kind::Item { done } => {
            item_open(*done, at, block, text, drawing, out);
            for inner in &block.inner {
                draw(inner, text, drawing, out);
            }
            out.push_str("</li>");
        }
        Kind::Code { tongue, title } => code(
            tongue.as_deref(),
            title.as_deref(),
            at,
            (block, text, drawing),
            out,
        ),
        Kind::Table { columns } => {
            let read = values::read(columns, block, text);
            table_open(columns, at, out);
            let mut body = false;
            for row_at in 0..block.inner.len() {
                row(
                    (columns, &read),
                    (block, row_at),
                    text,
                    drawing,
                    None,
                    &mut body,
                    out,
                );
            }
            table_shut(columns, &read, body, out);
        }
        Kind::Html => {
            let said = unquoted_lines(&text[block.at.clone()]);
            let drawn = cleaned(&said, drawing.aligned);
            match known_tag(&said) || shows_something(&drawn) {
                true => {
                    let _ = write!(out, "<div {at}>{drawn}</div>");
                }
                false => html_source(block, text, &said, drawing.placed, at, out),
            }
        }
        Kind::Rule => {
            let _ = write!(out, "<hr {at}>");
        }
        Kind::Front => {
            // Only an agent document holds a second block, the file's own, which the page shows.
            let own = crate::front::span(text).is_some_and(|top| top.end == block.at.start);
            front(&text[block.at.clone()], at, own, out);
        }
        Kind::Definition { label, to } => {
            let _ = write!(
                out,
                "<p class=\"refdef\" {at}><span class=\"refdef-label\">[{}]</span> <span class=\"refdef-to\">{}</span></p>",
                escaped(label),
                escaped(to)
            );
        }
        Kind::Quote
        | Kind::Callout(_)
        | Kind::List { .. }
        | Kind::Details { .. }
        | Kind::Aligned { .. }
        | Kind::Note { .. }
        | Kind::Row { .. }
        | Kind::Cell => {}
    }
}

fn called(kind: Callout, at: &str, block: &Block, text: &str) -> String {
    let name = match kind {
        Callout::Note => "note",
        Callout::Tip => "tip",
        Callout::Important => "important",
        Callout::Warning => "warning",
        Callout::Caution => "caution",
        Callout::Idea => "idea",
    };
    let mut said = String::new();
    for (key, value) in crate::IdeaHead::of(kind, &text[block.at.clone()]).said() {
        let _ = write!(said, " data-{key}=\"{value}\"");
    }
    format!("<blockquote class=\"callout\" data-callout=\"{name}\"{said} {at}>")
}

/// An item up to what it holds inside; whoever draws that shuts it with `</li>`.
pub(crate) fn item_open(
    done: Option<bool>,
    at: &str,
    block: &Block,
    text: &str,
    drawing: &Drawing,
    out: &mut String,
) {
    match done {
        Some(ticked) => {
            let _ = write!(
                out,
                "<li class=\"task\" {at}><span class=\"check\" data-done=\"{ticked}\"></span>"
            );
        }
        None => {
            let _ = write!(out, "<li {at}>");
        }
    }
    // A ticked step strikes its own words, never the list under it: unplaced words have no element of their own.
    let wrapped = done.is_some() && !drawing.placed && !block.spans.is_empty();
    if wrapped {
        out.push_str("<span>");
    }
    sourced(&block.spans, text, drawing.placed, drawing.told, out);
    if wrapped {
        out.push_str("</span>");
    }
}

fn code(
    tongue: Option<&str>,
    title: Option<&str>,
    at: &str,
    (block, text, drawing): (&Block, &str, &Drawing),
    out: &mut String,
) {
    let said: String = block
        .spans
        .iter()
        .map(|one| &text[one.at.clone()])
        .collect();
    if drawn(tongue, &said, at, out) {
        return;
    }
    let _ = write!(out, "<figure class=\"code\" {at}>");
    if let Some(title) = title {
        let _ = write!(out, "<figcaption>{}</figcaption>", escaped(title));
    }
    let class = tongue
        .map(|one| format!(" class=\"language-{}\"", escaped(one)))
        .unwrap_or_default();
    let _ = write!(
        out,
        "<pre><code{class}{}>",
        written_at(block, text, &said, drawing.placed)
    );
    let told = drawing.told;
    match told.at.is_empty() {
        true => out.push_str(&escaped(&said)),
        false => block.spans.iter().for_each(|one| {
            told.parted(one.at.clone(), |part, tells| {
                told.marked(tells, out, |out| out.push_str(&escaped(&text[part])));
            });
        }),
    }
    out.push_str("</code></pre></figure>");
}

// Code inside a quote loses each line's marker, so only code written in one piece can be written on.
fn written_at(block: &Block, text: &str, said: &str, placed: bool) -> String {
    let (Some(first), Some(last)) = (block.spans.first(), block.spans.last()) else {
        return String::new();
    };
    let whole = first.at.start..last.at.end;
    if !placed || text.get(whole.clone()) != Some(said) {
        return String::new();
    }
    format!(" data-src=\"{}-{}\"", whole.start, whole.end)
}

#[cfg(not(any(feature = "math", feature = "mermaid")))]
fn drawn(_: Option<&str>, _: &str, _: &str, _: &mut String) -> bool {
    false
}

#[cfg(any(feature = "math", feature = "mermaid"))]
fn drawn(tongue: Option<&str>, said: &str, at: &str, out: &mut String) -> bool {
    match tongue {
        #[cfg(feature = "math")]
        Some("math") => match crate::math::mathml(said, true) {
            Some(mathml) => {
                let _ = write!(out, "<div class=\"math\" {at}>{mathml}</div>");
                true
            }
            None => false,
        },
        // The window draws it; the page carries what it is drawn from, readable until then.
        #[cfg(feature = "mermaid")]
        Some(tongue @ ("mermaid" | "mmd")) => {
            let _ = write!(
                out,
                "<figure class=\"diagram\" {at}><pre><code class=\"language-{tongue}\">{}</code></pre></figure>",
                escaped(said)
            );
            true
        }
        _ => false,
    }
}

// The block is a box of its own so a table wider than the sheet scrolls instead of squeezing its words.
pub(crate) fn table_open(columns: &[Column], at: &str, out: &mut String) {
    let _ = write!(out, "<div class=\"table\" {at}><table><colgroup>");
    for column in columns {
        match column.wide {
            Some(wide) => {
                let _ = write!(out, "<col style=\"width:{wide}px\">");
            }
            None => out.push_str("<col>"),
        }
    }
    out.push_str("</colgroup>");
}

/// One row of a table, read as its own table reads it; `body` says whether the rows under the head began.
pub(crate) fn row(
    (columns, read): (&[Column], &values::Read),
    (table, row_at): (&Block, usize),
    text: &str,
    drawing: &Drawing,
    change: Option<&str>,
    body: &mut bool,
    out: &mut String,
) {
    let Some(row) = table.inner.get(row_at) else {
        return;
    };
    let head = matches!(row.kind, Kind::Row { head: true });
    if !head && !*body {
        out.push_str("<tbody>");
        *body = true;
    }
    let changed = change
        .map(|how| format!(" data-change=\"{how}\""))
        .unwrap_or_default();
    let _ = write!(out, "{}<tr{changed}>", if head { "<thead>" } else { "" });
    for (index, cell) in row.inner.iter().enumerate() {
        let column = columns.get(index);
        if head {
            headed(column, out);
            sourced(&cell.spans, text, false, drawing.told, out);
            out.push_str("</th>");
        } else {
            let seen = row_at.checked_sub(1).and_then(|one| read.at(one, index));
            // A typed value shows no word to mark, so the cell itself says its words changed.
            let touched = match drawing.told.touches(&cell.at) {
                true => format!(" data-change=\"{}\"", drawing.told.change),
                false => String::new(),
            };
            celled(column, seen, cell, text, (drawing.told, &touched), out);
        }
    }
    out.push_str(if head { "</tr></thead>" } else { "</tr>" });
}

pub(crate) fn table_shut(columns: &[Column], read: &values::Read, body: bool, out: &mut String) {
    if body {
        out.push_str("</tbody>");
    }
    if let Some(foot) = &read.foot {
        out.push_str("<tfoot><tr>");
        for (index, said) in foot.iter().enumerate() {
            let _ = write!(
                out,
                "<td{}{}>{}</td>",
                whole(columns.get(index)),
                leaned(columns.get(index)),
                escaped(said)
            );
        }
        out.push_str("</tr></tfoot>");
    }
    out.push_str("</table></div>");
}

fn leaned(column: Option<&Column>) -> &'static str {
    match column.and_then(Column::leaning) {
        Some(Lean::Left) => " style=\"text-align:left\"",
        Some(Lean::Center) => " style=\"text-align:center\"",
        Some(Lean::Right) => " style=\"text-align:right\"",
        None => "",
    }
}

// The head says what its column holds, so the window can sort, add up and edit it as such.
fn headed(column: Option<&Column>, out: &mut String) {
    out.push_str("<th scope=\"col\"");
    // Too long to be typed: the window says so instead of drawing the type.
    if column.is_some_and(|one| one.unread.is_some()) {
        out.push_str(" data-untyped");
    }
    if let Some(column) = column.filter(|one| one.typed.is_some()) {
        let _ = write!(out, " data-type=\"{}\"", column.holds.word());
        if let Holds::Money {
            currency: Some(currency),
        } = &column.holds
        {
            let _ = write!(out, " data-currency=\"{}\"", escaped(currency));
        }
        if let Some(total) = column.total {
            let _ = write!(out, " data-total=\"{}\"", total.word());
        }
    }
    let _ = write!(out, "{}>", leaned(column));
}

fn whole(column: Option<&Column>) -> &'static str {
    match column {
        Some(one) if one.typed.is_some() && one.holds.whole() => " class=\"whole\"",
        _ => "",
    }
}

fn celled(
    column: Option<&Column>,
    seen: Option<&values::Seen>,
    cell: &Block,
    text: &str,
    (told, touched): (Told, &str),
    out: &mut String,
) {
    let lean = leaned(column);
    let Some(seen) = seen.filter(|_| column.is_some_and(|one| one.typed.is_some())) else {
        let _ = write!(out, "<td{touched}{lean}>");
        sourced(&cell.spans, text, false, told, out);
        out.push_str("</td>");
        return;
    };
    out.push_str("<td");
    if let Some(key) = &seen.key {
        let _ = write!(out, " data-key=\"{}\"", escaped(key));
    }
    if seen.amiss {
        out.push_str(" data-amiss");
    }
    let _ = write!(out, "{touched}{}{lean}>", whole(column));
    match &seen.shown {
        Some(shown) => out.push_str(&escaped(shown)),
        None => sourced(&cell.spans, text, false, told, out),
    }
    out.push_str("</td>");
}

// Inside a quote the block still carries each line's marker, which is not part of its html.
pub(crate) fn unquoted_lines(source: &str) -> String {
    source
        .lines()
        .map(|line| match line.trim_start().strip_prefix('>') {
            Some(_) => crate::unquoted(line),
            None => line,
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(feature = "html")]
fn known_tag(said: &str) -> bool {
    static KNOWN: std::sync::LazyLock<std::collections::HashSet<&'static str>> =
        std::sync::LazyLock::new(|| {
            let builder = ammonia::Builder::default();
            let mut known = builder.clone_tags();
            known.extend(builder.clone_clean_content_tags());
            known
        });
    let opened = said.trim_start().strip_prefix('<').unwrap_or_default();
    let opened = opened.strip_prefix('/').unwrap_or(opened);
    let name: String = opened
        .chars()
        .take_while(|one| one.is_ascii_alphanumeric() || *one == '-')
        .collect::<String>()
        .to_ascii_lowercase();
    !name.starts_with(|one: char| one.is_ascii_alphabetic()) || KNOWN.contains(name.as_str())
}

#[cfg(not(feature = "html"))]
fn known_tag(_: &str) -> bool {
    true
}

fn shows_something(drawn: &str) -> bool {
    let lowered = drawn.to_ascii_lowercase();
    if ["<img", "<hr", "<br"]
        .iter()
        .any(|one| lowered.contains(one))
    {
        return true;
    }
    let mut inside = false;
    drawn.chars().any(|one| match one {
        '<' => {
            inside = true;
            false
        }
        '>' => {
            inside = false;
            false
        }
        _ => !inside && !one.is_whitespace(),
    })
}

fn html_source(block: &Block, text: &str, said: &str, placed: bool, at: &str, out: &mut String) {
    let written = text[block.at.clone()].trim_end_matches(['\r', '\n']);
    let said = said.trim_end_matches(['\r', '\n']);
    let _ = write!(out, "<p class=\"html-source\" {at}>");
    match (placed, said == written) {
        (true, true) => as_written(block.at.start..block.at.start + said.len(), text, true, out),
        (true, false) => {
            out.push_str("<span contenteditable=\"false\">");
            as_written(0..said.len(), said, false, out);
            out.push_str("</span>");
        }
        (false, _) => as_written(0..said.len(), said, false, out),
    }
    out.push_str("</p>");
}

#[cfg_attr(not(feature = "html"), allow(unused_variables))]
fn cleaned(html: &str, aligned: bool) -> String {
    #[cfg(feature = "html")]
    {
        let mut builder = ammonia::Builder::default();
        builder
            .url_schemes(crate::inline::SCHEMES.iter().copied().collect())
            .add_tag_attributes("span", ["data-ico", "data-hue"])
            .add_tag_attributes("mark", ["data-pen"]);
        if aligned {
            builder
                .add_tag_attributes("div", ["align"])
                .add_tag_attributes("p", ["align"]);
        }
        builder.clean(html).to_string()
    }
    #[cfg(not(feature = "html"))]
    format!("<pre>{}</pre>", escaped(html))
}

#[cfg(test)]
#[path = "page_test.rs"]
mod tests;
