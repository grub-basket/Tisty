#[path = "arriving_breaks.rs"]
mod breaks;
#[path = "arriving_html.rs"]
mod html;
#[path = "arriving_lists.rs"]
mod lists;
#[path = "arriving_marks.rs"]
mod marks;
#[path = "arriving_noise.rs"]
mod noise;
#[path = "arriving_obsidian.rs"]
mod obsidian;
#[path = "arriving_pasted.rs"]
mod pasted;
#[path = "arriving_plain.rs"]
mod plain;
#[path = "arriving_separated.rs"]
mod separated;
#[path = "arriving_spaces.rs"]
mod spaces;
#[path = "arriving_tables.rs"]
mod tables;
#[path = "arriving_word.rs"]
mod word;
#[path = "arriving_written.rs"]
mod written;

pub use html::{from_html, from_pasted_html};
pub use plain::from_plain;
pub use word::{WORD_AT_MOST, Word, from_word};

/// Plain text from a clipboard in Tisty's words, or `None` when it already reads as it should.
pub fn from_text(text: &str) -> Option<String> {
    let said = from_plain(text).or_else(|| {
        let even = plain::even(text);
        let said = crate::speaking::turned(&even);
        (said != even).then_some(said)
    });
    let base = said.clone().unwrap_or_else(|| plain::even(text));
    let landed = written::unscripted(&breaks::unbroken(&spaces::spaced_back(&base)));
    (said.is_some() || landed != base).then_some(landed)
}

/// The documents already here, by the title a note from elsewhere would call them.
#[derive(Debug, Default, Clone)]
pub struct Titles(std::collections::HashMap<String, Vec<String>>);

pub enum Titled<'a> {
    One(&'a str),
    Many,
    None,
}

impl Titles {
    pub fn of(docs: &[crate::docs::Doc]) -> Self {
        let mut all: std::collections::HashMap<String, Vec<String>> = Default::default();
        for doc in docs {
            let key = doc.title.trim().to_lowercase();
            if !key.is_empty() {
                all.entry(key).or_default().push(doc.id.clone());
            }
        }
        Self(all)
    }

    pub fn find(&self, title: &str) -> Titled<'_> {
        match self.0.get(&title.trim().to_lowercase()).map(Vec::as_slice) {
            Some([one]) => Titled::One(one),
            Some([]) | None => Titled::None,
            Some(_) => Titled::Many,
        }
    }
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Tidied {
    pub body: String,
    pub changed: Vec<&'static str>,
}

const TAGS: [(&str, &str, &str); 8] = [
    ("b", "**", "**"),
    ("strong", "**", "**"),
    ("i", "*", "*"),
    ("em", "*", "*"),
    ("code", "`", "`"),
    ("s", "~~", "~~"),
    ("del", "~~", "~~"),
    ("strike", "~~", "~~"),
];

/// What arrives from elsewhere in Tisty's words; a document already here is mended by `tidied` alone.
pub fn arrived_among(body: &str, titles: &Titles) -> Tidied {
    let even = spaces::spaced_back(body);
    let broken = breaks::unbroken(&even);
    let safe = written::unscripted(&broken);
    let mut made = tidied_among(&safe, titles);
    if even != body {
        made.changed
            .push("spaces written as &nbsp;, as plain spaces now");
    }
    if broken != even {
        made.changed
            .push("line breaks written as <br>, in Tisty's own words now");
    }
    if safe != broken {
        made.changed
            .push("links that would run a script, as their words alone");
    }
    made
}

pub fn arrived(body: &str) -> Tidied {
    arrived_among(body, &Titles::default())
}

pub fn tidied(body: &str) -> Tidied {
    tidied_among(body, &Titles::default())
}

/// What a note from elsewhere names by title becomes a link to the document here that bears it.
pub fn tidied_among(body: &str, titles: &Titles) -> Tidied {
    let windows = body.contains("\r\n");
    let even = match windows {
        true => body.replace("\r\n", "\n"),
        false => body.to_string(),
    };
    let plain = crate::speaking::turned(&even);
    let mut opened = match windows {
        true => vec!["Windows line endings"],
        false => Vec::new(),
    };
    if plain != even {
        opened.push("what an older Tisty wrote, in its own words now");
    }
    let plain = obsidian::obsidian(&plain, &mut opened, titles);
    if crate::docs::speaks(&plain).is_ok() {
        return Tidied {
            body: plain,
            changed: opened,
        };
    }
    let body = plain.as_str();
    let whole_again = body;
    let mut said: Vec<&'static str> = opened;
    let mut note = |what: &'static str, changed: &mut Vec<&'static str>| {
        if !changed.contains(&what) {
            changed.push(what);
        }
    };

    let body = body.trim_start_matches('\u{feff}');
    let (head, body) = body.split_at(tisty_markdown::front::span(body).map_or(0, |at| at.end));
    let blocked = written::converted(body, &mut said);
    let worded = breaks::unbroken_among_words(&blocked);
    if worded != blocked {
        note("line breaks written as tags", &mut said);
    }
    let body = worded.as_str();

    let mut out: Vec<String> = Vec::new();
    let mut fence: Option<String> = None;
    let maths = written::maths_of(body);
    let mut from = 0;

    for whole_line in body.split_inclusive('\n') {
        let line = whole_line.trim_end_matches('\n');
        let at = from;
        from += whole_line.len();
        if let Some(open) = &fence {
            if line.trim_start().starts_with(open.as_str()) {
                fence = None;
            }
            out.push(line.to_string());
            continue;
        }
        if let Some(open) = opens(line) {
            fence = Some(open);
            out.push(line.to_string());
            continue;
        }
        let named = mended(line, at, &maths);
        if named.is_some() {
            note("a colour or an icon Tisty does not have", &mut said);
        }
        out.push(named.unwrap_or_else(|| line.to_string()));
    }

    let whole = out.join("\n");

    let mut walked = String::with_capacity(whole.len());
    let mut fenced: Option<String> = None;
    let mut aside = false;
    let maths = written::maths_of(&whole);
    let mut from = 0;
    for line in whole.split_inclusive('\n') {
        let bare = line.trim_end_matches('\n');
        let at = from;
        from += line.len();
        if let Some(open) = &fenced {
            if bare.trim_start().starts_with(open.as_str()) {
                fenced = None;
            }
            walked.push_str(line);
            continue;
        }
        if let Some(open) = opens(bare) {
            fenced = Some(open);
            walked.push_str(line);
            continue;
        }
        for (kept, part) in crate::docs::commented(bare, &mut aside) {
            let start = at + (part.as_ptr() as usize - bare.as_ptr() as usize);
            match kept {
                true => walked.push_str(part),
                false => walked.push_str(&plainer(part, start, &maths, &mut said, &mut note)),
            }
        }
        if line.ends_with('\n') {
            walked.push('\n');
        }
    }

    match said.is_empty() {
        true => Tidied {
            body: whole_again.to_string(),
            changed: said,
        },
        false => Tidied {
            body: format!("{head}{}", spaced(&walked)),
            changed: said,
        },
    }
}

fn plainer(
    line: &str,
    from: usize,
    maths: &[std::ops::Range<usize>],
    said: &mut Vec<&'static str>,
    note: &mut impl FnMut(&'static str, &mut Vec<&'static str>),
) -> String {
    written::apart(line, from, maths)
        .into_iter()
        .map(|(coded, part)| match coded {
            true => part.to_string(),
            false => bared(part, said, note),
        })
        .collect()
}

// Outside code, a stray pen colour or icon becomes what the language can say instead.
fn mended(line: &str, from: usize, maths: &[std::ops::Range<usize>]) -> Option<String> {
    let mut changed = false;
    let said: String = written::apart(line, from, maths)
        .into_iter()
        .map(|(coded, part)| {
            if coded {
                return part.to_string();
            }
            let mut out = part.to_string();
            for (at, instead, _) in crate::docs::strays(part).into_iter().rev() {
                out.replace_range(at, &instead);
                changed = true;
            }
            out
        })
        .collect();
    changed.then_some(said)
}

pub fn spans(line: &str) -> Vec<(bool, &str)> {
    let bytes = line.as_bytes();
    let mut out = Vec::new();
    let mut from = 0;
    let mut at = 0;
    while at < bytes.len() {
        if bytes[at] != b'`' {
            at += 1;
            continue;
        }
        let run = bytes[at..].iter().take_while(|one| **one == b'`').count();
        let mut walk = at + run;
        let shut = loop {
            match line[walk..].find(&"`".repeat(run)) {
                None => break None,
                Some(found) => {
                    let start = walk + found;
                    let wide = bytes[start..]
                        .iter()
                        .take_while(|one| **one == b'`')
                        .count();
                    if wide == run {
                        break Some(start + run);
                    }
                    walk = start + wide;
                }
            }
        };
        match shut {
            None => at += run,
            Some(ends) => {
                if from < at {
                    out.push((false, &line[from..at]));
                }
                out.push((true, &line[at..ends]));
                from = ends;
                at = ends;
            }
        }
    }
    if from < line.len() {
        out.push((false, &line[from..]));
    }
    out
}

fn bared(
    line: &str,
    said: &mut Vec<&'static str>,
    note: &mut impl FnMut(&'static str, &mut Vec<&'static str>),
) -> String {
    let mut out = line.to_string();
    if out.contains("<br") {
        out = drop_of(&out, "<br");
        note("line breaks written as tags", said);
    }
    for (tag, open, close) in TAGS {
        let (found, changed) = paired(&out, tag, open, close);
        if changed {
            note("HTML that markdown can say", said);
        }
        out = found;
    }
    let (painted, changed) = unpainted(&out);
    if changed {
        out = painted;
        note("a colour turned into the nearest pen", said);
    }
    if tagged(&out) {
        out = tagless(&out);
        note("HTML with nothing markdown can say", said);
    }
    if tagged(&out) && out.matches('`').count() % 2 == 1 {
        out.push('`');
        note("a run of code left open", said);
    }
    out
}

// A `<span>` or `<font>` is taken off whole, both ends of it, so neither half is left behind alone.
fn unpainted(line: &str) -> (String, bool) {
    let mut out = String::with_capacity(line.len());
    let mut rest = line;
    let mut changed = false;
    while let Some((at, tag)) = ["<span", "<font"]
        .iter()
        .filter_map(|tag| rest.find(tag).map(|at| (at, &tag[1..])))
        .min_by_key(|(at, _)| *at)
    {
        let after = &rest[at + 1 + tag.len()..];
        let shut = format!("</{tag}>");
        let (Some(head), true) = (after.find('>'), after.starts_with([' ', '>'])) else {
            out.push_str(&rest[..at + 1]);
            rest = &rest[at + 1..];
            continue;
        };
        let inside = &after[..head];
        let Some(end) = after[head + 1..].find(&shut) else {
            out.push_str(&rest[..at + 1]);
            rest = &rest[at + 1..];
            continue;
        };
        if crate::docs::kept(&format!("{tag}{inside}")) {
            out.push_str(&rest[..at + 1]);
            rest = &rest[at + 1..];
            continue;
        }
        let words = &after[head + 1..head + 1 + end];
        let quoted = |name: &str| {
            let from = inside.find(&format!("{name}=\""))? + name.len() + 2;
            inside[from..].find('"').map(|to| &inside[from..from + to])
        };
        out.push_str(&rest[..at]);
        match html::written_hue(quoted("style").unwrap_or_default(), quoted("color")) {
            Some(hue) if hue == "yellow" => out.push_str(&format!("=={words}==")),
            Some(hue) => out.push_str(&format!("=={words}=={{{hue}}}")),
            None => out.push_str(words),
        }
        rest = &after[head + 1 + end + shut.len()..];
        changed = true;
    }
    out.push_str(rest);
    (out, changed)
}

fn opens(line: &str) -> Option<String> {
    let said = line.trim_start();
    for mark in ['`', '~'] {
        let run = said.chars().take_while(|one| *one == mark).count();
        if run >= 3 {
            return Some(mark.to_string().repeat(run));
        }
    }
    None
}

fn drop_of(line: &str, opens: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut rest = line;
    while let Some(found) = rest.find(opens) {
        out.push_str(&rest[..found]);
        match rest[found..].find('>') {
            Some(shut) => rest = &rest[found + shut + 1..],
            None => return out,
        }
    }
    out.push_str(rest);
    out
}

fn paired(line: &str, tag: &str, open: &str, close: &str) -> (String, bool) {
    let shut = format!("</{tag}>");
    let mut out = String::with_capacity(line.len());
    let mut rest = line;
    let mut changed = false;
    loop {
        let Some(found) = opened(rest, tag) else {
            out.push_str(rest);
            return (out, changed);
        };
        let Some(ends) = rest[found.1..].find(&shut) else {
            out.push_str(rest);
            return (out, changed);
        };
        out.push_str(&rest[..found.0]);
        out.push_str(open);
        out.push_str(&rest[found.1..found.1 + ends]);
        out.push_str(close);
        rest = &rest[found.1 + ends + shut.len()..];
        changed = true;
    }
}

fn opened(line: &str, tag: &str) -> Option<(usize, usize)> {
    let mut at = 0;
    while let Some(found) = line[at..].find('<').map(|one| at + one) {
        let rest = &line[found + 1..];
        let shut = rest.find('>')?;
        let inner = &rest[..shut];
        let name = inner.split_whitespace().next().unwrap_or(inner);
        if name.eq_ignore_ascii_case(tag) {
            return Some((found, found + 1 + shut + 1));
        }
        at = match inner.rfind('<') {
            Some(last) => found + 1 + last,
            None => found + 1 + shut + 1,
        };
    }
    None
}

fn tagged(line: &str) -> bool {
    crate::docs::markup(line).is_some()
}

fn tagless(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut rest = line;
    while let Some(found) = rest.find('<') {
        let after = &rest[found + 1..];
        let Some(shut) = after.find('>') else {
            out.push_str(rest);
            return out;
        };
        let inner = &after[..shut];
        let name = inner
            .trim_start_matches('/')
            .split(|one: char| one.is_whitespace() || one == '/' || one == '>')
            .next()
            .unwrap_or_default();
        let escaped = rest[..found]
            .chars()
            .rev()
            .take_while(|one| *one == '\\')
            .count()
            % 2
            == 1;
        let letters = !escaped
            && !name.is_empty()
            && name
                .chars()
                .next()
                .is_some_and(|one| one.is_ascii_alphabetic())
            && name.chars().all(|one| one.is_ascii_alphanumeric())
            && crate::docs::markup(&format!("<{inner}>")).is_some();
        let ends = found + 1 + shut + 1;
        let closer = inner.starts_with('/');
        let paired = match closer {
            false => rest[ends..].contains(&format!("</{name}>")),
            true => opened_before(&line[..line.len() - rest.len() + found], name),
        };
        if letters && !crate::docs::kept(inner) && paired {
            out.push_str(&rest[..found]);
            rest = &rest[ends..];
        } else if letters && !crate::docs::kept(inner) && closer {
            out.push_str(&rest[..found]);
            out.push_str(&format!("`{}`", &rest[found..ends]));
            rest = &rest[ends..];
        } else if letters && !crate::docs::kept(inner) {
            let word = rest[..found]
                .char_indices()
                .rev()
                .find(|(_, one)| one.is_whitespace())
                .map_or(0, |(at, one)| at + one.len_utf8());
            out.push_str(&rest[..word]);
            out.push_str(&format!("`{}`", &rest[word..found + 1 + shut + 1]));
            rest = &rest[found + 1 + shut + 1..];
        } else {
            out.push_str(&rest[..found + 1 + shut + 1]);
            rest = &rest[found + 1 + shut + 1..];
        }
    }
    out.push_str(rest);
    out
}

fn opened_before(line: &str, name: &str) -> bool {
    let open = format!("<{name}");
    line.match_indices(&open).any(|(at, _)| {
        line[at + open.len()..].starts_with(|one: char| one == '>' || one.is_whitespace())
    })
}

fn spaced(body: &str) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut fence: Option<String> = None;
    for line in body.lines() {
        if let Some(open) = &fence {
            if line.trim_start().starts_with(open.as_str()) {
                fence = None;
            }
            out.push(line.to_string());
            continue;
        }
        if let Some(open) = opens(line) {
            fence = Some(open);
        }
        out.push(line.to_string());
    }
    let mut whole = out.join("\n");
    if !whole.ends_with('\n') {
        whole.push('\n');
    }
    whole
}
