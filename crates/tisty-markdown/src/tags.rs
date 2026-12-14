use std::ops::Range;

use unicode_normalization::UnicodeNormalization;

// Past this a body is carrying something else, like a stylesheet whose colours all read as tags.
pub const AT_MOST: usize = 64;

pub fn tags_in(body: &str) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut fenced = crate::fences::fencing();
    let lines = lines_from(body, past(body))
        .filter(|(_, line)| !fenced(line))
        .flat_map(|(_, line)| on_line(line));
    for tag in fronted(body).chain(lines) {
        if seen.insert(tag.clone()) {
            found.push(tag);
        }
        if found.len() == AT_MOST {
            return found;
        }
    }
    found
}

pub(crate) fn fronted(body: &str) -> impl Iterator<Item = String> {
    crate::front::tags(body)
        .into_iter()
        .filter_map(|one| named(&one))
}

pub(crate) fn past(body: &str) -> usize {
    crate::front::span(body).map_or(0, |at| at.end)
}

pub(crate) fn lines_from(body: &str, from: usize) -> impl Iterator<Item = (Range<usize>, &str)> {
    let mut at = from;
    body[from..].split_inclusive('\n').map(move |piece| {
        let taken = at..at + piece.len();
        at = taken.end;
        let line = piece
            .strip_suffix('\n')
            .map_or(piece, |one| one.strip_suffix('\r').unwrap_or(one));
        (taken, line)
    })
}

pub(crate) fn on_line(line: &str) -> Vec<String> {
    if !line.contains('#') {
        return Vec::new();
    }
    // Composed first, or «ñ» pasted from macOS as two code points files #diseño under «disen».
    spots(&composed(line))
        .into_iter()
        .map(|(_, tag)| tag)
        .collect()
}

/// Every tag on one line, with the bytes it takes and the name it is filed under.
pub fn spots(line: &str) -> Vec<(Range<usize>, String)> {
    let mut found = Vec::new();
    let bytes = line.as_bytes();
    // A lone backtick is prose: only one that closes marks code.
    let mut code = false;
    let mut at = 0;
    while at < line.len() {
        if bytes[at] == b'`' {
            code = !code && line[at + 1..].contains('`');
            at += 1;
            continue;
        }
        if code {
            at += 1;
            continue;
        }
        // An HTML tag or an autolink is markup the reader never shows as words.
        if bytes[at] == b'<'
            && let Some(shut) = markup_end(&line[at..])
        {
            at += shut;
            continue;
        }
        if bytes[at] != b'#' || entity_at(line, at) || aimed(&line[..at]) {
            at += 1;
            continue;
        }
        // Anything but a separator before the hash ties it to what came first, as bg-#fff, and a mark counts as what it sits on.
        let before = line[..at]
            .chars()
            .rev()
            .find(|one| !unicode_normalization::char::is_combining_mark(*one));
        if escaped(&line[..at])
            || before.is_some_and(|one| one.is_alphanumeric() || "#/-_.:".contains(one))
        {
            at += 1;
            continue;
        }
        let rest = &line[at + 1..];
        // `#-` and `#_` are how code and addresses are written, never how anybody labels work.
        if !rest.chars().next().is_some_and(char::is_alphanumeric) {
            at += 1;
            continue;
        }
        let word = word_in(rest);
        if let Some(tag) = named(word).filter(|one| worth_reading(one)) {
            found.push((at..at + 1 + word.len(), tag));
        }
        at += 1 + word.len();
    }
    found
}

pub fn only_tags(line: &str) -> bool {
    let line = line.trim();
    let spots = spots(line);
    let mut left = line.to_string();
    for (at, _) in spots.iter().rev() {
        left.replace_range(at.clone(), "");
    }
    !spots.is_empty() && left.trim().is_empty()
}

/// Where the tags that close a line begin, when words come before them.
pub fn trailing_from(line: &str) -> Option<usize> {
    let mut cut = line.trim_end().len();
    for (at, _) in spots(line).iter().rev() {
        if at.end != cut {
            break;
        }
        cut = line[..at.start].trim_end().len();
    }
    let worded = line[..cut]
        .trim_start_matches('#')
        .chars()
        .any(char::is_alphanumeric);
    (cut < line.trim_end().len() && worded).then_some(cut)
}

fn markup_end(rest: &str) -> Option<usize> {
    let opens = rest.strip_prefix('<')?;
    if !opens.starts_with(|one: char| one.is_ascii_alphabetic() || one == '/' || one == '!') {
        return None;
    }
    opens.find('>').map(|shut| shut + 2)
}

// Written as an entity, `&#8212;` or `&#x2014;`, it is a character to any reader, never an ampersand and a label.
fn entity_at(line: &str, hash: usize) -> bool {
    let rest = &line[hash + 1..];
    let wide = rest.bytes().take_while(u8::is_ascii_alphanumeric).count();
    line[..hash].ends_with('&') && wide > 0 && rest[wide..].starts_with(';')
}

// A link's destination, `[ver](#parte)` or `[ver]: #parte`, says where it goes, never what it is about.
fn aimed(before: &str) -> bool {
    let before = before.trim_end_matches('<').trim_end();
    before.ends_with("](")
        || (before.ends_with("]:") && before.trim_start_matches([' ', '\t', '>']).starts_with('['))
}

// A backslash keeps the hash a plain character, unless that backslash is itself escaped.
fn escaped(before: &str) -> bool {
    before.bytes().rev().take_while(|one| *one == b'\\').count() % 2 == 1
}

// A joiner is how many scripts write inside a word, so it goes on only where the word does.
fn word_in(rest: &str) -> &str {
    let mut end = 0;
    let mut chars = rest.char_indices().peekable();
    while let Some((at, one)) = chars.next() {
        let joins = matches!(one, '\u{200C}' | '\u{200D}')
            && chars.peek().is_some_and(|(_, next)| next.is_alphanumeric());
        let holds = one.is_alphanumeric()
            || one == '-'
            || one == '_'
            || unicode_normalization::char::is_combining_mark(one);
        if !holds && !joins {
            break;
        }
        end = at + one.len_utf8();
    }
    &rest[..end]
}

// Where a mark is an accent or a vowel a reader can do without, over a letter that stands without it.
fn wears_accents(base: char) -> bool {
    base <= '\u{06FF}'
        || ('\u{0750}'..='\u{077F}').contains(&base)
        || ('\u{08A0}'..='\u{08FF}').contains(&base)
        || ('\u{1E00}'..='\u{1FFF}').contains(&base)
}

// It only asks for another drawing of what comes before it, so two tags would look the same and be two.
fn picks_a_drawing(one: char) -> bool {
    matches!(one, '\u{180B}'..='\u{180D}' | '\u{FE00}'..='\u{FE0F}' | '\u{E0100}'..='\u{E01EF}')
}

pub fn named(raw: &str) -> Option<String> {
    use unicode_normalization::char::is_combining_mark;
    // Accents come off so #camion and #camión are one tag; elsewhere a mark is how the word is written.
    let mut kept = String::with_capacity(raw.len());
    let mut base = '-';
    for one in raw.trim().to_lowercase().nfd() {
        if is_combining_mark(one) {
            if !picks_a_drawing(one) && !wears_accents(base) {
                kept.push(one);
            }
            continue;
        }
        let one = if one.is_whitespace() || one == '_' {
            '-'
        } else {
            one
        };
        // A mark on what goes goes with it, or it would land on the letter before.
        base = if one.is_alphanumeric() || one == '-' {
            one
        } else {
            '-'
        };
        if one.is_alphanumeric() || one == '-' {
            kept.push(one);
        }
    }
    let normalised: String = kept.nfc().collect();

    let trimmed = normalised.trim_matches('-');
    if !trimmed.chars().any(char::is_alphanumeric) {
        return None;
    }
    Some(collapse_dashes(trimmed))
}

/// What a reader may take from writing nobody meant as a label: «#1234» is a ticket, not a tag.
pub fn worth_reading(name: &str) -> bool {
    name.chars().nth(1).is_some() && name.chars().any(char::is_alphabetic)
}

pub fn composed(text: &str) -> String {
    if text.is_ascii() {
        return text.to_string();
    }
    text.nfc().collect()
}

fn collapse_dashes(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut previous_dash = false;
    for c in s.chars() {
        if c == '-' {
            if !previous_dash {
                out.push(c);
            }
            previous_dash = true;
        } else {
            out.push(c);
            previous_dash = false;
        }
    }
    out
}

#[cfg(test)]
#[path = "tags_test.rs"]
mod tests;
