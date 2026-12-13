use serde_json::{Value, json};

use super::super::Refused;

/// The table, numbered from 1, a passage sits inside without taking all of it.
pub(super) fn in_a_table(body: &str, start: usize, end: usize) -> Option<usize> {
    let end = start + body.get(start..end).map_or(0, |one| one.trim_end().len());
    tisty_markdown::grid::shown(body)
        .iter()
        .position(|table| {
            let whole_end = table.at.start + body[table.at.clone()].trim_end().len();
            let inside = start >= table.at.start && end <= table.at.end;
            let all_of_it = start <= table.at.start && end >= whole_end;
            inside && !all_of_it
        })
        .map(|at| at + 1)
}

pub(super) struct Celled<'a> {
    pub doc: &'a str,
    pub before: &'a str,
    pub after: &'a str,
    pub nth: usize,
}

pub(super) fn a_table_s_cells(named: &str, celled: &Celled) -> Refused {
    let nth = celled.nth;
    let kept = "so a row someone else just wrote is not written over. To replace the whole table, \
                name all of it.";
    Refused::Tool(match one_cell_changed(celled) {
        Some((row, column, value)) => {
            let call = json!({
                "doc": celled.doc,
                "action": "set",
                "table": nth,
                "row": row,
                "column": column,
                "value": value,
            });
            format!(
                "that passage is inside table {nth} of {named}, in row {row}, column {column}, so \
                 nothing was changed. Its cell changes with `doc_edit_table`, which names it by \
                 row and column, {kept} This call writes the cell as your edit had it:\n\n{call}"
            )
        }
        None => format!(
            "that passage is inside table {nth} of {named}, so nothing was changed. A table's \
             cells and rows change with `doc_edit_table` (`set`, `add_row`, `remove_row`, \
             `rename_column` and the rest), which names them by row and column, {kept}"
        ),
    })
}

fn one_cell_changed(celled: &Celled) -> Option<(usize, Value, String)> {
    let at = celled.nth.checked_sub(1)?;
    let was_at = tisty_markdown::grid::shown(celled.before)
        .get(at)?
        .at
        .clone();
    let now_at = tisty_markdown::grid::shown(celled.after)
        .get(at)?
        .at
        .clone();
    let was = tisty_markdown::grid::written(celled.before, was_at).ok()?;
    let now = tisty_markdown::grid::written(celled.after, now_at).ok()?;
    let same_shape = was.heads == now.heads
        && was.rows.len() == now.rows.len()
        && was
            .rows
            .iter()
            .zip(&now.rows)
            .all(|(a, b)| a.len() == b.len());
    if !same_shape {
        return None;
    }
    let mut changed = was
        .rows
        .iter()
        .zip(&now.rows)
        .enumerate()
        .flat_map(|(row, (a, b))| {
            a.iter()
                .zip(b)
                .enumerate()
                .filter(|(_, (x, y))| x != y)
                .map(move |(column, (_, y))| (row, column, y.clone()))
        });
    let (row, column, value) = changed.next()?;
    if changed.next().is_some() {
        return None;
    }
    let title = was.heads.get(column)?;
    let named_once = was.heads.iter().filter(|one| *one == title).count() == 1;
    let column = match named_once && !title.trim().is_empty() {
        true => json!(title),
        false => json!(column + 1),
    };
    Some((row + 1, column, value))
}
