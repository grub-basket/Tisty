//! HTML written into a Markdown file goes through the converter a paste goes through; a link that runs a script keeps its words.

use std::ops::Range;

use tisty_markdown::{Block, Kind, Mark};

type Edits = Vec<(Range<usize>, String)>;

const SAID: &str = "HTML that markdown can say";
const UNSAID: &str = "HTML with nothing markdown can say";

/// Each block of HTML said by `from_html`, and a `<details>` the reader already folded written as the language folds.
pub(super) fn converted(body: &str, said: &mut Vec<&'static str>) -> String {
    let doc = tisty_markdown::read_with_maths(body);
    let mut edits = Edits::new();
    gathered(doc.blocks(), body, &mut edits);
    for (at, one) in &edits {
        let plain = flat(one) == flat(&words(&body[at.clone()]));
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
    for (at, said) in edits {
        out.replace_range(at, &said);
    }
    out
}

fn gathered(blocks: &[Block], text: &str, edits: &mut Edits) {
    let mut at = 0;
    while at < blocks.len() {
        let block = &blocks[at];
        match &block.kind {
            Kind::Html => {
                let (whole, took) = joined(blocks, at, text);
                if let Some(said) = said_in_markdown(text, whole.clone()) {
                    edits.push((whole, said));
                }
                at += took;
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

// A blank line ends a block of HTML before its element shuts; the blocks up to its closing tag are one.
fn joined(blocks: &[Block], at: usize, text: &str) -> (Range<usize>, usize) {
    let first = blocks[at].at.clone();
    let lone = (first.clone(), 1);
    let raw = &text[first.clone()];
    let Some(open) = raw.find('<') else {
        return lone;
    };
    let Some(shut) = raw[open..].find('>').map(|one| open + one + 1) else {
        return lone;
    };
    let tag = &raw[open..shut];
    let name: String = tag[1..]
        .chars()
        .take_while(char::is_ascii_alphanumeric)
        .collect::<String>()
        .to_ascii_lowercase();
    if tag.starts_with("</")
        || tag.starts_with("<!")
        || tag.ends_with("/>")
        || EMPTY.contains(&name.as_str())
        || super::html::closing(tag, &raw[shut..]).is_some()
    {
        return lone;
    }
    let from = first.start + shut;
    for (far, next) in blocks.iter().enumerate().skip(at + 1) {
        if next.kind != Kind::Html {
            break;
        }
        if super::html::closing(tag, &text[from..next.at.end]).is_some() {
            return (first.start..next.at.end, far - at + 1);
        }
    }
    lone
}

const EMPTY: [&str; 13] = [
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "source", "track",
    "wbr",
];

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
