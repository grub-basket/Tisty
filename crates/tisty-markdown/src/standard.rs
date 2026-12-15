use std::cmp::Reverse;
use std::ops::Range;

use crate::{Block, Callout, Column, Kind, Mark, refs, values};

/// Where a link to another document lands outside Tisty; nothing found leaves the words alone.
pub enum Toward<'a> {
    Doc(&'a str),
    Ref(&'a str),
}

type Edits = Vec<(Range<usize>, String)>;

/// The Tisty language as GitHub and CommonMark read it, with the tags any reader passes over for the rest.
pub fn to_standard(text: &str, toward: &dyn Fn(Toward) -> Option<String>) -> String {
    let doc = crate::reading::read(text);
    let mut edits = Vec::new();
    for block in doc.blocks() {
        outward(block, text, toward, &mut edits);
    }
    edits.sort_by_key(|(at, _)| (Reverse(at.start), Reverse(at.end)));
    let mut out = text.to_string();
    for (at, said) in edits {
        out.replace_range(at, &said);
    }
    fronted(text, &out)
}

fn outward(
    block: &Block,
    text: &str,
    toward: &dyn Fn(Toward) -> Option<String>,
    edits: &mut Edits,
) {
    // A block followed by more words carries its line end, and the fence that closes it sits before.
    let said = text[block.at.clone()].trim_end_matches(['\r', '\n']);
    let start = block.at.start;
    match &block.kind {
        Kind::Callout(kind) if said.starts_with(":::") => quoted(said, start, *kind, edits),
        Kind::Details { summary, .. } if said.starts_with(":::") => {
            let first = said.find('\n').unwrap_or(said.len());
            let last = said.rfind('\n').map_or(said.len(), |at| at + 1);
            edits.push((
                start..start + first,
                format!("<details>\n<summary>{}</summary>", escaped(summary)),
            ));
            edits.push((start + last..start + said.len(), "</details>".to_string()));
        }
        Kind::Callout(Callout::Idea) => idea_out(said, start, edits),
        Kind::Callout(_) => headed(said, start, edits),
        // Tisty draws `mmd` too; GitHub and GitLab draw only a fence that says `mermaid`.
        Kind::Code {
            tongue: Some(tongue),
            ..
        } if tongue == "mmd" => {
            let line = &said[..said.find('\n').unwrap_or(said.len())];
            let fence = line.len() - line.trim_start_matches([' ', '`', '~']).len();
            // The word itself, never three letters inside a title written beside it.
            let word = line[fence..]
                .match_indices("mmd")
                .map(|(at, _)| fence + at)
                .find(|&at| {
                    let before = line[..at].chars().next_back();
                    let after = line[at + 3..].chars().next();
                    before.is_none_or(|one| one.is_whitespace() || one == '`' || one == '~')
                        && after.is_none_or(char::is_whitespace)
                });
            if let Some(at) = word {
                edits.push((start + at..start + at + 3, "mermaid".to_string()));
            }
        }
        Kind::Table { columns } => typed_out(block, columns, said, text, edits),
        Kind::Paragraph | Kind::Heading(_) => spaced_out(block, text, edits),
        _ => {}
    }
    let bracketed = bracketed_breaks(block, text);
    for span in &block.spans {
        spanned(span, (text, block.at.start, &bracketed), toward, edits);
    }
    for inner in &block.inner {
        outward(inner, text, toward, edits);
    }
}

// Tisty draws a run of spaces inside words as typed, and GitHub would draw one, so the spaces after the first go as `&nbsp;`.
fn spaced_out(block: &Block, text: &str, edits: &mut Edits) {
    let held = |at: usize| {
        block.spans.iter().any(|one| {
            one.at.contains(&at)
                && !matches!(
                    one.mark,
                    Mark::Text
                        | Mark::Emphasis
                        | Mark::Strong
                        | Mark::Strike
                        | Mark::Underline
                        | Mark::Pen { .. }
                )
        })
    };
    let bytes = text.as_bytes();
    let mut at = block.at.start;
    while at < block.at.end {
        if bytes[at] != b' ' {
            at += 1;
            continue;
        }
        let mut end = at;
        while end < block.at.end && bytes[end] == b' ' {
            end += 1;
        }
        let before = text[..at].chars().next_back();
        let after = text[end..block.at.end].chars().next();
        let inside = before.is_some_and(|one| !matches!(one, '\n' | '#'))
            && after.is_some_and(|one| !matches!(one, '\r' | '\n'));
        if end - at > 1 && at > block.at.start && inside && !held(at) && !shutting(block, text, end)
        {
            edits.push((at + 1..end, "&nbsp;".repeat(end - at - 1)));
        }
        at = end;
    }
}

// The spaces before the hashes that close a heading, `## Title ##`, belong to the hashes and never show.
fn shutting(block: &Block, text: &str, at: usize) -> bool {
    let rest = &text[at..block.at.end];
    let rest = rest[..rest.find('\n').unwrap_or(rest.len())].trim_end();
    matches!(block.kind, Kind::Heading(_))
        && text[block.at.clone()].trim_start().starts_with('#')
        && !rest.is_empty()
        && rest.bytes().all(|one| one == b'#')
}

fn spanned(
    span: &crate::Span,
    (text, from, bracketed): (&str, usize, &[usize]),
    toward: &dyn Fn(Toward) -> Option<String>,
    edits: &mut Edits,
) {
    let said = &text[span.at.clone()];
    let (start, end) = (span.at.start, span.at.end);
    match &span.mark {
        Mark::Underline if said.starts_with("++") => {
            edits.push((start..start + 2, "<ins>".to_string()));
            edits.push((end - 2..end, "</ins>".to_string()));
        }
        Mark::Pen { color } if said.starts_with("==") => {
            let Some(shut) = said.rfind("==") else {
                return;
            };
            let open = match color {
                Some(color) => format!("<mark data-pen=\"{color}\">"),
                None => "<mark>".to_string(),
            };
            edits.push((start..start + 2, open));
            edits.push((start + shut..end, "</mark>".to_string()));
        }
        Mark::Icon { name, hue } if said.starts_with("::") => {
            let tint = hue
                .as_deref()
                .map(|hue| format!(" data-hue=\"{hue}\""))
                .unwrap_or_default();
            edits.push((
                span.at.clone(),
                format!("<span data-ico=\"{name}\"{tint}>:{name}:</span>"),
            ));
        }
        Mark::Emoji { glyph } => edits.push((span.at.clone(), glyph.clone())),
        // A single line break is a break in Tisty, and CommonMark would join the two lines.
        Mark::Break if !said.starts_with(['\\', ' ']) => {
            let inside = bracketed.binary_search(&start).is_ok();
            edits.push((start..start, broken(text, from, start, inside).into()));
        }
        Mark::Ref { name } if said.starts_with("[[") => {
            let words = match toward(Toward::Ref(name)) {
                Some(at) => format!("[{name}](<{at}>)"),
                None => name.clone(),
            };
            edits.push((span.at.clone(), words));
        }
        Mark::Link { to } | Mark::Image { src: to } => {
            if let Some((file, heading)) = refs::doc_aimed(to) {
                let at = toward(Toward::Doc(file)).map(|at| match heading {
                    Some(one) => format!("{at}#{one}"),
                    None => at,
                });
                carded(span, said, at, edits);
            } else if to.starts_with(refs::TASK) {
                carded(span, said, None, edits);
            }
        }
        _ => {}
    }
}

// A backslash is a character too: where it would open a mark, end a table row, fill a list item or join a link's label, two spaces break the line instead.
fn broken(text: &str, from: usize, at: usize, bracketed: bool) -> &'static str {
    let line = &text[text[..at].rfind('\n').map_or(0, |one| one + 1).max(from)..at];
    if line.ends_with(' ') {
        " "
    } else if line.trim_end().ends_with('|') || opens_a_run(line.trim_end()) || bracketed {
        "  "
    } else {
        "\\"
    }
}

fn opens_a_run(line: &str) -> bool {
    let Some(mark) = line
        .chars()
        .next_back()
        .filter(|one| matches!(one, '*' | '_' | '~'))
    else {
        return false;
    };
    line.trim_end_matches(mark)
        .chars()
        .next_back()
        .is_none_or(|one| !one.is_alphanumeric())
}

// The breaks inside a `[` not yet shut, found in one walk over the block.
fn bracketed_breaks(block: &Block, text: &str) -> Vec<usize> {
    let mut breaks = block
        .spans
        .iter()
        .filter(|one| one.mark == Mark::Break)
        .map(|one| one.at.start)
        .peekable();
    let bytes = text.as_bytes();
    let (mut depth, mut at, mut inside) = (0usize, block.at.start, Vec::new());
    while let Some(&next) = breaks.peek() {
        if at >= next || at >= block.at.end {
            if depth > 0 {
                inside.push(next);
            }
            breaks.next();
            continue;
        }
        match bytes[at] {
            b'\\' => at += 1,
            b'[' => depth += 1,
            b']' => depth = depth.saturating_sub(1),
            _ => {}
        }
        at += 1;
    }
    inside
}

// Only the brackets and the target change, so whatever is marked inside the words keeps its own edits.
fn carded(span: &crate::Span, said: &str, at: Option<String>, edits: &mut Edits) {
    let (start, end) = (span.at.start, span.at.end);
    let Some(close) = said.rfind("](") else {
        return;
    };
    let pictured = usize::from(said.starts_with('!'));
    match at {
        Some(at) => {
            edits.push((start..start + pictured, String::new()));
            edits.push((start + close + 2..end - 1, format!("<{at}>")));
        }
        None => {
            edits.push((start..start + pictured + 1, String::new()));
            edits.push((start + close..end, String::new()));
        }
    }
}

fn quoted(said: &str, start: usize, kind: Callout, edits: &mut Edits) {
    let first = said.find('\n').unwrap_or(said.len());
    let last = said.rfind('\n').unwrap_or(said.len());
    let name = match kind {
        Callout::Note => "NOTE",
        Callout::Tip => "TIP",
        Callout::Important => "IMPORTANT",
        Callout::Warning => "WARNING",
        Callout::Caution => "CAUTION",
        Callout::Idea => "NOTE",
    };
    edits.push((start..start + first, format!("> [!{name}]")));
    for (at, _) in said.match_indices('\n').filter(|(at, _)| *at < last) {
        let line = at + 1;
        let blank = said[line..].starts_with('\n');
        edits.push((
            start + line..start + line,
            if blank { ">" } else { "> " }.into(),
        ));
    }
    edits.push((start + last..start + said.len(), String::new()));
}

// No other reader knows a sticky note, so it leaves as a note, and its date, hue and side stay behind.
fn idea_out(said: &str, start: usize, edits: &mut Edits) {
    let line = said.split('\n').next().unwrap_or_default();
    let line = line.strip_suffix('\r').unwrap_or(line);
    let Some(open) = line.find("[!") else {
        return;
    };
    let Some(shut) = line[open..].find(']').map(|at| open + at + 1) else {
        return;
    };
    if crate::idea_parts(&line[shut..]).says_any() {
        edits.push((start + open..start + line.len(), "[!NOTE]".into()));
        return;
    }
    edits.push((start + open..start + shut, "[!NOTE]".into()));
    headed(said, start, edits);
}

// GitHub reads a callout only when its marker stands alone, so the words after it go to the next line.
fn headed(said: &str, start: usize, edits: &mut Edits) {
    let line = said.split('\n').next().unwrap_or_default();
    let Some(open) = line.find("[!") else {
        return;
    };
    let Some(shut) = line[open..].find(']').map(|at| open + at + 1) else {
        return;
    };
    let rest = &line[shut..];
    let words = rest.trim_start();
    if words.trim().is_empty() {
        return;
    }
    let gap = rest.len() - words.len();
    edits.push((start + shut..start + shut + gap, "\n> ".into()));
}

// Outside Tisty a column's type is words nobody reads, so it goes, and its values read as Tisty shows them.
fn typed_out(block: &Block, columns: &[Column], said: &str, text: &str, edits: &mut Edits) {
    for at in columns.iter().filter_map(|one| one.unread.clone()) {
        edits.push((at, String::new()));
    }
    if columns.iter().all(|one| one.typed.is_none()) {
        return;
    }
    for at in columns.iter().filter_map(|one| one.typed.clone()) {
        edits.push((at, String::new()));
    }
    let read = values::read(columns, block, text);
    for (row_at, row) in block.inner.iter().skip(1).enumerate() {
        for (at, cell) in row.inner.iter().enumerate() {
            let shown = read.at(row_at, at).and_then(|one| one.shown.as_ref());
            if let (Some(shown), Some(spread)) = (shown, values::spread(cell)) {
                edits.push((spread, shown.replace('|', r"\|")));
            }
        }
    }
    if let Some(foot) = &read.foot {
        let end = block.at.start + said.len();
        let last = &said[said.rfind('\n').map_or(0, |at| at + 1)..];
        let quote = &last[..last.len() - last.trim_start_matches(['>', ' ']).len()];
        let row: String = foot
            .iter()
            .map(|one| format!(" {} |", one.replace('|', r"\|")))
            .collect();
        let broken = if said.contains("\r\n") { "\r\n" } else { "\n" };
        edits.push((end..end, format!("{broken}{quote}|{row}")));
    }
}

fn escaped(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

// A document's tags are its front matter's and its hashtags together, and a reader outside sees them in one place.
fn fronted(text: &str, out: &str) -> String {
    let tags = crate::tags::tags_in(text);
    if tags.is_empty() {
        return out.to_string();
    }
    let listed = format!("tags: [{}]", tags.join(", "));
    let Some(at) = crate::front::span(out) else {
        return format!("---\n{listed}\n---\n\n{out}");
    };
    let block = &out[at.clone()];
    let mut kept: Vec<&str> = Vec::new();
    let mut tagging = false;
    let lines: Vec<&str> = block.lines().collect();
    let shut = lines.len().saturating_sub(1);
    for (n, line) in lines.iter().enumerate() {
        if n == shut {
            break;
        }
        let key = line.split_once(':').map(|(key, _)| key.trim());
        if !line.starts_with([' ', '\t', '-']) {
            tagging = key.is_some_and(crate::front::tagging);
        }
        if !tagging {
            kept.push(line);
        }
    }
    kept.push(&listed);
    kept.push(lines.get(shut).copied().unwrap_or("---"));
    let ending = if block.ends_with('\n') { "\n" } else { "" };
    format!(
        "{}{}{ending}{}",
        &out[..at.start],
        kept.join("\n"),
        &out[at.end..]
    )
}
