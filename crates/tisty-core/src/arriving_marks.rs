//! Marks a page paints on its words: highlight, underline, bold, slant and colour, said as the language's own marks.
//! Code, check boxes and strikes a pasted or imported page carries belong here too.

use htmd::element_handler::{HandlerResult, Handlers};
use htmd::node::Node;
use htmd::{Element, HtmlToMarkdownBuilder};

use super::html::{attr, inner};
use super::pasted::kids;

/// The marks' handlers, asked after the noise's and before the tables' and the dispatcher's.
pub(super) fn hooked(builder: HtmlToMarkdownBuilder) -> HtmlToMarkdownBuilder {
    builder
        .add_handler(vec!["mark"], marked)
        .add_handler(vec!["u", "ins"], underlined)
        .add_handler(vec!["span", "font"], painted)
        .add_handler(vec!["b"], bolded)
}

// Highlighted code paints its words with the same tags, and a mark inside code would change the code.
fn coded(node: &Node) -> bool {
    within(node, &["pre", "code"])
}

fn within(node: &Node, tags: &[&str]) -> bool {
    std::iter::successors(node.parent(), Node::parent)
        .any(|up| up.tag_name().is_some_and(|name| tags.contains(&name)))
}

// A space just inside a tag belongs to the sentence, not to the mark, or the words around it run together.
fn wrapped(raw: &str, open: &str, close: &str) -> HandlerResult {
    let words = raw.trim();
    if words.is_empty() {
        return raw.to_string().into();
    }
    let lead = &raw[..raw.len() - raw.trim_start().len()];
    let trail = &raw[raw.trim_end().len()..];
    format!("{lead}{open}{words}{close}{trail}").into()
}

fn pen(raw: &str, hue: Option<&str>) -> HandlerResult {
    match hue {
        None | Some("yellow") => wrapped(raw, "==", "=="),
        Some(hue) => wrapped(raw, "==", &format!("=={{{hue}}}")),
    }
}

fn marked(handlers: &dyn Handlers, element: &Element) -> Option<HandlerResult> {
    let words = inner(handlers, element);
    if coded(element.node) {
        return Some(words.into());
    }
    let hue = attr(element, "data-pen")
        .filter(|one| tisty_markdown::vocab::pen(one))
        .or_else(|| {
            styled(element, &["background-color", "background"]).and_then(|one| nearest(one, true))
        });
    Some(pen(&words, hue.as_deref()))
}

fn underlined(handlers: &dyn Handlers, element: &Element) -> Option<HandlerResult> {
    let words = inner(handlers, element);
    Some(match coded(element.node) {
        true => words.into(),
        false => wrapped(&words, "++", "++"),
    })
}

// Pasted pages colour words with `style` or `<font color>`; the language has a pen of the nearest palette colour.
fn painted(handlers: &dyn Handlers, element: &Element) -> Option<HandlerResult> {
    if coded(element.node) {
        return handlers.fallback(element);
    }
    if spaced_apart(element.node) {
        return Some(" ".into());
    }
    let style = attr(element, "style")
        .unwrap_or_default()
        .to_ascii_lowercase()
        .replace(' ', "");
    let heavy = [
        "font-weight:700",
        "font-weight:bold",
        "font-weight:600",
        "font-weight:800",
    ]
    .iter()
    .any(|one| style.contains(one));
    let slanted = style.contains("font-style:italic");
    // A link's own colour is how a page shows it is a link, not a colour anyone chose for its words.
    let hue = match within(element.node, &["a"]) {
        true => None,
        false => styled(element, &["background-color", "background"])
            .and_then(|one| nearest(one, true))
            .or_else(|| {
                styled(element, &["color"])
                    .or_else(|| attr(element, "color").and_then(|one| rgb(&one)))
                    .and_then(|one| nearest(one, false))
            }),
    };
    if !heavy && !slanted && hue.is_none() {
        return handlers.fallback(element);
    }
    let mut out = inner(handlers, element);
    if slanted {
        out = wrapped(&out, "*", "*").content;
    }
    if heavy {
        out = wrapped(&out, "**", "**").content;
    }
    Some(match hue {
        Some(hue) => pen(&out, Some(&hue)),
        None => out.into(),
    })
}

// Chromium copies the space between two tags as a span holding one no-break space, styled like its words; it meant a plain space.
fn spaced_apart(node: &Node) -> bool {
    let mut children = kids(node);
    match (children.next(), children.next()) {
        (Some(only), None) => only.text().is_some_and(|said| &*said == "\u{a0}"),
        _ => false,
    }
}

// Google Docs wraps a whole copy in a bold tag that says it is not bold.
fn bolded(handlers: &dyn Handlers, element: &Element) -> Option<HandlerResult> {
    let style = attr(element, "style").unwrap_or_default().replace(' ', "");
    if style.contains("font-weight:normal") || style.contains("font-weight:400") {
        return Some(inner(handlers, element).into());
    }
    handlers.fallback(element)
}

fn styled(element: &Element, names: &[&str]) -> Option<(u8, u8, u8)> {
    style_colour(&attr(element, "style")?, names)
}

/// The pen a tag written inside Markdown asks for, by its `style` or an old `color`, as a pasted page's would be.
pub(super) fn written_hue(style: &str, color: Option<&str>) -> Option<String> {
    style_colour(style, &["background-color", "background"])
        .and_then(|one| nearest(one, true))
        .or_else(|| {
            style_colour(style, &["color"])
                .or_else(|| color.and_then(rgb))
                .and_then(|one| nearest(one, false))
        })
}

fn style_colour(style: &str, names: &[&str]) -> Option<(u8, u8, u8)> {
    style.split(';').find_map(|one| {
        let (name, value) = one.split_once(':')?;
        names
            .contains(&name.trim().to_ascii_lowercase().as_str())
            .then(|| rgb(value).or_else(|| value.split_whitespace().find_map(rgb)))
            .flatten()
    })
}

fn rgb(said: &str) -> Option<(u8, u8, u8)> {
    let said = said.trim().trim_end_matches(';').to_ascii_lowercase();
    if let Some(hex) = said.strip_prefix('#') {
        let wide = |at: usize, len: usize| u8::from_str_radix(hex.get(at..at + len)?, 16).ok();
        return match hex.len() {
            3 | 4 => Some((wide(0, 1)? * 17, wide(1, 1)? * 17, wide(2, 1)? * 17)),
            6 | 8 => Some((wide(0, 2)?, wide(2, 2)?, wide(4, 2)?)),
            _ => None,
        };
    }
    if let Some(inside) = said
        .strip_prefix("rgba(")
        .or_else(|| said.strip_prefix("rgb("))
        .and_then(|rest| rest.strip_suffix(')'))
    {
        let parts: Vec<&str> = inside
            .split([',', ' ', '/'])
            .filter(|one| !one.is_empty())
            .collect();
        let channel = |one: &str| match one.strip_suffix('%') {
            Some(share) => share.parse::<f32>().ok().map(|n| n * 2.55),
            None => one.parse::<f32>().ok(),
        };
        let gone = parts
            .get(3)
            .and_then(|one| channel(one))
            .is_some_and(|alpha| alpha == 0.0);
        if gone || parts.len() < 3 {
            return None;
        }
        let at = |n: usize| channel(parts[n]).map(|one| one.clamp(0.0, 255.0) as u8);
        return Some((at(0)?, at(1)?, at(2)?));
    }
    NAMED
        .iter()
        .find(|(name, _)| *name == said)
        .map(|(_, one)| *one)
}

const NAMED: [(&str, (u8, u8, u8)); 12] = [
    ("red", (255, 0, 0)),
    ("orange", (255, 165, 0)),
    ("yellow", (255, 255, 0)),
    ("gold", (255, 215, 0)),
    ("green", (0, 128, 0)),
    ("lime", (0, 255, 0)),
    ("teal", (0, 128, 128)),
    ("blue", (0, 0, 255)),
    ("navy", (0, 0, 128)),
    ("purple", (128, 0, 128)),
    ("pink", (255, 192, 203)),
    ("brown", (165, 42, 42)),
];

// Each pen by the hue a person would call it; pale and deep shades of one colour share its hue.
const PALETTE: [(&str, f32); 10] = [
    ("red", 0.0),
    ("orange", 25.0),
    ("amber", 38.0),
    ("yellow", 52.0),
    ("green", 142.0),
    ("teal", 173.0),
    ("blue", 217.0),
    ("indigo", 239.0),
    ("purple", 271.0),
    ("pink", 330.0),
];

// Black, white and greys are how text is set, not a colour anyone chose to mark it with.
fn nearest((r, g, b): (u8, u8, u8), lit: bool) -> Option<String> {
    let most = r.max(g).max(b) as i32;
    let least = r.min(g).min(b) as i32;
    if most - least < if lit { 24 } else { 48 } || (lit && least > 245) {
        return None;
    }
    let hue = hue_of(r, g, b);
    let light = (most + least) as f32 / 510.0;
    if (12.0..48.0).contains(&hue) && light < 0.32 {
        return Some("brown".to_string());
    }
    PALETTE
        .iter()
        .min_by(|(_, a), (_, b)| apart(hue, *a).total_cmp(&apart(hue, *b)))
        .map(|(name, _)| name.to_string())
}

fn apart(one: f32, other: f32) -> f32 {
    let gap = (one - other).abs() % 360.0;
    gap.min(360.0 - gap)
}

fn hue_of(r: u8, g: u8, b: u8) -> f32 {
    let (r, g, b) = (r as f32, g as f32, b as f32);
    let most = r.max(g).max(b);
    let span = most - r.min(g).min(b);
    let raw = if most == r {
        ((g - b) / span).rem_euclid(6.0)
    } else if most == g {
        (b - r) / span + 2.0
    } else {
        (r - g) / span + 4.0
    };
    raw * 60.0
}
