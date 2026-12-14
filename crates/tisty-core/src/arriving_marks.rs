//! Marks a page paints on its words: highlight, underline, bold, slant and colour, said as the language's own marks.
//! Code, check boxes and strikes a pasted or imported page carries belong here too.

use htmd::element_handler::{Context, HandlerResult, Handlers};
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
        .add_handler(vec!["pre"], fenced)
        .add_handler(vec!["input"], boxed)
        .add_handler(vec!["s", "del", "strike"], struck)
        .add_handler(vec!["sup", "sub"], raised)
        .add_handler(vec!["kbd"], keyed)
        .add_handler(vec!["a"], linked)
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
    let crossed = style.contains("line-through");
    // Google Docs raises a figure with a style on a span, not with `sup` or `sub`.
    let lifted = ["vertical-align:super", "vertical-align:sub"]
        .iter()
        .position(|one| style.contains(one));
    if let Some(said) = lifted.and_then(|at| scripted(element.node, at == 0)) {
        return Some(said.into());
    }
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
    if !heavy && !slanted && !crossed && hue.is_none() {
        return handlers.fallback(element);
    }
    let mut out = inner(handlers, element);
    if slanted {
        out = wrapped(&out, "*", "*").content;
    }
    if heavy {
        out = wrapped(&out, "**", "**").content;
    }
    if crossed {
        out = wrapped(&out, "~~", "~~").content;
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

// GitHub writes highlighted code as a `pre` of coloured spans with no `code` inside; it is still a block of code.
fn fenced(handlers: &dyn Handlers, element: &Element) -> Option<HandlerResult> {
    // A fence cannot open inside a line, such as a table's cell; there the `pre` stays htmd's.
    if element.context.is_inline() {
        return handlers.fallback(element);
    }
    if super::tables::in_a_cell() {
        return spanned(element.node).map(Into::into);
    }
    let shown: Vec<Node> = kids(element.node)
        .filter(|one| !one.text().is_some_and(|said| said.trim().is_empty()))
        .collect();
    let holds_code = kids(element.node).any(|one| one.tag_name() == Some("code"));
    let walked = match (holds_code, shown.as_slice()) {
        // A `code` alone in the `pre` is htmd's, unless only GitHub's box around it names the language.
        (true, [code]) if code.tag_name() == Some("code") => {
            match (
                own_language(code),
                own_language(element.node),
                boxed_language(element.node),
            ) {
                (None, None, Some(language)) => (code.clone(), language),
                _ => return handlers.fallback(element),
            }
        }
        (true, _) => return handlers.fallback(element),
        (false, _) => {
            let language = own_language(element.node)
                .or_else(|| boxed_language(element.node))
                .unwrap_or_default();
            (element.node.clone(), language)
        }
    };
    let (node, language) = walked;
    // A fence holds letters only: a bold or a link inside it would show its marks, not set them.
    let mut said = String::new();
    lettered(&node, &mut said);
    let said = said.trim_end_matches('\n');
    let said = said.strip_prefix('\n').unwrap_or(said);
    if said.trim().is_empty() {
        return handlers.fallback(element);
    }
    let longest = said
        .split(|one| one != '`')
        .map(str::len)
        .max()
        .unwrap_or(0);
    let fence = "`".repeat(longest.max(2) + 1);
    Some(format!("\n\n{fence}{language}\n{said}\n{fence}\n\n").into())
}

// A grid's cell holds one line, so its `pre` is said as code within the line.
fn spanned(node: &Node) -> Option<String> {
    let mut said = String::new();
    lettered(node, &mut said);
    let line = said.split_whitespace().collect::<Vec<_>>().join(" ");
    if line.is_empty() {
        return None;
    }
    let longest = line
        .split(|one| one != '`')
        .map(str::len)
        .max()
        .unwrap_or(0);
    let ticks = "`".repeat(longest + 1);
    let pad = if line.starts_with('`') || line.ends_with('`') {
        " "
    } else {
        ""
    };
    Some(format!("{ticks}{pad}{line}{pad}{ticks}"))
}

fn lettered(node: &Node, out: &mut String) {
    for child in kids(node) {
        match (child.text(), child.tag_name()) {
            (Some(said), _) => out.push_str(&said),
            (None, Some("br")) => out.push('\n'),
            (None, Some(name)) if super::html::SKIPPED.contains(&name) => {}
            _ => lettered(&child, out),
        }
    }
}

// An element says its language in `lang`, `data-lang` or a `language-` class.
fn own_language(node: &Node) -> Option<String> {
    let said = ["lang", "data-lang"]
        .iter()
        .find_map(|name| node.attr(name).map(|one| one.trim().to_string()))
        .filter(|one| !one.is_empty())
        .or_else(|| {
            classes(node).find_map(|one| {
                one.strip_prefix("language-")
                    .or_else(|| one.strip_prefix("lang-"))
                    .map(str::to_string)
            })
        })?;
    fit_language(said)
}

// GitHub names the language on the box around the `pre`: `highlight-source-rust`, `highlight-text-html-basic`.
fn boxed_language(node: &Node) -> Option<String> {
    let said = std::iter::successors(node.parent(), Node::parent).find_map(|up| {
        classes(&up).find_map(|one| {
            one.strip_prefix("highlight-source-")
                .or_else(|| one.strip_prefix("highlight-text-"))
                .and_then(|rest| rest.split('-').next())
                .map(str::to_string)
        })
    })?;
    fit_language(said)
}

fn fit_language(said: String) -> Option<String> {
    let fit = !said.is_empty()
        && said
            .chars()
            .all(|one| one.is_ascii_alphanumeric() || "+-#_.".contains(one));
    fit.then_some(said)
}

fn classes(node: &Node) -> impl Iterator<Item = String> {
    node.attr("class")
        .map(|one| one.to_string())
        .unwrap_or_default()
        .split_ascii_whitespace()
        .map(str::to_string)
        .collect::<Vec<_>>()
        .into_iter()
}

// A ticked box at the head of a list item is a task; GitHub and Notion copy it as a form's check box.
fn boxed(handlers: &dyn Handlers, element: &Element) -> Option<HandlerResult> {
    let checkbox =
        attr(element, "type").is_some_and(|one| one.trim().eq_ignore_ascii_case("checkbox"));
    if !checkbox {
        return handlers.fallback(element);
    }
    if !within(element.node, &["li"]) {
        return Some("".into());
    }
    Some(match element.node.attr("checked").is_some() {
        true => "[x] ".into(),
        false => "[ ] ".into(),
    })
}

fn struck(handlers: &dyn Handlers, element: &Element) -> Option<HandlerResult> {
    let words = inner(handlers, element);
    Some(match coded(element.node) {
        true => words.into(),
        false => wrapped(&words, "~~", "~~"),
    })
}

// x² must not arrive as x2: a raised or lowered figure keeps its own character, or else a formula.
fn raised(handlers: &dyn Handlers, element: &Element) -> Option<HandlerResult> {
    if coded(element.node) {
        return Some(inner(handlers, element).into());
    }
    let up = element.node.tag_name() == Some("sup");
    match scripted(element.node, up) {
        Some(said) => Some(said.into()),
        None => handlers.fallback(element),
    }
}

// Only bare words are raised; a note's link inside a `sup` is left for the noise to judge.
fn scripted(node: &Node, up: bool) -> Option<String> {
    let mut words = String::new();
    for child in kids(node) {
        words.push_str(&child.text()?);
    }
    let words = words.trim();
    if words.is_empty() {
        return None;
    }
    let table: &[(char, char)] = if up { &RAISED } else { &LOWERED };
    let mapped: Option<String> = words
        .chars()
        .map(|one| {
            table
                .iter()
                .find(|(from, _)| *from == one)
                .map(|(_, to)| *to)
        })
        .collect();
    Some(mapped.unwrap_or_else(|| {
        let side = if up { '^' } else { '_' };
        format!("${side}{{{}}}$", formula_words(words))
    }))
}

fn formula_words(words: &str) -> String {
    let mut out = String::new();
    for one in words.chars() {
        match one {
            '\\' => out.push_str("\\backslash "),
            '^' => out.push_str("\\wedge "),
            '~' => out.push_str("\\sim "),
            '{' | '}' | '$' | '%' | '&' | '#' | '_' => {
                out.push('\\');
                out.push(one);
            }
            _ if one.is_whitespace() => out.push_str("\\ "),
            _ => out.push(one),
        }
    }
    out
}

const RAISED: [(char, char); 60] = [
    ('0', '⁰'),
    ('1', '¹'),
    ('2', '²'),
    ('3', '³'),
    ('4', '⁴'),
    ('5', '⁵'),
    ('6', '⁶'),
    ('7', '⁷'),
    ('8', '⁸'),
    ('9', '⁹'),
    ('+', '⁺'),
    ('-', '⁻'),
    ('−', '⁻'),
    ('=', '⁼'),
    ('(', '⁽'),
    (')', '⁾'),
    ('a', 'ᵃ'),
    ('b', 'ᵇ'),
    ('c', 'ᶜ'),
    ('d', 'ᵈ'),
    ('e', 'ᵉ'),
    ('f', 'ᶠ'),
    ('g', 'ᵍ'),
    ('h', 'ʰ'),
    ('i', 'ⁱ'),
    ('j', 'ʲ'),
    ('k', 'ᵏ'),
    ('l', 'ˡ'),
    ('m', 'ᵐ'),
    ('n', 'ⁿ'),
    ('o', 'ᵒ'),
    ('p', 'ᵖ'),
    ('r', 'ʳ'),
    ('s', 'ˢ'),
    ('t', 'ᵗ'),
    ('u', 'ᵘ'),
    ('v', 'ᵛ'),
    ('w', 'ʷ'),
    ('x', 'ˣ'),
    ('y', 'ʸ'),
    ('z', 'ᶻ'),
    ('A', 'ᴬ'),
    ('B', 'ᴮ'),
    ('D', 'ᴰ'),
    ('E', 'ᴱ'),
    ('G', 'ᴳ'),
    ('H', 'ᴴ'),
    ('I', 'ᴵ'),
    ('J', 'ᴶ'),
    ('K', 'ᴷ'),
    ('L', 'ᴸ'),
    ('M', 'ᴹ'),
    ('N', 'ᴺ'),
    ('O', 'ᴼ'),
    ('P', 'ᴾ'),
    ('R', 'ᴿ'),
    ('T', 'ᵀ'),
    ('U', 'ᵁ'),
    ('V', 'ⱽ'),
    ('W', 'ᵂ'),
];

const LOWERED: [(char, char); 35] = [
    ('0', '₀'),
    ('1', '₁'),
    ('2', '₂'),
    ('3', '₃'),
    ('4', '₄'),
    ('5', '₅'),
    ('6', '₆'),
    ('7', '₇'),
    ('8', '₈'),
    ('9', '₉'),
    ('+', '₊'),
    ('-', '₋'),
    ('−', '₋'),
    ('=', '₌'),
    ('(', '₍'),
    (')', '₎'),
    ('a', 'ₐ'),
    ('e', 'ₑ'),
    ('h', 'ₕ'),
    ('i', 'ᵢ'),
    ('j', 'ⱼ'),
    ('k', 'ₖ'),
    ('l', 'ₗ'),
    ('m', 'ₘ'),
    ('n', 'ₙ'),
    ('o', 'ₒ'),
    ('p', 'ₚ'),
    ('r', 'ᵣ'),
    ('s', 'ₛ'),
    ('t', 'ₜ'),
    ('u', 'ᵤ'),
    ('v', 'ᵥ'),
    ('x', 'ₓ'),
    ('β', 'ᵦ'),
    ('γ', 'ᵧ'),
];

// The language has no key of its own, and a `<kbd>` tag is refused; a key reads best as code, as typed.
fn keyed(handlers: &dyn Handlers, element: &Element) -> Option<HandlerResult> {
    let said = handlers.walk_children_content(
        element.node,
        Context {
            literal: true,
            ..element.context
        },
    );
    let key = said.split_whitespace().collect::<Vec<_>>().join(" ");
    // MDN writes a shortcut as keys inside a key; only the outer one is set as code.
    if coded(element.node) || within(element.node, &["kbd"]) || key.is_empty() {
        return Some(said.into());
    }
    let longest = key.split(|one| one != '`').map(str::len).max().unwrap_or(0);
    let ticks = "`".repeat(longest + 1);
    let pad = if key.starts_with('`') || key.ends_with('`') {
        " "
    } else {
        ""
    };
    Some(format!("{ticks}{pad}{key}{pad}{ticks}").into())
}

// A link that runs a script or carries a page in itself is no place to go: its words arrive, its destination does not.
fn linked(handlers: &dyn Handlers, element: &Element) -> Option<HandlerResult> {
    let goes = attr(element, "href").unwrap_or_default();
    match scripted_destination(&goes) {
        true => Some(inner(handlers, element).into()),
        false => handlers.fallback(element),
    }
}

/// Whether a link's destination runs something when followed, read as a browser reads its scheme.
pub(super) fn scripted_destination(goes: &str) -> bool {
    let flat: String = goes
        .trim_start_matches(|one: char| one <= ' ')
        .chars()
        .filter(|one| !matches!(one, '\t' | '\n' | '\r'))
        .take(16)
        .collect::<String>()
        .to_ascii_lowercase();
    ["javascript:", "vbscript:", "data:"]
        .iter()
        .any(|scheme| flat.starts_with(scheme))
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
