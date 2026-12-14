use std::ops::Range;

use tisty_markdown::grid::{self, Edit, Refused};
use tisty_markdown::{Block, Kind, html, read, reread, to_standard};

fn alone(text: &str) -> String {
    to_standard(text, &|_| None)
}

fn page(text: &str) -> String {
    html(&read(text))
}

fn table_in(blocks: &[Block]) -> Option<Range<usize>> {
    blocks.iter().find_map(|one| match one.kind {
        Kind::Table { .. } => Some(one.at.clone()),
        _ => table_in(&one.inner),
    })
}

fn cell(text: &str, row: usize, said: &str) -> Result<String, Refused> {
    let at = table_in(read(text).blocks()).expect("a table");
    let said = said.to_string();
    grid::edit(
        text,
        at,
        &Edit::Cell {
            row,
            column: 0,
            said,
        },
    )
}

#[test]
fn a_cell_ending_in_a_backslash_never_escapes_the_border_of_a_tight_table() {
    for table in ["|a|b|\n|-|-|\n|1|2|\n", "|a|\n|-|\n|1|\n"] {
        let written = cell(table, 0, "x\\").expect(table);
        assert_eq!(grid::shown(&written)[0].rows[0], "x\\", "{written:?}");
        assert_eq!(
            grid::shown(&written)[0].columns.len(),
            grid::shown(table)[0].columns.len(),
            "{written:?}"
        );
    }
}

#[test]
fn a_table_in_a_blockquote_or_with_crlf_takes_an_edit_in_place() {
    assert_eq!(
        cell("> | a |\n> | - |\n> | 1 |\n", 0, "z").unwrap(),
        "> | a |\n> | - |\n> | z |\n"
    );
    assert_eq!(
        cell("| a |\r\n| - |\r\n| 1 |\r\n", 0, "z").unwrap(),
        "| a |\r\n| - |\r\n| z |\r\n"
    );
}

#[test]
fn a_break_keeps_a_backslash_after_a_closed_mark_and_uses_spaces_where_it_would_change_the_text() {
    assert_eq!(alone("**a**\nb"), "**a**\\\nb");
    assert_eq!(alone("x _\ny_"), "x _  \ny_");
    assert_eq!(alone("a|\nb"), "a|  \nb");
    assert_eq!(alone("[a\nb](u)"), "[a  \nb](u)");
    assert!(page(&alone("[a\nb](u)")).contains("<a href=\"u\">a<br>b</a>"));
}

#[test]
fn a_tight_item_with_a_fence_draws_its_words_after_it_and_a_loose_one_stays_as_it_was() {
    let tight = "- a\n  ```\n  c\n  ```\n  x\n  y\n";
    let drawn = page(tight);
    assert!(
        drawn.find("</figure>").unwrap() < drawn.find("x<br>y").unwrap(),
        "{drawn}"
    );
    let loose = "- a\n\n  ```\n  c\n  ```\n  x\n";
    let drawn = page(loose);
    assert!(
        drawn.contains("<p data-at=\"2-4\">a</p>") && drawn.contains("<p data-at=\"23-25\">x</p>"),
        "{drawn}"
    );
}

#[test]
fn reading_again_a_text_gives_the_blocks_reading_it_new_gives() {
    let was = read("- a\n");
    for text in [
        "- a\n  ```\n  c\n  ```\n  x\n  y\n",
        "- a\n\n  ```\n  c\n  ```\n  x\n",
        "| a |\n| - |\n| `c \\| d` |\n",
    ] {
        assert_eq!(
            reread(was.clone(), text).blocks(),
            read(text).blocks(),
            "{text:?}"
        );
    }
}

#[test]
fn a_letter_typed_in_the_words_after_a_block_of_an_item_reads_as_the_whole_text_does() {
    let text = "Antes.\n\n- paso\n  ```\n  c\n  ```\n  despues\n  y mas\n\nFin.\n";
    for at in [
        text.find("despues").unwrap() + 3,
        text.find("y mas").unwrap(),
        text.find("paso").unwrap(),
    ] {
        for typed in ["x", "", "\n"] {
            let end = if typed.is_empty() { at + 1 } else { at };
            let mut now = text.to_string();
            now.replace_range(at..end, typed);
            let again = tisty_markdown::reread_edit(read(text), at..end, typed)
                .unwrap_or_else(|was| reread(was, &now));
            let fresh = read(&now);
            assert_eq!(again.blocks(), fresh.blocks(), "{now:?}");
            assert_eq!(
                tisty_markdown::html_placed(&again),
                tisty_markdown::html_placed(&fresh),
                "{now:?}"
            );
        }
    }
}
