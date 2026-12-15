//! The tags in text the reader already took for HTML, each where it is written, read past quoted values.

use std::ops::Range;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Shape {
    Open,
    Close,
    Alone,
    Other,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Tag {
    pub at: Range<usize>,
    pub name: String,
    pub shape: Shape,
}

const VOID: [&str; 13] = [
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "source", "track",
    "wbr",
];

impl Tag {
    pub fn opens(&self) -> bool {
        self.shape == Shape::Open && !VOID.contains(&self.name.as_str())
    }

    pub fn inner<'a>(&self, text: &'a str) -> &'a str {
        let said = &text[self.at.clone()];
        &said[1..said.len() - 1]
    }
}

pub(super) fn tags(html: &str) -> Vec<Tag> {
    let mut out = Vec::new();
    let mut at = 0;
    while let Some(open) = html[at..].find('<').map(|one| at + one) {
        match tag_at(html, open) {
            Some(tag) => {
                at = tag.at.end;
                out.push(tag);
            }
            None => at = open + 1,
        }
    }
    out
}

/// The one tag that is the whole of `said`, as an inline piece of HTML is.
pub(super) fn only(said: &str) -> Option<Tag> {
    tag_at(said, 0).filter(|one| one.at.end == said.len())
}

fn tag_at(html: &str, open: usize) -> Option<Tag> {
    let rest = &html[open + 1..];
    let other = |end: usize| Tag {
        at: open..end,
        name: String::new(),
        shape: Shape::Other,
    };
    if let Some(comment) = rest.strip_prefix("!--") {
        return Some(other(open + 4 + comment.find("-->")? + 3));
    }
    if rest.starts_with(['!', '?']) {
        return Some(other(open + 1 + rest.find('>')? + 1));
    }
    let closer = rest.starts_with('/');
    let named = &rest[usize::from(closer)..];
    if !named.starts_with(|one: char| one.is_ascii_alphabetic()) {
        return None;
    }
    let name: String = named
        .chars()
        .take_while(|one| one.is_ascii_alphanumeric() || *one == '-')
        .collect::<String>()
        .to_ascii_lowercase();
    let from = open + 1 + usize::from(closer) + name.len();
    let end = shut_past_quotes(html, from)?;
    let shape = match (closer, html[..end - 1].ends_with('/')) {
        (true, _) => Shape::Close,
        (false, true) => Shape::Alone,
        (false, false) => Shape::Open,
    };
    let attributes = &html[from..end - 1];
    let bounded = attributes.is_empty()
        || attributes.starts_with(|one: char| one.is_whitespace() || one == '/');
    bounded.then_some(Tag {
        at: open..end,
        name,
        shape,
    })
}

fn shut_past_quotes(html: &str, from: usize) -> Option<usize> {
    let mut quote = None;
    for (at, one) in html[from..].char_indices() {
        match (quote, one) {
            (Some(open), _) if one == open => quote = None,
            (Some(_), _) => {}
            (None, '"' | '\'') => quote = Some(one),
            (None, '>') => return Some(from + at + 1),
            (None, '<') => return None,
            (None, _) => {}
        }
    }
    None
}
