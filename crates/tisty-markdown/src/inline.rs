use std::collections::HashSet;
use std::fmt::Write as _;
use std::ops::Range;

use crate::ranges::{Nearby, outside};
use crate::{Mark, Span};

/// The words a comparison tells apart: where they are written, and whether they are gone or came.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Told<'a> {
    pub change: &'static str,
    pub at: &'a [Range<usize>],
}

impl Told<'_> {
    fn tag(&self) -> &'static str {
        match self.change {
            "gone" => "del",
            _ => "ins",
        }
    }

    pub(crate) fn touches(&self, piece: &Range<usize>) -> bool {
        let from = self.at.partition_point(|one| one.end <= piece.start);
        self.at.get(from).is_some_and(|one| one.start < piece.end)
    }

    // A cut falls where a word or a piece ends, never inside a letter or an entity.
    pub(crate) fn parted(&self, piece: Range<usize>, mut each: impl FnMut(Range<usize>, bool)) {
        let mut at = piece.start;
        let from = self.at.partition_point(|one| one.end <= piece.start);
        for one in self.at[from..]
            .iter()
            .take_while(|one| one.start < piece.end)
        {
            let (start, end) = (one.start.max(at), one.end.min(piece.end));
            if start > at {
                each(at..start, false);
            }
            each(start..end, true);
            at = end;
        }
        if at < piece.end {
            each(at..piece.end, false);
        }
    }

    pub(crate) fn marked(&self, tells: bool, out: &mut String, drawn: impl FnOnce(&mut String)) {
        if tells {
            let _ = write!(out, "<{}>", self.tag());
        }
        drawn(out);
        if tells {
            let _ = write!(out, "</{}>", self.tag());
        }
    }
}

// Raw html opens and shuts in pieces of its own, and a break holds no word: neither is wrapped.
fn tellable(mark: &Mark) -> bool {
    !matches!(mark, Mark::Html | Mark::Break)
}

// Each piece of words says where it is written, so an editor on the page changes the Markdown and never the html.
pub(crate) fn sourced(spans: &[Span], text: &str, placed: bool, told: Told, out: &mut String) {
    signed_sourced(spans, text, (placed, told), None, out);
}

pub(crate) fn signed_sourced(
    spans: &[Span],
    text: &str,
    (placed, told): (bool, Told),
    signer: Option<&Range<usize>>,
    out: &mut String,
) {
    debug_assert!(spans.is_sorted_by_key(|one| one.at.start));
    let atoms: Vec<&Span> = spans.iter().filter(|one| atom(&one.mark)).collect();
    let mut items: Vec<(usize, Item)> = atoms
        .iter()
        .map(|one| (one.at.start, Item::Atom(one)))
        .collect();
    let mut silent: Vec<Range<usize>> = atoms.iter().map(|one| one.at.clone()).collect();
    silent.extend(walls(spans, text));
    let silent = Nearby::merged(silent);
    for span in spans.iter().filter(|one| one.mark == Mark::Text) {
        for piece in outside(span.at.clone(), silent.near(&span.at)) {
            items.push((piece.start, Item::Words(piece)));
        }
    }
    items.sort_by_key(|(at, _)| *at);
    let kept = paired(spans, text);
    let containers: Vec<&Span> = spans.iter().filter(|one| holds(&one.mark)).collect();
    let mut open: Vec<&Span> = Vec::new();
    let mut next = 0;
    let mut signed = false;
    for (at, item) in items {
        let reach = match &item {
            Item::Words(piece) => piece.clone(),
            Item::Atom(one) => one.at.clone(),
        };
        if signed && signer.is_some_and(|name| name.start <= reach.start && reach.end <= name.end) {
            continue;
        }
        while open.last().is_some_and(|one| one.at.end <= at) {
            shut(open.pop().map(|one| &one.mark), out);
        }
        while next < containers.len() && containers[next].at.start <= at {
            if containers[next].at.end > at {
                opening(&containers[next].mark, out);
                open.push(containers[next]);
            }
            next += 1;
        }
        let name = signer.filter(|name| crosses(&reach, name));
        match (item, name) {
            (Item::Words(piece), Some(name)) => {
                for (part, signs) in cut_at(piece, name) {
                    match signs {
                        true if signed => {}
                        true => {
                            signed = true;
                            told.marked(told.touches(name), out, |out| {
                                signed_words(name.clone(), text, placed, out);
                            });
                        }
                        false => words_of(part, text, placed, told, out),
                    }
                }
            }
            (Item::Atom(_), Some(name)) if !signed => {
                signed = true;
                told.marked(told.touches(name), out, |out| {
                    signed_words(name.clone(), text, placed, out);
                });
            }
            (Item::Words(piece), _) => words_of(piece, text, placed, told, out),
            (Item::Atom(one), _) if placed => {
                let mut drawn = String::new();
                atomic(one, spans, text, &kept, &mut drawn);
                placed_atom(&drawn, &one.at, out);
            }
            (Item::Atom(one), _) => {
                let tells = tellable(&one.mark) && told.touches(&one.at);
                told.marked(tells, out, |out| atomic(one, spans, text, &kept, out));
            }
        }
    }
    while let Some(one) = open.pop() {
        shut(Some(&one.mark), out);
    }
}

fn words_of(piece: Range<usize>, text: &str, placed: bool, told: Told, out: &mut String) {
    if placed {
        return placed_words(piece, text, out);
    }
    if entity(&text[piece.clone()]) {
        return told.marked(told.touches(&piece), out, |out| out.push_str(&text[piece]));
    }
    told.parted(piece, |part, tells| {
        told.marked(tells, out, |out| {
            out.push_str(&dashed(&spaced(&escaped(&text[part]))))
        });
    });
}

fn crosses(piece: &Range<usize>, name: &Range<usize>) -> bool {
    piece.start < name.end && name.start < piece.end
}

fn cut_at(piece: Range<usize>, name: &Range<usize>) -> Vec<(Range<usize>, bool)> {
    let (start, end) = (name.start.max(piece.start), name.end.min(piece.end));
    [
        (piece.start..start, false),
        (start..end, true),
        (end..piece.end, false),
    ]
    .into_iter()
    .filter(|(part, _)| !part.is_empty())
    .collect()
}

// The window shows the signer as the person chose, so the name is moved whole like an entity.
fn signed_words(part: Range<usize>, text: &str, placed: bool, out: &mut String) {
    let name = escaped(&text[part.clone()]);
    let _ = write!(out, "<span class=\"signer\" data-by=\"{name}\"");
    if placed {
        let _ = write!(
            out,
            " data-src=\"{}-{}\" contenteditable=\"false\"",
            part.start, part.end
        );
    }
    let _ = write!(out, ">{name}</span>");
}

enum Item<'a> {
    Words(Range<usize>),
    Atom(&'a Span),
}

pub(crate) fn atom(mark: &Mark) -> bool {
    !matches!(mark, Mark::Text) && !holds(mark)
}

pub(crate) fn holds(mark: &Mark) -> bool {
    matches!(
        mark,
        Mark::Emphasis
            | Mark::Strong
            | Mark::Strike
            | Mark::Link { .. }
            | Mark::Pen { .. }
            | Mark::Underline
    )
}

// The walls of a pen or an underline, and the colour named after a pen, mark it and are never shown.
pub(crate) fn walls(spans: &[Span], text: &str) -> Vec<Range<usize>> {
    spans
        .iter()
        .filter_map(|one| {
            let said = &text[one.at.clone()];
            let (start, end) = (one.at.start, one.at.end);
            match one.mark {
                Mark::Pen { .. } if said.starts_with("==") => {
                    let shut = start + said.rfind("==")?;
                    Some([start..start + 2, shut..end])
                }
                Mark::Underline if said.starts_with("++") => Some([start..start + 2, end - 2..end]),
                _ => None,
            }
        })
        .flatten()
        .collect()
}

fn opening(mark: &Mark, out: &mut String) {
    match mark {
        Mark::Emphasis => out.push_str("<em>"),
        Mark::Strong => out.push_str("<strong>"),
        Mark::Strike => out.push_str("<s>"),
        Mark::Underline => out.push_str("<u>"),
        Mark::Link { to } if crate::nowhere(to) => out.push_str("<span>"),
        Mark::Link { to } => {
            let _ = write!(out, "<a href=\"{}\">", escaped(&safe(to)));
        }
        Mark::Pen { color } => match color {
            Some(pen) => {
                let _ = write!(out, "<mark data-pen=\"{}\">", escaped(pen));
            }
            None => out.push_str("<mark>"),
        },
        _ => {}
    }
}

fn shut(mark: Option<&Mark>, out: &mut String) {
    out.push_str(match mark {
        Some(Mark::Emphasis) => "</em>",
        Some(Mark::Strong) => "</strong>",
        Some(Mark::Strike) => "</s>",
        Some(Mark::Underline) => "</u>",
        Some(Mark::Link { to }) if crate::nowhere(to) => "</span>",
        Some(Mark::Link { .. }) => "</a>",
        Some(Mark::Pen { .. }) => "</mark>",
        _ => "",
    });
}

fn atomic(one: &Span, spans: &[Span], text: &str, kept: &HashSet<usize>, out: &mut String) {
    let said = &text[one.at.clone()];
    match &one.mark {
        Mark::Code { celled } => {
            let words = code_words(said, *celled);
            let _ = write!(out, "<code>{}</code>", spaced(&escaped(&words)));
        }
        Mark::Image { src } => pictured(src, &alt(one, spans, text), filed(said), out),
        Mark::Icon { name, hue } => {
            let hue = hue.as_deref().map(escaped).unwrap_or_default();
            let _ = write!(
                out,
                "<span class=\"ico\" data-ico=\"{0}\" data-hue=\"{hue}\" title=\"{0}\"></span>",
                escaped(name)
            );
        }
        Mark::Math => {
            let wall = math_wall(said);
            formula(
                said.get(wall..said.len().saturating_sub(wall))
                    .unwrap_or(said),
                wall == 2,
                out,
            );
        }
        Mark::Emoji { glyph } => out.push_str(&escaped(glyph)),
        Mark::Tag { name } => {
            let _ = write!(
                out,
                "<span class=\"tag\" data-tag=\"{}\">{}</span>",
                escaped(name),
                escaped(said)
            );
        }
        Mark::Ref { name } => {
            let _ = write!(
                out,
                "<span class=\"ref\" data-ref=\"{0}\">{0}</span>",
                escaped(name)
            );
        }
        Mark::NoteRef { label } => {
            let _ = write!(
                out,
                "<sup class=\"fnref\"><a href=\"#fn-{0}\">{1}</a></sup>",
                escaped(&label.to_lowercase()),
                escaped(label)
            );
        }
        Mark::Break => out.push_str("<br>"),
        Mark::Html if kept.contains(&one.at.start) => out.push_str(&said.to_ascii_lowercase()),
        Mark::Html if said.starts_with("<!--") => {}
        Mark::Html => out.push_str(&escaped(said)),
        _ => {}
    }
}

// An atom drawn as one HTML element carries its place itself, so the page keeps the shape it has when only read.
fn placed_atom(drawn: &str, at: &Range<usize>, out: &mut String) {
    let place = format!(
        " data-src=\"{}-{}\" contenteditable=\"false\"",
        at.start, at.end
    );
    match lone_tag(drawn) {
        Some(end) => {
            out.push_str(&drawn[..end]);
            out.push_str(&place);
            out.push_str(&drawn[end..]);
        }
        None => {
            let _ = write!(out, "<span{place}>");
            out.push_str(drawn);
            out.push_str("</span>");
        }
    }
}

const VOID: [&str; 4] = ["img", "br", "hr", "wbr"];

// Where the attributes of the one HTML element `drawn` is go, or None when it is words or several elements.
fn lone_tag(drawn: &str) -> Option<usize> {
    let rest = drawn.strip_prefix('<')?;
    let name: String = rest
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric())
        .collect();
    if name.is_empty() || !name.starts_with(|c: char| c.is_ascii_alphabetic()) || name == "math" {
        return None;
    }
    let shut = drawn.find('>')?;
    let end = if drawn[..shut].ends_with('/') {
        shut - 1
    } else {
        shut
    };
    if VOID.contains(&name.as_str()) {
        return (shut + 1 == drawn.len()).then_some(end);
    }
    let close = format!("</{name}>");
    if !drawn.ends_with(&close) {
        return None;
    }
    let open = format!("<{name}");
    let mut depth = 0usize;
    let mut at = 0;
    while at < drawn.len() {
        let here = &drawn[at..];
        if here.starts_with(&close) {
            depth = depth.checked_sub(1)?;
            at += close.len();
            if depth == 0 && at < drawn.len() {
                return None;
            }
            continue;
        }
        if here.starts_with(&open) && here[open.len()..].starts_with(['>', ' ', '/']) {
            depth += 1;
        }
        at += here.chars().next().map_or(1, char::len_utf8);
    }
    (depth == 0).then_some(end)
}

pub(crate) fn as_written(piece: Range<usize>, text: &str, placed: bool, out: &mut String) {
    match placed {
        true => placed_words(piece, text, out),
        false => words(&text[piece], out),
    }
}

// An entity shows other letters than it is written with, so it is moved whole like a picture.
fn placed_words(piece: Range<usize>, text: &str, out: &mut String) {
    let solid = if entity(&text[piece.clone()]) {
        " contenteditable=\"false\""
    } else {
        ""
    };
    let _ = write!(
        out,
        "<span data-src=\"{}-{}\"{solid}>",
        piece.start, piece.end
    );
    words(&text[piece], out);
    out.push_str("</span>");
}

// Only what CommonMark reads as an entity: seven digits at most, or six hexadecimal ones.
fn entity(said: &str) -> bool {
    let Some(name) = said.strip_prefix('&').and_then(|one| one.strip_suffix(';')) else {
        return false;
    };
    let (digits, most, hex) = match name.strip_prefix('#') {
        Some(number) => match number.strip_prefix(['x', 'X']) {
            Some(hex) => (hex, 6, true),
            None => (number, 7, false),
        },
        None => {
            return name.starts_with(|c: char| c.is_ascii_alphabetic())
                && name.chars().all(|c| c.is_ascii_alphanumeric());
        }
    };
    (1..=most).contains(&digits.len())
        && digits.chars().all(|c| {
            if hex {
                c.is_ascii_hexdigit()
            } else {
                c.is_ascii_digit()
            }
        })
}

// An entity arrives as its own piece, already valid html; everything else is escaped.
fn words(said: &str, out: &mut String) {
    if entity(said) {
        out.push_str(said);
    } else {
        out.push_str(&dashed(&spaced(&escaped(said))));
    }
}

pub(crate) fn code_words(said: &str, celled: bool) -> String {
    let wall = said.chars().take_while(|c| *c == '`').count();
    let inner = &said[wall..said.len() - wall.min(said.len() - wall)];
    let inner = if celled {
        std::borrow::Cow::Owned(inner.replace("\\|", "|"))
    } else {
        std::borrow::Cow::Borrowed(inner)
    };
    let joined = inner
        .split('\n')
        .enumerate()
        .map(|(index, line)| {
            let line = line.strip_suffix('\r').unwrap_or(line);
            if index == 0 {
                line
            } else {
                crate::unquoted(line)
            }
        })
        .collect::<Vec<_>>()
        .join(" ");
    match joined
        .strip_prefix(' ')
        .and_then(|one| one.strip_suffix(' '))
    {
        Some(trimmed) if !joined.trim().is_empty() => trimmed.to_string(),
        _ => joined,
    }
}

// A block's spans are sorted by start, so only those from the image's start on are looked at.
pub(crate) fn alt(image: &Span, spans: &[Span], text: &str) -> String {
    let first = spans.partition_point(|one| one.at.start < image.at.start);
    spans[first..]
        .iter()
        .take_while(|one| one.at.start < image.at.end)
        .filter(|one| one.mark == Mark::Text && one.at.end <= image.at.end)
        .map(|one| &text[one.at.clone()])
        .collect()
}

// A title of "file" asks for the attachment as a file, where a page would otherwise be drawn live.
pub fn filed(said: &str) -> bool {
    let said = said.trim_end().trim_end_matches(')').trim_end();
    ["\"file\"", "'file'", "(file"]
        .iter()
        .any(|one| said.ends_with(one))
}

fn pictured(src: &str, alt: &str, filed: bool, out: &mut String) {
    if let Some(task) = src.strip_prefix(crate::refs::TASK) {
        let _ = write!(
            out,
            "<a class=\"card\" data-task=\"{}\">{}</a>",
            escaped(task),
            escaped(alt)
        );
        return;
    }
    match crate::refs::doc_aimed(src) {
        Some((doc, _)) => {
            let _ = write!(
                out,
                "<a class=\"card\" data-doc=\"{}\">{}</a>",
                escaped(doc),
                escaped(alt)
            );
        }
        None => {
            let _ = write!(
                out,
                "<img src=\"{}\" alt=\"{}\" loading=\"lazy\"{}>",
                escaped(&safe(src)),
                escaped(alt),
                if filed { " data-as=\"file\"" } else { "" }
            );
        }
    }
}

pub(crate) fn math_wall(said: &str) -> usize {
    if said.len() >= 4 && said.starts_with("$$") {
        2
    } else {
        1
    }
}

#[cfg_attr(not(feature = "math"), allow(unused_variables))]
fn formula(latex: &str, block: bool, out: &mut String) {
    #[cfg(feature = "math")]
    if let Some(mathml) = crate::math::mathml(latex, block) {
        out.push_str(&mathml);
        return;
    }
    let _ = write!(out, "<code class=\"math\">{}</code>", escaped(latex));
}

// A tag left open would carry on through every block after it, so only matched pairs are kept.
pub(crate) fn paired(spans: &[Span], text: &str) -> HashSet<usize> {
    const PAIRS: &[&str] = &["kbd", "u", "sub", "sup", "mark", "small"];
    const BREAKS: &[&str] = &["<br>", "<br/>", "<br />"];
    let mut kept = HashSet::new();
    let mut open: Vec<(&str, usize)> = Vec::new();
    for one in spans.iter().filter(|one| one.mark == Mark::Html) {
        let said = text[one.at.clone()].to_ascii_lowercase();
        if BREAKS.contains(&said.as_str()) {
            kept.insert(one.at.start);
        } else if let Some(name) = said
            .strip_prefix("</")
            .and_then(|rest| rest.strip_suffix('>'))
        {
            if let Some(at) = open.iter().rposition(|(tag, _)| *tag == name) {
                kept.insert(open[at].1);
                kept.insert(one.at.start);
                open.truncate(at);
            }
        } else if let Some(name) = said
            .strip_prefix('<')
            .and_then(|rest| rest.strip_suffix('>'))
            && let Some(tag) = PAIRS.iter().find(|tag| **tag == name)
        {
            open.push((tag, one.at.start));
        }
    }
    kept
}

// A browser draws a run of spaces as one, so each space after the first is drawn unbreakable and the run shows as typed.
pub(crate) fn spaced(said: &str) -> String {
    let mut out = String::with_capacity(said.len());
    let mut after_space = false;
    for one in said.chars() {
        let space = one == ' ';
        out.push(if space && after_space { '\u{a0}' } else { one });
        after_space = space;
    }
    out
}

// A dash in prose is held to the word before it, so it never starts a line.
fn dashed(said: &str) -> String {
    let mut out = String::with_capacity(said.len());
    for one in said.chars() {
        if matches!(one, '—' | '–') {
            let words = out.trim_end_matches([' ', '\u{a0}']).len();
            let run = out[words..].chars().count();
            out.truncate(words);
            out.extend(std::iter::repeat_n('\u{a0}', run));
        }
        out.push(one);
    }
    out
}

pub fn escaped(said: &str) -> String {
    said.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

pub const SCHEMES: &[&str] = &["http", "https", "mailto", "tisty"];

pub fn safe(to: &str) -> String {
    let lowered = to.trim().to_ascii_lowercase();
    let scheme = lowered.split_once(':').map(|(head, _)| head);
    let allowed = match scheme {
        None => true,
        Some(head) if head.contains(['/', '?', '#']) => true,
        Some(head) if head.len() == 1 && head.chars().all(|c| c.is_ascii_alphabetic()) => true,
        Some(head) => SCHEMES.contains(&head),
    };
    if allowed {
        to.trim().to_string()
    } else {
        "#".to_string()
    }
}

pub(crate) fn holder(spans: &[Span], wall: usize) -> Option<Range<usize>> {
    spans
        .iter()
        .filter(|one| !matches!(one.mark, Mark::Text | Mark::Break | Mark::Html))
        .filter(|one| one.at.start < wall && wall < one.at.end)
        .min_by_key(|one| one.at.end - one.at.start)
        .map(|one| one.at.clone())
}
