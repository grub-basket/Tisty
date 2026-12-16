use serde_json::{Value, json};

use crate::inline::{alt, atom, code_words, holds, paired, walls};
use crate::ranges::{Nearby, outside};
use crate::{Block, Callout, Column, Doc, Kind, Lean, Mark, Span, values};

pub fn printed(doc: &Doc) -> Value {
    let content: Vec<Value> = doc
        .blocks()
        .iter()
        .flat_map(|one| nodes(one, doc.text()))
        .collect();
    json!({ "type": "doc", "content": content })
}

// What the page shows of a block with no shape of its own on paper still reaches it, as its words.
fn nodes(block: &Block, text: &str) -> Vec<Value> {
    match &block.kind {
        Kind::Aligned { .. } => block
            .inner
            .iter()
            .flat_map(|one| nodes(one, text))
            .collect(),
        Kind::Html => html_words(&crate::page::unquoted_lines(&text[block.at.clone()]))
            .iter()
            .map(|said| json!({ "type": "paragraph", "content": worded(said) }))
            .collect(),
        _ => node(block, text).into_iter().collect(),
    }
}

fn node(block: &Block, text: &str) -> Option<Value> {
    let inner = |block: &Block| -> Vec<Value> {
        block
            .inner
            .iter()
            .flat_map(|one| nodes(one, text))
            .collect()
    };
    Some(match &block.kind {
        Kind::Heading(level) => json!({
            "type": "heading",
            "attrs": { "level": level },
            "content": runs(&block.spans, text),
        }),
        Kind::Paragraph => json!({ "type": "paragraph", "content": runs(&block.spans, text) }),
        Kind::Quote => json!({ "type": "blockquote", "content": inner(block) }),
        Kind::Callout(kind) => {
            let mut attrs = json!({ "kind": called(*kind) });
            for (key, value) in crate::IdeaHead::of(*kind, &text[block.at.clone()]).said() {
                attrs[key] = json!(value);
            }
            json!({ "type": "callout", "attrs": attrs, "content": inner(block) })
        }
        Kind::List { start } => listed(block, *start, text),
        Kind::Item { .. } => return None,
        Kind::Code { tongue, .. } => {
            let said: String = block
                .spans
                .iter()
                .map(|one| &text[one.at.clone()])
                .collect();
            let drawn = tongue
                .as_deref()
                .and_then(crate::diagrams::Held::of_fence)
                .and_then(|held| match held {
                    crate::diagrams::Held::Diagram => Some("diagram"),
                    crate::diagrams::Held::Widget => Some("widget"),
                    _ => None,
                });
            let mut attrs = json!({ "language": tongue });
            if let Some(drawn) = drawn {
                attrs["drawn"] = json!(drawn);
            }
            json!({
                "type": "codeBlock",
                "attrs": attrs,
                "content": [{ "type": "text", "text": said }],
            })
        }
        Kind::Table { columns } => tabled(block, columns, text),
        Kind::Rule => json!({ "type": "horizontalRule" }),
        Kind::Details { summary, .. } => {
            let mut content = vec![json!({
                "type": "paragraph",
                "content": [{ "type": "text", "text": summary, "marks": [{ "type": "bold" }] }],
            })];
            content.extend(inner(block));
            json!({ "type": "blockquote", "content": content })
        }
        Kind::Note { label } => {
            let mut content = vec![json!({
                "type": "paragraph",
                "content": [{ "type": "text", "text": label, "marks": [{ "type": "bold" }] }],
            })];
            content.extend(inner(block));
            json!({ "type": "blockquote", "content": content })
        }
        Kind::Definition { label, to } => json!({
            "type": "paragraph",
            "content": worded(&format!("[{label}] {to}")),
        }),
        Kind::Aligned { .. } | Kind::Html | Kind::Front | Kind::Row { .. } | Kind::Cell => {
            return None;
        }
    })
}

fn called(kind: Callout) -> &'static str {
    match kind {
        Callout::Note => "note",
        Callout::Tip => "tip",
        Callout::Important => "important",
        Callout::Warning => "warning",
        Callout::Caution => "caution",
        Callout::Idea => "idea",
    }
}

fn listed(block: &Block, start: Option<u64>, text: &str) -> Value {
    let ticked = block
        .inner
        .iter()
        .any(|one| matches!(one.kind, Kind::Item { done: Some(_) }));
    let items: Vec<Value> = block
        .inner
        .iter()
        .map(|item| {
            let done = match item.kind {
                Kind::Item { done } => done,
                _ => None,
            };
            let mut content = Vec::new();
            if !item.spans.is_empty() {
                content.push(json!({ "type": "paragraph", "content": runs(&item.spans, text) }));
            }
            content.extend(item.inner.iter().flat_map(|one| nodes(one, text)));
            if ticked {
                json!({ "type": "taskItem", "attrs": { "checked": done == Some(true) }, "content": content })
            } else {
                json!({ "type": "listItem", "content": content })
            }
        })
        .collect();
    match (ticked, start) {
        (true, _) => json!({ "type": "taskList", "content": items }),
        (false, Some(first)) => {
            json!({ "type": "orderedList", "attrs": { "start": first }, "content": items })
        }
        (false, None) => json!({ "type": "bulletList", "content": items }),
    }
}

fn tabled(block: &Block, columns: &[Column], text: &str) -> Value {
    let read = values::read(columns, block, text);
    let mut rows: Vec<Value> = block
        .inner
        .iter()
        .enumerate()
        .map(|(row_at, row)| {
            let cells: Vec<Value> = row
                .inner
                .iter()
                .enumerate()
                .map(|(at, cell)| {
                    let shown = row_at
                        .checked_sub(1)
                        .and_then(|one| read.at(one, at))
                        .and_then(|one| one.shown.as_deref());
                    let content = match shown {
                        Some(shown) => worded(shown),
                        None => runs(&cell.spans, text),
                    };
                    celled(columns.get(at), content)
                })
                .collect();
            json!({ "type": "tableRow", "content": cells })
        })
        .collect();
    if let Some(foot) = &read.foot {
        let cells: Vec<Value> = foot
            .iter()
            .enumerate()
            .map(|(at, said)| celled(columns.get(at), worded(said)))
            .collect();
        rows.push(json!({ "type": "tableRow", "content": cells }));
    }
    json!({ "type": "table", "content": rows })
}

fn celled(column: Option<&Column>, content: Vec<Value>) -> Value {
    let lean = column.and_then(Column::leaning).map(|lean| match lean {
        Lean::Left => "left",
        Lean::Center => "center",
        Lean::Right => "right",
    });
    json!({
        "type": "tableCell",
        "attrs": { "textAlign": lean },
        "content": [{ "type": "paragraph", "content": content }],
    })
}

fn worded(said: &str) -> Vec<Value> {
    if said.is_empty() {
        return Vec::new();
    }
    vec![json!({ "type": "text", "text": said })]
}

fn marked(mark: &Mark) -> Option<Value> {
    match mark {
        Mark::Strong => Some(json!({ "type": "bold" })),
        Mark::Emphasis => Some(json!({ "type": "italic" })),
        Mark::Strike => Some(json!({ "type": "strike" })),
        Mark::Underline => Some(json!({ "type": "underline" })),
        Mark::Link { to } if crate::nowhere(to) => None,
        Mark::Link { to } => Some(json!({ "type": "link", "attrs": { "href": to } })),
        Mark::Pen { color } => Some(json!({
            "type": "highlight",
            "attrs": { "color": color.as_deref().unwrap_or("yellow") },
        })),
        _ => None,
    }
}

fn runs(spans: &[Span], text: &str) -> Vec<Value> {
    let atoms: Vec<&Span> = spans.iter().filter(|one| atom(&one.mark)).collect();
    let mut silent: Vec<std::ops::Range<usize>> = atoms.iter().map(|one| one.at.clone()).collect();
    silent.extend(walls(spans, text));
    let mut items: Vec<(usize, Option<&Span>, std::ops::Range<usize>)> = atoms
        .iter()
        .map(|one| (one.at.start, Some(*one), one.at.clone()))
        .collect();
    let silent = Nearby::merged(silent);
    for span in spans.iter().filter(|one| one.mark == Mark::Text) {
        for piece in outside(span.at.clone(), silent.near(&span.at)) {
            items.push((piece.start, None, piece));
        }
    }
    items.sort_by_key(|(at, ..)| *at);
    let kept = paired(spans, text);
    debug_assert!(spans.is_sorted_by_key(|one| one.at.start));
    let containers: Vec<&Span> = spans.iter().filter(|one| holds(&one.mark)).collect();
    // Walked once beside the items, keeping only the marks still open, as the page does.
    let (mut next, mut open) = (0, Vec::<&Span>::new());
    let mut out = Vec::new();
    for (at, one, piece) in items {
        while next < containers.len() && containers[next].at.start <= at {
            open.push(containers[next]);
            next += 1;
        }
        open.retain(|span| at < span.at.end);
        let marks: Vec<Value> = open.iter().filter_map(|span| marked(&span.mark)).collect();
        let said = &text[piece];
        let Some(span) = one else {
            out.push(json!({ "type": "text", "text": decoded(said), "marks": marks }));
            continue;
        };
        let (words, code) = match &span.mark {
            Mark::Code { celled } => (code_words(said, *celled), true),
            Mark::Break => {
                out.push(json!({ "type": "hardBreak" }));
                continue;
            }
            Mark::Image { src } => {
                out.push(json!({
                    "type": "image",
                    "attrs": { "src": src, "alt": alt(span, spans, text) },
                }));
                continue;
            }
            Mark::Ref { name } => (name.clone(), false),
            Mark::NoteRef { label } => (format!("[{label}]"), false),
            Mark::Html if kept.contains(&at) => {
                if said.to_ascii_lowercase().starts_with("<br") {
                    out.push(json!({ "type": "hardBreak" }));
                }
                continue;
            }
            Mark::Html if said.starts_with("<!--") => continue,
            Mark::Icon { .. } => continue,
            _ => (said.to_string(), false),
        };
        if words.is_empty() {
            continue;
        }
        let mut marks = marks;
        if code {
            marks.push(json!({ "type": "code" }));
        }
        out.push(json!({ "type": "text", "text": words, "marks": marks }));
    }
    out
}

// An entity reaches the sheet as its own piece of source; the window decodes it, paper must too.
fn decoded(said: &str) -> String {
    let Some(inner) = said
        .strip_prefix('&')
        .and_then(|rest| rest.strip_suffix(';'))
    else {
        return said.to_string();
    };
    let number = match inner.strip_prefix('#') {
        Some(hex) if hex.starts_with(['x', 'X']) => u32::from_str_radix(&hex[1..], 16).ok(),
        Some(digits) => digits.parse().ok(),
        None => None,
    };
    if let Some(one) = number.and_then(char::from_u32) {
        return one.to_string();
    }
    match inner {
        "amp" => "&",
        "lt" => "<",
        "gt" => ">",
        "quot" => "\"",
        "apos" => "'",
        "nbsp" => "\u{a0}",
        "copy" => "©",
        "reg" => "®",
        "trade" => "™",
        "mdash" => "—",
        "ndash" => "–",
        "hellip" => "…",
        "laquo" => "«",
        "raquo" => "»",
        "middot" => "·",
        "deg" => "°",
        "euro" => "€",
        _ => said,
    }
    .to_string()
}

const UNSAID: [&str; 2] = ["script", "style"];
const BREAKS: [&str; 19] = [
    "br",
    "p",
    "div",
    "li",
    "tr",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "blockquote",
    "hr",
    "ul",
    "ol",
    "table",
    "pre",
    "summary",
    "details",
];
const APART: [&str; 2] = ["td", "th"];

// The words of written html, a line for each of its breaks, with no tag, comment or script left in them.
fn html_words(html: &str) -> Vec<String> {
    let mut out = String::new();
    let mut rest = html;
    while let Some(at) = rest.find('<') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        if let Some(after) = rest.strip_prefix("<!--") {
            rest = after.find("-->").map_or("", |end| &after[end + 3..]);
            continue;
        }
        let opens_tag = rest[1..]
            .chars()
            .next()
            .is_some_and(|one| one.is_ascii_alphabetic() || one == '/' || one == '!');
        let end = rest.find('>').filter(|_| opens_tag);
        let Some(end) = end else {
            out.push('<');
            rest = &rest[1..];
            continue;
        };
        let shuts = rest[1..].starts_with('/');
        let tag = rest[1..end].trim_start_matches('/').trim();
        let name: String = tag
            .chars()
            .take_while(char::is_ascii_alphanumeric)
            .collect::<String>()
            .to_ascii_lowercase();
        rest = &rest[end + 1..];
        if UNSAID.contains(&name.as_str()) && !shuts && !tag.ends_with('/') {
            let shut = format!("</{name}");
            rest = rest
                .to_ascii_lowercase()
                .find(&shut)
                .and_then(|from| {
                    rest[from..]
                        .find('>')
                        .map(|close| &rest[from + close + 1..])
                })
                .unwrap_or("");
        } else if BREAKS.contains(&name.as_str()) {
            out.push('\n');
        } else if APART.contains(&name.as_str()) {
            out.push(' ');
        }
    }
    out.push_str(rest);
    out.lines()
        .map(|line| {
            entities(line)
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
        })
        .filter(|line| !line.is_empty())
        .collect()
}

fn entities(line: &str) -> String {
    let mut out = String::new();
    let mut rest = line;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        match rest.find(';').filter(|end| *end <= 10) {
            Some(end) => {
                out.push_str(&decoded(&rest[..=end]));
                rest = &rest[end + 1..];
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}
