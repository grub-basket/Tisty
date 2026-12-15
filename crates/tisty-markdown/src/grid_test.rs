use std::ops::Range;

use super::*;
use crate::read;

fn table_in(blocks: &[Block]) -> Option<Range<usize>> {
    blocks.iter().find_map(|one| match one.kind {
        Kind::Table { .. } => Some(one.at.clone()),
        _ => table_in(&one.inner),
    })
}

fn edited(text: &str, asked: &Edit) -> Result<String, Refused> {
    let at = table_in(read(text).blocks()).expect("a table");
    edit(text, at, asked)
}

// Tables as people write them, split by a line of `~`, so a new one is a few new lines.
const WRITTEN: &str = "| Vaccine        | Given | Due again |
| :------------- | :---: | --------: |
| Six-in-one     | march | 12 months |
| Rabies         | march | 12 months |
~
| Servicio | Precio {money CLP sum} | Nota \\| x |
| -------- | ---------------------: | ---- |
| Netflix \\| 4K | 9990 | `a \\| b` |
| Vacío |  |  |
~
a | b
--- | ---
1 | 2
~
| a | b |
| --- | --- |
| 1 | 2 |
~
> | Horas {duration sum} |
> | --- |
> | 1h30m |
~
- Una lista:

  | a | b |
  | - | - |
  | 1 |
~
| a | b |\r
| --- | --- |\r
| 1 | 2 |\r
";

#[test]
fn a_table_read_and_written_untouched_is_the_same_bytes() {
    for table in WRITTEN.split("~\n") {
        let said = table.trim_end_matches('\n');
        let said = said.strip_suffix('\r').unwrap_or(said);
        assert_eq!(Lines::read(said, false).written(), said, "{table}");
        let moved = edited(table, &Edit::RowMove { from: 0, to: 0 }).expect(table);
        assert_eq!(moved, table, "{table}");
    }
}

// Each case: `@` and the edit as the window sends it, the table, `=>`, and the table after or why not.
const EDITS: &str = r#"
@ {"kind":"cell","row":0,"column":1,"said":"9990"}
| Servicio | Precio |
| -------- | -----: |
| Spotify  | 6490   |
=>
| Servicio | Precio |
| -------- | -----: |
| Spotify  | 9990   |
@ {"kind":"cell","row":0,"column":0,"said":"Netflix | 4K\nUHD"}
| Servicio | Precio |
| --- | --- |
| x | 1 |
=>
| Servicio | Precio |
| --- | --- |
| Netflix \| 4K UHD | 1 |
@ {"kind":"cell","row":0,"column":2,"said":"sí"}
| a | b | c |
| --- | --- | --- |
| 1 |
=>
| a | b | c |
| --- | --- | --- |
| 1 |  | sí |
@ {"kind":"rename","column":1,"said":"Costo"}
| Servicio | Precio {money CLP sum} |
| --- | --- |
| x | 1 |
=>
| Servicio | Costo {money CLP sum}  |
| --- | --- |
| x | 1 |
@ {"kind":"retype","column":1,"words":"money  USD"}
| Servicio | Precio |
| --- | --- |
| x | 1 |
=>
| Servicio | Precio {money USD} |
| --- | --- |
| x | 1 |
@ {"kind":"retype","column":0,"words":""}
| Precio {money} |
| --- |
| 1 |
=>
| Precio         |
| --- |
| 1 |
@ {"kind":"retype","column":0,"words":"plata"}
| Precio |
| --- |
| 1 |
=>
unknownType
@ {"kind":"rowAdd","at":1}
> | a | b |
> | --- | --- |
> | 1 | 2 |
=>
> | a | b |
> | --- | --- |
> | 1 | 2 |
> |  |  |
@ {"kind":"rowAdd","at":0}
| a |
| --- |
=>
| a |
| --- |
|  |
@ {"kind":"rowRemove","row":0}
| a |
| --- |
| 1 |
| 2 |
=>
| a |
| --- |
| 2 |
@ {"kind":"rowCopy","row":0}
| a | b |
| --- | --- |
| 1 | x \| y |
| 2 | z |
=>
| a | b |
| --- | --- |
| 1 | x \| y |
| 1 | x \| y |
| 2 | z |
@ {"kind":"rowMove","from":2,"to":0}
| a |
| --- |
| 1 |
| 2 |
| 3 |
=>
| a |
| --- |
| 3 |
| 1 |
| 2 |
@ {"kind":"columnAdd","at":1}
| a | b |
| --- | :-: |
| 1 | 2 |
=>
| a |  | b |
| --- | --- | :-: |
| 1 |  | 2 |
@ {"kind":"columnRemove","column":0}
| a | b {number} |
| ------ | --: |
| 1 | 2 |
=>
| b {number} |
| --: |
| 2 |
@ {"kind":"columnRemove","column":0}
| a |
| --- |
| 1 |
=>
lastColumn
@ {"kind":"columnMove","from":0,"to":1}
| a | b {date} |
| :---------- | --- |
| 1 | 2026-11-14 |
=>
| b {date} | a |
| --- | :---------- |
| 2026-11-14 | 1 |
@ {"kind":"sort","column":1,"down":false}
| Servicio | Precio {money CLP} |
| --- | --: |
| Netflix | 9990 |
| Nada |  |
| Raro | pronto |
| Spotify | 6490 |
| Gratis | 0 |
=>
| Servicio | Precio {money CLP} |
| --- | --: |
| Gratis | 0 |
| Spotify | 6490 |
| Netflix | 9990 |
| Raro | pronto |
| Nada |  |
@ {"kind":"sort","column":1,"down":true}
| Servicio | Precio {money CLP} |
| --- | --: |
| Netflix | 9990 |
| Nada |  |
| Spotify | 6490 |
=>
| Servicio | Precio {money CLP} |
| --- | --: |
| Netflix | 9990 |
| Spotify | 6490 |
| Nada |  |
@ {"kind":"sort","column":0,"down":false}
| Ciudad |
| --- |
| Zapallar |
| **Ávila** |
| arica |
=>
| Ciudad |
| --- |
| arica |
| **Ávila** |
| Zapallar |
@ {"kind":"sort","column":0,"down":false}
| Cuándo {date} |
| --- |
| 2026-11-14 |
| 2026-03-01 |
| 2025-12-31 |
=>
| Cuándo {date} |
| --- |
| 2025-12-31 |
| 2026-03-01 |
| 2026-11-14 |
@ {"kind":"cell","row":5,"column":0,"said":"x"}
| a |
| --- |
| 1 |
=>
beyond
@ {"kind":"columnMove","from":0,"to":3}
| a | b |
| --- | --- |
=>
beyond
"#;

#[test]
fn each_edit_changes_the_table_as_asked_and_nothing_else() {
    for case in EDITS.split("\n@ ").filter(|one| !one.trim().is_empty()) {
        let case = case.trim_start_matches("@ ");
        let (asked, rest) = case.split_once('\n').expect(case);
        let (before, after) = rest.split_once("=>\n").expect(case);
        let asked: Edit = serde_json::from_str(asked).expect(asked);
        let text = format!("Antes.\n\n{before}\nDespués.\n");
        let expected = match after.trim_end() {
            "moved" | "beyond" | "unknownType" | "lastColumn" => Err(after.trim_end().to_string()),
            table => Ok(format!("Antes.\n\n{table}\n\nDespués.\n")),
        };
        let got = edited(&text, &asked).map_err(|why| why.word().to_string());
        assert_eq!(got, expected, "{case}");
        // The same edit on a file written with Windows line ends keeps them, whichever row ends up last.
        let crlf = |one: &str| one.replace('\n', "\r\n");
        let got = edited(&crlf(&text), &asked).map_err(|why| why.word().to_string());
        assert_eq!(got, expected.map(|one| crlf(&one)), "CRLF {case}");
    }
}

#[test]
fn a_table_that_moved_since_it_was_drawn_is_left_alone() {
    let text = "Antes.\n\n| a |\n| --- |\n| 1 |\n";
    let at = table_in(read(text).blocks()).expect("a table");
    let asked = Edit::RowRemove { row: 0 };
    assert_eq!(
        edit(text, at.start + 1..at.end, &asked),
        Err(Refused::Moved)
    );
    assert_eq!(edit(text, 0..6, &asked), Err(Refused::Moved));
    assert_eq!(
        edit(text, at.start..at.end + 50, &asked),
        Err(Refused::Moved)
    );
    assert!(edit(text, at, &asked).is_ok());
}

#[test]
fn an_edit_travels_as_the_window_writes_it() {
    let asked = Edit::Retype {
        column: 2,
        words: "money CLP sum".to_string(),
    };
    let said = serde_json::to_string(&asked).expect("written");
    assert_eq!(
        said,
        r#"{"kind":"retype","column":2,"words":"money CLP sum"}"#
    );
    assert_eq!(Refused::LastColumn.to_string(), "lastColumn");
}

#[test]
fn the_page_is_told_the_order_a_column_sorts_its_rows_in() {
    let text = "| Servicio | Precio {money CLP} |\n| --- | --: |\n| Netflix | 9990 |\n| Nada |  |\n| Spotify | 6490 |\n";
    let at = table_in(read(text).blocks()).expect("a table");
    assert_eq!(order(text, at.clone(), 1, false), Ok(vec![2, 0, 1]));
    assert_eq!(order(text, at.clone(), 1, true), Ok(vec![0, 2, 1]));
    assert_eq!(order(text, at.clone(), 0, false), Ok(vec![1, 0, 2]));
    assert_eq!(order(text, at, 2, false), Err(Refused::Beyond));
    assert_eq!(order(text, 0..3, 0, false), Err(Refused::Moved));
}

#[test]
fn edits_in_a_row_land_on_the_table_as_each_one_left_it() {
    let text = "Antes.\n\n| a |\n| --- |\n| 1 |\n| 2 |\n\nDespués.\n";
    let at = table_in(read(text).blocks()).expect("a table");
    let asked = [
        Edit::Cell {
            row: 0,
            column: 0,
            said: "uno largo".to_string(),
        },
        Edit::RowMove { from: 0, to: 1 },
        Edit::RowAdd { at: 2 },
    ];
    assert_eq!(
        edits(text, at.clone(), &asked),
        Ok("Antes.\n\n| a |\n| --- |\n| 2 |\n| uno largo |\n|  |\n\nDespués.\n".to_string())
    );
    assert_eq!(
        edits(text, at, &[Edit::RowRemove { row: 5 }]),
        Err(Refused::Beyond)
    );
}

#[test]
fn a_cell_opens_for_writing_as_the_file_has_it() {
    let text = "| Servicio | Precio {money CLP sum} |\n| --- | --: |\n| Netflix \\| 4K | **9990** |\n| Solo |\n";
    let at = table_in(read(text).blocks()).expect("a table");
    let said = written(text, at).expect("written");
    assert_eq!(said.heads, vec!["Servicio", "Precio"]);
    assert_eq!(
        said.rows,
        vec![vec![r"Netflix \| 4K", "**9990**"], vec!["Solo"]]
    );
    assert_eq!(written(text, 0..3), Err(Refused::Moved));
}

#[test]
fn a_byte_names_the_table_that_holds_it_even_inside_a_quote_or_a_list() {
    let text = "Antes.\n\n| a |\n| --- |\n| 1 |\n\n> | b |\n> | --- |\n> | 2 |\n\nDespués.\n";
    let first = table_in(read(text).blocks()).expect("a table");
    assert_eq!(around(text, first.start), Some(first.clone()));
    assert_eq!(around(text, first.start + 9), Some(first.clone()));
    assert_eq!(around(text, 2), None);
    let quoted = text.find("> | b").expect("the quote");
    let inner = around(text, quoted + 4).expect("the quoted table");
    assert!(text[inner.clone()].contains("| b |"));
    assert!(edit(text, inner, &Edit::RowAdd { at: 1 }).is_ok());
    assert_eq!(around(text, text.len() - 2), None);
}

// A column's head, the type word asked for, then the head after it.
const RECASTS: &str = "
Precio {money CLP sum} | money   => Precio {money CLP sum}
Precio {money CLP sum} | number  => Precio {number sum}
Precio {money CLP sum} | date    => Precio {date}
Fecha {date max}       | number  => Fecha {number max}
Fecha {date max}       | text    => Fecha
Notas                  | rating  => Notas {rating}
Notas                  | plata   => unknownType
";

#[test]
fn a_new_type_keeps_the_currency_and_total_that_still_apply() {
    for line in RECASTS.lines().filter(|one| !one.trim().is_empty()) {
        let (asked, expected) = line.split_once("=>").expect(line);
        let (head, word) = asked.split_once('|').expect(line);
        let text = format!("| {} |\n| --- |\n| 1 |\n", head.trim());
        let byte = text.find('|').expect("a pipe") + 2;
        let made = edits_near(
            &text,
            byte,
            &[Edit::Recast {
                column: 0,
                word: word.trim().to_string(),
            }],
        );
        let said = match made {
            Ok(one) => one
                .lines()
                .next()
                .unwrap_or_default()
                .trim_matches(['|', ' '])
                .to_string(),
            Err(why) => why.word().to_string(),
        };
        assert_eq!(said, expected.trim(), "{line}");
    }
}

#[test]
fn edits_near_a_byte_find_their_table_inside_a_quote_and_nothing_outside_it() {
    let text = "Antes.\n\n> | b |\n> | --- |\n> | 2 |\n";
    let byte = text.find("> | 2").expect("the row") + 4;
    let made = edits_near(text, byte, &[Edit::RowAdd { at: 1 }]).expect("edited");
    assert!(made.ends_with("> | 2 |\n> |  |\n"), "{made}");
    assert_eq!(
        edits_near(text, 1, &[Edit::RowAdd { at: 1 }]),
        Err(Refused::Moved)
    );
}

#[test]
fn a_text_tells_its_tables_by_the_heading_over_them_their_columns_and_first_cells() {
    let text = "# Casa\n\n| Cosa | Precio {money CLP sum} |\n| --- | --: |\n| **Sofá** | 90000 |\n| Mesa | pronto |\n\n## Viajes\n\n> | Lugar | Cuándo {date} |\n> | --- | --- |\n> | Lima | 2026-11-14 |\n";
    let all = shown(text);
    assert_eq!(all.len(), 2);
    assert_eq!(all[0].heading.as_deref(), Some("Casa"));
    assert_eq!(
        all[0]
            .columns
            .iter()
            .map(|one| (one.title.as_str(), one.kind.as_str()))
            .collect::<Vec<_>>(),
        vec![("Cosa", ""), ("Precio", "money CLP sum")]
    );
    assert_eq!(all[0].rows, vec!["Sofá", "Mesa"]);
    assert_eq!(all[1].heading.as_deref(), Some("Viajes"));
    assert_eq!(all[1].rows, vec!["Lima"]);
    assert_eq!(amiss(text, all[0].at.clone()), Ok(vec![(1, 1)]));
    assert_eq!(amiss(text, all[1].at.clone()), Ok(vec![]));
    assert!(shown("Sin tablas.\n").is_empty());
}

#[test]
fn a_table_s_heading_is_named_by_its_words_without_its_marks() {
    for (written, named) in [
        ("## Despensa ##", "Despensa"),
        ("Despensa\n--------", "Despensa"),
        ("Gastos\n======", "Gastos"),
        ("## Notas de C#", "Notas de C#"),
        ("### Lista #", "Lista"),
        ("## **Despensa**", "Despensa"),
        ("## Gastos de `casa`", "Gastos de casa"),
        ("## Gastos\n\n> [!NOTE]\n> ### Nota\n> dentro.", "Gastos"),
    ] {
        let text = format!("{written}\n\n| A | B |\n| --- | --- |\n| 1 | 2 |\n");
        assert_eq!(shown(&text)[0].heading.as_deref(), Some(named), "{written}");
    }
}

fn cells_written_again(text: &str) -> String {
    let at = table_in(read(text).blocks()).expect("a table");
    let said = written(text, at.clone()).expect("a table");
    let asked: Vec<Edit> = said
        .rows
        .iter()
        .enumerate()
        .flat_map(|(row, cells)| {
            cells
                .iter()
                .enumerate()
                .map(move |(column, one)| Edit::Cell {
                    row,
                    column,
                    said: one.clone(),
                })
        })
        .collect();
    edits(text, at, &asked).expect("the edits")
}

const PIPED_CODE: &str = "| `Moo\\\\|ooo` |\n|-------------|\n| `ooo\\\\|ooo` |\n";

#[test]
fn a_pipe_after_a_backslash_stays_inside_its_cell_as_the_reader_reads_it() {
    let said = written(PIPED_CODE, table_in(read(PIPED_CODE).blocks()).unwrap()).unwrap();
    assert_eq!(said.heads, vec![r"`Moo\\|ooo`"]);
    assert_eq!(said.rows, vec![vec![r"`ooo\\|ooo`".to_string()]]);
    let asked = Edit::Cell {
        row: 0,
        column: 0,
        said: r"`ooo\\|ooo` Z".to_string(),
    };
    assert_eq!(
        edited(PIPED_CODE, &asked).unwrap(),
        "| `Moo\\\\|ooo` |\n|-------------|\n| `ooo\\\\|ooo` Z |\n"
    );
}

#[test]
fn every_cell_written_again_as_it_was_leaves_the_table_as_it_was() {
    let tables = WRITTEN
        .split("~\n")
        .chain([PIPED_CODE, "|R1C1 |R1C2 |\n|--|--|\n|R1C1 |R1C2 |\n"])
        .chain(["| a|b |c|\n|-|-|-|\n|a|  b|c  |\n| x\\| |`\\|` |\n"]);
    for table in tables {
        assert_eq!(cells_written_again(table), table, "{table}");
    }
}

// The body cells of the first column, trimmed, after it is given `words` as its type.
fn column_after_retype(table: &str, words: &str) -> Vec<String> {
    let made = edited(
        table,
        &Edit::Retype {
            column: 0,
            words: words.to_string(),
        },
    )
    .expect("retyped");
    made.lines()
        .skip(2)
        .map(|line| {
            let line = line.trim().trim_start_matches('|');
            line.split('|')
                .next()
                .unwrap_or_default()
                .trim()
                .to_string()
        })
        .collect()
}

#[test]
fn a_new_type_rewrites_the_cells_it_can_read_its_way() {
    let cases = [
        (
            "percent",
            "| a |\n| --- |\n| 18% |\n| 5 |\n",
            vec!["18", "5"],
        ),
        (
            "check",
            "| a |\n| --- |\n| x |\n| sí |\n| no |\n",
            vec!["[x]", "[x]", "[ ]"],
        ),
        ("money", "| a |\n| --- |\n| \\$1200 |\n", vec!["1200"]),
        ("number", "| a |\n| --- |\n| 1,5 |\n", vec!["1.5"]),
    ];
    for (words, table, expected) in cases {
        assert_eq!(column_after_retype(table, words), expected, "{words}");
    }
}

#[test]
fn a_new_type_leaves_marked_odd_empty_and_valid_cells_as_they_are() {
    let table = "| a |\n| --- |\n| **18%** |\n| hola |\n|  |\n| 7 |\n| `18%` |\n";
    assert_eq!(
        column_after_retype(table, "percent"),
        vec!["**18%**", "hola", "", "7", "`18%`"]
    );
    let valid = "| a |\n| --- |\n| 7 |\n| 12.5 |\n";
    let made = edited(
        valid,
        &Edit::Retype {
            column: 0,
            words: "number".to_string(),
        },
    )
    .expect("retyped");
    assert!(made.contains("| 7"), "{made}");
    assert!(made.contains("| 12.5"), "{made}");
}

#[test]
fn turning_a_type_off_changes_no_body_cell() {
    let table = "| a {percent} |\n| --- |\n| 18% |\n| hola |\n";
    let off = edited(
        table,
        &Edit::Retype {
            column: 0,
            words: String::new(),
        },
    )
    .expect("retyped");
    assert_eq!(column_after_retype(&off, ""), vec!["18%", "hola"]);
    let text = edited(
        table,
        &Edit::Recast {
            column: 0,
            word: "text".to_string(),
        },
    )
    .expect("recast");
    assert!(text.contains("18%") && text.contains("hola"), "{text}");
}

#[test]
fn a_recast_rewrites_the_cells_like_a_retype_and_a_short_row_does_not_panic() {
    let table = "| a | b |\n| --- | --- |\n| 18% | y |\n| 5 |\n";
    let made = edited(
        table,
        &Edit::Recast {
            column: 1,
            word: "percent".to_string(),
        },
    )
    .expect("recast");
    assert!(made.contains("| 18%"), "{made}");
    let made = edited(
        table,
        &Edit::Retype {
            column: 1,
            words: "check".to_string(),
        },
    )
    .expect("retyped");
    assert!(made.contains("| [x]") && made.contains("| 5 |\n"), "{made}");
    let again = edited(
        table,
        &Edit::Recast {
            column: 0,
            word: "percent".to_string(),
        },
    )
    .expect("recast");
    assert!(again.contains("| 18 ") && !again.contains("18%"), "{again}");
}

#[test]
fn renaming_a_column_of_a_table_too_long_to_be_typed_keeps_its_hidden_braces() {
    let mut text = String::from("| Precio {money CLP} | Nota |\n| --- | --- |\n");
    for _ in 0..2001 {
        text.push_str("| 1 | x |\n");
    }
    let said = edited(
        &text,
        &Edit::Rename {
            column: 0,
            said: "Costo".into(),
        },
    )
    .unwrap();
    assert!(
        said.contains("Costo {money CLP}") && !said.contains("Precio"),
        "{said}"
    );
}
