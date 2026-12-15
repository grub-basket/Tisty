use std::ops::Range;

use crate::{Block, Holds, Kind, Mark, Total};

// Past this a table is drawn as plain words, so one huge table never slows its page down.
const MOST_ROWS: usize = 2000;
const MOST_BYTES: usize = 256 * 1024;

/// A column's head may end in `{type}`; it is read only when every word in it is known.
pub fn typed(block: &mut Block, text: &str) {
    let Kind::Table { columns } = &mut block.kind else {
        return;
    };
    let over = block.inner.len() > MOST_ROWS + 1 || block.at.len() > MOST_BYTES;
    let Some(head) = block.inner.first_mut() else {
        return;
    };
    for (column, cell) in columns.iter_mut().zip(head.inner.iter_mut()) {
        let Some((said, holds, total)) = braced(cell, text) else {
            continue;
        };
        cell.spans.retain_mut(|span| {
            span.at.end = span.at.end.min(said.start);
            span.at.start < span.at.end
        });
        if over {
            column.unread = Some(said);
            continue;
        }
        column.holds = holds;
        column.total = total;
        column.typed = Some(said);
    }
}

fn braced(cell: &Block, text: &str) -> Option<(Range<usize>, Holds, Option<Total>)> {
    let end = cell.spans.iter().map(|one| one.at.end).max()?;
    let written = text.get(cell.at.start..end)?;
    let open = written.strip_suffix('}')?.rfind('{')?;
    let before = &written[..open];
    let kept = before.trim_end();
    // Glued to a word, as a pen's colour is, the braces belong to that word.
    if !kept.is_empty() && kept.len() == before.len() {
        return None;
    }
    let from = cell.at.start + open;
    if cell
        .spans
        .iter()
        .any(|one| one.at.end > from && one.mark != Mark::Text)
    {
        return None;
    }
    let (holds, total) = understood(&written[open + 1..written.len() - 1])?;
    Some((cell.at.start + kept.len()..end, holds, total))
}

/// A pasted or brought-in table's columns, each typed when every cell that says something already reads as one type.
pub fn guessed(head: &mut [String], body: &mut [Vec<String>]) {
    if body.len() > MOST_ROWS {
        return;
    }
    for (at, title) in head.iter_mut().enumerate() {
        if title.contains(['{', '}']) {
            continue;
        }
        let cells: Vec<&str> = body
            .iter()
            .map(|row| row.get(at).map_or("", |one| one.trim()))
            .collect();
        let Some((word, made)) = fitted(&cells) else {
            continue;
        };
        for (row, one) in body.iter_mut().zip(made) {
            if let Some(cell) = row.get_mut(at) {
                *cell = one;
            }
        }
        *title = match title.trim() {
            "" => format!("{{{word}}}"),
            said => format!("{said} {{{word}}}"),
        };
    }
}

// Only types whose cells cannot be mistaken for words, from two values up; a dotted thousands mark, `1.488`, could be either.
fn fitted(cells: &[&str]) -> Option<(&'static str, Vec<String>)> {
    if cells.iter().filter(|one| !one.is_empty()).count() < 2
        || cells.iter().any(|one| grouped(one))
    {
        return None;
    }
    ["date", "number", "percent", "url", "email"]
        .into_iter()
        .find_map(|word| {
            let holds = Holds::from_word(word)?;
            let made = cells
                .iter()
                .map(|said| {
                    let one = match holds {
                        Holds::Percent => said.strip_suffix('%').map_or(*said, str::trim_end),
                        _ => said,
                    };
                    let fits = !one.is_empty() && !crate::values::seen(&holds, one).amiss;
                    (said.is_empty() || fits).then(|| one.to_string())
                })
                .collect::<Option<Vec<_>>>()?;
            Some((word, made))
        })
}

fn grouped(said: &str) -> bool {
    let said = said.trim_start_matches('-').trim_end_matches('%');
    let mut parts = said.split('.');
    let first = parts.next().unwrap_or_default();
    let digits = |one: &str| one.bytes().all(|byte| byte.is_ascii_digit());
    let rest: Vec<&str> = parts.collect();
    !rest.is_empty()
        && (1..=3).contains(&first.len())
        && digits(first)
        && rest.iter().all(|one| one.len() == 3 && digits(one))
}

pub(crate) fn understood(words: &str) -> Option<(Holds, Option<Total>)> {
    let mut words = words.split_whitespace();
    let mut holds = Holds::from_word(words.next()?)?;
    let mut total = None;
    for word in words {
        match (&mut holds, Total::from_word(word)) {
            (_, Some(one)) if total.is_none() => total = Some(one),
            (Holds::Money { currency }, None)
                if currency.is_none() && total.is_none() && coded(word) =>
            {
                *currency = Some(word.to_ascii_uppercase());
            }
            _ => return None,
        }
    }
    total
        .is_none_or(|one| adds_up(&holds, one))
        .then_some((holds, total))
}

// An ISO 4217 code: three letters.
fn coded(word: &str) -> bool {
    word.len() == 3 && word.bytes().all(|one| one.is_ascii_alphabetic())
}

pub(crate) fn adds_up(holds: &Holds, total: Total) -> bool {
    let measured = matches!(
        holds,
        Holds::Number | Holds::Money { .. } | Holds::Percent | Holds::Duration | Holds::Rating
    );
    match total {
        Total::Count => true,
        Total::Sum | Total::Avg => measured,
        Total::Min | Total::Max => measured || *holds == Holds::Date,
    }
}

#[cfg(test)]
#[path = "typed_test.rs"]
mod tests;
