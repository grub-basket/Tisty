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
#[path = "arriving_signs.rs"]
mod signs;
#[path = "arriving_spaces.rs"]
mod spaces;
#[path = "arriving_tables.rs"]
mod tables;
#[path = "arriving_tags.rs"]
mod tags;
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

pub(crate) fn unwrapped(body: &str) -> Vec<(std::ops::Range<usize>, std::ops::Range<usize>)> {
    written::unwrapped(body)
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
    let note = |what: &'static str, changed: &mut Vec<&'static str>| {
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

    let walked = shut_open_runs(&written::tags_said(&whole, &mut said), &mut said);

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

// A run of code left open would read the tag after it as HTML, so it is shut where its line ends.
fn shut_open_runs(body: &str, said: &mut Vec<&'static str>) -> String {
    let maths = written::maths_of(body);
    let mut out = String::with_capacity(body.len());
    let mut fence: Option<String> = None;
    let mut from = 0;
    for line in body.split_inclusive('\n') {
        let bare = line.trim_end_matches('\n');
        let at = from;
        from += line.len();
        if let Some(open) = &fence {
            if bare.trim_start().starts_with(open.as_str()) {
                fence = None;
            }
            out.push_str(line);
            continue;
        }
        if let Some(open) = opens(bare) {
            fence = Some(open);
            out.push_str(line);
            continue;
        }
        for (coded, part) in written::apart(bare, at, &maths) {
            out.push_str(part);
            if !coded && crate::docs::markup(part).is_some() && part.matches('`').count() % 2 == 1 {
                out.push('`');
                if !said.contains(&"a run of code left open") {
                    said.push("a run of code left open");
                }
            }
        }
        if line.ends_with('\n') {
            out.push('\n');
        }
    }
    out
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
