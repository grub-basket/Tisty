use htmd::HtmlToMarkdown;
use htmd::node::{Node, NodeType};
use std::borrow::Cow;
use std::collections::HashSet;

use super::pasted::kids;

struct Item {
    level: usize,
    number: Option<u32>,
    body: String,
    opening: Option<String>,
}

/// What Word drew before a paragraph: a bullet, a plain number, or words a list cannot say.
enum Marker {
    Bullet,
    Number(u32),
    Words(String),
}

/// Word and Google Docs write a nested list their own way; the list they were is said again.
pub(super) fn listed(html: &str) -> Cow<'_, str> {
    let unheaded = super::noise::unheaded(html);
    let html_now = unheaded.as_deref().unwrap_or(html);
    let worded = worded(html_now);
    let now = worded.as_deref().unwrap_or(html_now);
    match (docs(now), worded, unheaded) {
        (Some(one), _, _) | (None, Some(one), _) | (None, None, Some(one)) => Cow::Owned(one),
        (None, None, None) => Cow::Borrowed(html),
    }
}

fn worded(html: &str) -> Option<String> {
    let low = html.to_ascii_lowercase();
    if !low.contains("mso-list:l") {
        return None;
    }
    let mut out = String::with_capacity(html.len());
    let mut run: Vec<Item> = Vec::new();
    let mut base = 0;
    let mut copied = 0;
    let mut seek = 0;
    while let Some(found) = paragraph(&low, seek) {
        let Some(opened) = low[found..].find('>').map(|at| found + at + 1) else {
            break;
        };
        let Some(level) = level_of(&low[found..opened]) else {
            seek = opened;
            continue;
        };
        let Some(shut) = low[opened..].find("</p>").map(|at| opened + at) else {
            break;
        };
        let between = &html[copied..found];
        let (marker, body) = unmarked(&html[opened..shut]);
        let number = match marker_of(&marker) {
            Marker::Bullet => None,
            Marker::Number(one) => Some(one),
            Marker::Words(said) => {
                let depth = level.saturating_sub(base).max(1);
                let under = |last: &&mut Item| level > 1 && last.level < depth && quiet(between);
                if let Some(last) = run.last_mut().filter(under) {
                    last.body.push_str(&format!("<p>{said} {body}</p>"));
                    copied = shut + "</p>".len();
                    seek = copied;
                    continue;
                }
                if !run.is_empty() {
                    out.push_str(&nested(&run));
                    run.clear();
                }
                out.push_str(between);
                out.push_str(&format!("<p>{said} {body}</p>"));
                copied = shut + "</p>".len();
                seek = copied;
                continue;
            }
        };
        if !run.is_empty() && !quiet(between) {
            out.push_str(&nested(&run));
            run.clear();
        }
        if run.is_empty() {
            out.push_str(between);
            base = level - 1;
        }
        // A list picked up below its first level, as after a paragraph, starts at the top rather than under empty items.
        run.push(Item {
            level: level.saturating_sub(base).max(1),
            number,
            body,
            opening: None,
        });
        copied = shut + "</p>".len();
        seek = copied;
    }
    if !run.is_empty() {
        out.push_str(&nested(&run));
    }
    out.push_str(&html[copied..]);
    Some(out)
}

fn paragraph(low: &str, from: usize) -> Option<usize> {
    let mut at = from;
    loop {
        let found = at + low[at..].find("<p")?;
        let next = low.as_bytes().get(found + 2);
        if next.is_some_and(|one| *one == b'>' || one.is_ascii_whitespace()) {
            return Some(found);
        }
        at = found + 2;
    }
}

// `mso-list:l0 level2 lfo1` puts a paragraph second deep in list 0; `mso-list:Ignore` marks the bullet itself.
fn level_of(tag: &str) -> Option<usize> {
    let rest = &tag[tag.find("mso-list:")? + "mso-list:".len()..];
    let rest = rest.trim_start();
    if !rest.starts_with('l') || rest.starts_with("lfo") {
        return None;
    }
    let rest = &rest[..rest.find([';', '\'', '"', '>']).unwrap_or(rest.len())];
    let after = &rest[rest.find("level")? + "level".len()..];
    let digits: String = after.chars().take_while(char::is_ascii_digit).collect();
    digits.parse::<usize>().ok().map(|one| one.clamp(1, 9))
}

fn quiet(between: &str) -> bool {
    let mut rest = between;
    while let Some(open) = rest.find("<!") {
        if !rest[..open].trim().is_empty() {
            return false;
        }
        match rest[open..].find('>') {
            Some(shut) => rest = &rest[open + shut + 1..],
            None => return false,
        }
    }
    rest.trim().is_empty()
}

fn unmarked(inner: &str) -> (String, String) {
    let low = inner.to_ascii_lowercase();
    let mut marker = String::new();
    let mut body = inner.to_string();
    if let Some(ignored) = low.find("mso-list:ignore")
        && let Some(start) = low[..ignored].rfind("<span")
        && let Some(opened) = low[start..].find('>').map(|at| start + at + 1)
        && let Some(ends) = super::html::closing(&low[start..opened], &low[opened..])
    {
        marker = bare(&inner[opened..opened + ends]);
        body = format!("{}{}", &inner[..start], &inner[opened + ends..]);
    }
    for said in ["<![if !supportLists]>", "<![endif]>"] {
        body = body.replace(said, "");
    }
    (marker, body)
}

fn bare(fragment: &str) -> String {
    let mut out = String::new();
    let mut inside = false;
    for one in fragment.chars() {
        match one {
            '<' => inside = true,
            '>' => inside = false,
            _ if !inside => out.push(one),
            _ => {}
        }
    }
    out.replace("&nbsp;", " ")
        .replace('\u{a0}', " ")
        .trim()
        .to_string()
}

// Markdown counts only `1.` or `1)`; a bullet is a symbol, or Word's `o` set in a symbol font. `1.1.`, `a)` or `Artículo 2.` stay words.
fn marker_of(marker: &str) -> Marker {
    let said = marker.trim();
    let digits = said.trim_end_matches(['.', ')']);
    if said.len() == digits.len() + 1
        && !digits.is_empty()
        && digits.len() <= 9
        && digits.chars().all(|one| one.is_ascii_digit())
    {
        return digits
            .parse()
            .map_or(Marker::Words(said.to_string()), Marker::Number);
    }
    let symbol = said.chars().count() == 1 && !said.chars().all(char::is_alphanumeric);
    match symbol || said == "o" || said.is_empty() {
        true => Marker::Bullet,
        false => Marker::Words(said.to_string()),
    }
}

// A numbered list opens on the number Word gave its first item, so one cut by a paragraph goes on counting.
fn opened(item: &Item) -> String {
    match item.number {
        Some(start) if start != 1 => format!("<ol start=\"{start}\">"),
        Some(_) => "<ol>".to_string(),
        None => "<ul>".to_string(),
    }
}

// Every list kept open holds one item still open, so a deeper list always lands inside an item.
fn nested(run: &[Item]) -> String {
    let mut out = String::new();
    let mut open: Vec<&str> = Vec::new();
    for (at, item) in run.iter().enumerate() {
        let kind = if item.number.is_some() { "ol" } else { "ul" };
        while open.len() > item.level {
            out.push_str(&format!("</li></{}>", open.pop().unwrap_or("ul")));
        }
        if open.len() == item.level {
            match open.last() {
                Some(was) if *was != kind => {
                    out.push_str(&format!("</li></{was}>{}", opened(item)));
                    open.pop();
                    open.push(kind);
                }
                _ => out.push_str("</li>"),
            }
        }
        while open.len() < item.level {
            let last = open.len() + 1 == item.level;
            out.push_str(&if last {
                opened(item)
            } else {
                format!("<{kind}>")
            });
            open.push(kind);
            if open.len() < item.level {
                out.push_str("<li>");
            }
        }
        out.push_str(item.opening.as_deref().unwrap_or("<li>"));
        // Only a list counting from 1 may follow an item's words on the next line; a later count needs its own paragraph.
        let counted_on = run
            .get(at + 1)
            .is_some_and(|next| next.level > item.level && next.number.is_some_and(|one| one != 1));
        match counted_on {
            true => out.push_str(&format!("<p>{}</p>", item.body)),
            false => out.push_str(&item.body),
        }
    }
    while let Some(kind) = open.pop() {
        out.push_str(&format!("</li></{kind}>"));
    }
    out
}

const LEVELS_AT_MOST: usize = 9;

const NESTED_AT_MOST: usize = 256;

// Google Docs hangs a deeper list beside the item it belongs to, or says the depth in `aria-level` or a margin.
fn docs(html: &str) -> Option<String> {
    let low = html
        .to_ascii_lowercase()
        .replace([' ', '\t', '\n', '\r'], "");
    let hinted = [
        "aria-level",
        "margin-left",
        "</li><ul",
        "</li><ol",
        "</ul><li",
        "</ol><li",
    ]
    .iter()
    .any(|one| low.contains(one));
    if !hinted || (!low.contains("<ul") && !low.contains("<ol")) {
        return None;
    }
    let tree = HtmlToMarkdown::new().html_to_tree(html).ok()?;
    let root = tree.root();
    if deeper_than(&root, NESTED_AT_MOST) {
        return None;
    }
    let mut runs: Vec<Vec<Node>> = Vec::new();
    let mut holding = HashSet::new();
    found(&root, &mut Vec::new(), &mut runs, &mut holding);
    if runs.is_empty() {
        return None;
    }
    let mut out = String::with_capacity(html.len());
    said(&root, &mut Vec::new(), &runs, &holding, &mut out);
    Some(out)
}

fn deeper_than(node: &Node, most: usize) -> bool {
    kids(node).any(|child| most == 0 || deeper_than(&child, most - 1))
}

fn listing(node: &Node) -> bool {
    matches!(node.tag_name(), Some("ul" | "ol"))
}

fn blank(node: &Node) -> bool {
    match node.node_type() {
        NodeType::Text => node.text().is_none_or(|said| said.trim().is_empty()),
        NodeType::Comment => true,
        _ => false,
    }
}

// htmd's `Node` cannot key a set, so `holding` keys the nodes above a run by their child positions.
fn found<'a>(
    node: &Node<'a>,
    path: &mut Vec<usize>,
    runs: &mut Vec<Vec<Node<'a>>>,
    holding: &mut HashSet<Vec<usize>>,
) {
    let children: Vec<Node<'a>> = kids(node).collect();
    let mut at = 0;
    while at < children.len() {
        let child = &children[at];
        if !listing(child) {
            path.push(at);
            found(child, path, runs, holding);
            path.pop();
            at += 1;
            continue;
        }
        let mut run = vec![child.clone()];
        let mut next = at + 1;
        loop {
            let look = (next..children.len())
                .find(|one| !blank(&children[*one]))
                .unwrap_or(children.len());
            match children.get(look).filter(|one| listing(one)) {
                Some(one) => {
                    run.push(one.clone());
                    next = look + 1;
                }
                None => break,
            }
        }
        // A deeper list hangs from the item before it, so only a run that opens at its shallowest margin steps.
        let stepped = run.iter().any(|one| margin(one) != margin(&run[0]))
            && run.iter().all(|one| margin(one) >= margin(&run[0]));
        if !stepped {
            run.truncate(1);
            next = at + 1;
        }
        if stepped || askew(&run[0]) {
            if !holding.contains(path.as_slice()) {
                holding.extend((0..=path.len()).map(|end| path[..end].to_vec()));
            }
            runs.push(run);
        } else {
            path.push(at);
            found(child, path, runs, holding);
            path.pop();
        }
        at = next;
    }
}

fn askew(list: &Node) -> bool {
    kids(list).any(|child| match child.tag_name() {
        Some("ul" | "ol") => true,
        Some("li") => child.attr("aria-level").is_some(),
        _ => false,
    })
}

fn margin(list: &Node) -> i64 {
    let Some(style) = list.attr("style") else {
        return 0;
    };
    let flat = style
        .to_ascii_lowercase()
        .replace([' ', '\t', '\n', '\r'], "");
    let Some(rest) = flat
        .split(';')
        .find_map(|one| one.strip_prefix("margin-left:"))
    else {
        return 0;
    };
    let number: String = rest
        .chars()
        .take_while(|one| one.is_ascii_digit() || *one == '.')
        .collect();
    let value = number.parse::<f64>().unwrap_or(0.0);
    let points = match &rest[number.len()..] {
        "px" => value * 0.75,
        "em" | "rem" => value * 12.0,
        "in" => value * 72.0,
        "cm" => value * 28.35,
        _ => value,
    };
    points.round() as i64
}

fn itemized(run: &[Node]) -> Vec<Item> {
    let mut margins: Vec<i64> = run.iter().map(margin).collect();
    margins.sort_unstable();
    margins.dedup();
    let mut items = Vec::new();
    let mut counted = [0u32; LEVELS_AT_MOST + 1];
    for list in run {
        let step = margins
            .iter()
            .position(|one| *one == margin(list))
            .unwrap_or(0);
        gathered(list, 1 + step, &mut items, &mut counted);
    }
    items
}

fn gathered(list: &Node, depth: usize, items: &mut Vec<Item>, counted: &mut [u32]) {
    let ordered = list.tag_name() == Some("ol");
    let mut start = list
        .attr("start")
        .and_then(|said| said.trim().parse::<u32>().ok());
    for child in kids(list) {
        match child.tag_name() {
            Some("li") => {
                let level = child
                    .attr("aria-level")
                    .and_then(|said| said.trim().parse::<usize>().ok())
                    .unwrap_or(depth)
                    .clamp(1, LEVELS_AT_MOST);
                let number = ordered.then(|| {
                    counted[level] = match start.take() {
                        Some(from) => from,
                        None => counted[level].saturating_add(1),
                    };
                    counted[level]
                });
                for deeper in counted.iter_mut().skip(level + 1) {
                    *deeper = 0;
                }
                items.push(Item {
                    level,
                    number,
                    body: worded_item(&child),
                    opening: child.opening_tag(),
                });
            }
            Some("ul" | "ol") => gathered(&child, depth + 1, items, counted),
            _ => {}
        }
    }
}

// Docs sets each item's words in a paragraph of their own, which would leave a blank line between items.
fn worded_item(item: &Node) -> String {
    let elements: Vec<Node> = kids(item).filter(|one| one.tag_name().is_some()).collect();
    let alone = elements.len() == 1
        && elements[0].tag_name() == Some("p")
        && kids(item).all(|one| one.tag_name().is_some() || blank(&one));
    match alone {
        true => inner_html(&elements[0]),
        false => inner_html(item),
    }
}

fn inner_html(node: &Node) -> String {
    kids(node).map(|one| one.html()).collect()
}

fn said(
    node: &Node,
    path: &mut Vec<usize>,
    runs: &[Vec<Node>],
    holding: &HashSet<Vec<usize>>,
    out: &mut String,
) {
    match node.node_type() {
        NodeType::Document => said_within(node, path, runs, holding, out),
        NodeType::Element if holding.contains(path.as_slice()) => {
            out.push_str(&node.opening_tag().unwrap_or_default());
            said_within(node, path, runs, holding, out);
            out.push_str(&node.closing_tag().unwrap_or_default());
        }
        _ => out.push_str(&node.html()),
    }
}

fn said_within(
    node: &Node,
    path: &mut Vec<usize>,
    runs: &[Vec<Node>],
    holding: &HashSet<Vec<usize>>,
    out: &mut String,
) {
    let children: Vec<Node> = kids(node).collect();
    let mut at = 0;
    while at < children.len() {
        let child = &children[at];
        match runs.iter().find(|run| run[0] == *child) {
            Some(run) => {
                out.push_str(&nested(&itemized(run)));
                let last = run.last().unwrap_or(child);
                at = children
                    .iter()
                    .position(|one| one == last)
                    .map_or(at + 1, |one| one + 1);
            }
            None => {
                path.push(at);
                said(child, path, runs, holding, out);
                path.pop();
                at += 1;
            }
        }
    }
}
