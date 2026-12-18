//! Tables a pasted or imported page holds: spreadsheets, Word, Docs and the web, said as the language's tables.
//! Spans are laid on a grid so no cell changes column, a head of two rows is said as one, and a table with no `th` takes its first row as its head.

use htmd::Element;
use htmd::HtmlToMarkdownBuilder;
use htmd::element_handler::{Context, HandlerResult, Handlers};
use htmd::node::Node;

use super::pasted::kids;

/// The tables' handlers, asked after the noise's and the marks' and before the dispatcher's.
pub(super) fn hooked(builder: HtmlToMarkdownBuilder) -> HtmlToMarkdownBuilder {
    builder.add_handler(vec!["table"], tabled)
}

const COLSPAN_AT_MOST: usize = 1000;
const ROWSPAN_AT_MOST: usize = 65_534;
const SLOTS_AT_MOST: usize = 1 << 20;
const JOINED: &str = " · ";
// A `pre` is not among them: a data table can hold code, said inline in its cell.
const BLOCKS: [&str; 11] = [
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "ul",
    "ol",
    "dl",
    "blockquote",
    "hr",
];

thread_local! {
    static CELLS_OPEN: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Whether the walk is inside a cell of a table said as a grid, where only one line fits.
pub(super) fn in_a_cell() -> bool {
    CELLS_OPEN.with(|open| open.get() > 0)
}

struct CellOpen;

impl CellOpen {
    fn opened() -> Self {
        CELLS_OPEN.with(|open| open.set(open.get() + 1));
        Self
    }
}

impl Drop for CellOpen {
    fn drop(&mut self) {
        CELLS_OPEN.with(|open| open.set(open.get().saturating_sub(1)));
    }
}

struct Cell {
    said: String,
    lean: Option<Lean>,
    head: bool,
    rows: usize,
}

#[derive(Clone, Copy)]
struct Slot {
    cell: usize,
    first: bool,
}

struct Row<'a> {
    node: Node<'a>,
    headed: bool,
    // A span reaches no further than its own section: the head, a body or the foot.
    ends: usize,
}

struct Grid {
    cells: Vec<Cell>,
    slots: Vec<Vec<Option<Slot>>>,
    headed: Vec<bool>,
    width: usize,
}

fn tabled(handlers: &dyn Handlers, element: &Element) -> Option<HandlerResult> {
    let (captions, rows) = parts(element.node);
    let grid = (!laid_out(element.node))
        .then(|| gridded(handlers, &rows))
        .flatten();
    // A table holding another or blocks of a page lays it out; with no `th`, so does one of a single row or column, as for tabbed text.
    let Some(mut grid) = grid.filter(|one| {
        one.cells.len() > 1 && (named_its_head(one) || one.slots.len() > 1 && one.width > 1)
    }) else {
        return unwrapped(handlers, &captions, &rows);
    };
    let mut above: Vec<String> = captions
        .iter()
        .map(|one| flat(&handlers.walk_children_content(one, Context::INLINE)))
        .filter(|one| !one.is_empty())
        .collect();
    if let Some(title) = titled(&grid) {
        above.push(title);
        grid.slots.remove(0);
        grid.headed.remove(0);
    }
    let headed = match grid.headed.iter().take_while(|one| **one).count() {
        0 => named(&grid).max(1),
        some => some,
    };
    let headed = match reached(&grid, headed) {
        // A head of every row would fold the whole table into one line.
        all if all == grid.slots.len() && all > 1 => 1,
        some => some,
    };
    let (mut head, mut body) = said(&grid, headed);
    tisty_markdown::typed_pasted(&mut head, &mut body);
    let mut out = String::from("\n\n");
    for one in above {
        out.push_str(&one);
        out.push_str("\n\n");
    }
    out.push_str(&drawn(&head, &body, &leans(&grid)));
    out.push('\n');
    Some(out.into())
}

fn parts<'a>(table: &Node<'a>) -> (Vec<Node<'a>>, Vec<Row<'a>>) {
    let mut captions = Vec::new();
    let (mut head, mut body, mut foot) = (Vec::new(), Vec::new(), Vec::new());
    let mut loose = Vec::new();
    for child in kids(table) {
        let tag = child.tag_name();
        if tag != Some("tr") && !loose.is_empty() {
            body.push((std::mem::take(&mut loose), false));
        }
        match tag {
            Some("caption") => captions.push(child),
            Some("thead") => head.push((rows_of(&child), true)),
            Some("tbody") => body.push((rows_of(&child), false)),
            Some("tfoot") => foot.push((rows_of(&child), false)),
            Some("tr") => loose.push(child),
            _ => {}
        }
    }
    if !loose.is_empty() {
        body.push((loose, false));
    }
    let mut rows = Vec::new();
    for (section, headed) in head.into_iter().chain(body).chain(foot) {
        let ends = rows.len() + section.len();
        rows.extend(section.into_iter().map(|node| Row { node, headed, ends }));
    }
    (captions, rows)
}

fn rows_of<'a>(section: &Node<'a>) -> Vec<Node<'a>> {
    kids(section)
        .filter(|one| one.tag_name() == Some("tr"))
        .collect()
}

fn laid_out(table: &Node) -> bool {
    kids(table).any(|child| holds_a_block(&child))
}

fn holds_a_block(node: &Node) -> bool {
    node.tag_name()
        .is_some_and(|tag| tag == "table" || BLOCKS.contains(&tag))
        || kids(node).any(|child| holds_a_block(&child))
}

fn gridded(handlers: &dyn Handlers, rows: &[Row]) -> Option<Grid> {
    let mut grid = Grid {
        cells: Vec::new(),
        slots: vec![Vec::new(); rows.len()],
        headed: rows.iter().map(|one| one.headed).collect(),
        width: 0,
    };
    for (at, row) in rows.iter().enumerate() {
        let mut column = 0;
        for node in kids(&row.node) {
            let head = match node.tag_name() {
                Some("th") => true,
                Some("td") => false,
                _ => continue,
            };
            while grid.slots[at].get(column).is_some_and(Option::is_some) {
                column += 1;
            }
            let left = row.ends - at;
            let down = match spanned(&node, "rowspan", ROWSPAN_AT_MOST) {
                0 => left,
                many => many.min(left),
            };
            let across = spanned(&node, "colspan", COLSPAN_AT_MOST).max(1);
            let width = grid.width.max(column + across);
            if width.saturating_mul(rows.len()) > SLOTS_AT_MOST {
                return None;
            }
            grid.width = width;
            let cell = grid.cells.len();
            for (below, slots) in grid.slots[at..at + down].iter_mut().enumerate() {
                if slots.len() < column + across {
                    slots.resize(column + across, None);
                }
                for (aside, slot) in slots[column..column + across].iter_mut().enumerate() {
                    let first = below == 0 && aside == 0;
                    slot.get_or_insert(Slot { cell, first });
                }
            }
            let said = {
                let _open = CellOpen::opened();
                handlers.walk_children_content(&node, Context::BLOCK)
            };
            grid.cells.push(Cell {
                said: celled(&said),
                lean: leaning(&node),
                head,
                rows: down,
            });
            column += across;
        }
    }
    for row in &mut grid.slots {
        row.resize(grid.width, None);
    }
    let filled: Vec<bool> = grid
        .slots
        .iter()
        .map(|row| row.iter().any(Option::is_some))
        .collect();
    let mut kept = filled.iter();
    grid.slots.retain(|_| kept.next().copied().unwrap_or(false));
    let mut kept = filled.iter();
    grid.headed
        .retain(|_| kept.next().copied().unwrap_or(false));
    Some(lean(grid))
}

#[derive(Clone, Copy)]
enum Lean {
    Left,
    Center,
    Right,
}

// A column leans as its head says in `align` or a `text-align` style; a spreadsheet leans every cell on its own.
fn leaning(node: &Node) -> Option<Lean> {
    let style = node
        .attr("style")
        .map(|one| one.to_ascii_lowercase())
        .unwrap_or_default();
    let styled = style.split(';').find_map(|one| {
        let (name, value) = one.split_once(':')?;
        (name.trim() == "text-align").then(|| value.trim().to_string())
    });
    match styled
        .or_else(|| {
            node.attr("align")
                .map(|one| one.trim().to_ascii_lowercase())
        })?
        .as_str()
    {
        "left" | "start" => Some(Lean::Left),
        "center" => Some(Lean::Center),
        "right" | "end" => Some(Lean::Right),
        _ => None,
    }
}

fn leans(grid: &Grid) -> Vec<Option<Lean>> {
    (0..grid.width)
        .map(|column| {
            grid.slots.iter().find_map(|row| {
                row[column]
                    .map(|one| &grid.cells[one.cell])
                    .filter(|cell| cell.head)
                    .and_then(|cell| cell.lean)
            })
        })
        .collect()
}

fn lean(mut grid: Grid) -> Grid {
    let opened: Vec<bool> = (0..grid.width)
        .map(|column| {
            grid.slots
                .iter()
                .any(|row| row[column].is_some_and(|one| one.first))
        })
        .collect();
    for row in &mut grid.slots {
        let mut column = opened.iter();
        row.retain(|_| column.next().copied().unwrap_or(false));
    }
    grid.width = opened.iter().filter(|one| **one).count();
    grid
}

fn spanned(node: &Node, name: &str, most: usize) -> usize {
    let digits: Option<String> = node.attr(name).map(|one| {
        one.trim()
            .chars()
            .take_while(char::is_ascii_digit)
            .collect()
    });
    match digits.filter(|one| !one.is_empty()) {
        Some(digits) => digits.parse::<usize>().map_or(most, |one| one.min(most)),
        None => 1,
    }
}

fn titled(grid: &Grid) -> Option<String> {
    let first = grid.slots.first()?;
    let cell = first.first().copied().flatten()?.cell;
    let alone = grid.width > 1
        && grid.slots.len() > 1
        && grid.cells[cell].rows == 1
        && first
            .iter()
            .all(|one| one.is_some_and(|one| one.cell == cell));
    // A `th` across the table over a row of `th` heads a group of columns, said joined with each.
    let grouping = || grid.cells[cell].head && all_heads(grid, &grid.slots[1]);
    (alone && !grouping()).then(|| grid.cells[cell].said.clone())
}

fn named_its_head(grid: &Grid) -> bool {
    grid.headed.iter().any(|one| *one) || grid.cells.iter().any(|one| one.head)
}

fn named(grid: &Grid) -> usize {
    grid.slots
        .iter()
        .take_while(|row| all_heads(grid, row))
        .count()
}

fn all_heads(grid: &Grid, row: &[Option<Slot>]) -> bool {
    let mut own = row
        .iter()
        .flatten()
        .filter(|one| one.first)
        .map(|one| &grid.cells[one.cell])
        .peekable();
    own.peek().is_some() && own.all(|one| one.head)
}

fn reached(grid: &Grid, headed: usize) -> usize {
    let mut reach = headed.min(grid.slots.len());
    let mut at = 0;
    while at < reach {
        for one in grid.slots[at].iter().flatten().filter(|one| one.first) {
            reach = reach.max((at + grid.cells[one.cell].rows).min(grid.slots.len()));
        }
        at += 1;
    }
    reach
}

fn said(grid: &Grid, headed: usize) -> (Vec<String>, Vec<Vec<String>>) {
    let head = (0..grid.width)
        .map(|column| {
            let mut cells: Vec<usize> = grid.slots[..headed]
                .iter()
                .filter_map(|row| row[column].map(|one| one.cell))
                .collect();
            cells.dedup();
            let mut words: Vec<&str> = cells
                .iter()
                .map(|one| unbolded(&grid.cells[*one].said))
                .filter(|one| !one.is_empty())
                .collect();
            words.dedup();
            words.join(JOINED)
        })
        .collect();
    let body = grid.slots[headed..]
        .iter()
        .map(|row| {
            row.iter()
                .map(|one| match one {
                    Some(one) if one.first => grid.cells[one.cell].said.clone(),
                    _ => String::new(),
                })
                .collect()
        })
        .collect();
    (head, body)
}

fn unbolded(said: &str) -> &str {
    said.strip_prefix("**")
        .and_then(|one| one.strip_suffix("**"))
        .filter(|one| !one.is_empty() && !one.contains("**"))
        .unwrap_or(said)
}

// The language's cell holds one line, so its paragraphs and breaks part words with a space, as `breaks::unbroken` does.
fn celled(said: &str) -> String {
    unbroken(said)
        .lines()
        .map(str::trim)
        .filter(|one| !one.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
        .replace('|', "\\|")
}

// A `<br>` escaped with a backslash is text the page wrote, not a break.
fn unbroken(said: &str) -> String {
    let mut out = String::with_capacity(said.len());
    let mut rest = said;
    while let Some(at) = rest.find("<br>") {
        let before = &rest[..at];
        out.push_str(before);
        match before.ends_with('\\') {
            true => out.push_str("<br>"),
            false => out.push('\n'),
        }
        rest = &rest[at + "<br>".len()..];
    }
    out.push_str(rest);
    out
}

fn flat(said: &str) -> String {
    said.split_whitespace().collect::<Vec<_>>().join(" ")
}

// htmd reads a cell's insides as words, which would undo a layout's headings and lists.
fn unwrapped(handlers: &dyn Handlers, captions: &[Node], rows: &[Row]) -> Option<HandlerResult> {
    let cells = rows
        .iter()
        .flat_map(|row| kids(&row.node).filter(|one| matches!(one.tag_name(), Some("td" | "th"))));
    let said: Vec<String> = captions
        .iter()
        .cloned()
        .chain(cells)
        .map(|one| {
            let said = handlers.walk_children_content(&one, Context::BLOCK);
            said.trim_matches('\n').to_string()
        })
        .filter(|one| !one.trim().is_empty())
        .collect();
    match said.is_empty() {
        true => None,
        false => Some(format!("\n\n{}\n\n", said.join("\n\n")).into()),
    }
}

// htmd's own padding, so a table that always arrived well arrives the same.
fn drawn(head: &[String], body: &[Vec<String>], leans: &[Option<Lean>]) -> String {
    let width = |said: &str| said.chars().count();
    let mut widths: Vec<usize> = head.iter().map(|one| width(one).max(1)).collect();
    for row in body {
        for (wide, one) in widths.iter_mut().zip(row) {
            *wide = (*wide).max(width(one));
        }
    }
    let line = |row: &[String]| {
        let mut out = String::from("|");
        for (at, wide) in widths.iter().enumerate() {
            let one = row.get(at).map(String::as_str).unwrap_or_default();
            out.push_str(&format!(" {one}{} |", " ".repeat(wide - width(one))));
        }
        out.push('\n');
        out
    };
    let mut out = line(head);
    out.push('|');
    for (at, wide) in widths.iter().enumerate() {
        let rule = match leans.get(at).copied().flatten() {
            None => "-".repeat(*wide),
            Some(Lean::Left) => format!(":{}", "-".repeat((*wide).max(3) - 1)),
            Some(Lean::Center) => format!(":{}:", "-".repeat((*wide).max(3) - 2)),
            Some(Lean::Right) => format!("{}:", "-".repeat((*wide).max(3) - 1)),
        };
        out.push_str(&format!(" {rule} |"));
    }
    out.push('\n');
    for row in body {
        out.push_str(&line(row));
    }
    out
}
