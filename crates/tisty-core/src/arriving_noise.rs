//! What a page carries that no one meant to bring along, asked before every other handler.

use htmd::element_handler::{Context, ContextKind, HandlerResult, Handlers};
use htmd::node::{Node, NodeType};
use htmd::{Element, HtmlToMarkdownBuilder};
use std::cell::RefCell;
use url::Url;

use super::pasted::kids;

const SAID_AT_MOST: usize = 30;

const HOLDING: [&str; 17] = [
    "p",
    "pre",
    "code",
    "table",
    "ul",
    "ol",
    "li",
    "blockquote",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "img",
    "math",
    "kbd",
];

const PERMALINKS: [&str; 8] = [
    "anchor",
    "anchor-link",
    "anchorjs-link",
    "hash-link",
    "header-anchor",
    "headerlink",
    "heading-anchor",
    "permalink",
];

const COPY_LABELS: [&str; 4] = ["copy", "copiar", "copier", "kopieren"];

const TEX: &str = "application/x-tex";

thread_local! {
    static PASTED_FROM: RefCell<Vec<Option<Url>>> = const { RefCell::new(Vec::new()) };
}

pub(super) fn hooked(builder: HtmlToMarkdownBuilder, pasted: bool) -> HtmlToMarkdownBuilder {
    builder
        .add_handler(
            vec!["span", "sup", "div", "clipboard-copy"],
            |handlers: &dyn Handlers, element: &Element| match noise(element.node) {
                true => Some(HandlerResult::from("")),
                false => formula(handlers, element),
            },
        )
        .add_handler(vec!["math"], formula)
        .add_handler(
            vec!["a"],
            move |handlers: &dyn Handlers, element: &Element| linked(handlers, element, pasted),
        )
        .add_handler(
            vec!["html"],
            move |handlers: &dyn Handlers, element: &Element| {
                if !pasted {
                    return handlers.fallback(element);
                }
                let _held = Origin::held(based(element.node));
                handlers.fallback(element)
            },
        )
}

pub(super) fn noise(node: &Node) -> bool {
    let Some(tag) = node.tag_name() else {
        return false;
    };
    let classes = node.attr("class").map(|one| one.to_ascii_lowercase());
    let classed = |name: &str| {
        classes
            .as_deref()
            .is_some_and(|said| said.split_ascii_whitespace().any(|one| one == name))
    };
    match tag {
        "clipboard-copy" => true,
        _ if classed("mw-editsection") => true,
        "sup" if classed("reference") => true,
        "a" => empty_anchor(node) || permalink(node, classes.as_deref()),
        _ if HOLDING.contains(&tag) => false,
        _ => copying(node, classes.as_deref()),
    }
}

fn empty_anchor(node: &Node) -> bool {
    shown(node).is_empty() && !holds(node, &|one| one.tag_name() == Some("img"))
}

fn permalink(node: &Node, classes: Option<&str>) -> bool {
    let marked = classes.is_some_and(|said| {
        said.split_ascii_whitespace()
            .any(|one| PERMALINKS.contains(&one))
    });
    let said = shown(node);
    marked && said.chars().count() <= 2 && !said.chars().any(char::is_alphanumeric)
}

// `copy` is also the word for a page's text, so a class alone is not enough without a control's role or words.
fn copying(node: &Node, classes: Option<&str>) -> bool {
    let tokens: Vec<&str> =
        classes.map_or(Vec::new(), |said| said.split_ascii_whitespace().collect());
    let clipboard = tokens.iter().any(|one| one.contains("clipboard"));
    let copy_classed = tokens
        .iter()
        .any(|one| one.split(['-', '_']).any(|part| part == "copy"));
    let control_classed = tokens.iter().any(|one| {
        one.split(['-', '_'])
            .any(|part| matches!(part, "btn" | "button" | "icon"))
    });
    let labelled = ["aria-label", "title"]
        .iter()
        .any(|name| node.attr(name).is_some_and(|said| copy_word(&said)));
    let button = node
        .attr("role")
        .is_some_and(|said| said.trim().eq_ignore_ascii_case("button"));
    if !clipboard && !copy_classed && !(labelled && button) {
        return false;
    }
    let shown = shown(node);
    let control = clipboard
        || (copy_classed && (button || control_classed || copy_word(&shown)))
        || (labelled && button);
    control
        && shown.chars().count() <= SAID_AT_MOST
        && !holds(node, &|one| {
            one.tag_name().is_some_and(|name| HOLDING.contains(&name))
        })
}

fn copy_word(said: &str) -> bool {
    let said = said.trim().to_lowercase();
    COPY_LABELS.iter().chain(["copied"].iter()).any(|one| {
        said.strip_prefix(one)
            .is_some_and(|rest| !rest.starts_with(char::is_alphabetic))
    })
}

fn holds(node: &Node, found: &dyn Fn(&Node) -> bool) -> bool {
    kids(node).any(|child| found(&child) || holds(&child, found))
}

fn shown(node: &Node) -> String {
    let mut said = String::new();
    gathered(node, &mut said);
    said.trim_matches(|one: char| one.is_whitespace() || one == '\u{a0}')
        .to_string()
}

fn gathered(node: &Node, out: &mut String) {
    match node.node_type() {
        NodeType::Text => {
            if let Some(text) = node.text() {
                out.push_str(&text);
            }
        }
        NodeType::Element
            if super::html::SKIPPED.contains(&node.tag_name().unwrap_or_default()) => {}
        NodeType::Element | NodeType::Document => {
            for child in kids(node) {
                gathered(&child, out);
            }
        }
        _ => {}
    }
}

fn class_has(node: &Node, wanted: &dyn Fn(&str) -> bool) -> bool {
    node.attr("class").is_some_and(|said| {
        said.split_ascii_whitespace()
            .any(|one| wanted(&one.to_ascii_lowercase()))
    })
}

// Wikipedia and KaTeX write a formula as MathML, as TeX and as a picture or glyphs; it arrives once, from its TeX.
fn formula(handlers: &dyn Handlers, element: &Element) -> Option<HandlerResult> {
    let node = element.node;
    let held = element.tag == "math"
        || class_has(node, &|one| {
            one == "mwe-math-element" || one == "katex" || one == "katex-display"
        });
    if !held {
        return handlers.fallback(element);
    }
    let math = match element.tag {
        "math" => Some(node.clone()),
        _ => first(node, &|one| one.tag_name() == Some("math")),
    };
    let Some(tex) = math.as_ref().and_then(tex_of) else {
        return handlers.fallback(element);
    };
    let displayed = |one: &Node| {
        class_has(one, &|name| {
            name == "katex-display" || name.starts_with("mwe-math-mathml-display")
        })
    };
    let block = math.as_ref().is_some_and(|one| {
        one.attr("display")
            .is_some_and(|said| said.trim().eq_ignore_ascii_case("block"))
    }) || displayed(node)
        || first(node, &displayed).is_some();
    let line = tex.split_whitespace().collect::<Vec<_>>().join(" ");
    Some(HandlerResult::from(
        match (block, element.context.is_block() || alone(node)) {
            (true, true) => format!("\n\n$$\n{tex}\n$$\n\n"),
            (true, false) => format!("$${line}$$"),
            (false, _) => format!("${line}$"),
        },
    ))
}

// A formula drawn whole with nothing beside it in its paragraph is a block of its own, as the page drew it.
fn alone(node: &Node) -> bool {
    node.parent().is_some_and(|up| {
        up.tag_name() == Some("p")
            && kids(&up).all(|one| {
                one == *node || one.tag_name().is_none() && shown(&one).trim().is_empty()
            })
    })
}

fn tex_of(math: &Node) -> Option<String> {
    let annotated = first(math, &|one| {
        one.tag_name() == Some("annotation")
            && one
                .attr("encoding")
                .is_some_and(|said| said.trim().eq_ignore_ascii_case(TEX))
    })
    .map(|one| shown(&one));
    let said = annotated
        .filter(|one| !one.is_empty())
        .or_else(|| math.attr("alttext").map(|one| one.trim().to_string()))?;
    let said = undisplayed(&said);
    (!said.is_empty() && !said.contains('$')).then_some(said)
}

fn undisplayed(tex: &str) -> String {
    let tex = tex.trim();
    let inner = tex
        .strip_prefix('{')
        .and_then(|rest| rest.strip_suffix('}'))
        .map(str::trim_start)
        .and_then(|rest| rest.strip_prefix("\\displaystyle"))
        .filter(|rest| rest.starts_with(|one: char| !one.is_ascii_alphabetic()))
        .filter(|rest| balanced(rest));
    inner.unwrap_or(tex).trim().to_string()
}

fn balanced(tex: &str) -> bool {
    let mut depth = 0i64;
    let mut escaped = false;
    for one in tex.chars() {
        match one {
            _ if escaped => escaped = false,
            '\\' => escaped = true,
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth < 0 {
                    return false;
                }
            }
            _ => {}
        }
    }
    depth == 0
}

fn first<'a>(node: &Node<'a>, found: &dyn Fn(&Node) -> bool) -> Option<Node<'a>> {
    kids(node).find_map(|child| match found(&child) {
        true => Some(child),
        false => first(&child, found),
    })
}

fn linked(handlers: &dyn Handlers, element: &Element, pasted: bool) -> Option<HandlerResult> {
    if noise(element.node) {
        return Some(HandlerResult::from(""));
    }
    if !pasted {
        return handlers.fallback(element);
    }
    let Some(href) = element.node.attr("href").map(|one| one.trim().to_string()) else {
        return handlers.fallback(element);
    };
    if schemed(&href) {
        return handlers.fallback(element);
    }
    let led = match href.starts_with('#') || href.is_empty() {
        true => None,
        false => PASTED_FROM
            .with(|from| from.borrow().last().cloned().flatten())
            .and_then(|base| base.join(&href).ok())
            .filter(|one| matches!(one.scheme(), "http" | "https")),
    };
    // A path from a page no one named, or a place on it, leads nowhere here; its words stay.
    let Some(led) = led else {
        return Some(handlers.walk_children(element.node, element.context));
    };
    let words = handlers.walk_children_content(
        element.node,
        Context {
            kind: ContextKind::Inline,
            ..element.context
        },
    );
    let words = words.replace(['\r', '\n'], " ");
    let at = led.as_str().replace('(', "%28").replace(')', "%29");
    let title = element
        .node
        .attr("title")
        .map(|one| format!(" \"{}\"", one.replace('\\', "\\\\").replace('"', "\\\"")))
        .unwrap_or_default();
    Some(HandlerResult::from(format!("[{words}]({at}{title})")))
}

fn schemed(href: &str) -> bool {
    let Some(colon) = href.find(':') else {
        return false;
    };
    let scheme = &href[..colon];
    scheme.starts_with(|one: char| one.is_ascii_alphabetic())
        && scheme
            .chars()
            .all(|one| one.is_ascii_alphanumeric() || matches!(one, '+' | '-' | '.'))
}

fn based(html: &Node) -> Option<Url> {
    let base = first(html, &|one| {
        one.tag_name() == Some("base") && one.attr("href").is_some()
    })?;
    let href = base.attr("href")?;
    Url::parse(href.trim())
        .ok()
        .filter(|one| matches!(one.scheme(), "http" | "https"))
}

struct Origin;

impl Origin {
    fn held(base: Option<Url>) -> Self {
        PASTED_FROM.with(|from| from.borrow_mut().push(base));
        Self
    }
}

impl Drop for Origin {
    fn drop(&mut self) {
        PASTED_FROM.with(|from| {
            from.borrow_mut().pop();
        });
    }
}

pub(super) fn unheaded(html: &str) -> Option<String> {
    let head = html.trim_start_matches('\u{feff}');
    if !head.starts_with("Version:") {
        return None;
    }
    let opened = head.find('<').unwrap_or(head.len());
    let (header, page) = head.split_at(opened);
    let fields: Vec<(&str, &str)> = header
        .lines()
        .filter_map(|line| line.trim().split_once(':'))
        .collect();
    if !fields
        .iter()
        .any(|(key, _)| *key == "StartHTML" || *key == "StartFragment")
    {
        return None;
    }
    let source = fields
        .iter()
        .find(|(key, _)| *key == "SourceURL")
        .and_then(|(_, said)| Url::parse(said.trim()).ok())
        .filter(|one| matches!(one.scheme(), "http" | "https"));
    Some(match source {
        Some(source) => format!("<base href=\"{}\">{page}", attributed(source.as_str())),
        None => page.to_string(),
    })
}

fn attributed(said: &str) -> String {
    said.replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;")
}
