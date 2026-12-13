use tisty_markdown::{Block, Mark};

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Highlight {
    pub line: usize,
    pub said: String,
}

/// What the writer highlighted with a pen or set in bold, as written, in reading order.
pub fn highlighted(body: &str) -> Vec<Highlight> {
    let doc = tisty_markdown::read(body);
    let mut spans = Vec::new();
    for block in doc.blocks() {
        spans_of(block, &mut spans);
    }
    spans.sort_by_key(|at: &std::ops::Range<usize>| (at.start, std::cmp::Reverse(at.end)));
    let mut kept: Vec<std::ops::Range<usize>> = Vec::new();
    for at in spans {
        if kept.last().is_some_and(|outer| at.end <= outer.end) {
            continue;
        }
        kept.push(at);
    }
    kept.into_iter()
        .filter_map(|at| {
            let said = doc.text().get(at.clone())?;
            Some(Highlight {
                line: doc.text()[..at.start].matches('\n').count() + 1,
                said: said.to_string(),
            })
        })
        .collect()
}

fn spans_of(block: &Block, into: &mut Vec<std::ops::Range<usize>>) {
    into.extend(
        block
            .spans
            .iter()
            .filter(|one| matches!(one.mark, Mark::Strong | Mark::Pen { .. }))
            .map(|one| one.at.clone()),
    );
    for inner in &block.inner {
        spans_of(inner, into);
    }
}

/// The entry of an assistant's notes a line sits in: its signature's date and hand.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Entry {
    pub at: String,
    pub by: String,
}

/// A passage of a task's page as its short read names it: its first line, its words, the entry
/// it sits in, and how many times the same words stand.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Marked {
    pub line: usize,
    pub said: String,
    pub entry: Option<Entry>,
    pub times: usize,
}

/// What a task's page holds worth reading first: `marks`, set on purpose, and `labels`, lines
/// of the assistants' notes that open with a label no one marked. `entries` counts its signed
/// entries by hand.
#[derive(Debug, Default)]
pub struct PageMarks {
    pub marks: Vec<Marked>,
    pub labels: Vec<Marked>,
    pub entries: std::collections::BTreeMap<String, usize>,
}

// A labelled line is named by its words up to this much.
const LABEL_SAID_UP_TO: usize = 300;

/// A task's page read for what matters: the pen, the bold and the important, warning and caution
/// callouts, without the signatures that open each entry; and apart, the labelled lines of the
/// assistants' notes. The same words are said once, with how many times they stand.
pub fn page_marks(body: &str) -> PageMarks {
    let signed = signatures(body);
    let entry_at = |line: usize| {
        signed
            .range(..=line)
            .next_back()
            .map(|(_, entry)| entry.clone())
    };
    let mut entries = std::collections::BTreeMap::new();
    for entry in signed.values() {
        *entries.entry(entry.by.clone()).or_default() += 1;
    }
    // A signature's date is bold wherever it signs, the state's included: never a mark.
    let signing: std::collections::BTreeSet<usize> = body
        .lines()
        .enumerate()
        .filter(|(_, line)| tisty_markdown::signer(line).is_some())
        .map(|(at, _)| at + 1)
        .collect();
    let mut found: Vec<(usize, String)> = highlighted(body)
        .into_iter()
        .filter(|one| !signing.contains(&one.line))
        .map(|one| (one.line, one.said))
        .collect();
    let doc = tisty_markdown::read(body);
    let mut called = Vec::new();
    for block in doc.blocks() {
        callouts(block, doc.text(), &mut called);
    }
    // What a callout holds is told with it, so a bold run inside one is not told again.
    found.retain(|(line, _)| !called.iter().any(|(at, _, to)| (at..=to).contains(&line)));
    found.extend(called.into_iter().map(|(at, said, _)| (at, said)));
    found.sort_by_key(|(line, _)| *line);
    // A label set in bold is already a mark: it is told once, among the marks.
    let marked: std::collections::BTreeSet<usize> = found.iter().map(|(line, _)| *line).collect();
    let marks = counted(found.into_iter(), &entry_at);
    let section = notes_lines(body);
    let labels = counted(
        body.lines()
            .enumerate()
            .map(|(at, line)| (at + 1, line))
            .filter(|(at, _)| section.as_ref().is_some_and(|lines| lines.contains(at)))
            .filter(|(at, line)| {
                !signing.contains(at)
                    && !marked.contains(at)
                    && crate::mother::label_of(line).is_some()
            })
            .map(|(at, line)| {
                let said = line.trim();
                let said = match said.char_indices().nth(LABEL_SAID_UP_TO) {
                    Some((cut, _)) => format!("{}…", &said[..cut]),
                    None => said.to_string(),
                };
                (at, said)
            }),
        &entry_at,
    );
    PageMarks {
        marks,
        labels,
        entries,
    }
}

// The same words stand once, at their first line, with how many times they were written.
fn counted(
    found: impl Iterator<Item = (usize, String)>,
    entry_at: &impl Fn(usize) -> Option<Entry>,
) -> Vec<Marked> {
    let mut kept: Vec<Marked> = Vec::new();
    for (line, said) in found {
        match kept.iter_mut().find(|one| one.said == said) {
            Some(one) => one.times += 1,
            None => kept.push(Marked {
                line,
                entry: entry_at(line),
                said,
                times: 1,
            }),
        }
    }
    kept
}

// The lines of the assistants' notes, where entries are signed.
fn notes_lines(body: &str) -> Option<std::ops::RangeInclusive<usize>> {
    let (_, words) = crate::closing::held(body, crate::assistant_notes::headings())?;
    let first = body[..words.start].matches('\n').count() + 1;
    let last = body[..words.end].matches('\n').count() + 1;
    Some(first..=last)
}

// Each signature line of the assistants' notes, by its line.
fn signatures(body: &str) -> std::collections::BTreeMap<usize, Entry> {
    let Some(section) = notes_lines(body) else {
        return Default::default();
    };
    body.lines()
        .enumerate()
        .map(|(at, line)| (at + 1, line))
        .filter(|(at, _)| section.contains(at))
        .filter_map(|(at, line)| {
            let by = tisty_markdown::signer(line)?;
            let day = line.trim().strip_prefix("**")?.split_once("** · ")?.0;
            Some((
                at,
                Entry {
                    at: day.to_string(),
                    by: by.to_string(),
                },
            ))
        })
        .collect()
}

// A callout that warns or matters is a mark too, by its words.
fn callouts(block: &Block, text: &str, into: &mut Vec<(usize, String, usize)>) {
    use tisty_markdown::{Callout, Kind};
    if let Kind::Callout(Callout::Important | Callout::Warning | Callout::Caution) = block.kind {
        let said: Vec<&str> = text[block.at.clone()]
            .lines()
            .map(|line| line.trim_start().trim_start_matches('>').trim())
            .filter(|line| !line.is_empty() && !line.starts_with("[!") && !line.starts_with(":::"))
            .collect();
        if !said.is_empty() {
            let line = |at: usize| text[..at].matches('\n').count() + 1;
            into.push((
                line(block.at.start),
                said.join(" "),
                line(block.at.end.saturating_sub(1).max(block.at.start)),
            ));
        }
        return;
    }
    for inner in &block.inner {
        callouts(inner, text, into);
    }
}

#[cfg(test)]
#[path = "highlighted_test.rs"]
mod tests;
