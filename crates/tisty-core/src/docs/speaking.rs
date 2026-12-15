//! Whether a body is said in Tisty's own words, and what in it is not.

use super::*;

/// What the widgets of a body hold that a widget cannot, said as the contract says it.
pub fn widgets_hold(body: &str) -> std::result::Result<(), String> {
    let doc = tisty_markdown::read(body);
    let wrong: Vec<String> = doc
        .blocks()
        .iter()
        .filter(|block| {
            matches!(&block.kind, tisty_markdown::Kind::Code { tongue: Some(tongue), .. } if tongue == "widget")
        })
        .flat_map(|block| {
            let held: String = block.spans.iter().map(|one| &body[one.at.clone()]).collect();
            tisty_contracts::check_widget(&held)
        })
        .collect();
    if wrong.is_empty() {
        Ok(())
    } else {
        Err(wrong.join(", "))
    }
}

pub fn speaks(body: &str) -> std::result::Result<(), &'static str> {
    match said_lines(body)
        .iter()
        .find_map(|plain| worded(plain).or_else(|| markup(plain)))
    {
        Some(why) => Err(why),
        None => Ok(()),
    }
}

/// The icon names a body writes that Tisty does not draw, each once, in the order they come.
pub fn unknown_icons(body: &str) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for plain in said_lines(body) {
        for (_, name, why) in strays(&plain) {
            if why == UNKNOWN_ICON && !found.contains(&name) {
                found.push(name);
            }
        }
    }
    found
}

// The lines Tisty reads as its own words: past the front matter, outside code and comments.
fn said_lines(body: &str) -> Vec<String> {
    let body = body.trim_start_matches('\u{feff}');
    let body = &body[tisty_markdown::front::span(body).map_or(0, |at| at.end)..];
    let mut fence = Fencing::default();
    let mut aside = false;
    let mut out = Vec::new();

    for line in body.lines() {
        if fence.inside(line) {
            continue;
        }
        if !aside && (line.starts_with("    ") || line.starts_with('\t')) {
            continue;
        }
        out.push(
            commented(&outside_code_spans(line), &mut aside)
                .into_iter()
                .filter_map(|(note, part)| (!note).then_some(part))
                .collect(),
        );
    }
    out
}

const UNKNOWN_COLOUR: &str = "a colour outside the palette";
const UNKNOWN_ICON: &str = "an icon name it does not know";

fn lowered(name: &str) -> bool {
    !name.is_empty() && name.chars().all(|one| one.is_ascii_lowercase())
}

/// A pen or an icon written in the language's own words but naming what it has not got, with
/// what it reads as once mended: the plain pen, the icon without the colour, or the word alone.
pub(crate) fn strays(line: &str) -> Vec<(std::ops::Range<usize>, String, &'static str)> {
    let mut found = Vec::new();
    for (at, _) in line.match_indices("=={") {
        let rest = &line[at + 3..];
        if let Some(end) = rest.find('}')
            && lowered(&rest[..end])
            && !tisty_markdown::vocab::pen(&rest[..end])
        {
            found.push((at + 2..at + 4 + end, String::new(), UNKNOWN_COLOUR));
        }
    }
    let joined = |one: Option<char>| one.is_some_and(char::is_alphanumeric);
    for (at, _) in line.match_indices("::") {
        if joined(line[..at].chars().next_back()) || found.iter().any(|one| one.0.contains(&at)) {
            continue;
        }
        let rest = &line[at + 2..];
        let Some(end) = rest.find("::") else {
            continue;
        };
        if joined(rest[end + 2..].chars().next()) {
            continue;
        }
        let said = &rest[..end];
        let (name, hue) = said.split_once(' ').unwrap_or((said, ""));
        let shaped = !name.is_empty()
            && name
                .chars()
                .all(|one| one.is_ascii_lowercase() || one.is_ascii_digit() || one == '-');
        if !shaped || (!hue.is_empty() && !lowered(hue)) {
            continue;
        }
        let whole = at..at + 4 + end;
        let known = tisty_markdown::vocab::icon(name);
        if !known && !hue.is_empty() {
            continue;
        }
        if !known {
            found.push((whole, name.to_string(), UNKNOWN_ICON));
        } else if !hue.is_empty() && !tisty_markdown::vocab::hue(hue) {
            found.push((whole, format!("::{name}::"), UNKNOWN_COLOUR));
        }
    }
    found.sort_by_key(|one| one.0.start);
    found
}

fn worded(line: &str) -> Option<&'static str> {
    strays(line).first().map(|one| one.2)
}

fn outside_code_spans(line: &str) -> String {
    let bytes = line.as_bytes();
    let ticks = |from: usize| bytes[from..].iter().take_while(|c| **c == b'`').count();
    let mut out = String::with_capacity(line.len());
    let mut at = 0;

    while at < bytes.len() {
        if bytes[at] != b'`' {
            let one = line[at..].chars().next().unwrap_or('\0');
            out.push(one);
            at += one.len_utf8();
            continue;
        }
        let open = ticks(at);
        let mut scan = at + open;
        let mut shut = None;
        while scan < bytes.len() {
            if bytes[scan] != b'`' {
                scan += 1;
                continue;
            }
            let many = ticks(scan);
            if many == open {
                shut = Some(scan + many);
                break;
            }
            scan += many;
        }
        match shut {
            Some(end) => at = end,
            None => {
                out.push_str(&line[at..at + open]);
                at += open;
            }
        }
    }
    out
}

/// A line cut where HTML comments start and end, each piece saying whether it sits inside one;
/// `aside` carries a comment left open on to the next line.
pub(crate) fn commented<'a>(line: &'a str, aside: &mut bool) -> Vec<(bool, &'a str)> {
    let mut out = Vec::new();
    let mut rest = line;
    while !rest.is_empty() {
        let (wall, len) = if *aside { ("-->", 3) } else { ("<!--", 0) };
        let Some(at) = rest.find(wall) else {
            out.push((*aside, rest));
            break;
        };
        let cut = at + len;
        if cut > 0 {
            out.push((*aside, &rest[..cut]));
        }
        rest = &rest[cut..];
        *aside = !*aside;
    }
    out
}

/// A `<` that opens a tag, wherever it sits on the line. An autolink is markdown and comes
/// back untouched, so it is not markup, and neither is a `\<` the writer escaped into a letter.
pub(crate) fn markup(line: &str) -> Option<&'static str> {
    let bytes = line.as_bytes();
    let mut shut = 0;
    for at in 0..bytes.len() {
        if bytes[at] != b'<' {
            continue;
        }
        let slashes = bytes[..at]
            .iter()
            .rev()
            .take_while(|one| **one == b'\\')
            .count();
        if slashes % 2 == 1 {
            continue;
        }
        let rest = &line[at + 1..];
        if rest.starts_with("!--") {
            continue;
        }
        if !rest.starts_with(|c: char| c.is_ascii_alphabetic() || c == '/' || c == '!' || c == '?')
        {
            continue;
        }
        if shut <= at {
            shut = match rest.find('>') {
                Some(end) => at + 1 + end,
                None => line.len(),
            };
        }
        let inner = &line[at + 1..shut];
        if inner.contains("://") || (inner.contains('@') && !inner.contains(' ')) {
            continue;
        }
        // `](<…>)` is where markdown puts a target that has spaces or brackets in it, and it is
        // what an attachment is written as.
        if line[..at].ends_with("](") && !inner.contains('<') && anchored(&line[..at - 2]) {
            continue;
        }
        if kept(inner) {
            continue;
        }
        return Some("HTML");
    }
    None
}

fn quotedly<'a>(said: &'a str, name: &str, plain: fn(char) -> bool) -> Option<&'a str> {
    let rest = said.strip_prefix(name)?.strip_prefix("=\"")?;
    let (value, after) = rest.split_once('"')?;
    if value.is_empty() || !value.chars().all(plain) {
        return None;
    }
    Some(after.trim_start())
}

fn named_or_marked(said: &str) -> Option<&str> {
    let rest = said.strip_prefix("data-ico")?.strip_prefix("=\"")?;
    let (value, after) = rest.split_once('"')?;
    if value.is_empty() {
        return None;
    }
    (tisty_markdown::vocab::icon(value) || crate::model::icon::a_mark(value))
        .then(|| after.trim_start())
}

fn iconed(inner: &str) -> bool {
    let Some(rest) = inner
        .get(..5)
        .filter(|one| one.eq_ignore_ascii_case("span "))
        .map(|_| inner[5..].trim())
    else {
        return false;
    };
    let Some(after) = named_or_marked(rest) else {
        return false;
    };
    if after.is_empty() {
        return true;
    }
    quotedly(after, "data-hue", |one| one.is_ascii_alphabetic()).is_some_and(str::is_empty)
        && after
            .strip_prefix("data-hue=\"")
            .and_then(|one| one.split_once('"'))
            .is_some_and(|(hue, _)| tisty_markdown::vocab::hue(hue))
}

pub(crate) fn kept(inner: &str) -> bool {
    for one in ["u", "/u", "mark", "/mark", "/span"] {
        if inner.eq_ignore_ascii_case(one) {
            return true;
        }
    }
    if iconed(inner) {
        return true;
    }
    let Some(pen) = inner
        .get(..5)
        .filter(|one| one.eq_ignore_ascii_case("mark "))
        .map(|_| inner[5..].trim())
    else {
        return false;
    };
    let Some(said) = pen
        .strip_prefix("data-pen=\"")
        .and_then(|one| one.strip_suffix('"'))
    else {
        return false;
    };
    tisty_markdown::vocab::pen(said)
}

fn anchored(said: &str) -> bool {
    match said.rfind('[') {
        Some(open) => !said[open + 1..].contains(']'),
        None => false,
    }
}
