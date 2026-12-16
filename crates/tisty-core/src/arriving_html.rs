//! The one converter from HTML: it walks the page and asks the tables', the marks' and the noise's modules for their tags.
//! It keeps what is the page's own shape: limits, page breaks, folds, pictures, rules, breaks and the export's dateline.

use htmd::element_handler::{HandlerResult, Handlers};
use htmd::node::Node;
use htmd::options::{BulletListMarker, HrStyle, Options};
use htmd::{Element, HtmlToMarkdown};
use std::sync::{Arc, Mutex, PoisonError};

use super::pasted::{Arrived, kids};

// Others read the marks' pen by the name they always used.
pub(super) use super::marks::written_hue;

pub(super) const SKIPPED: [&str; 11] = [
    "script", "style", "head", "noscript", "template", "iframe", "object", "embed", "button",
    "select", "textarea",
];

// A page copied from anywhere may nest without end; past this, walking it would overflow the stack.
const NESTED_AT_MOST: usize = 256;

// Parsing slows with the square of the nesting, so a page far past the limit is turned away before it is read.
const OPENED_AT_MOST: usize = 2048;
const SHUT_ALONE: [&str; 21] = [
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "source", "track",
    "wbr", "p", "li", "dt", "dd", "tr", "td", "th", "option",
];

// Every element a page may write, the old ones browsers still draw among them; any other name is a writer's own.
const ELEMENTS: &[&str] = &[
    "a",
    "abbr",
    "acronym",
    "address",
    "area",
    "article",
    "aside",
    "audio",
    "b",
    "base",
    "basefont",
    "bdi",
    "bdo",
    "big",
    "blink",
    "blockquote",
    "body",
    "br",
    "button",
    "canvas",
    "caption",
    "center",
    "cite",
    "code",
    "col",
    "colgroup",
    "data",
    "datalist",
    "dd",
    "del",
    "details",
    "dfn",
    "dialog",
    "dir",
    "div",
    "dl",
    "dt",
    "em",
    "embed",
    "fieldset",
    "figcaption",
    "figure",
    "font",
    "footer",
    "form",
    "frame",
    "frameset",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "head",
    "header",
    "hgroup",
    "hr",
    "html",
    "i",
    "iframe",
    "img",
    "input",
    "ins",
    "kbd",
    "label",
    "legend",
    "li",
    "link",
    "main",
    "map",
    "mark",
    "marquee",
    "math",
    "menu",
    "meta",
    "meter",
    "nav",
    "nobr",
    "noembed",
    "noframes",
    "noscript",
    "object",
    "ol",
    "optgroup",
    "option",
    "output",
    "p",
    "param",
    "picture",
    "plaintext",
    "pre",
    "progress",
    "q",
    "rb",
    "rp",
    "rt",
    "rtc",
    "ruby",
    "s",
    "samp",
    "script",
    "search",
    "section",
    "select",
    "slot",
    "small",
    "source",
    "span",
    "strike",
    "strong",
    "style",
    "sub",
    "summary",
    "sup",
    "svg",
    "table",
    "tbody",
    "td",
    "template",
    "textarea",
    "tfoot",
    "th",
    "thead",
    "time",
    "title",
    "tr",
    "track",
    "tt",
    "u",
    "ul",
    "var",
    "video",
    "wbr",
    "xmp",
];

pub(super) fn element(name: &str) -> bool {
    ELEMENTS.contains(&name.to_ascii_lowercase().as_str())
}

fn opened_past(html: &str, most: usize) -> bool {
    let mut depth = 0usize;
    let mut rest = html;
    while let Some(at) = rest.find('<') {
        rest = &rest[at + 1..];
        let shut = rest.starts_with('/');
        let name: String = rest
            .trim_start_matches('/')
            .chars()
            .take_while(char::is_ascii_alphanumeric)
            .collect::<String>()
            .to_ascii_lowercase();
        let ends = rest.find('>').unwrap_or(rest.len());
        if name.is_empty() || SHUT_ALONE.contains(&name.as_str()) || rest[..ends].ends_with('/') {
            continue;
        }
        if shut {
            depth = depth.saturating_sub(1);
            continue;
        }
        depth += 1;
        if depth > most {
            return true;
        }
    }
    false
}

fn deeper_than(tree: &Node, most: usize) -> bool {
    let mut waiting = vec![(tree.clone(), 0usize)];
    while let Some((node, depth)) = waiting.pop() {
        if depth > most {
            return true;
        }
        waiting.extend(kids(&node).map(|child| (child, depth + 1)));
    }
    false
}

/// A page or a document brought in as a file, said in Markdown by what its tags say.
pub fn from_html(html: &str) -> String {
    converted(html, false)
}

/// What a clipboard's html says, read by what it holds: Markdown typed into a chat, a terminal, a code editor or a page.
pub fn from_pasted_html(html: &str) -> String {
    converted(html, true)
}

fn converted(html: &str, pasted: bool) -> String {
    if opened_past(html, OPENED_AT_MOST) {
        return String::new();
    }
    let html = broken(html);
    let html = super::lists::listed(&html);
    // A file Tisty made says its day under the title; it comes back as the day the document speaks of.
    let day: Arc<Mutex<Option<String>>> = Arc::default();
    let found = Arc::clone(&day);
    let builder = HtmlToMarkdown::builder()
        .options(Options {
            bullet_list_marker: BulletListMarker::Dash,
            ul_bullet_spacing: 1,
            ol_number_spacing: 1,
            hr_style: HrStyle::Dashes,
            ..Options::default()
        })
        .skip_tags(SKIPPED.to_vec())
        .add_handler(vec!["details"], folded)
        .add_handler(vec!["img"], pictured)
        .add_handler(vec!["hr"], |_: &dyn Handlers, _: &Element| {
            Some(HandlerResult::from("\n\n---\n\n"))
        })
        // A break kept as `<br>` arrives as Tisty's own line break or blank line, as one typed in Markdown does.
        // Inside a block of code a break is the next line of the code.
        .add_handler(vec!["br"], |_: &dyn Handlers, element: &Element| {
            let coded = std::iter::successors(element.node.parent(), Node::parent)
                .any(|up| up.tag_name() == Some("pre"));
            Some(HandlerResult::from(if coded { "\n" } else { "<br>" }))
        })
        .add_handler(vec!["summary"], |_: &dyn Handlers, _: &Element| {
            Some(HandlerResult::from(""))
        })
        .add_handler(
            vec!["p"],
            move |handlers: &dyn Handlers, element: &Element| {
                // The lock is let go before the paragraph's words are walked, which may hold a paragraph of their own.
                let took = !pasted && {
                    let mut taken = found.lock().unwrap_or_else(PoisonError::into_inner);
                    let day = taken.is_none().then(|| dateline_of(element.node)).flatten();
                    let took = day.is_some();
                    if took {
                        *taken = day;
                    }
                    took
                };
                match took {
                    true => None,
                    false => handlers.fallback(element),
                }
            },
        );
    // The later hook is asked first and hands an element it leaves down with `handlers.fallback`.
    let builder =
        super::noise::hooked(super::marks::hooked(super::tables::hooked(builder)), pasted);
    let converter = builder.build();
    let Ok(tree) = converter.html_to_tree(&html) else {
        return String::new();
    };
    // Reading the tree walks it by recursion; nothing is said, and the page lands the plain text instead.
    if deeper_than(&tree.root(), NESTED_AT_MOST) {
        return String::new();
    }
    // A file says what it is by its tags; only a clipboard needs reading for what was meant.
    if !pasted {
        let said = super::signs::signed(&evened(&converter.convert(&tree).unwrap_or_default()));
        let day = day.lock().unwrap_or_else(PoisonError::into_inner).take();
        return match day {
            Some(day) if !dated(&said) => tisty_markdown::front::with_field(&said, "date", &day),
            _ => said,
        };
    }
    match super::pasted::arrived(&tree.root()) {
        Arrived::Laid(said) | Arrived::Written(said) => said,
        Arrived::Formatted => super::signs::signed(&formulas(&evened(
            &converter.convert(&tree).unwrap_or_default(),
        ))),
    }
}

// The converter escapes every `$`; a pair the reader takes for a formula, `$v = d/t$`, comes back as written.
fn formulas(said: &str) -> String {
    let mut fence: Option<&str> = None;
    let mut out: Vec<String> = Vec::new();
    for line in said.split('\n') {
        let flat = line.trim_start();
        let mark = ["```", "~~~"].into_iter().find(|one| flat.starts_with(one));
        match (fence, mark) {
            (Some(open), Some(mark)) if mark == open => fence = None,
            (None, Some(mark)) => fence = Some(mark),
            _ => {}
        }
        if fence.is_some() || mark.is_some() || !line.contains("\\$") {
            out.push(line.to_string());
            continue;
        }
        let kept: String = super::spans(line)
            .into_iter()
            .map(|(coded, part)| match coded {
                true => part.to_string(),
                false => formulaed(part),
            })
            .collect();
        out.push(kept);
    }
    out.join("\n")
}

#[derive(Clone, Copy, PartialEq)]
enum Letter {
    Escaped(char),
    Plain(char),
}

impl Letter {
    fn said(self) -> char {
        match self {
            Self::Escaped(one) | Self::Plain(one) => one,
        }
    }
}

fn formulaed(part: &str) -> String {
    let mut letters: Vec<Letter> = Vec::new();
    let mut chars = part.chars().peekable();
    while let Some(one) = chars.next() {
        match chars.peek() {
            Some(&next) if one == '\\' && next.is_ascii_punctuation() => {
                chars.next();
                letters.push(Letter::Escaped(next));
            }
            _ => letters.push(Letter::Plain(one)),
        }
    }
    let dollar = Letter::Escaped('$');
    let run = |at: usize| {
        letters[at..]
            .iter()
            .take_while(|one| **one == dollar)
            .count()
    };
    let mut out = String::with_capacity(part.len());
    let mut at = 0;
    while at < letters.len() {
        let wide = run(at).min(2);
        let shut = (wide > 0)
            .then(|| (at + wide..letters.len()).find(|&one| letters[one] == dollar))
            .flatten()
            .filter(|&shut| run(shut) >= wide);
        let inside: String = shut.map_or_else(String::new, |shut| {
            letters[at + wide..shut]
                .iter()
                .map(|one| one.said())
                .collect()
        });
        let after = shut
            .and_then(|shut| letters.get(shut + wide))
            .map(|one| one.said());
        let formula = !inside.is_empty()
            && !inside.starts_with(char::is_whitespace)
            && !inside.ends_with(char::is_whitespace)
            && !after.is_some_and(|one| one.is_ascii_digit());
        match shut {
            Some(shut) if formula => {
                let fence = "$".repeat(wide);
                out.push_str(&format!("{fence}{inside}{fence}"));
                at = shut + wide;
            }
            _ => {
                match letters[at] {
                    Letter::Escaped(one) => {
                        out.push('\\');
                        out.push(one);
                    }
                    Letter::Plain(one) => out.push(one),
                }
                at += 1;
            }
        }
    }
    out
}

// Only the line a Tisty export writes: `p.dateline` with a calendar day, right under the page's title.
fn dateline_of(node: &Node) -> Option<String> {
    let marked = node
        .attr("class")
        .is_some_and(|one| one.split_ascii_whitespace().any(|name| name == "dateline"));
    if !marked {
        return None;
    }
    // The sheet's TITLED: the page's first block, a heading up to the third or a paragraph, or one classed as its title.
    let title = elements_before(node).next()?;
    let first = elements_before(&title).next().is_none()
        && matches!(title.tag_name(), Some("h1" | "h2" | "h3" | "p"));
    let classed = |one: &Node| {
        one.attr("class")
            .is_some_and(|said| said.split_ascii_whitespace().any(|name| name == "title"))
    };
    if !first && !classed(&title) {
        return None;
    }
    let day = node.attr("data-day")?;
    crate::leaving_word::calendar_day(&day).map(|day| day.to_string())
}

fn elements_before<'a>(node: &Node<'a>) -> impl Iterator<Item = Node<'a>> {
    std::iter::successors(node.prev_sibling(), Node::prev_sibling)
        .filter(|one| one.tag_name().is_some())
}

// A date the file already gives in its properties is the one that stands.
fn dated(said: &str) -> bool {
    tisty_markdown::front::fields(said)
        .iter()
        .any(|one| one.key.eq_ignore_ascii_case("date"))
}

// A gap held with no-break spaces arrives as plain ones, a line of them alone as a blank line; at a line's start they stay, or four would make code.
fn evened(said: &str) -> String {
    said.split('\n')
        .map(|line| {
            let words = line.trim_start_matches([' ', '\u{a0}']);
            let lead = &line[..line.len() - words.len()];
            match words.is_empty() && lead.contains('\u{a0}') {
                true => tisty_markdown::BLANK.to_string(),
                false => format!("{lead}{}", words.replace('\u{a0}', " ")),
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

const TURNS: [&str; 4] = [
    "page-break-before:always",
    "page-break-after:always",
    "break-before:page",
    "break-after:page",
];

fn named(rest: &str, name: &str) -> bool {
    let bytes = rest.as_bytes();
    bytes
        .get(..name.len())
        .is_some_and(|said| said.eq_ignore_ascii_case(name.as_bytes()))
        && bytes
            .get(name.len())
            .is_some_and(|next| *next == b'>' || *next == b'/' || next.is_ascii_whitespace())
}

// The element ends at its own closing tag, past any of the same name opened inside it.
pub(super) fn closing(tag: &str, after: &str) -> Option<usize> {
    let name: String = tag[1..]
        .chars()
        .take_while(char::is_ascii_alphanumeric)
        .collect();
    if name.is_empty() || tag.ends_with("/>") {
        return None;
    }
    let mut inside = 0usize;
    let mut at = 0;
    while let Some(open) = after[at..].find('<') {
        let start = at + open;
        let end = start + after[start..].find('>')? + 1;
        let rest = &after[start + 1..];
        if let Some(shut) = rest.strip_prefix('/') {
            if named(shut, &name) {
                if inside == 0 {
                    return Some(end);
                }
                inside -= 1;
            }
        } else if named(rest, &name) && !after[start..end].ends_with("/>") {
            inside += 1;
        }
        at = end;
    }
    None
}

// Word and the web end a sheet with a style on an element; the language ends it with a rule.
fn broken(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(open) = rest.find('<') {
        let Some(shut) = rest[open..].find('>').map(|at| open + at + 1) else {
            break;
        };
        let tag = &rest[open..shut];
        let flat = tag
            .to_ascii_lowercase()
            .replace([' ', '\t', '\n', '\r'], "");
        let turn = TURNS.iter().position(|one| flat.contains(one));
        out.push_str(&rest[..open]);
        match turn {
            Some(at) if at % 2 == 0 => {
                out.push_str("<hr>");
                out.push_str(tag);
                rest = &rest[shut..];
            }
            Some(_) => {
                let ends = closing(tag, &rest[shut..]).map_or(shut, |at| shut + at);
                out.push_str(&rest[open..ends]);
                out.push_str("<hr>");
                rest = &rest[ends..];
            }
            None => {
                out.push_str(tag);
                rest = &rest[shut..];
            }
        }
    }
    out.push_str(rest);
    out
}

pub(super) fn attr(element: &Element, name: &str) -> Option<String> {
    element.node.attr(name).map(|one| one.to_string())
}

pub(super) fn inner(handlers: &dyn Handlers, element: &Element) -> String {
    handlers.walk_children_content(element.node, element.context)
}

// A picture written into the page itself would put megabytes of letters in the text.
fn pictured(handlers: &dyn Handlers, element: &Element) -> Option<HandlerResult> {
    match attr(element, "src").is_some_and(|one| one.trim_start().starts_with("data:")) {
        true => Some(attr(element, "alt").unwrap_or_default().into()),
        false => handlers.fallback(element),
    }
}

fn folded(handlers: &dyn Handlers, element: &Element) -> Option<HandlerResult> {
    let title = kids(element.node)
        .find(|one| one.tag_name() == Some("summary"))
        .map(|one| handlers.walk_children_content(&one, element.context))
        .unwrap_or_default();
    let title = title.split_whitespace().collect::<Vec<_>>().join(" ");
    let body = inner(handlers, element);
    let body = body.trim();
    Some(format!("\n\n:::details {title}\n\n{body}\n\n:::\n\n").into())
}
