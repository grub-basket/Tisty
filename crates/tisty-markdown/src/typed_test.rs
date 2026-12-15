use crate::{Holds, Kind, read, vocab};

// One head per line: as written, then the type read from it (or `-`), then the words left in the head.
const HEADS: &str = "
Precio {money CLP sum}  => money CLP sum => Precio
Precio {money clp}      => money CLP     => Precio
Precio {money sum}      => money sum     => Precio
Precio {money}          => money         => Precio
Activa {check}          => check         => Activa
Activa {check count}    => check count   => Activa
{check}                 => check         =>
Fecha {date max}        => date max      => Fecha
Horas {duration avg}    => duration avg  => Horas
Nota {rating avg}       => rating avg    => Nota
Etiquetas {tags count}  => tags count    => Etiquetas
Notas {text}            => text          => Notas
Notas {importante}      => -             => Notas {importante}
Precio{money}           => -             => Precio{money}
Fecha {date sum}        => -             => Fecha {date sum}
Activa {check sum}      => -             => Activa {check sum}
Precio {money CLP USD}  => -             => Precio {money CLP USD}
Precio {money sum CLP}  => -             => Precio {money sum CLP}
Precio {number CLP}     => -             => Precio {number CLP}
Precio {money CL}       => -             => Precio {money CL}
Total {sum avg}         => -             => Total {sum avg}
Precio {}               => -             => Precio {}
Precio {Money}          => -             => Precio {Money}
";

fn typed(holds: &Holds, total: Option<crate::Total>) -> String {
    let currency = match holds {
        Holds::Money {
            currency: Some(code),
        } => format!(" {code}"),
        _ => String::new(),
    };
    let total = total
        .map(|one| format!(" {}", one.word()))
        .unwrap_or_default();
    format!("{}{currency}{total}", holds.word())
}

#[test]
fn a_head_says_its_type_in_braces_only_when_every_word_is_known() {
    for line in HEADS.lines().filter(|one| !one.trim().is_empty()) {
        let parts: Vec<&str> = line.split("=>").map(str::trim).collect();
        let [head, expected, left] = parts[..] else {
            panic!("a case is three parts: {line}");
        };
        let text = format!("| {head} | b |\n| --- | --- |\n| 1 | 2 |\n");
        let doc = read(&text);
        let table = &doc.blocks()[0];
        let Kind::Table { columns } = &table.kind else {
            panic!("not a table: {line}");
        };
        let column = &columns[0];
        let read_as = match column.typed {
            Some(_) => typed(&column.holds, column.total),
            None => "-".to_string(),
        };
        assert_eq!(read_as, expected, "{line}");
        let cell = &table.inner[0].inner[0];
        let shown: String = cell.spans.iter().map(|one| &text[one.at.clone()]).collect();
        assert_eq!(shown.trim(), left, "{line}");
    }
}

#[test]
fn the_type_is_cut_from_the_head_and_nothing_else_moves() {
    let text = "| Servicio | Precio {money CLP sum} |\n| --- | --: |\n| Spotify | 6490 |\n";
    let doc = read(text);
    let Kind::Table { columns } = &doc.blocks()[0].kind else {
        panic!("not a table");
    };
    let at = columns[1].typed.clone().expect("typed");
    assert_eq!(&text[at], " {money CLP sum}");
    assert_eq!(columns[0].typed, None);
    assert_eq!(doc.text(), text);
}

#[test]
fn braces_in_code_or_after_a_pen_are_not_a_type() {
    for head in ["`{money}`", "==Precio=={green}", "**Precio {money}**"] {
        let text = format!("| {head} |\n| --- |\n| 1 |\n");
        let doc = read(&text);
        let Kind::Table { columns } = &doc.blocks()[0].kind else {
            panic!("not a table");
        };
        assert_eq!(columns[0].typed, None, "{head}");
    }
}

#[test]
fn a_table_past_its_size_is_read_as_words() {
    let mut text = String::from("| Precio {money} |\n| --- |\n");
    for _ in 0..2001 {
        text.push_str("| 1 |\n");
    }
    let doc = read(&text);
    let Kind::Table { columns } = &doc.blocks()[0].kind else {
        panic!("not a table");
    };
    assert_eq!(columns[0].typed, None);
}

#[test]
fn a_table_past_its_bytes_is_read_as_words_however_few_its_rows() {
    let mut text = String::from("| Precio {money} | Notas |\n| --- | --- |\n");
    let long = "palabra ".repeat(60);
    for _ in 0..600 {
        text.push_str(&format!("| 1 | {long} |\n"));
    }
    assert!(text.len() > 256 * 1024);
    let doc = read(&text);
    let Kind::Table { columns } = &doc.blocks()[0].kind else {
        panic!("not a table");
    };
    assert_eq!(columns[0].typed, None);
}

#[test]
fn every_word_in_the_vocabulary_is_a_type_or_a_total_tisty_reads() {
    for word in vocab::HOLDS {
        let (holds, _) = super::understood(word).expect(word);
        assert_eq!(holds.word(), *word);
    }
    for word in vocab::TOTALS {
        let (_, total) = super::understood(&format!("number {word}")).expect(word);
        assert_eq!(total.map(crate::Total::word), Some(*word));
    }
}

fn guess(head: &[&str], body: &[&[&str]]) -> (Vec<String>, Vec<Vec<String>>) {
    let mut head: Vec<String> = head.iter().map(|one| one.to_string()).collect();
    let mut body: Vec<Vec<String>> = body
        .iter()
        .map(|row| row.iter().map(|one| one.to_string()).collect())
        .collect();
    super::guessed(&mut head, &mut body);
    (head, body)
}

fn column(body: &[Vec<String>], at: usize) -> Vec<&str> {
    body.iter().map(|row| row[at].as_str()).collect()
}

#[test]
fn a_column_of_one_reading_gets_its_type() {
    let cases: [(&[&str], &str); 5] = [
        (&["2026-01-02", "2025-12-31"], "date"),
        (&["1488", "-149", "3.5"], "number"),
        (&["18%", "5 %"], "percent"),
        (&["https://a.cl", "http://b.cl/x?y=1"], "url"),
        (&["ana@x.cl", "luis@y.org"], "email"),
    ];
    for (cells, word) in cases {
        let rows: Vec<[&str; 1]> = cells.iter().map(|one| [*one]).collect();
        let rows: Vec<&[&str]> = rows.iter().map(|row| row.as_slice()).collect();
        let (head, _) = guess(&["col"], &rows);
        assert_eq!(head, vec![format!("col {{{word}}}")], "{cells:?}");
    }
}

#[test]
fn a_percent_column_drops_its_sign() {
    let (head, body) = guess(&["avance"], &[&["18%"], &["5 %"], &[""]]);
    assert_eq!(head, vec!["avance {percent}"]);
    assert_eq!(column(&body, 0), vec!["18", "5", ""]);
}

#[test]
fn empty_cells_are_allowed_and_an_empty_head_takes_the_bare_type() {
    let (head, body) = guess(&[""], &[&["1"], &[""], &["2"]]);
    assert_eq!(head, vec!["{number}"]);
    assert_eq!(column(&body, 0), vec!["1", "", "2"]);
}

#[test]
fn a_column_mixing_a_number_and_a_word_stays_text() {
    let (head, body) = guess(&["a"], &[&["1"], &["dos"], &["3"]]);
    assert_eq!(head, vec!["a"]);
    assert_eq!(column(&body, 0), vec!["1", "dos", "3"]);
}

#[test]
fn a_dotted_thousands_mark_keeps_the_column_text() {
    for cells in [
        ["1.488", "149"],
        ["12.300.000", "5"],
        ["-1.488", "7"],
        ["1.488%", "7%"],
    ] {
        let rows: Vec<[&str; 1]> = cells.iter().map(|one| [*one]).collect();
        let rows: Vec<&[&str]> = rows.iter().map(|row| row.as_slice()).collect();
        let (head, body) = guess(&["n"], &rows);
        assert_eq!(head, vec!["n"], "{cells:?}");
        assert_eq!(column(&body, 0), cells, "{cells:?}");
    }
    let (head, _) = guess(&["n"], &[&["1.5"], &["2.25"]]);
    assert_eq!(head, vec!["n {number}"], "plain decimals are numbers");
}

#[test]
fn fewer_than_two_values_stay_text() {
    for rows in [
        vec![&["5"][..]],
        vec![&["5"][..], &[""][..]],
        vec![&[""][..], &[""][..]],
    ] {
        let (head, _) = guess(&["n"], &rows);
        assert_eq!(head, vec!["n"]);
    }
}

#[test]
fn a_head_that_already_holds_braces_is_left_alone() {
    for title in ["Precio {money}", "x {", "x }"] {
        let (head, body) = guess(&[title], &[&["1"], &["2"]]);
        assert_eq!(head, vec![title]);
        assert_eq!(column(&body, 0), vec!["1", "2"]);
    }
}

#[test]
fn the_two_thousand_row_cap_holds() {
    let rows =
        |count: usize| -> Vec<Vec<String>> { (0..count).map(|at| vec![at.to_string()]).collect() };
    let mut head = vec!["n".to_string()];
    super::guessed(&mut head, &mut rows(2000));
    assert_eq!(head, vec!["n {number}"]);
    let mut head = vec!["n".to_string()];
    super::guessed(&mut head, &mut rows(2001));
    assert_eq!(head, vec!["n"]);
}

#[test]
fn columns_are_typed_on_their_own_and_a_short_row_counts_as_empty() {
    let mut head = vec!["nombre".to_string(), "edad".to_string(), "mail".to_string()];
    let mut body = vec![
        vec!["Ana".to_string(), "30".to_string()],
        vec!["Luis".to_string(), "25".to_string(), "l@x.cl".to_string()],
        vec!["Eva".to_string(), "41".to_string(), "e@x.cl".to_string()],
    ];
    super::guessed(&mut head, &mut body);
    assert_eq!(head, vec!["nombre", "edad {number}", "mail {email}"]);
    assert_eq!(body[0], vec!["Ana", "30"]);
}

#[test]
fn types_that_cannot_be_told_from_words_are_never_guessed() {
    for cells in [
        ["yes", "no"],
        ["+56 9 1234 5678", "+56 9 8765 4321"],
        ["4", "5 stars"],
    ] {
        let rows: Vec<[&str; 1]> = cells.iter().map(|one| [*one]).collect();
        let rows: Vec<&[&str]> = rows.iter().map(|row| row.as_slice()).collect();
        let (head, _) = guess(&["c"], &rows);
        assert_eq!(head, vec!["c"], "{cells:?}");
    }
}

fn long_table(rows: usize) -> String {
    let mut text = String::from("| Precio {money CLP} | Nota |\n| --- | --- |\n");
    for _ in 0..rows {
        text.push_str("| 1 | x |\n");
    }
    text
}

fn first_column(text: &str) -> crate::Column {
    let doc = read(text);
    let Kind::Table { columns } = &doc.blocks()[0].kind else {
        panic!("not a table");
    };
    columns[0].clone()
}

#[test]
fn two_thousand_rows_are_typed_and_two_thousand_and_one_hide_their_braces() {
    let text = long_table(2000);
    let column = first_column(&text);
    assert!(column.typed.is_some() && column.unread.is_none());
    let html = crate::html(&read(&text));
    assert!(html.contains("data-type=\"money\"") && !html.contains("data-untyped"));

    let text = long_table(2001);
    let column = first_column(&text);
    assert!(column.typed.is_none());
    let at = column.unread.expect("braces kept apart");
    assert_eq!(&text[at], " {money CLP}");
    let html = crate::html(&read(&text));
    assert!(html.contains("<th scope=\"col\" data-untyped"), "{html}");
    assert!(
        !html.contains("{money") && !html.contains("data-type"),
        "{html}"
    );
    assert!(html.contains("Precio"));
}

#[test]
fn a_table_past_its_bytes_hides_the_braces_too() {
    let mut text = String::from("| Precio {money} | Notas |\n| --- | --- |\n");
    let long = "palabra ".repeat(60);
    for _ in 0..600 {
        text.push_str(&format!("| 1 | {long} |\n"));
    }
    let column = first_column(&text);
    assert!(column.typed.is_none() && column.unread.is_some());
}

#[test]
fn an_untyped_long_table_says_no_braces_in_prose_and_drops_them_on_export() {
    let text = long_table(2001);
    assert!(!crate::prose(&text).contains("money"));
    let out = crate::to_standard(&text, &|_| None);
    assert!(!out.contains("{money"));
    assert!(out.starts_with("| Precio"));
}

#[test]
fn reading_again_shifts_the_hidden_braces_with_the_table() {
    let text = format!("Uno.\n\n{}", long_table(2001));
    let was = read(&text);
    let next = text.replacen("Uno.", "Uno y dos.", 1);
    let again = crate::reread(was, &next);
    assert_eq!(again, read(&next));
    let Kind::Table { columns } = &again.blocks()[1].kind else {
        panic!("not a table");
    };
    let at = columns[0].unread.clone().expect("kept");
    assert_eq!(&next[at], " {money CLP}");
}

#[test]
fn a_lone_percent_sign_is_not_an_empty_cell() {
    let (head, body) = guess(&["col"], &[&["5%"], &["%"], &["6%"]]);
    assert_eq!(head, vec!["col".to_string()]);
    assert_eq!(column(&body, 0), ["5%", "%", "6%"]);
}
