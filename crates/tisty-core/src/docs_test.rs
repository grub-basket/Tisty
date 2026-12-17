const REPRO: &str = "Repro\n\n## S\n\nx";

#[test]
fn a_run_that_begins_past_the_last_line_is_nothing_at_all() {
    assert_eq!(super::lines_between(REPRO, 6, 5), "");
    assert_eq!(super::lines_between(REPRO, 9, 9), "");
}

#[test]
fn a_section_reaches_the_next_heading_of_its_own_rank_and_drops_the_blank_lines_before_it() {
    const BODY: &str = "# Uno\ntexto a\n## Dos\ntexto b\n\n# Tres\ntexto c\n";

    assert_eq!(super::section_lines(BODY, 0), Some((1, 4)));
    assert_eq!(super::section_lines(BODY, 1), Some((3, 4)));
    assert_eq!(super::section_lines(BODY, 2), Some((6, 7)));
    assert_eq!(super::section_lines(BODY, 3), None);
}

#[test]
fn a_line_that_opens_a_list_is_measured_from_its_own_indent() {
    assert_eq!(tisty_markdown::fences::listed(5, 0, ""), 5);
    assert_eq!(tisty_markdown::fences::listed(5, 0, "- x"), 2);
    assert_eq!(tisty_markdown::fences::listed(5, 2, "- x"), 4);
    assert_eq!(tisty_markdown::fences::listed(2, 5, "- x"), 2);
    assert_eq!(tisty_markdown::fences::listed(5, 2, "texto"), 0);
    assert_eq!(tisty_markdown::fences::listed(2, 5, "texto"), 2);
    assert_eq!(tisty_markdown::fences::listed(3, 3, "texto"), 3);
}

#[test]
fn a_heading_is_counted_by_its_hashes_and_never_read_inside_a_fence() {
    let body = "# Uno\ntexto\n#### Cuatro\n#Sin espacio\n### Tres\n```\n# Dentro\n```\n## Dos\n";

    assert_eq!(
        super::headings(body),
        vec![
            (1, 1, "Uno".to_string()),
            (5, 3, "Tres".to_string()),
            (9, 2, "Dos".to_string()),
        ]
    );
}

#[test]
fn a_number_opens_a_list_only_up_to_nine_digits_and_with_a_gap_after_it() {
    assert_eq!(tisty_markdown::fences::bullet("- x"), Some(2));
    assert_eq!(tisty_markdown::fences::bullet("-x"), None);
    assert_eq!(tisty_markdown::fences::bullet("1. x"), Some(3));
    assert_eq!(tisty_markdown::fences::bullet("1x y"), None);
    assert_eq!(tisty_markdown::fences::bullet(". x"), None);
    assert_eq!(tisty_markdown::fences::bullet("123456789. x"), Some(11));
    assert_eq!(tisty_markdown::fences::bullet("1234567890. x"), None);
}

#[test]
fn a_run_that_ends_before_it_begins_is_nothing_at_all() {
    assert_eq!(super::lines_between(REPRO, 1, 0), "");
    assert_eq!(super::lines_between(REPRO, 4, 2), "");
}

#[test]
fn a_run_that_is_really_there_is_the_lines_it_names() {
    assert_eq!(super::lines_between(REPRO, 1, 1), "Repro\n");
    assert_eq!(super::lines_between(REPRO, 3, 3), "## S\n");
    assert_eq!(super::lines_between(REPRO, 5, 5), "x");
    assert_eq!(super::lines_between(REPRO, 3, 5), "## S\n\nx");
    assert_eq!(super::lines_between(REPRO, 1, 5), REPRO);
    assert_eq!(
        super::lines_between(REPRO, 1, 99),
        REPRO,
        "asking past the end is not asking for the start again"
    );
}

#[test]
fn line_endings_and_the_last_newline_are_not_a_change_anybody_made() {
    let told = "# Guia\r\n\r\nlo escrito\r\n";

    assert!(super::unchanged(told, "# Guia\n\nlo escrito\n"));
    assert!(super::unchanged(told, "# Guia\n\nlo escrito"));
    assert!(super::unchanged("# Guia\n", "# Guia"));
    assert!(!super::unchanged(told, "# Guia\n\nlo escrito ya no\n"));
}

#[test]
fn the_other_copy_is_always_told_apart_from_this_one() {
    for body in [
        "````
```
titulo falso
````

# Real
",
        "~~~
```
titulo falso
~~~

# Real
",
        "> [!NOTE]
> ```bash
> rm -rf /tmp
> ```

# Guia
",
        "> > [!NOTE]
> > hola
",
        "# Titulo

texto
",
    ] {
        let out = marked(body, "otra");
        assert_ne!(
            titled(body),
            titled(&out),
            "two copies of {body:?} read the same"
        );
    }
}

#[test]
fn naming_the_other_copy_does_not_break_a_table_or_a_marker() {
    let table = marked(
        "| a | b |
| --- | --- |
| 1 | 2 |
",
        "otra",
    );
    assert!(
        table.contains(
            "| a | b |
"
        ),
        "the header row keeps its cells: {table:?}"
    );
    let alert = marked(
        "> [!NOTE]
> Un aviso
",
        "otra",
    );
    assert!(
        alert.starts_with(
            "> [!NOTE]
"
        ),
        "the marker line is left alone: {alert:?}"
    );
}

#[test]
fn a_fence_inside_a_quote_is_still_a_fence() {
    assert_eq!(
        titled(
            "> [!NOTE]
> ```bash
> rm -rf /tmp
> ```

# Guia
"
        ),
        "Guia"
    );
}

#[test]
fn a_fence_is_closed_by_its_own_marker_and_nothing_shorter() {
    assert_eq!(
        titled(
            "```
~~~
no soy titulo
```

# Real"
        ),
        "Real"
    );
    assert_eq!(
        titled(
            "````
```
````

# Real"
        ),
        "Real"
    );
    assert_eq!(
        titled(
            "~~~
```
tampoco
~~~

# Real"
        ),
        "Real"
    );
}

#[test]
fn a_marker_that_is_a_link_is_not_a_marker() {
    assert_eq!(bare("[!important](https://ejemplo.com)"), "!important");
    assert_eq!(
        bare("[!tip]: https://ejemplo.com"),
        "!tip: https://ejemplo.com"
    );
    assert_eq!(
        bare("[!CAUTION] es solo texto"),
        "!CAUTION es solo texto",
        "a marker only means something at the head of a quote"
    );
    assert_eq!(bare("- [!NOTE] revisar esto"), "!NOTE revisar esto");
    assert_eq!(bare("> [!WARNING] Cuidado"), "Cuidado");
}

#[test]
fn a_quote_of_a_quote_is_still_read_through() {
    assert_eq!(
        titled(
            "> > [!NOTE]
> > hola"
        ),
        "hola"
    );
}

#[test]
fn a_document_that_opens_with_a_diagram_is_not_titled_after_the_fence() {
    assert_eq!(
        titled(
            "```mermaid
graph TD;
A --> B
```

# El plano de la red"
        ),
        "El plano de la red"
    );
    assert_eq!(
        titled(
            "```
solo codigo
```"
        ),
        "",
        "a fence alone names nothing"
    );
}

#[test]
fn a_fence_a_list_item_held_stops_hiding_what_comes_after_it_too() {
    assert_eq!(
        titled("-\n\n  ```\n  aun es codigo\n\n# El titulo real\n"),
        "El titulo real"
    );
    assert_eq!(
        titled("- uno\n\n  ```\n  codigo\n\n# El titulo real\n"),
        "- uno",
        "the list item still speaks first"
    );
    assert_eq!(
        titled("```\n# aun es codigo\n"),
        "",
        "nothing outside a container closes a fence nobody closed"
    );
}

#[test]
fn a_fence_the_quote_around_it_closed_stops_hiding_what_comes_after() {
    assert_eq!(titled("> ```\n> code\n\n# El titulo\n"), "El titulo");
    assert_eq!(titled("> ```\n> code\n> ```\n\n# El titulo\n"), "El titulo");
    assert_eq!(
        titled("```\ncode\n\n# El titulo\n"),
        "",
        "nobody closed it and nothing outside a quote closes it either"
    );
}

#[test]
fn a_document_that_opens_with_an_alert_is_titled_by_what_the_alert_says() {
    assert_eq!(
        titled(
            "> [!NOTE]
> Un aviso importante"
        ),
        "Un aviso importante"
    );
    assert_eq!(
        titled(
            "> [!WARNING] Cuidado

texto"
        ),
        "Cuidado"
    );
    assert_eq!(
        titled("> Una cita cualquiera"),
        "Una cita cualquiera",
        "a quote with no marker is still its own first line"
    );
}

#[test]
fn the_alert_marker_is_not_a_word_the_search_can_find() {
    assert_eq!(
        bare("> [!WARNING] Cuidado con el horno"),
        "Cuidado con el horno"
    );
    assert_eq!(bare("> [!NOTE]"), "");
    assert_eq!(
        bare("> [!raro] no es un aviso"),
        "!raro no es un aviso",
        "only the five GitHub reads are markers"
    );
}

#[test]
fn a_stray_paper_is_listed_with_what_it_weighs_and_what_it_says() {
    let room = tempfile::tempdir().unwrap();
    let root = room.path();
    std::fs::write(
        root.join("mac0-0001.md"),
        "# Minuta

Algo escrito.",
    )
    .unwrap();
    std::fs::write(
        root.join("mac0-0002.md"),
        "# Guardado
",
    )
    .unwrap();

    let strays = strayed(root, &["mac0-0002".to_string()]);
    assert_eq!(strays.len(), 1, "only the one no document names");
    let one = &strays[0];
    assert_eq!(one.file, "mac0-0001");
    assert_eq!(one.title, "Minuta");
    assert!(one.bytes > 0, "it says what it weighs");
    assert!(one.when > 0, "and when it was written");

    assert!(
        strayed(root, &["mac0-0001".to_string(), "mac0-0002".to_string()]).is_empty(),
        "nothing is stray when the log names them all"
    );
}
use super::*;

fn device(named: &str) -> DeviceId {
    DeviceId(named.to_string())
}

fn root() -> tempfile::TempDir {
    tempfile::tempdir().unwrap()
}

fn papers() -> tempfile::TempDir {
    let room = root();
    for (id, body) in [
        (
            "mac0-0001",
            "# Minuta de octubre\n\nHablamos del presupuesto y del riego.\n",
        ),
        ("mac0-0002", "# Riego\n\nCambiar la manguera del patio.\n"),
        (
            "mac0-0003",
            "# Recetas\n\nSopa de zapallo con MERKÉN encima.\n",
        ),
    ] {
        write(room.path(), id, body).unwrap();
    }
    room
}

#[test]
fn a_diagram_is_still_found_but_never_shown_as_the_line() {
    let room = root();
    write(
        room.path(),
        "mac0-0009",
        "# El plano

La red pasa por el proxy de casa.

```mermaid
graph TD;
proxy --> salida
```
",
    )
    .unwrap();

    let found = Corpus::default().searching(room.path(), "proxy", 40, |_| true);

    assert_eq!(found.len(), 1);
    assert_eq!(
        found[0].line, "La red pasa por el proxy de casa.",
        "prose wins over the diagram that also holds the word"
    );
}

#[test]
fn what_only_the_diagram_says_is_shown_rather_than_hidden() {
    let room = root();
    write(
        room.path(),
        "mac0-0010",
        "# El plano

```mermaid
graph TD;
proxy --> salida
```
",
    )
    .unwrap();

    let found = Corpus::default().searching(room.path(), "proxy", 40, |_| true);

    assert_eq!(found.len(), 1);
    assert_eq!(found[0].line, "proxy --> salida");
}

#[test]
fn a_fence_inside_a_quote_hides_its_lines_from_the_excerpt_too() {
    let room = root();
    write(
        room.path(),
        "mac0-0011",
        "# El plano

> [!NOTE]
> ```bash
> rsync respaldo
> ```

Cada noche corre el respaldo.
",
    )
    .unwrap();

    let found = Corpus::default().searching(room.path(), "respaldo", 40, |_| true);

    assert_eq!(found.len(), 1);
    assert_eq!(found[0].line, "Cada noche corre el respaldo.");
}

#[test]
fn a_search_reaches_the_body_of_a_document_and_says_the_line_it_found() {
    let room = papers();

    let found = Corpus::default().searching(room.path(), "manguera", 40, |_| true);

    assert_eq!(found.len(), 1);
    assert_eq!(found[0].id, "mac0-0002");
    assert_eq!(found[0].title, "Riego");
    assert_eq!(found[0].line, "Cambiar la manguera del patio.");
}

#[test]
fn what_is_added_leaves_every_byte_that_was_there() {
    let room = papers();

    let whole = append(
        room.path(),
        &crate::history::Writer::now(room.path(), None),
        "mac0-0002",
        "Y la llave de paso.",
    )
    .unwrap();

    assert_eq!(
        whole,
        "# Riego

Cambiar la manguera del patio.

Y la llave de paso.
"
    );
    assert_eq!(read(room.path(), "mac0-0002").unwrap(), whole);
}

#[test]
fn adding_keeps_one_blank_line_between_what_was_there_and_what_arrives() {
    let room = root();
    write(
        room.path(),
        "mac0-0001",
        "# Acta



",
    )
    .unwrap();

    let whole = append(
        room.path(),
        &crate::history::Writer::now(room.path(), None),
        "mac0-0001",
        "

Primer punto.",
    )
    .unwrap();

    assert_eq!(
        whole,
        "# Acta

Primer punto.
"
    );
}

#[test]
fn adding_to_an_empty_document_writes_only_what_arrives() {
    let room = root();
    write(room.path(), "mac0-0001", "").unwrap();

    assert_eq!(
        append(
            room.path(),
            &crate::history::Writer::now(room.path(), None),
            "mac0-0001",
            "# Nuevo"
        )
        .unwrap(),
        "# Nuevo
"
    );
}

#[test]
fn nothing_is_added_to_a_document_that_is_not_there() {
    let room = papers();

    assert!(
        append(
            room.path(),
            &crate::history::Writer::now(room.path(), None),
            "mac0-0404",
            "algo"
        )
        .is_err()
    );
    assert!(
        append(
            room.path(),
            &crate::history::Writer::now(room.path(), None),
            "../escaped",
            "algo"
        )
        .is_err()
    );
}

#[test]
fn adding_past_the_ceiling_is_refused_and_leaves_the_document_alone() {
    let room = root();
    write(room.path(), "mac0-0001", "# Acta").unwrap();

    let refused = append(
        room.path(),
        &crate::history::Writer::now(room.path(), None),
        "mac0-0001",
        &"a".repeat(BODY_AT_MOST as usize),
    );

    assert!(matches!(refused, Err(Error::DocumentTooBig { .. })));
    assert_eq!(
        read(room.path(), "mac0-0001").unwrap(),
        "# Acta
"
    );
}

#[test]
fn two_hands_adding_at_once_both_land() {
    let room = root();
    write(room.path(), "mac0-0001", "# Acta").unwrap();
    let at = room.path().to_path_buf();

    let hands: Vec<_> = (0..8)
        .map(|n| {
            let at = at.clone();
            std::thread::spawn(move || {
                append(
                    &at,
                    &crate::history::Writer::now(&at, None),
                    "mac0-0001",
                    &format!("linea {n}"),
                )
            })
        })
        .collect();
    for one in hands {
        one.join().unwrap().unwrap();
    }

    let whole = read(room.path(), "mac0-0001").unwrap();
    for n in 0..8 {
        assert!(
            whole.contains(&format!("linea {n}")),
            "se perdio {n}: {whole}"
        );
    }
}

#[test]
fn what_one_machine_adds_needs_nobody_to_decide_it() {
    let base = "# Minuta

## 3 de marzo

Riego.
";
    let room = root();
    write(room.path(), "mac0-0001", base).unwrap();

    let mine = append(
        room.path(),
        &crate::history::Writer::now(room.path(), None),
        "mac0-0001",
        "## 10 de marzo

Presupuestos.",
    )
    .unwrap();

    assert_eq!(
        crate::merge::merged(base, &mine, base).as_deref(),
        Some(mine.as_str()),
        "the other machine did not move, so there is nothing to ask about"
    );
}

#[test]
fn what_two_machines_add_at_once_is_one_question_that_loses_nothing() {
    let base = "# Minuta

## 3 de marzo

Riego.
";
    let room = root();
    write(room.path(), "mac0-0001", base).unwrap();
    write(room.path(), "mac0-0002", base).unwrap();
    let mine = append(
        room.path(),
        &crate::history::Writer::now(room.path(), None),
        "mac0-0001",
        "## 10 de marzo

Presupuestos.",
    )
    .unwrap();
    let theirs = append(
        room.path(),
        &crate::history::Writer::now(room.path(), None),
        "mac0-0002",
        "## 12 de marzo

Gasfiter.",
    )
    .unwrap();

    assert_eq!(crate::merge::merged(base, &mine, &theirs), None);
    let rifts = crate::merge::rifts(base, &mine, &theirs);
    assert_eq!(rifts.len(), 1, "one question, not one per line");

    let both = crate::merge::woven_with(
        base,
        &mine,
        &theirs,
        &vec![crate::merge::Pick::Both; rifts.len()],
    )
    .expect("keeping both is what the person is offered first");

    assert_eq!(
        both,
        format!(
            "{base}
## 10 de marzo

Presupuestos.

## 12 de marzo

Gasfiter.
"
        )
    );
}

#[test]
fn an_edit_replaces_the_one_place_it_names() {
    let room = papers();

    let made = edit(
        room.path(),
        &crate::history::Writer::now(room.path(), None),
        "mac0-0002",
        "Cambiar la manguera del patio.",
        "Cambiar la manguera y la llave de paso.",
    )
    .unwrap();

    let Change::Made { was, whole } = made else {
        panic!("{made:?}");
    };
    assert_eq!(
        was,
        "# Riego

Cambiar la manguera del patio.
"
    );
    assert_eq!(
        whole,
        "# Riego

Cambiar la manguera y la llave de paso.
"
    );
    assert_eq!(read(room.path(), "mac0-0002").unwrap(), whole);
}

#[test]
fn an_edit_that_names_what_is_not_there_writes_nothing() {
    let room = papers();

    let missed = edit(
        room.path(),
        &crate::history::Writer::now(room.path(), None),
        "mac0-0002",
        "la reja del patio",
        "otra cosa",
    )
    .unwrap();

    assert_eq!(missed, Change::Missing);
    assert_eq!(
        read(room.path(), "mac0-0002").unwrap(),
        "# Riego

Cambiar la manguera del patio.
"
    );
}

#[test]
fn an_edit_that_would_fit_in_two_places_writes_in_neither() {
    let room = root();
    write(
        room.path(),
        "mac0-0001",
        "# Riego

regar

regar
",
    )
    .unwrap();

    let twice = edit(
        room.path(),
        &crate::history::Writer::now(room.path(), None),
        "mac0-0001",
        "regar",
        "regar el patio",
    )
    .unwrap();

    assert_eq!(twice, Change::Twice(2));
    assert_eq!(
        read(room.path(), "mac0-0001").unwrap(),
        "# Riego

regar

regar
"
    );
}

#[test]
fn naming_nothing_at_all_is_not_a_way_to_write_everywhere() {
    let room = papers();

    assert_eq!(
        edit(
            room.path(),
            &crate::history::Writer::now(room.path(), None),
            "mac0-0002",
            "",
            "algo"
        )
        .unwrap(),
        Change::Missing
    );
    assert_eq!(
        read(room.path(), "mac0-0002").unwrap(),
        "# Riego

Cambiar la manguera del patio.
"
    );
}

#[test]
fn an_edit_can_take_a_line_out_and_can_put_lines_in() {
    let room = root();
    write(
        room.path(),
        "mac0-0001",
        "# Acta

uno

dos

tres
",
    )
    .unwrap();

    edit(
        room.path(),
        &crate::history::Writer::now(room.path(), None),
        "mac0-0001",
        "

dos",
        "",
    )
    .unwrap();
    edit(
        room.path(),
        &crate::history::Writer::now(room.path(), None),
        "mac0-0001",
        "uno",
        "uno

uno y medio",
    )
    .unwrap();

    assert_eq!(
        read(room.path(), "mac0-0001").unwrap(),
        "# Acta

uno

uno y medio

tres
"
    );
}

#[test]
fn a_document_written_on_windows_is_edited_by_what_a_person_would_type() {
    let room = root();
    write(
        room.path(),
        "mac0-0001",
        "# Acta

uno

dos
",
    )
    .unwrap();

    let made = edit(
        room.path(),
        &crate::history::Writer::now(room.path(), None),
        "mac0-0001",
        "uno

dos",
        "uno

tres",
    )
    .unwrap();

    assert!(matches!(made, Change::Made { .. }), "{made:?}");
    assert_eq!(
        read(room.path(), "mac0-0001").unwrap(),
        "# Acta

uno

tres
",
        "the endings it had are the endings it keeps"
    );
}

#[test]
fn an_edit_past_the_ceiling_is_refused_and_leaves_the_document_alone() {
    let room = root();
    write(
        room.path(),
        "mac0-0001",
        "# Acta

uno
",
    )
    .unwrap();

    let refused = edit(
        room.path(),
        &crate::history::Writer::now(room.path(), None),
        "mac0-0001",
        "uno",
        &"a".repeat(BODY_AT_MOST as usize),
    );

    assert!(matches!(refused, Err(Error::DocumentTooBig { .. })));
    assert_eq!(
        read(room.path(), "mac0-0001").unwrap(),
        "# Acta

uno
"
    );
}

#[test]
fn a_body_is_replaced_whole_by_whoever_read_what_is_there_now() {
    let room = root();
    let was = "# Acta\n\nlo que escribio la persona\n";
    write(room.path(), "mac0-0001", was).unwrap();
    let print = print_of(&resolve(room.path(), "mac0-0001").unwrap())
        .unwrap()
        .unwrap();

    assert_eq!(
        rewrite(
            room.path(),
            &crate::history::Writer::now(room.path(), None),
            "mac0-0001",
            "# Otra acta\n\notra cosa\n",
            &print
        )
        .unwrap(),
        Rewrite::Made {
            was: was.to_string(),
            whole: "# Otra acta\n\notra cosa\n".to_string(),
        }
    );
    assert_eq!(
        read(room.path(), "mac0-0001").unwrap(),
        "# Otra acta\n\notra cosa\n"
    );
}

#[test]
fn a_body_another_editor_left_without_its_last_line_is_still_replaced() {
    let room = root();
    let at = resolve(room.path(), "mac0-0001").unwrap();
    std::fs::create_dir_all(room.path()).unwrap();
    std::fs::write(&at, b"# Acta\n\nsin salto final").unwrap();
    let print = print_of(&at).unwrap().unwrap();

    assert_eq!(
        rewrite(
            room.path(),
            &crate::history::Writer::now(room.path(), None),
            "mac0-0001",
            "# Otra\n\notra cosa\n",
            &print
        )
        .unwrap(),
        Rewrite::Made {
            was: "# Acta\n\nsin salto final".to_string(),
            whole: "# Otra\n\notra cosa\n".to_string(),
        }
    );
}

#[test]
fn a_body_that_moved_since_it_was_read_is_left_exactly_as_the_person_left_it() {
    let room = root();
    write(room.path(), "mac0-0001", "# Acta\n\nlo primero\n").unwrap();
    let print = print_of(&resolve(room.path(), "mac0-0001").unwrap())
        .unwrap()
        .unwrap();

    let mine = "# Acta\n\nlo que escribio la persona despues\n";
    write(room.path(), "mac0-0001", mine).unwrap();

    assert_eq!(
        rewrite(
            room.path(),
            &crate::history::Writer::now(room.path(), None),
            "mac0-0001",
            "# Otra\n\notra cosa\n",
            &print
        )
        .unwrap(),
        Rewrite::Moved
    );
    assert_eq!(read(room.path(), "mac0-0001").unwrap(), mine);
}

#[test]
fn a_print_of_a_document_that_is_not_there_replaces_nothing() {
    let room = root();
    assert_eq!(
        rewrite(
            room.path(),
            &crate::history::Writer::now(room.path(), None),
            "mac0-0009",
            "# Algo\n",
            "sea lo que sea"
        )
        .unwrap(),
        Rewrite::Moved
    );
}

#[test]
fn naming_the_whole_body_is_a_rewrite_and_is_refused_as_one() {
    let room = root();
    let was = "# Acta

lo que escribio la persona
";
    write(room.path(), "mac0-0001", was).unwrap();

    for named in [
        was,
        was.trim(),
        "# Acta

lo que escribio la persona",
    ] {
        assert_eq!(
            edit(
                room.path(),
                &crate::history::Writer::now(room.path(), None),
                "mac0-0001",
                named,
                "# Otro

otra cosa"
            )
            .unwrap(),
            Change::TheLot
        );
    }
    assert_eq!(read(room.path(), "mac0-0001").unwrap(), was);
}

#[test]
fn a_passage_that_is_almost_the_whole_body_is_still_an_edit() {
    let room = root();
    write(
        room.path(),
        "mac0-0001",
        "# Acta

uno

dos
",
    )
    .unwrap();

    let made = edit(
        room.path(),
        &crate::history::Writer::now(room.path(), None),
        "mac0-0001",
        "uno

dos",
        "uno

tres",
    )
    .unwrap();

    assert!(matches!(made, Change::Made { .. }), "{made:?}");
}

#[test]
fn the_lock_holds_every_writer_and_not_only_the_agent() {
    let room = root();
    write(
        room.path(),
        "mac0-0001",
        "# Acta

lo que escribio la persona
",
    )
    .unwrap();
    let held = std::fs::OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(false)
        .open(room.path().join(".lock"))
        .unwrap();
    assert!(held.try_lock().is_ok());

    let while_held = write(
        room.path(),
        "mac0-0001",
        "# Acta

lo que guardo la ventana
",
    );

    assert!(
        matches!(while_held, Err(Error::AlreadyRunning)),
        "a body read by one writer must not be written under another: {while_held:?}"
    );
    assert_eq!(
        read(room.path(), "mac0-0001").unwrap(),
        "# Acta

lo que escribio la persona
"
    );
    held.unlock().unwrap();
    assert!(
        write(
            room.path(),
            "mac0-0001",
            "# Acta

despues
"
        )
        .is_ok()
    );
}

#[test]
fn the_lock_is_not_read_as_a_document_of_its_own() {
    let room = papers();

    append(
        room.path(),
        &crate::history::Writer::now(room.path(), None),
        "mac0-0002",
        "algo",
    )
    .unwrap();

    assert!(room.path().join(".lock").exists());
    assert_eq!(all(room.path()).len(), 3);
    assert!(!print(room.path()).contains("lock"));
}

#[test]
fn the_print_of_the_documents_moves_when_a_body_does_and_no_event_is_written() {
    let room = papers();
    let before = print(room.path());

    append(
        room.path(),
        &crate::history::Writer::now(room.path(), None),
        "mac0-0002",
        "una linea mas",
    )
    .unwrap();

    assert_ne!(print(room.path()), before);
    assert_eq!(print(room.path()), print(room.path()));
}

#[test]
fn the_print_of_a_room_with_no_documents_is_empty_rather_than_a_guess() {
    let room = root();

    assert_eq!(print(&room.path().join("nowhere")), String::new());
    assert_eq!(print(room.path()), String::new());
}

#[test]
fn a_document_is_found_whether_or_not_the_accent_was_typed() {
    let room = papers();
    write(
        room.path(),
        "mac0-0004",
        "# Análisis del repositorio\n\nRevisión de la migración.\n",
    )
    .unwrap();

    for asked in ["analisis", "Análisis", "ANALISIS", "revision", "migracion"] {
        let found = Corpus::default().searching(room.path(), asked, 40, |_| true);

        assert_eq!(found.len(), 1, "{asked}");
        assert_eq!(found[0].id, "mac0-0004", "{asked}");
    }
}

#[test]
fn the_words_do_not_have_to_be_written_together_or_in_order() {
    let room = papers();

    let found = Corpus::default().searching(room.path(), "octubre riego", 40, |_| true);

    assert_eq!(found.len(), 1);
    assert_eq!(
        found[0].id, "mac0-0001",
        "una en el titulo, otra en el cuerpo"
    );

    assert!(
        Corpus::default()
            .searching(room.path(), "octubre dentista", 40, |_| true)
            .is_empty(),
        "todas las palabras o ninguna"
    );
}

#[test]
fn a_phrase_in_quotes_keeps_its_order() {
    let room = papers();

    assert_eq!(
        Corpus::default()
            .searching(room.path(), "\"manguera del patio\"", 40, |_| true)
            .len(),
        1
    );
    assert!(
        Corpus::default()
            .searching(room.path(), "\"patio del manguera\"", 40, |_| true)
            .is_empty()
    );
}

#[test]
fn the_line_shown_is_the_one_that_holds_most_of_what_was_asked() {
    let room = root();
    write(
        room.path(),
        "mac0-0009",
        "# Condominio\n\nHablamos del riego.\n\nEl riego del patio queda para octubre.\n",
    )
    .unwrap();

    let found = Corpus::default().searching(room.path(), "riego octubre", 40, |_| true);

    assert_eq!(found[0].line, "El riego del patio queda para octubre.");
}

#[test]
fn a_hit_on_the_title_shows_no_line_because_the_title_is_already_there() {
    let room = papers();

    let found = Corpus::default().searching(room.path(), "recetas", 40, |_| true);

    assert_eq!(found.len(), 1);
    assert_eq!(found[0].title, "Recetas");
    assert!(found[0].line.is_empty());
}

#[test]
fn the_title_wins_over_the_body_so_one_document_never_lands_twice() {
    let room = papers();

    let found = Corpus::default().searching(room.path(), "riego", 40, |_| true);

    assert_eq!(found.len(), 2);
    assert_eq!(found.iter().filter(|one| one.id == "mac0-0002").count(), 1);
}

#[test]
fn what_the_caller_does_not_want_never_gets_read() {
    let room = papers();

    let found = Corpus::default().searching(room.path(), "riego", 40, |id| id != "mac0-0002");

    assert_eq!(found.len(), 1);
    assert_eq!(found[0].id, "mac0-0001");
}

#[test]
fn a_search_ignores_case_on_both_sides_accents_included() {
    let room = papers();

    assert_eq!(
        Corpus::default()
            .searching(room.path(), "MERKÉN", 40, |_| true)
            .len(),
        1
    );
    assert_eq!(
        Corpus::default()
            .searching(room.path(), "merkén", 40, |_| true)
            .len(),
        1
    );
    assert_eq!(
        Corpus::default()
            .searching(room.path(), "Zapallo", 40, |_| true)
            .len(),
        1
    );
}

#[test]
fn nothing_at_all_comes_back_from_a_query_of_spaces() {
    let room = papers();

    assert!(
        Corpus::default()
            .searching(room.path(), "   ", 40, |_| true)
            .is_empty()
    );
    assert!(
        Corpus::default()
            .searching(room.path(), "", 40, |_| true)
            .is_empty()
    );
}

#[test]
fn a_search_stops_at_the_ceiling_it_was_given() {
    let room = papers();

    assert_eq!(
        Corpus::default()
            .searching(room.path(), "a", 2, |_| true)
            .len(),
        2
    );
}

#[test]
fn the_line_it_shows_is_cut_and_never_splits_a_character_in_half() {
    let room = root();
    let long = "ñ".repeat(400);
    write(
        room.path(),
        "mac0-0009",
        &format!("# Larga\n\n{long} aguja\n"),
    )
    .unwrap();

    let found = Corpus::default().searching(room.path(), "aguja", 40, |_| true);

    assert_eq!(found.len(), 1);
    let line = cut_around(
        found[0].line.clone(),
        &crate::text::terms("aguja"),
        SAID_AT_MOST,
    );
    assert_eq!(line.chars().count(), SAID_AT_MOST);
    assert!(line.ends_with("aguja"), "{line}");
    assert!(line.starts_with('…'), "{line}");
}

#[test]
fn a_long_line_is_cut_around_the_words_it_was_found_by() {
    let room = root();
    let before = "word ".repeat(60);
    let after = " tail".repeat(60);
    write(
        room.path(),
        "mac0-0010",
        &format!("# Keys\n\n{before}Idempotency keys are kept 90 days{after}\n"),
    )
    .unwrap();

    let found = Corpus::default().searching(room.path(), "idempotency", 40, |_| true);

    let line = cut_around(
        found[0].line.clone(),
        &crate::text::terms("idempotency"),
        SAID_AT_MOST,
    );
    assert!(line.contains("Idempotency keys are kept 90 days"), "{line}");
    assert!(line.starts_with('…') && line.ends_with('…'), "{line}");
    assert_eq!(line.chars().count(), SAID_AT_MOST);
}

#[test]
fn a_blank_line_is_never_offered_as_the_line_that_matched() {
    let room = root();
    write(room.path(), "mac0-0010", "# Hueca\n\n   \n\ncon aguja\n").unwrap();

    let found = Corpus::default().searching(room.path(), "aguja", 40, |_| true);

    assert_eq!(found[0].line, "con aguja");
}

#[test]
fn a_document_too_big_to_read_is_skipped_and_the_rest_still_answer() {
    let room = papers();
    std::fs::write(
        room.path().join("mac0-0004.md"),
        "x".repeat((BODY_AT_MOST + 1) as usize),
    )
    .unwrap();

    let found = Corpus::default().searching(room.path(), "riego", 40, |_| true);

    assert_eq!(found.len(), 2);
}

#[test]
fn a_body_that_changed_is_read_again_and_not_answered_from_what_was_kept() {
    let room = papers();
    let mut corpus = Corpus::default();

    assert!(
        corpus
            .searching(room.path(), "azadón", 40, |_| true)
            .is_empty()
    );
    write(
        room.path(),
        "mac0-0002",
        "# Riego\n\nComprar un azadón nuevo.\n",
    )
    .unwrap();

    let found = corpus.searching(room.path(), "azadón", 40, |_| true);

    assert_eq!(found.len(), 1);
    assert_eq!(found[0].id, "mac0-0002");
}

#[test]
fn a_body_swapped_under_the_same_stamp_is_missed_which_is_the_price_of_keeping_it() {
    let room = papers();
    let at = room.path().join("mac0-0002.md");
    let told = std::fs::metadata(&at).unwrap();
    let mut corpus = Corpus::default();

    assert!(
        corpus
            .searching(room.path(), "azadón", 40, |_| true)
            .is_empty()
    );

    let was = std::fs::read_to_string(&at).unwrap();
    let swapped = format!("{}azadón", &was[..was.len() - "azadón".len()]);
    assert_eq!(swapped.len(), was.len());
    std::fs::write(&at, &swapped).unwrap();
    std::fs::File::options()
        .write(true)
        .open(&at)
        .unwrap()
        .set_times(
            std::fs::FileTimes::new()
                .set_modified(told.modified().unwrap())
                .set_accessed(told.accessed().unwrap()),
        )
        .unwrap();

    assert!(
        corpus
            .searching(room.path(), "azadón", 40, |_| true)
            .is_empty()
    );
    corpus.forget("mac0-0002");
    assert_eq!(
        corpus.searching(room.path(), "azadón", 40, |_| true).len(),
        1
    );
}

#[test]
fn a_document_that_is_gone_stops_taking_room() {
    let room = papers();
    let mut corpus = Corpus::default();

    corpus.searching(room.path(), "nada de nada", 40, |_| true);
    let before = corpus.held();
    assert!(before > 0);

    std::fs::remove_file(room.path().join("mac0-0002.md")).unwrap();
    corpus.searching(room.path(), "nada de nada", 40, |_| true);

    assert!(corpus.held() < before);
}

#[test]
fn what_was_kept_once_is_not_kept_twice() {
    let room = papers();
    let mut corpus = Corpus::default();

    corpus.searching(room.path(), "nada de nada", 40, |_| true);
    let once = corpus.held();
    corpus.searching(room.path(), "nada de nada", 40, |_| true);

    assert_eq!(corpus.held(), once);
}

#[test]
fn a_corpus_with_no_room_left_still_answers_by_reading() {
    let room = papers();
    let mut corpus = Corpus::holding(0);

    let found = corpus.searching(room.path(), "manguera", 40, |_| true);

    assert_eq!(found.len(), 1);
    assert_eq!(corpus.held(), 0);
}

#[test]
fn a_title_hit_never_costs_the_body_being_read_or_kept() {
    let room = papers();
    let mut corpus = Corpus::default();

    let found = corpus.searching(room.path(), "recetas", 40, |_| true);

    assert_eq!(found.len(), 1);
    let others: usize = ["mac0-0001", "mac0-0002"]
        .iter()
        .map(|id| bared(&read(room.path(), id).unwrap()).to_lowercase().len())
        .sum();
    assert_eq!(corpus.held(), others);
}

#[test]
fn what_is_shown_is_the_text_and_never_the_markup_around_it() {
    assert_eq!(
        bare("un **texto** con *cursiva* y `codigo`"),
        "un texto con cursiva y codigo"
    );
    assert_eq!(bare("## Un titulo"), "Un titulo");
    assert_eq!(bare("> una cita"), "una cita");
    assert_eq!(bare("- [ ] pendiente"), "pendiente");
    assert_eq!(bare("- [x] hecho"), "hecho");
    assert_eq!(bare("* una vinieta"), "una vinieta");
    assert_eq!(bare("un ~~tachado~~ y un ~/home"), "un tachado y un ~/home");
}

#[test]
fn a_reference_shows_what_it_says_and_never_where_it_points() {
    assert_eq!(
        bare("mira [el informe](tisty:doc/mac0-0001) hoy"),
        "mira el informe hoy"
    );
    assert_eq!(
        bare("![la terraza](attachments/3f/foto-a1b2c3d4.png)"),
        "la terraza"
    );
    assert_eq!(bare("ver [esto][uno]"), "ver esto");
}

#[test]
fn a_search_never_lands_inside_the_path_of_an_attachment() {
    let room = root();
    write(
        room.path(),
        "mac0-0020",
        "# Terraza\n\n![la terraza](attachments/3f/foto-a1b2c3d4.png)\n",
    )
    .unwrap();

    let mut corpus = Corpus::default();

    assert!(
        corpus
            .searching(room.path(), "attachments", 40, |_| true)
            .is_empty()
    );
    assert!(
        corpus
            .searching(room.path(), "a1b2c3d4", 40, |_| true)
            .is_empty()
    );
    assert_eq!(
        corpus.searching(room.path(), "terraza", 40, |_| true).len(),
        1
    );
}

#[test]
fn a_table_is_never_shown_as_the_line_that_matched_when_a_real_one_exists() {
    let room = root();
    write(
        room.path(),
        "mac0-0021",
        "# Prueba\n\n|  |  |\n| --- | --- |\n| uno | dos |\n\nel patio con aguja\n",
    )
    .unwrap();

    let found = Corpus::default().searching(room.path(), "uno", 40, |_| true);

    assert_eq!(found[0].line, "uno dos");
}

#[test]
fn a_document_whose_title_is_a_blank_line_away_is_still_named_by_it() {
    let room = root();
    write(
        room.path(),
        "mac0-0022",
        "\n# Estado Actual\n\nla red de casa\n",
    )
    .unwrap();

    let found = Corpus::default().searching(room.path(), "red de casa", 40, |_| true);

    assert_eq!(found[0].title, "Estado Actual");
}

#[test]
fn a_document_with_no_title_at_all_is_never_named_after_its_file() {
    let room = root();
    write(room.path(), "mac0-0023", "\n\nsolo cuerpo con aguja\n").unwrap();

    let found = Corpus::default().searching(room.path(), "aguja", 40, |_| true);

    assert_eq!(found.len(), 1);
    assert!(!found[0].title.contains("mac0-0023"));
}

#[test]
fn the_other_version_is_marked_on_the_line_the_title_comes_from() {
    assert_eq!(
        marked("# Kit de transmision\n\ncuerpo\n", "sin combinar"),
        "# Kit de transmision (sin combinar)\n\ncuerpo\n"
    );
    assert_eq!(
        titled(&marked("# Kit\n\ncuerpo", "sin combinar")),
        "Kit (sin combinar)"
    );
}

#[test]
fn a_blank_line_before_the_title_does_not_send_the_mark_somewhere_else() {
    assert_eq!(
        titled(&marked("\n\n# Estado Actual\n\ncuerpo", "otra version")),
        "Estado Actual (otra version)"
    );
}

#[test]
fn a_conflict_marks_the_title_where_the_title_comes_from() {
    let said = marked("---\ntitle: x\n---\n\n# Compras\n\nleche", "otra version");
    assert!(
        said.starts_with("---\ntitle: \"x (otra version)\"\n---"),
        "{said}"
    );
    assert!(said.contains("\n# Compras\n"), "{said}");
    assert_eq!(titled(&said), "x (otra version)");

    for front in ["title: \"x\"", "title : x", "title: [x, y]", "Title: x"] {
        let said = marked(&format!("---\n{front}\n---\n\nleche"), "otra version");
        assert_eq!(titled(&said), "x (otra version)", "{front}");
    }

    let long = "a".repeat(400);
    let said = marked(&format!("---\ntitle: {long}\n---\n"), "otra version");
    assert!(titled(&said).ends_with(" (otra version)"), "{said}");
    assert!(!tisty_markdown::front::fields(&said).is_empty());

    let said = marked("---\ntags: [a]\n---\n\n# Compras\n\nleche", "otra version");
    assert!(said.starts_with("---\ntags: [a]\n---"), "{said}");
    assert_eq!(titled(&said), "Compras (otra version)");

    let said = marked("---\n\ntexto\n\n---\n\nmas", "otra version");
    assert_eq!(
        titled(&said),
        "texto (otra version)",
        "a rule is no front matter"
    );
}

#[test]
fn a_body_with_no_title_at_all_gets_one_instead_of_losing_the_mark() {
    let said = marked("   \n\n---\n", "otra version");

    assert_eq!(titled(&said), "otra version");
    assert!(said.contains("---"), "se comio el cuerpo: {said}");
}

#[test]
fn what_a_document_was_before_is_kept_beside_the_documents_and_not_among_them() {
    let room = tempfile::tempdir().unwrap();
    let data = room.path();
    let papers = data.join("docs");
    std::fs::create_dir_all(&papers).unwrap();

    crate::history::Writer::now(data, None)
        .replaces(
            "mac0-0001",
            "---\nx: 1\n---\n\n# Minuta".as_bytes(),
            "# Minuta",
            crate::history::Step::Back,
        )
        .unwrap();

    assert!(
        all(&papers).is_empty(),
        "what it used to be was read as a document of its own"
    );
    assert_eq!(
        crate::history::back(data, "mac0-0001")
            .map(|one| one.body)
            .as_deref(),
        Some("---\nx: 1\n---\n\n# Minuta")
    );
}

#[test]
fn converting_twice_keeps_what_it_was_the_second_time_not_the_first() {
    let room = tempfile::tempdir().unwrap();

    crate::history::Writer::now(room.path(), None)
        .replaces(
            "mac0-0001",
            "# La primera".as_bytes(),
            "# Otra",
            crate::history::Step::Back,
        )
        .unwrap();
    crate::history::Writer::now(room.path(), None)
        .replaces(
            "mac0-0001",
            "# La segunda".as_bytes(),
            "# Otra",
            crate::history::Step::Back,
        )
        .unwrap();

    assert_eq!(
        crate::history::back(room.path(), "mac0-0001")
            .map(|one| one.body)
            .as_deref(),
        Some("# La segunda"),
        "it kept a version older than the one just converted"
    );
}

#[test]
fn a_document_that_was_never_converted_has_nothing_before_it() {
    let room = tempfile::tempdir().unwrap();

    assert_eq!(
        crate::history::back(room.path(), "mac0-0001").map(|one| one.body),
        None
    );
}

#[test]
fn what_was_before_can_never_be_named_outside_the_store() {
    let room = tempfile::tempdir().unwrap();

    assert!(
        crate::history::Writer::now(room.path(), None)
            .replaces(
                "../escaped",
                "x".as_bytes(),
                "y",
                crate::history::Step::Back
            )
            .is_err()
    );
    assert_eq!(
        crate::history::back(room.path(), "../escaped").map(|one| one.body),
        None
    );
}

#[test]
fn what_a_document_looked_like_before_is_kept_byte_for_byte_however_uncomfortable_it_is() {
    let room = tempfile::tempdir().unwrap();
    let long = "x".repeat(BODY_ROOMY as usize);
    let cases: [(&str, &str); 6] = [
        ("empty", ""),
        ("blank", "   \n\t  \n  "),
        ("long", &long),
        ("accented", "café ñandú 日本語 🎉"),
        ("windows line endings", "una linea\r\notra linea\r\n"),
        ("a byte order mark up front", "\u{FEFF}# Titulo\n\ncuerpo"),
    ];

    for (label, body) in cases {
        crate::history::Writer::now(room.path(), None)
            .replaces(
                "mac0-0001",
                body.as_bytes(),
                "# Otra",
                crate::history::Step::Back,
            )
            .unwrap();
        assert_eq!(
            crate::history::back(room.path(), "mac0-0001")
                .map(|one| one.body)
                .as_deref(),
            Some(body),
            "lost what it was before on: {label}"
        );
    }
}

#[test]
fn what_this_machine_carried_is_written_beside_the_documents_and_not_among_them() {
    let room = tempfile::tempdir().unwrap();
    let data = room.path();
    let papers = data.join("docs");
    std::fs::create_dir_all(&papers).unwrap();

    let mut said = Carried::default();
    said.keep("mac0-0001", "abc123");
    said.save(data).unwrap();

    assert!(data.join("carried.json").is_file());
    assert!(
        !papers.join("carried.json").exists(),
        "the ledger would travel with the documents"
    );
    assert!(all(&papers).is_empty(), "the ledger was read as a document");
    assert_eq!(Carried::read(data).of("mac0-0001"), Some("abc123"));
}

#[test]
fn what_it_forgets_it_no_longer_answers_for() {
    let room = tempfile::tempdir().unwrap();
    let mut said = Carried::default();
    said.keep("mac0-0001", "abc123");
    said.forget("mac0-0001");
    said.save(room.path()).unwrap();

    assert_eq!(Carried::read(room.path()).of("mac0-0001"), None);
}

#[test]
fn a_base_is_kept_for_the_folder_it_was_taken_against_and_dropped_in_any_other() {
    let room = tempfile::tempdir().unwrap();
    let data = room.path();
    let folder = tempfile::tempdir().unwrap();

    let mut said = Carried::default();
    assert!(
        said.facing(data, folder.path(), false, false),
        "a folder it never faced"
    );
    said.keep("mac0-0001", "abc123");
    said.save(data).unwrap();

    let mut again = Carried::read(data);
    assert!(
        !again.facing(data, folder.path(), false, false),
        "the folder it was taken against was read as another one"
    );
    assert_eq!(again.of("mac0-0001"), Some("abc123"));

    let elsewhere = tempfile::tempdir().unwrap();
    assert!(again.facing(data, elsewhere.path(), false, false));
    assert_eq!(
        again.of("mac0-0001"),
        None,
        "a version the second folder never held was offered as what the two came from"
    );
}

#[test]
fn a_ledger_written_before_any_folder_was_named_is_a_base_for_none_it_cannot_place() {
    let room = tempfile::tempdir().unwrap();
    let folder = tempfile::tempdir().unwrap();
    std::fs::write(
        room.path().join("carried.json"),
        br#"{"mac0-0001":"abc123"}"#,
    )
    .unwrap();

    let mut said = Carried::read(room.path());

    assert_eq!(
        said.of("mac0-0001"),
        Some("abc123"),
        "the shape written before the folder was named was read as nothing at all"
    );
    assert!(said.facing(room.path(), folder.path(), false, false));
    assert_eq!(said.of("mac0-0001"), None);
}

#[test]
fn a_ledger_written_before_any_folder_was_named_still_stands_where_this_machine_last_carried() {
    let room = tempfile::tempdir().unwrap();
    let folder = tempfile::tempdir().unwrap();
    std::fs::write(
        room.path().join("carried.json"),
        br#"{"mac0-0001":"abc123"}"#,
    )
    .unwrap();

    let mut said = Carried::read(room.path());

    assert!(
        !said.facing(room.path(), folder.path(), true, false),
        "updating in place was read as carrying somewhere else"
    );
    assert_eq!(said.of("mac0-0001"), Some("abc123"));

    said.save(room.path()).unwrap();
    let mut again = Carried::read(room.path());
    assert!(
        !again.facing(room.path(), folder.path(), false, false),
        "the folder it was just given a name for was read as another one"
    );
    assert_eq!(again.of("mac0-0001"), Some("abc123"));
}

#[test]
fn a_ledger_that_is_not_there_answers_for_nothing_instead_of_failing() {
    let room = tempfile::tempdir().unwrap();

    assert_eq!(Carried::read(room.path()).of("mac0-0001"), None);
}

#[test]
fn a_body_past_the_ceiling_is_refused_before_it_can_replace_a_readable_one() {
    let room = tempfile::tempdir().unwrap();
    let at = room.path().join("huge.md");
    std::fs::write(&at, vec![b'x'; (BODY_AT_MOST + 1) as usize]).unwrap();

    assert!(
        print_of(&at).is_err(),
        "a body the reader will refuse was carried in anyway"
    );
}

#[test]
fn a_body_right_up_to_the_ceiling_still_travels() {
    let room = tempfile::tempdir().unwrap();
    let at = room.path().join("big.md");
    std::fs::write(&at, vec![b'x'; BODY_AT_MOST as usize]).unwrap();

    assert!(print_of(&at).unwrap().is_some());
}

#[test]
fn a_body_is_handed_over_only_as_what_was_printed() {
    let room = tempfile::tempdir().unwrap();
    let at = room.path().join("acta.md");
    std::fs::write(&at, "# Uno\n").unwrap();
    let print = print_of(&at).unwrap().unwrap();

    assert_eq!(
        read_as_printed(&at, &print).unwrap(),
        Some(b"# Uno\n".to_vec())
    );

    std::fs::write(&at, "# Dos\n").unwrap();
    assert_eq!(
        read_as_printed(&at, &print).unwrap(),
        None,
        "a body that changed after its print was taken was handed over"
    );
    assert_eq!(
        read_as_printed(&room.path().join("nada.md"), &print).unwrap(),
        None
    );
}

#[test]
fn a_body_is_handed_over_as_it_is_and_printed_as_it_settles() {
    let room = tempfile::tempdir().unwrap();
    let at = room.path().join("acta.md");
    std::fs::write(&at, "# Uno").unwrap();
    let print = print_of(&at).unwrap().unwrap();

    assert_eq!(
        read_as_printed(&at, &print).unwrap(),
        Some(b"# Uno".to_vec())
    );
    assert_eq!(print, crate::attach::printed(b"# Uno\n"));

    std::fs::write(&at, "").unwrap();
    assert_eq!(
        print_of(&at).unwrap().unwrap(),
        crate::attach::printed(b""),
        "an empty body was printed as a line break"
    );
}

#[test]
fn a_body_past_the_ceiling_is_never_handed_over() {
    let room = tempfile::tempdir().unwrap();
    let at = room.path().join("huge.md");
    std::fs::write(&at, vec![b'x'; (BODY_AT_MOST + 1) as usize]).unwrap();

    assert!(read_as_printed(&at, "whatever").is_err());
}

#[cfg(unix)]
fn shut(at: &Path) -> Option<std::fs::File> {
    use std::os::unix::fs::PermissionsExt;
    let mut how = std::fs::metadata(at).unwrap().permissions();
    how.set_mode(0o000);
    std::fs::set_permissions(at, how).unwrap();
    None
}

#[cfg(windows)]
fn shut(at: &Path) -> Option<std::fs::File> {
    use std::os::windows::fs::OpenOptionsExt;
    Some(
        std::fs::OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(at)
            .unwrap(),
    )
}

#[test]
fn a_body_that_cannot_be_read_is_never_mistaken_for_one_that_is_not_there() {
    let room = tempfile::tempdir().unwrap();
    let at = room.path().join("locked.md");
    std::fs::write(&at, b"# Minuta").unwrap();
    let _held = shut(&at);

    assert!(
        print_of(&at).is_err(),
        "an unreadable body read as an absent one, which overwrites"
    );
    assert_eq!(
        print_of(&room.path().join("nada.md")).unwrap(),
        None,
        "a body that is truly absent must still read as absent"
    );
}

#[cfg(windows)]
#[test]
fn a_document_held_open_for_a_moment_is_waited_out_rather_than_refused() {
    let room = tempfile::tempdir().unwrap();
    let at = room.path().join("a3f1-0001.md");
    std::fs::write(&at, b"# Minuta").unwrap();
    let held = shut(&at);

    std::thread::scope(|threads| {
        threads.spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(40));
            drop(held);
        });
        assert_eq!(
            read_patiently(room.path(), "a3f1-0001").unwrap(),
            "# Minuta"
        );
    });
}

#[cfg(unix)]
#[test]
fn a_document_shut_for_a_moment_is_waited_out_only_by_a_read_that_may_wait() {
    use std::os::unix::fs::PermissionsExt;

    let room = tempfile::tempdir().unwrap();
    let at = room.path().join("a3f1-0001.md");
    std::fs::write(&at, b"# Minuta").unwrap();
    shut(&at);
    let refused = |e: &std::io::Error| e.kind() == std::io::ErrorKind::PermissionDenied;

    assert!(read(room.path(), "a3f1-0001").is_err());
    std::thread::scope(|threads| {
        threads.spawn(|| {
            std::thread::sleep(std::time::Duration::from_millis(40));
            std::fs::set_permissions(&at, std::fs::Permissions::from_mode(0o644)).unwrap();
        });
        assert_eq!(
            read_waiting(room.path(), "a3f1-0001", refused).unwrap(),
            "# Minuta"
        );
    });
}

#[test]
fn two_bodies_that_differ_by_one_letter_do_not_share_a_print() {
    let room = tempfile::tempdir().unwrap();
    let one = room.path().join("one.md");
    let other = room.path().join("other.md");
    std::fs::write(&one, b"# Minuta\n\nlo que dije").unwrap();
    std::fs::write(&other, b"# Minuta\n\nlo que dijo").unwrap();

    assert_ne!(print_of(&one).unwrap(), print_of(&other).unwrap());
    assert_eq!(print_of(&one).unwrap(), print_of(&one).unwrap());
    assert_eq!(print_of(&room.path().join("nada.md")).unwrap(), None);
}

#[test]
fn what_only_one_side_has_travels_without_asking() {
    assert_eq!(moved(None, Some("a"), None), Move::Send);
    assert_eq!(moved(None, None, Some("a")), Move::Bring);
}

#[test]
fn what_both_sides_already_agree_on_moves_nothing() {
    assert_eq!(moved(None, Some("a"), Some("a")), Move::Nothing);
    assert_eq!(moved(Some("a"), Some("a"), Some("a")), Move::Nothing);
    assert_eq!(moved(None, None, None), Move::Nothing);
}

#[test]
fn the_side_that_stayed_still_is_the_one_that_takes() {
    assert_eq!(moved(Some("a"), Some("a"), Some("b")), Move::Bring);
    assert_eq!(moved(Some("a"), Some("b"), Some("a")), Move::Send);
}

#[test]
fn when_both_moved_nobody_but_the_person_decides() {
    assert_eq!(moved(Some("a"), Some("b"), Some("c")), Move::TheyDecide);
}

#[test]
fn two_sides_that_differ_with_nothing_behind_them_are_not_guessed() {
    assert_eq!(moved(None, Some("a"), Some("b")), Move::TheyDecide);
}

#[test]
fn an_attachment_written_the_way_attach_writes_it_speaks() {
    let kept = "Lo hablado.

![el plano](plano-a1b2c3d4.pdf)
";
    assert!(speaks(kept).is_ok(), "attach writes exactly this");

    let spaced = "![x](<attachments/ab/Primer_Piso_(medidas aprox)-a1b2c3d4.pdf>)";
    assert!(
        speaks(spaced).is_ok(),
        "the angles are there for names like this one"
    );

    assert_eq!(speaks("<div>algo</div>"), Err("HTML"));
    assert_eq!(speaks("texto <b>fuerte</b>"), Err("HTML"));
    assert_eq!(
        speaks("![x](<a<b>)"),
        Err("HTML"),
        "an angle inside the target is not a target"
    );
}

#[test]
fn a_body_that_went_missing_here_is_brought_back_not_buried() {
    assert_eq!(moved(Some("a"), None, Some("a")), Move::Bring);
    assert_eq!(moved(Some("a"), None, Some("b")), Move::Bring);
}

#[test]
fn presence_on_one_side_alone_is_never_weighed_against_where_a_body_used_to_sit() {
    assert_eq!(moved(Some("a"), Some("b"), None), Move::Send);
    assert_eq!(moved(Some("b"), Some("b"), None), Move::Send);
    assert_eq!(moved(Some("z"), Some("b"), None), Move::Send);
    assert_eq!(moved(Some("a"), None, Some("b")), Move::Bring);
    assert_eq!(moved(Some("b"), None, Some("b")), Move::Bring);
    assert_eq!(moved(Some("z"), None, Some("b")), Move::Bring);
}

#[test]
fn two_sides_that_land_on_the_same_words_are_trusted_even_against_a_base_that_matches_neither() {
    assert_eq!(moved(Some("z"), Some("a"), Some("a")), Move::Nothing);
}

#[test]
fn no_clock_ever_enters_the_decision() {
    let said = std::fs::read_to_string("src/docs.rs").unwrap();
    let at = said.find("pub fn moved").expect("the decision is there");
    let end = said[at..].find("\npub fn ").unwrap_or(said.len() - at);

    let body = &said[at..at + end];
    for clock in ["Timestamp", "SystemTime", "now()", "modified()"] {
        assert!(
            !body.contains(clock),
            "a clock got into the decision: {clock}"
        );
    }
}

#[test]
fn what_only_a_document_names_is_not_adrift() {
    let root = root();
    create(
        root.path(),
        &device("dev_a"),
        "# Notas\n\nver [el informe](informe-91f2ab00.pdf)",
    )
    .unwrap();

    let named = referenced(root.path()).unwrap();

    assert!(
        named.contains(&"attachments/informe-91f2ab00.pdf".to_string()),
        "counting only tasks called this one loose: {named:?}"
    );
}

#[test]
fn a_document_that_names_nothing_adds_nothing() {
    let root = root();
    create(root.path(), &device("dev_a"), "# Solo palabras").unwrap();

    assert!(referenced(root.path()).unwrap().is_empty());
}

#[test]
fn a_document_that_cannot_be_read_leaves_nothing_counted_as_loose() {
    let root = root();
    create(
        root.path(),
        &device("dev_a"),
        "# Notas\n\n![p](foto-91f2ab00.png)",
    )
    .unwrap();
    let broken = create(root.path(), &device("dev_a"), "# Otra").unwrap();
    std::fs::write(
        resolve(root.path(), &broken.id).unwrap(),
        [0xff, 0xfe, 0x00],
    )
    .unwrap();

    assert_eq!(referenced(root.path()), Err(broken.id));
}

#[test]
fn two_documents_made_at_once_never_land_in_one_file() {
    let root = root();
    let made: Vec<Doc> = std::thread::scope(|scope| {
        let hands: Vec<_> = (0..8)
            .map(|which| {
                let at = root.path().to_path_buf();
                scope.spawn(move || {
                    create(&at, &device("dev_a"), &format!("el numero {which}")).unwrap()
                })
            })
            .collect();
        hands.into_iter().map(|one| one.join().unwrap()).collect()
    });

    let mut ids: Vec<String> = made.iter().map(|one| one.id.clone()).collect();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), 8, "two of them share a file: {made:?}");
    assert_eq!(all(root.path()).len(), 8);
}

#[test]
fn a_device_name_with_nothing_usable_still_makes_documents() {
    let root = root();

    let made = create(root.path(), &device("dev_ÁÉÍ"), "").expect("a document");

    assert!(named(&root.path().join(format!("{}.md", made.id))).is_some());
}

#[test]
fn a_title_is_read_without_pulling_in_the_whole_body() {
    let root = root();
    let body = "x".repeat(2 * 1024 * 1024);
    std::fs::create_dir_all(root.path()).unwrap();
    std::fs::write(root.path().join("a-0001.md"), &body).unwrap();

    let title = all(root.path())[0].title.clone();

    assert!(
        title.len() <= TITLE_AT_MOST as usize,
        "read {} bytes of a body with no newline",
        title.len()
    );
}

#[test]
fn the_ceiling_is_what_the_editor_can_hold_not_what_the_disk_can() {
    let room = tempfile::tempdir().unwrap();
    let write = |name: &str, size: usize| {
        let at = room.path().join(name);
        std::fs::write(&at, "x".repeat(size)).unwrap();
        read_outside(&at)
    };

    assert!(
        write("half.md", 250 * 1024).is_ok(),
        "a long note still opens"
    );
    assert!(
        matches!(
            write("huge.md", 900 * 1024),
            Err(Error::DocumentTooBig { .. })
        ),
        "typing in it would cost more than a frame"
    );
}

#[test]
fn an_imported_file_right_at_the_limit_still_comes_in_whole() {
    let room = tempfile::tempdir().unwrap();
    let big = room.path().join("edge.md");
    std::fs::write(&big, "z".repeat(BODY_AT_MOST as usize)).unwrap();

    assert_eq!(read_outside(&big).unwrap().len(), BODY_AT_MOST as usize);
}

#[test]
fn an_imported_file_too_big_to_hold_is_refused_whole() {
    let room = tempfile::tempdir().unwrap();
    let big = room.path().join("big.md");
    std::fs::write(&big, "z".repeat(BODY_AT_MOST as usize + 8192)).unwrap();

    let refused = read_outside(&big);

    assert!(
        matches!(refused, Err(Error::DocumentTooBig { .. })),
        "half a document imported in silence is worse than none"
    );
}

#[test]
fn a_body_too_big_to_hold_is_refused_rather_than_opened_with_its_tail_cut() {
    let root = root();
    let made = create(root.path(), &device("dev_a"), "").unwrap();
    std::fs::write(
        root.path().join(format!("{}.md", made.id)),
        "y".repeat(BODY_AT_MOST as usize + 4096),
    )
    .unwrap();

    let refused = read(root.path(), &made.id);

    assert!(
        matches!(refused, Err(Error::DocumentTooBig { .. })),
        "opening it cut would have saved it cut seven hundred milliseconds later"
    );
}

#[test]
fn a_body_right_at_the_ceiling_still_opens_whole() {
    let root = root();
    let made = create(root.path(), &device("dev_a"), "").unwrap();
    std::fs::write(
        root.path().join(format!("{}.md", made.id)),
        "y".repeat(BODY_AT_MOST as usize),
    )
    .unwrap();

    assert_eq!(
        read(root.path(), &made.id).unwrap().len(),
        BODY_AT_MOST as usize
    );
}

#[test]
fn a_name_that_is_not_a_regular_file_is_never_listed() {
    let root = root();
    create(root.path(), &device("dev_a"), "# Compras").unwrap();
    std::fs::create_dir(root.path().join("dev_b-0001.md")).unwrap();

    let found = all(root.path());

    assert_eq!(found.len(), 1);
    assert_eq!(found[0].title, "Compras");
}

#[test]
fn a_file_at_the_last_number_refuses_instead_of_naming_one_too_long() {
    let root = root();
    std::fs::create_dir_all(root.path()).unwrap();
    std::fs::write(root.path().join("a-999999999999.md"), "").unwrap();

    assert!(create(root.path(), &device("dev_a"), "").is_err());
}

#[test]
fn two_device_names_that_differ_never_collapse_to_one_prefix() {
    let mine = root();
    let yours = root();

    let a = create(mine.path(), &device("dev_a3f1"), "").unwrap();
    let b = create(yours.path(), &device("dev_a-3f1"), "").unwrap();

    assert_ne!(
        a.id.rsplit_once('-').unwrap().0,
        b.id.rsplit_once('-').unwrap().0
    );
}

#[test]
fn the_first_line_is_the_title_with_or_without_a_hash() {
    assert_eq!(titled("## Compras\n\ncuerpo"), "Compras");
    assert_eq!(titled("Compras\n\ncuerpo"), "Compras");
    assert_eq!(titled("###   Compras   "), "Compras");
}

#[test]
fn a_document_with_nothing_written_yet_has_no_title_rather_than_failing() {
    assert_eq!(titled(""), "");
    assert_eq!(titled("\n\n   \n"), "");
}

#[test]
fn a_blank_line_before_the_heading_does_not_cost_the_document_its_title() {
    assert_eq!(titled("\n# Estado Actual\n\ncuerpo"), "Estado Actual");
    assert_eq!(titled("\n\n\ncuerpo"), "cuerpo");
}

#[test]
fn a_document_a_machine_deleted_stops_taking_room_on_the_others() {
    let root = root();
    let who = device("dev_a");
    let one = create(root.path(), &who, "# Uno").unwrap();
    let two = create(root.path(), &who, "# Dos").unwrap();
    let shed: std::collections::BTreeSet<String> = [two.id.clone()].into();

    let gone = sweep(root.path(), &shed);

    assert_eq!(gone, 1);
    assert!(
        resolve(root.path(), &two.id).is_ok_and(|at| !at.exists()),
        "el fichero se quedo ahi para siempre"
    );
    assert!(resolve(root.path(), &one.id).is_ok_and(|at| at.exists()));
}

#[test]
fn sweeping_twice_is_quiet_the_second_time() {
    let root = root();
    let who = device("dev_a");
    let one = create(root.path(), &who, "# Uno").unwrap();
    let shed: std::collections::BTreeSet<String> = [one.id.clone()].into();

    assert_eq!(sweep(root.path(), &shed), 1);
    assert_eq!(sweep(root.path(), &shed), 0);
}

#[test]
fn a_body_past_the_ceiling_is_refused_where_it_is_written_not_where_it_is_read() {
    let root = root();
    let who = device("dev_a");
    let made = create(root.path(), &who, "# Uno").unwrap();
    let huge = "x".repeat((BODY_AT_MOST + 1) as usize);

    let said = write(root.path(), &made.id, &huge);

    assert!(
        matches!(said, Err(Error::DocumentTooBig { .. })),
        "escribiendo se dejaria un documento que ya no se puede leer ni exportar ni llevar"
    );
    assert_eq!(read(root.path(), &made.id).unwrap(), "# Uno\n");
}

#[test]
fn a_body_right_at_the_ceiling_still_goes_in() {
    let root = root();
    let who = device("dev_a");
    let made = create(root.path(), &who, "# Uno").unwrap();
    let full = "x".repeat((BODY_AT_MOST - 1) as usize);

    write(root.path(), &made.id, &full).expect("cabe justo");

    assert_eq!(
        read(root.path(), &made.id).unwrap().len(),
        BODY_AT_MOST as usize
    );
}

#[test]
fn a_title_is_cut_like_a_task_title_instead_of_filling_the_rail() {
    let long = "a".repeat(10_000);

    let said = titled(&format!("# {long}"));

    assert_eq!(said.chars().count(), 120, "un titulo de 10 000 letras");
}

#[test]
fn a_paper_the_log_never_heard_of_is_counted_as_stranded() {
    let root = root();
    let who = device("dev_a");
    let mine = create(root.path(), &who, "# Mio").unwrap();
    std::fs::write(root.path().join("otro-0001.md"), "# De otra maquina").unwrap();

    let said = loose(root.path(), std::slice::from_ref(&mine.id));

    assert_eq!(said.len(), 1, "el huerfano no se ve por ningun sitio");
    assert_eq!(said[0].id, "otro-0001");
}

#[test]
fn nothing_is_stranded_when_the_log_knows_them_all() {
    let root = root();
    let who = device("dev_a");
    let one = create(root.path(), &who, "# Uno").unwrap();
    let two = create(root.path(), &who, "# Dos").unwrap();

    assert!(loose(root.path(), &[one.id, two.id]).is_empty());
}

#[test]
fn a_number_once_given_out_is_never_given_again() {
    let root = root();
    let who = device("dev_a");
    let first = create(root.path(), &who, "# Uno").unwrap();
    let second = create(root.path(), &who, "# Dos").unwrap();
    std::fs::remove_file(resolve(root.path(), &second.id).unwrap()).unwrap();

    let third = create(root.path(), &who, "# Tres").unwrap();

    assert_ne!(
        third.id, second.id,
        "una referencia colgada apuntaria ahora a otro documento"
    );
    assert_ne!(third.id, first.id);
}

#[test]
fn the_title_front_matter_gives_names_the_document_before_any_heading() {
    assert_eq!(titled("---\ntitle: x\ntags: [a]\n---\n\n# Compras"), "x");
    assert_eq!(titled("---\ntags: [a]\n---\n\n# Compras"), "Compras");
    assert_eq!(titled("---\ntitle: |\n  x\n---\n\n# Compras"), "Compras");
    assert_eq!(titled("---\ntitle: \"\"\n---\n\nCompras"), "Compras");
    assert_eq!(
        titled(&format!("---\ntitle: {}\n---\n", "a".repeat(300))).len(),
        titled(&format!("# {}", "a".repeat(300))).len()
    );
    assert_eq!(
        titled("---\nsolo una raya y nada que la cierre"),
        "solo una raya y nada que la cierre"
    );
}

#[test]
fn an_agent_skills_own_properties_never_name_the_document() {
    let skill = "---\nagent: claude/skill/pdf/SKILL.md\n---\n---\nname: pdf\n---\n# PDF\n";
    assert_eq!(titled(skill), "PDF");
    assert_eq!(
        titled("---\ntags: [a]\n---\n---\nname: pdf\n---\n"),
        "name: pdf"
    );
}

#[test]
fn a_title_is_read_in_one_spelling() {
    assert_eq!(titled("# Disen\u{0303}o"), "Diseño");
}

#[test]
fn a_byte_order_mark_left_by_windows_does_not_stop_the_hash_from_being_stripped() {
    assert_eq!(titled("\u{FEFF}# Titulo\n\ncuerpo"), "Titulo");
}

#[test]
fn a_document_survives_the_round_trip_byte_for_byte() {
    let root = root();
    let body = "# Compras\n\n- uno\n\ttabulado  \ny espacios al final   \n";

    let doc = create(root.path(), &device("dev_a3f1"), body).unwrap();

    assert_eq!(read(root.path(), &doc.id).unwrap(), body);
}

#[test]
fn the_name_carries_the_device_so_two_machines_cannot_collide() {
    let root = root();

    let mine = create(root.path(), &device("dev_a3f1"), "# mío").unwrap();
    let theirs = create(root.path(), &device("dev_b7c2"), "# suyo").unwrap();

    assert_eq!(mine.id, "a3f1-0001");
    assert_eq!(theirs.id, "b7c2-0001");
    assert_eq!(all(root.path()).len(), 2);
}

#[test]
fn each_device_counts_on_its_own() {
    let root = root();
    let mine = device("dev_a3f1");

    create(root.path(), &mine, "# uno").unwrap();
    create(root.path(), &device("dev_b7c2"), "# suyo").unwrap();
    let third = create(root.path(), &mine, "# dos").unwrap();

    assert_eq!(third.id, "a3f1-0002");
}

fn made(root: &Path, id: &str, body: &str) {
    std::fs::create_dir_all(root).unwrap();
    std::fs::write(root.join(format!("{id}.md")), body).unwrap();
}

#[test]
fn a_number_already_on_disk_is_never_minted_again() {
    let root = root();
    made(root.path(), "a3f1-0007", "# llegó del otro lado");

    let next = create(root.path(), &device("dev_a3f1"), "# nuevo").unwrap();

    assert_eq!(next.id, "a3f1-0008");
    assert_eq!(
        read(root.path(), "a3f1-0007").unwrap(),
        "# llegó del otro lado"
    );
}

#[test]
fn an_id_that_climbs_out_of_the_store_is_refused() {
    let root = root();
    for id in [
        "../../.ssh/id_rsa",
        "..",
        "a3f1-0001/../../x",
        "a3f1",
        "-0001",
        "a3f1-",
        "A3F1-0001",
        "a3f1-00x1",
        "",
    ] {
        assert!(read(root.path(), id).is_err(), "{id} was allowed");
        assert!(write(root.path(), id, "x").is_err(), "{id} was allowed");
    }
}

#[test]
fn an_id_written_the_windows_way_still_cannot_climb_out() {
    let root = root();
    for id in [
        "..\\escaped",
        "..\\..\\escaped",
        "a3f1\\..\\..\\x-0001",
        "docs\\..\\a3f1-0001",
    ] {
        assert!(resolve(root.path(), id).is_err(), "{id} was allowed");
        assert!(read(root.path(), id).is_err(), "{id} was allowed");
        assert!(write(root.path(), id, "x").is_err(), "{id} was allowed");
    }
}

#[test]
fn an_id_naming_an_absolute_path_on_either_platform_is_refused() {
    let root = root();
    for id in [
        "/etc/passwd",
        "/etc/passwd-0001",
        "C:\\Windows\\System32\\config\\SAM-0001",
        "C:/Windows/System32-0001",
        "c:secret-0001",
        "D:-0001",
        "\\\\server\\share\\secret-0001",
    ] {
        assert!(resolve(root.path(), id).is_err(), "{id} was allowed");
        assert!(read(root.path(), id).is_err(), "{id} was allowed");
    }
}

#[test]
fn an_id_that_is_only_a_windows_reserved_device_name_is_refused() {
    let root = root();
    for id in [
        "CON", "con", "NUL", "PRN", "AUX", "COM1", "com9", "LPT1", "lpt3",
    ] {
        assert!(resolve(root.path(), id).is_err(), "{id} was allowed");
    }
}

#[test]
fn a_device_stem_that_reads_like_a_reserved_name_never_lands_on_disk_as_one() {
    let root = root();
    let made = create(root.path(), &device("dev_con"), "").unwrap();

    assert_eq!(made.id, "con-0001");
    assert!(root.path().join("con-0001.md").is_file());
    assert!(!root.path().join("con.md").exists());
}

#[test]
fn an_id_with_a_control_character_or_a_null_byte_is_refused() {
    let root = root();
    for id in [
        "a3f1\0-0001",
        "\0-0001",
        "a3f1-00\u{0}0",
        "a3f1\t-0001",
        "a3f1\n-0001",
        "a3f1\u{1b}-0001",
    ] {
        assert!(resolve(root.path(), id).is_err(), "{id:?} was allowed");
    }
}

#[test]
fn an_id_with_a_trailing_space_or_dot_is_refused() {
    let root = root();
    for id in [
        "a3f1 -0001",
        "a3f1-0001 ",
        "a3f1.-0001",
        "a3f1-0001.",
        " a3f1-0001",
    ] {
        assert!(resolve(root.path(), id).is_err(), "{id:?} was allowed");
    }
}

#[test]
fn an_id_far_longer_than_any_filesystem_would_carry_is_refused() {
    let root = root();
    for id in [
        format!("{}-0001", "a".repeat(255)),
        format!("{}-0001", "a".repeat(4096)),
        format!("a3f1-{}", "1".repeat(255)),
    ] {
        assert!(
            resolve(root.path(), &id).is_err(),
            "an id {} characters long was allowed",
            id.len()
        );
    }
}

#[test]
fn two_spellings_of_the_same_letter_are_both_refused_rather_than_collapsed_into_one_file() {
    let root = root();
    let composed_form = "dispositivo_caf\u{e9}-0001";
    let decomposed_form = "dispositivo_cafe\u{301}-0001";

    assert!(resolve(root.path(), composed_form).is_err());
    assert!(resolve(root.path(), decomposed_form).is_err());
}

#[test]
fn an_id_carrying_a_text_direction_override_is_refused() {
    let root = root();
    for id in [
        "\u{202e}0001-1f3a-0001",
        "a3f1\u{200f}-0001",
        "\u{2066}a3f1\u{2069}-0001",
    ] {
        assert!(resolve(root.path(), id).is_err(), "{id:?} was allowed");
    }
}

#[test]
fn what_was_before_stays_unreadable_under_every_shape_of_hostile_name() {
    let room = tempfile::tempdir().unwrap();
    let data = room.path();
    std::fs::create_dir_all(data.join("docs")).unwrap();
    let long = "a".repeat(300);

    for id in [
        "../escaped",
        "..\\escaped",
        "/etc/passwd",
        "C:\\Windows\\loot",
        "CON",
        "a3f1\0-0001",
        "a3f1-0001 ",
        long.as_str(),
    ] {
        assert!(
            crate::history::Writer::now(data, None)
                .replaces(id, "x".as_bytes(), "y", crate::history::Step::Back)
                .is_err(),
            "{id:?} was written before"
        );
        assert_eq!(
            crate::history::back(data, id).map(|one| one.body),
            None,
            "{id:?} answered for something"
        );
    }
}

#[test]
fn what_a_document_looked_like_before_keeps_embedded_null_bytes_without_flinching() {
    let room = tempfile::tempdir().unwrap();
    let data = room.path();
    std::fs::create_dir_all(data.join("docs")).unwrap();
    let body = "antes\0del cero\0despues";

    crate::history::Writer::now(data, None)
        .replaces(
            "mac0-0001",
            body.as_bytes(),
            "# Otra",
            crate::history::Step::Back,
        )
        .unwrap();

    assert_eq!(
        crate::history::back(data, "mac0-0001")
            .map(|one| one.body)
            .as_deref(),
        Some(body)
    );
}

#[test]
fn a_shared_original_that_is_not_valid_utf8_reads_as_absent_not_as_garbage() {
    let room = tempfile::tempdir().unwrap();
    let data = room.path();
    write(&data.join("docs"), "mac0-0001", "# Acta").unwrap();
    let originals = data.join("originals");
    std::fs::create_dir_all(&originals).unwrap();
    std::fs::write(
        originals.join("mac0-0001.md"),
        [0x66, 0x6f, 0xff, 0xfe, 0x62, 0x61, 0x72],
    )
    .unwrap();

    assert_eq!(
        crate::history::back(data, "mac0-0001").map(|one| one.body),
        None
    );
}

#[test]
fn what_was_before_reads_back_whole_even_across_forty_thousand_lines() {
    let room = tempfile::tempdir().unwrap();
    let many = "una linea\n".repeat(40_000);

    crate::history::Writer::now(room.path(), None)
        .replaces(
            "mac0-0001",
            many.as_bytes(),
            "# Otra",
            crate::history::Step::Back,
        )
        .unwrap();

    assert_eq!(
        crate::history::back(room.path(), "mac0-0001")
            .map(|one| one.body)
            .as_deref(),
        Some(many.as_str())
    );
}

#[test]
fn a_document_full_of_null_bytes_is_read_back_whole_not_treated_as_empty() {
    let root = root();
    let made = create(root.path(), &device("dev_a"), "").unwrap();
    let body = "antes\0en medio\0al final\0";
    std::fs::write(root.path().join(format!("{}.md", made.id)), body).unwrap();

    assert_eq!(read(root.path(), &made.id).unwrap(), body);
}

#[test]
fn a_document_that_is_not_valid_utf8_is_refused_when_opened_not_read_as_garbage() {
    let root = root();
    let made = create(root.path(), &device("dev_a"), "").unwrap();
    std::fs::write(
        root.path().join(format!("{}.md", made.id)),
        [0x66, 0x6f, 0xff, 0xfe],
    )
    .unwrap();

    assert!(read(root.path(), &made.id).is_err());
}

#[test]
fn what_is_not_a_document_is_not_listed() {
    let root = root();
    made(root.path(), "a3f1-0001", "# real");
    std::fs::write(root.path().join(".meta.toml"), "x").unwrap();
    std::fs::write(root.path().join("notas.txt"), "x").unwrap();
    std::fs::write(root.path().join("suelto.md"), "# sin id").unwrap();

    let found = all(root.path());

    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].id, "a3f1-0001");
}

#[test]
fn a_directory_that_is_not_there_yet_lists_nothing_instead_of_failing() {
    let root = root();

    assert!(all(&root.path().join("absent")).is_empty());
}

#[test]
fn rewriting_keeps_the_name_and_the_reference_with_it() {
    let root = root();
    let doc = create(root.path(), &device("dev_a3f1"), "# Compras").unwrap();

    write(root.path(), &doc.id, "# Compras del mes\n\notra cosa").unwrap();

    let found = all(root.path());
    assert_eq!(found[0].id, doc.id);
    assert_eq!(found[0].title, "Compras del mes");
}

#[test]
fn removing_what_is_not_there_is_not_an_error() {
    let root = root();

    assert!(remove(root.path(), "a3f1-0001").is_ok());
}

#[test]
fn an_imported_file_one_byte_past_the_limit_is_refused_not_truncated() {
    let room = tempfile::tempdir().unwrap();
    let big = room.path().join("edge.md");
    std::fs::write(&big, "z".repeat(BODY_AT_MOST as usize + 1)).unwrap();

    let refused = read_outside(&big);

    assert!(
        matches!(
            refused,
            Err(Error::DocumentTooBig { bytes, limit })
                if bytes == BODY_AT_MOST + 1 && limit == BODY_AT_MOST
        ),
        "{refused:?}"
    );
}

#[test]
fn a_file_that_is_not_valid_utf8_is_refused_rather_than_read_as_garbage() {
    let room = tempfile::tempdir().unwrap();
    let bad = room.path().join("bad.md");
    std::fs::write(&bad, [0x66, 0x6f, 0xff, 0xfe, 0x62, 0x61, 0x72]).unwrap();

    assert!(matches!(read_outside(&bad), Err(Error::Io(_))));
}

#[cfg(unix)]
#[test]
fn what_a_document_names_can_never_be_written_outside_the_folder_that_was_chosen() {
    let room = tempfile::tempdir().unwrap();
    let data = room.path().join("data");
    std::fs::create_dir_all(data.join("docs")).unwrap();
    let shed = data.join("attachments");
    std::fs::create_dir_all(&shed).unwrap();
    std::fs::write(shed.join("foto-91f2ab00.png"), b"a picture").unwrap();
    std::fs::write(
        data.join("docs").join("mac0-0001.md"),
        "# Minuta\n\n![x](<attachments/foto-91f2ab00.png?/../../../pwned.txt>)\n\n             ![y](<attachments/foto-91f2ab00.png#/../../../also.txt>)",
    )
    .unwrap();

    let out = tempfile::tempdir().unwrap();
    let chosen = out.path().join("chosen");
    exported(&data, "mac0-0001", &chosen).unwrap();

    assert!(
        !out.path().join("pwned.txt").exists(),
        "it wrote outside the folder"
    );
    assert!(!out.path().join("also.txt").exists());
    assert!(!room.path().join("pwned.txt").exists());
}

#[test]
fn a_document_taken_out_carries_its_pages_in_the_order_they_are_read() {
    let room = tempfile::tempdir().unwrap();
    let data = room.path().join("data");
    std::fs::create_dir_all(data.join("docs")).unwrap();
    let shed = data.join("attachments");
    std::fs::create_dir_all(&shed).unwrap();
    std::fs::write(shed.join("plano-91f2ab00.png"), b"a picture").unwrap();
    std::fs::write(
        data.join("docs").join("mac0-0001.md"),
        "# Actas\n\nlas de 2026.",
    )
    .unwrap();
    std::fs::write(
        data.join("docs").join("mac0-0002.md"),
        "# Marzo\n\n![plano](<attachments/plano-91f2ab00.png>)",
    )
    .unwrap();
    std::fs::write(
        data.join("docs").join("mac0-0003.md"),
        "# Abril\n\nlo que se dijo.",
    )
    .unwrap();

    let out = tempfile::tempdir().unwrap();
    let taken = with_pages(
        &data,
        "mac0-0001",
        &["mac0-0002".into(), "mac0-0003".into()],
        out.path(),
        None,
    )
    .unwrap();

    let folder = out.path().join("Actas");
    assert!(folder.join("Actas.md").exists());
    assert!(
        folder.join("01 Marzo.md").exists(),
        "the page stayed behind"
    );
    assert!(folder.join("02 Abril.md").exists());
    assert_eq!(taken.files, 1, "what a page holds comes out with it");
}

#[test]
fn a_body_too_big_leaves_no_reserved_file_behind() {
    let room = tempfile::tempdir().unwrap();
    let root = room.path().join("docs");
    let device = DeviceId("mac0".into());
    let body = "a".repeat(BODY_AT_MOST as usize + 1);

    let refused = create(&root, &device, &body);
    let made = create(&root, &device, "# Cabe\n\nesto sí.").unwrap();

    assert!(matches!(refused, Err(Error::DocumentTooBig { .. })));
    assert_eq!(
        all(&root).len(),
        1,
        "the name it reserved was never given back"
    );
    assert_eq!(made.id, "mac0-0002", "a number is never handed out twice");
}

#[test]
fn only_what_lives_under_attachments_is_carried_out() {
    let room = tempfile::tempdir().unwrap();
    let data = room.path().join("data");
    std::fs::create_dir_all(data.join("docs")).unwrap();
    std::fs::write(data.join("attachments.jsonl"), b"the ledger").unwrap();
    std::fs::write(data.join("docs").join("mac0-0009.md"), b"someone else").unwrap();
    std::fs::write(
        data.join("docs").join("mac0-0001.md"),
        "# Minuta\n\n[a](<attachments.jsonl>) [b](<docs/mac0-0009.md>)",
    )
    .unwrap();

    let out = tempfile::tempdir().unwrap();
    let taken = exported(&data, "mac0-0001", &out.path().join("chosen")).unwrap();

    assert_eq!(
        taken.files, 0,
        "it carried out something that is not an attachment"
    );
}

#[test]
fn a_document_is_never_taken_out_into_the_store_it_came_from() {
    let room = tempfile::tempdir().unwrap();
    let data = room.path().join("data");
    std::fs::create_dir_all(data.join("docs")).unwrap();
    let shed = data.join("attachments");
    std::fs::create_dir_all(&shed).unwrap();
    std::fs::write(shed.join("foto-91f2ab00.png"), b"a picture").unwrap();
    std::fs::write(
        data.join("docs").join("mac0-0001.md"),
        "# Minuta\n\n![x](<attachments/foto-91f2ab00.png>)",
    )
    .unwrap();

    assert!(exported(&data, "mac0-0001", &data).is_err());
    assert!(exported(&data, "mac0-0001", &data.join("docs")).is_err());
    assert_eq!(
        std::fs::read(shed.join("foto-91f2ab00.png")).unwrap(),
        b"a picture",
        "taking it out into its own store emptied the attachment"
    );
}

#[test]
fn taking_one_out_twice_never_writes_over_what_is_already_there() {
    let room = tempfile::tempdir().unwrap();
    let data = room.path().join("data");
    std::fs::create_dir_all(data.join("docs")).unwrap();
    std::fs::write(data.join("docs").join("mac0-0001.md"), "# Minuta\n\nlo mio").unwrap();
    let out = tempfile::tempdir().unwrap();

    exported(&data, "mac0-0001", out.path()).unwrap();
    let again = exported(&data, "mac0-0001", out.path());

    assert!(again.is_err(), "it wrote over what was already taken out");
    assert_eq!(
        std::fs::read_to_string(out.path().join("Minuta").join("Minuta.md")).unwrap(),
        "# Minuta\n\nlo mio"
    );
}

#[test]
fn a_document_taken_out_carries_the_files_it_names() {
    let room = tempfile::tempdir().unwrap();
    let data = room.path();
    std::fs::create_dir_all(data.join("docs")).unwrap();
    let shed = data.join("attachments");
    std::fs::create_dir_all(&shed).unwrap();
    std::fs::write(shed.join("foto-91f2ab00.png"), b"a picture").unwrap();
    std::fs::write(
        data.join("docs").join("mac0-0001.md"),
        "# Minuta del lunes\n\n![una foto](<attachments/foto-91f2ab00.png>)",
    )
    .unwrap();

    let out = tempfile::tempdir().unwrap();
    let taken = exported(data, "mac0-0001", out.path()).unwrap();

    assert_eq!(taken.files, 1);
    let folder = out.path().join("Minuta-del-lunes");
    assert_eq!(
        std::fs::read(folder.join("attachments/foto-91f2ab00.png")).unwrap(),
        b"a picture"
    );
    let said = std::fs::read_to_string(folder.join("Minuta-del-lunes.md")).unwrap();
    assert!(
        said.contains("attachments/foto-91f2ab00.png"),
        "the reference was rewritten when it did not need to be"
    );
}

#[test]
fn a_file_that_is_not_in_the_store_is_named_rather_than_dropped_in_silence() {
    let room = tempfile::tempdir().unwrap();
    let data = room.path();
    std::fs::create_dir_all(data.join("docs")).unwrap();
    let shed = data.join("attachments");
    std::fs::create_dir_all(&shed).unwrap();
    std::fs::write(shed.join("foto-91f2ab00.png"), b"a picture").unwrap();
    std::fs::write(
        data.join("docs").join("mac0-0001.md"),
        "# Minuta\n\n![una foto](<attachments/foto-91f2ab00.png>)\n\n![un video](<attachments/clip-da1d77da.mov>)",
    )
    .unwrap();

    let out = tempfile::tempdir().unwrap();
    let taken = exported(data, "mac0-0001", out.path()).unwrap();

    assert_eq!(taken.files, 1);
    assert_eq!(taken.left, ["attachments/clip-da1d77da.mov"]);
    assert!(
        !out.path()
            .join("Minuta/attachments/clip-da1d77da.mov")
            .exists(),
        "it left something where the file was not"
    );
}

#[test]
fn a_file_named_by_a_page_and_by_its_document_is_only_missed_once() {
    let room = tempfile::tempdir().unwrap();
    let data = room.path();
    std::fs::create_dir_all(data.join("docs")).unwrap();
    std::fs::write(
        data.join("docs").join("mac0-0001.md"),
        "# Libro\n\n![un video](<attachments/clip-da1d77da.mov>)",
    )
    .unwrap();
    std::fs::write(
        data.join("docs").join("mac0-0002.md"),
        "# Capitulo\n\n![el mismo video](<attachments/clip-da1d77da.mov>)",
    )
    .unwrap();

    let out = tempfile::tempdir().unwrap();
    let taken = with_pages(data, "mac0-0001", &["mac0-0002".into()], out.path(), None).unwrap();

    assert_eq!(taken.left, ["attachments/clip-da1d77da.mov"]);
}

#[test]
fn what_is_taken_out_is_named_after_the_document_and_not_after_its_file() {
    let room = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(room.path().join("docs")).unwrap();
    std::fs::write(
        room.path().join("docs").join("mac0-0002.md"),
        "# Cosas / raras: \\ y demas\n\ntexto",
    )
    .unwrap();
    let out = tempfile::tempdir().unwrap();

    exported(room.path(), "mac0-0002", out.path()).unwrap();

    let made: Vec<String> = std::fs::read_dir(out.path())
        .unwrap()
        .filter_map(|one| one.ok())
        .map(|one| one.file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(made.len(), 1, "{made:?}");
    assert!(!made[0].contains('/'), "{made:?}");
    assert!(!made[0].contains('\\'), "{made:?}");
    assert!(
        std::fs::read_dir(out.path().join(&made[0]))
            .unwrap()
            .any(|one| one.unwrap().file_name().to_string_lossy().ends_with(".md")),
        "{made:?}"
    );
}

#[test]
fn a_document_with_nothing_attached_still_comes_out_whole() {
    let room = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(room.path().join("docs")).unwrap();
    std::fs::write(
        room.path().join("docs").join("mac0-0003.md"),
        "# Sola\n\nnada mas",
    )
    .unwrap();
    let out = tempfile::tempdir().unwrap();

    assert_eq!(
        exported(room.path(), "mac0-0003", out.path())
            .unwrap()
            .files,
        0
    );
    assert!(!out.path().join("Sola").join("attachments").exists());
}

#[test]
fn only_what_the_editor_can_open_is_taken_in() {
    let room = tempfile::tempdir().unwrap();
    for named in [
        "notas.md",
        "notas.MARKDOWN",
        "notas.txt",
        "README",
        "LICENSE",
    ] {
        let at = room.path().join(named);
        std::fs::write(&at, b"# Hola").unwrap();
        assert_eq!(read_outside(&at).unwrap(), "# Hola", "{named}");
    }

    for named in [
        "archivo.zip",
        "foto.png",
        "guion.doc",
        "guion.docx",
        "notas.text",
    ] {
        let at = room.path().join(named);
        std::fs::write(&at, b"# Hola").unwrap();
        assert!(
            matches!(read_outside(&at), Err(Error::OutsideTheStore(_))),
            "{named} was taken in as a document"
        );
    }
}

#[test]
fn a_web_page_is_taken_in_by_its_own_reader_and_only_by_it() {
    let room = tempfile::tempdir().unwrap();
    for named in ["pagina.html", "pagina.HTM", "pagina.htm"] {
        let at = room.path().join(named);
        std::fs::write(&at, "<h1>Hola</h1>").unwrap();
        assert_eq!(
            read_web_page_outside(&at).unwrap(),
            "<h1>Hola</h1>",
            "{named}"
        );
        assert!(
            matches!(read_outside(&at), Err(Error::OutsideTheStore(_))),
            "{named} became an importable document"
        );
    }

    for named in ["notas.md", "programa.exe"] {
        let at = room.path().join(named);
        std::fs::write(&at, "# Hola").unwrap();
        assert!(
            matches!(read_web_page_outside(&at), Err(Error::OutsideTheStore(_))),
            "{named} was read as a web page"
        );
    }
}

#[test]
fn a_folder_named_like_a_web_page_is_refused_not_read() {
    let room = tempfile::tempdir().unwrap();
    let dir = room.path().join("sitio.html");
    std::fs::create_dir(&dir).unwrap();

    assert!(read_web_page_outside(&dir).is_err());
}

#[test]
fn a_web_page_weighs_up_to_what_a_word_file_may_and_not_past_it() {
    let room = tempfile::tempdir().unwrap();
    let edge = room.path().join("edge.html");
    std::fs::write(&edge, "z".repeat(crate::arriving::WORD_AT_MOST as usize)).unwrap();
    let big = room.path().join("big.html");
    std::fs::write(
        &big,
        "z".repeat(crate::arriving::WORD_AT_MOST as usize + 8192),
    )
    .unwrap();

    assert_eq!(
        read_web_page_outside(&edge).unwrap().len(),
        crate::arriving::WORD_AT_MOST as usize
    );
    assert!(matches!(
        read_web_page_outside(&big),
        Err(Error::DocumentTooBig { .. })
    ));
}

#[cfg(unix)]
#[test]
fn a_file_with_no_extension_is_judged_by_what_it_holds() {
    let room = tempfile::tempdir().unwrap();
    let plain = room.path().join("README");
    std::fs::write(&plain, b"# Hola\n\ntexto").unwrap();
    let binary = room.path().join("CACHEDB");
    std::fs::write(&binary, [0x89, 0x50, 0x4e, 0x47, 0xff, 0xfe]).unwrap();

    assert_eq!(read_outside(&plain).unwrap(), "# Hola\n\ntexto");
    assert!(
        read_outside(&binary).is_err(),
        "bytes that are not text were taken in as a document"
    );
}

#[cfg(unix)]
#[test]
fn a_symlink_to_a_real_file_is_read_like_any_other_file() {
    let room = tempfile::tempdir().unwrap();
    let real = room.path().join("real.md");
    std::fs::write(&real, "# contenido real").unwrap();
    let link = room.path().join("link.md");
    std::os::unix::fs::symlink(&real, &link).unwrap();

    assert_eq!(read_outside(&link).unwrap(), "# contenido real");
}

#[cfg(unix)]
#[test]
fn a_symlink_to_a_directory_is_refused_like_any_other_directory() {
    let room = tempfile::tempdir().unwrap();
    let target_dir = room.path().join("adir");
    std::fs::create_dir(&target_dir).unwrap();
    let link = room.path().join("link_to_dir.md");
    std::os::unix::fs::symlink(&target_dir, &link).unwrap();

    assert!(matches!(
        read_outside(&link),
        Err(Error::OutsideTheStore(_))
    ));
}

#[cfg(unix)]
#[test]
fn a_directory_given_as_a_document_is_refused_not_read() {
    let room = tempfile::tempdir().unwrap();
    let dir = room.path().join("adir");
    std::fs::create_dir(&dir).unwrap();

    assert!(matches!(read_outside(&dir), Err(Error::OutsideTheStore(_))));
}

#[test]
fn a_title_carries_the_icon_name_rather_than_the_tag_around_it() {
    let said = titled("# <span data-ico=\"star\">:star:</span> Plan de marzo");

    assert_eq!(said, ":star: Plan de marzo");
}

#[test]
fn an_excerpt_carries_the_icon_name_rather_than_the_tag_around_it() {
    let said =
        bare("Lanzamiento <span data-ico=\"rocket\" data-hue=\"blue\">:rocket:</span> del jueves");

    assert_eq!(said, "Lanzamiento :rocket: del jueves");
}

#[test]
fn a_line_that_only_looks_like_a_span_is_left_alone() {
    assert_eq!(bare("a < b and c > d"), "a < b and c > d");
    assert_eq!(bare("<https://example.com>"), "<https://example.com>");
}

#[test]
fn an_unclosed_icon_span_still_gives_back_what_it_wrapped() {
    assert_eq!(bare("antes <span data-ico=\"star\">:star:"), "antes :star:");
    assert_eq!(
        bare("antes <span data-ico=\"star\""),
        "antes <span data-ico=\"star\""
    );
}

#[test]
fn a_document_taken_out_names_its_files_where_they_land_beside_it() {
    let room = tempfile::tempdir().unwrap();
    let data = room.path();
    std::fs::create_dir_all(data.join("docs")).unwrap();
    let shed = data.join("attachments");
    std::fs::create_dir_all(&shed).unwrap();
    std::fs::write(shed.join("foto-91f2ab00.png"), b"a picture").unwrap();
    std::fs::write(
        data.join("docs").join("mac0-0001.md"),
        "# Minuta\n\n![una foto](foto-91f2ab00.png) y ==ojo=={green}",
    )
    .unwrap();

    let out = tempfile::tempdir().unwrap();
    exported(data, "mac0-0001", out.path()).unwrap();

    let said = std::fs::read_to_string(out.path().join("Minuta").join("Minuta.md")).unwrap();
    assert_eq!(
        said,
        "# Minuta\n\n![una foto](attachments/foto-91f2ab00.png) y <mark data-pen=\"green\">ojo</mark>"
    );
}

#[test]
fn a_file_named_by_reference_or_by_html_is_taken_out_and_named_where_it_lands() {
    let room = tempfile::tempdir().unwrap();
    let data = room.path();
    std::fs::create_dir_all(data.join("docs")).unwrap();
    let shed = data.join("attachments");
    std::fs::create_dir_all(&shed).unwrap();
    std::fs::write(shed.join("foto-91f2ab00.png"), b"a picture").unwrap();
    std::fs::write(shed.join("plano-91f2ab01.png"), b"a plan").unwrap();
    std::fs::write(
        data.join("docs").join("mac0-0001.md"),
        "# Minuta\n\n![una foto][1]\n\n<img src='plano-91f2ab01.png'>\n\n[1]: foto-91f2ab00.png\n",
    )
    .unwrap();

    let out = tempfile::tempdir().unwrap();
    exported(data, "mac0-0001", out.path()).unwrap();

    let folder = out.path().join("Minuta");
    let said = std::fs::read_to_string(folder.join("Minuta.md")).unwrap();
    assert!(
        said.contains("[1]: attachments/foto-91f2ab00.png"),
        "{said}"
    );
    assert!(
        said.contains("src='attachments/plano-91f2ab01.png'"),
        "{said}"
    );
    assert!(folder.join("attachments/foto-91f2ab00.png").is_file());
    assert!(folder.join("attachments/plano-91f2ab01.png").is_file());
}

#[test]
fn a_task_document_is_found_by_its_words_and_never_by_the_line_naming_its_task() {
    let terms = |said: &str| vec![crate::text::folded(said)];
    let body = "---\ntask: \"01M563T6T541A3Q2PP5YQW5XK1\"\n---\nRemember the task deadline\nTask: 01ARZ3NDEKTSV4RRFFQ69G5FAV\n";
    assert_eq!(
        super::line_saying(body, &terms("task")).as_deref(),
        Some("Remember the task deadline")
    );
    assert_eq!(
        super::line_saying(body, &terms("01arz3ndek")).as_deref(),
        Some("Task: 01ARZ3NDEKTSV4RRFFQ69G5FAV")
    );
    assert_eq!(super::line_saying(body, &terms("01m563t6t5")), None);
}

#[test]
fn the_window_writes_over_only_the_body_it_typed_on() {
    let room = root();
    write(
        room.path(),
        "mac0-0001",
        "# Acta\n\nlo que leyo la ventana\n",
    )
    .unwrap();
    let seen = print_of_text("# Acta\n\nlo que leyo la ventana");
    write(
        room.path(),
        "mac0-0001",
        "# Acta\n\nlo que escribio un agente\n",
    )
    .unwrap();

    assert!(
        !write_over(
            room.path(),
            &crate::history::Writer::now(room.path(), None),
            "mac0-0001",
            "# Acta\n\nlo de la ventana\n",
            &seen
        )
        .unwrap()
    );
    assert_eq!(
        read(room.path(), "mac0-0001").unwrap(),
        "# Acta\n\nlo que escribio un agente\n"
    );

    let now = print_of_text("# Acta\n\nlo que escribio un agente\n");
    assert!(
        write_over(
            room.path(),
            &crate::history::Writer::now(room.path(), None),
            "mac0-0001",
            "# Acta\n\nlo de la ventana\n",
            &now
        )
        .unwrap()
    );
    assert_eq!(
        read(room.path(), "mac0-0001").unwrap(),
        "# Acta\n\nlo de la ventana\n"
    );
}

#[test]
fn the_window_writes_back_a_body_gone_from_the_disk() {
    let room = root();
    let seen = print_of_text("# Acta\n\nlo que leyo la ventana\n");

    assert!(
        write_over(
            room.path(),
            &crate::history::Writer::now(room.path(), None),
            "mac0-0001",
            "# Acta\n\nlo de la ventana\n",
            &seen
        )
        .unwrap()
    );
    assert_eq!(
        read(room.path(), "mac0-0001").unwrap(),
        "# Acta\n\nlo de la ventana\n"
    );
}

#[test]
fn a_body_rewritten_for_good_leaves_no_step_back() {
    let room = root();
    let data = tempfile::tempdir().unwrap();
    write(
        room.path(),
        "mac0-0001",
        "# Acta\n\n![](foto-a42d4603.png)\n",
    )
    .unwrap();
    let print = print_of(&resolve(room.path(), "mac0-0001").unwrap())
        .unwrap()
        .unwrap();

    let made = rewrite_for_good(
        room.path(),
        &crate::history::Writer::now(data.path(), None),
        "mac0-0001",
        "# Acta\n\n![](playa-a42d4603.png)\n",
        &print,
    )
    .unwrap();

    assert!(matches!(made, Rewrite::Made { .. }));
    assert!(
        crate::history::back(data.path(), "mac0-0001")
            .map(|one| one.body)
            .is_none()
    );
    assert!(
        matches!(
            rewrite_for_good(
                room.path(),
                &crate::history::Writer::now(data.path(), None),
                "mac0-0001",
                "# Otra\n",
                &print
            )
            .unwrap(),
            Rewrite::Moved
        ),
        "a print read before the write no longer matches"
    );
}

#[test]
fn lines_are_fenced_only_when_every_one_is_code_inside_one_block() {
    let body = "# Uno\n\n```mermaid\nA --> B\nB --> C\n```\n\ntexto\n\n> ```\n> citado\n> ```";
    assert!(fenced_between(body, 4, 5), "the two lines of the diagram");
    assert!(fenced_between(body, 4, 4));
    assert!(!fenced_between(body, 3, 4), "the opening mark is not code");
    assert!(!fenced_between(body, 5, 6), "nor is the closing one");
    assert!(!fenced_between(body, 8, 8), "prose after the block");
    assert!(
        fenced_between(body, 11, 11),
        "a fence inside a quote is a fence"
    );
    assert!(!fenced_between(body, 5, 4));
    assert!(!fenced_between(body, 0, 1));
    assert!(!fenced_between(body, 12, 99));
}

#[test]
fn a_line_written_with_separate_accents_is_still_cut_around_the_match() {
    let room = root();
    let before = "cafe\u{301} ".repeat(80);
    write(
        room.path(),
        "mac0-0011",
        &format!("# Notas\n\n{before}aguja final{}\n", " cola".repeat(10)),
    )
    .unwrap();

    let found = Corpus::default().searching(room.path(), "aguja", 40, |_| true);

    assert!(found[0].line.contains("aguja final"), "{}", found[0].line);
}

#[test]
fn a_blank_heading_is_no_title_and_the_next_line_names_the_document() {
    for body in [" ", "# ", "#  \n", "# \u{3164}", "\u{200b}"] {
        assert_eq!(titled(body), "", "{body:?}");
    }
    assert_eq!(titled("# \n\nTexto"), "Texto");
}

#[test]
fn a_blank_title_in_the_front_matter_falls_back_to_the_body() {
    assert_eq!(titled("---\ntitle: \"\u{3164}\"\n---\n# Real\n"), "Real");
    assert_eq!(titled("---\ntitle: \"  \"\n---\n# Real\n"), "Real");
    assert_eq!(titled("---\ntitle: Dicho\n---\n# Real\n"), "Dicho");
}

fn taken_by_someone_else(room: &Path, leaf: &str) -> std::fs::File {
    let file = std::fs::OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(false)
        .open(room.join(leaf))
        .unwrap();
    file.try_lock().unwrap();
    file
}

#[test]
fn a_lock_taken_by_another_gives_up_near_the_wait_by_the_clock() {
    let room = root();
    let _theirs = taken_by_someone_else(room.path(), ".lock");

    let start = Instant::now();
    let got = hold_named(room.path(), ".lock", 150);
    let waited = start.elapsed();

    assert!(got.is_none());
    assert!(waited >= Duration::from_millis(150), "{waited:?}");
    assert!(waited < LOCK_WAIT / 2, "{waited:?}");
}

#[test]
fn a_wait_already_over_tries_the_lock_once_and_does_not_wait() {
    let room = root();
    let past = Instant::now();

    let free = hold_by(room.path(), past);
    assert!(
        free.is_some(),
        "a free lock is taken even with no time left"
    );
    drop(free);

    let _theirs = taken_by_someone_else(room.path(), ".lock");
    let start = Instant::now();
    let busy = hold_by(room.path(), past);
    assert!(busy.is_none());
    assert!(start.elapsed() < LOCK_WAIT / 2);
}

#[test]
fn the_turn_is_let_go_when_the_wait_runs_out() {
    let room = root();
    let theirs = taken_by_someone_else(room.path(), ".lock");

    assert!(hold_named(room.path(), ".lock", 50).is_none());
    theirs.unlock().unwrap();

    let start = Instant::now();
    assert!(hold_named(room.path(), ".lock", 2_000).is_some());
    assert!(start.elapsed() < LOCK_WAIT / 2);
}

#[test]
fn only_the_locks_and_their_turns_are_locks() {
    for leaf in [
        ".lock",
        "attachments.lock",
        "bin.lock",
        ".lock.turn",
        "attachments.lock.turn",
        "bin.lock.turn",
    ] {
        assert!(a_lock(leaf), "{leaf}");
    }
    for leaf in [
        "mac0-0001.md",
        ".turn",
        "lock",
        "other.lock",
        "other.lock.turn",
        ".lock.turn.md",
        ".lock.turns",
        "",
    ] {
        assert!(!a_lock(leaf), "{leaf}");
    }
}

#[test]
fn writing_with_the_lock_already_in_hand_does_not_wait_for_it() {
    let room = root();
    let by = crate::history::Writer::now(room.path(), None);
    write(room.path(), "mac0-0001", "# Acta\n\nuno\n").unwrap();
    let held = hold(room.path()).unwrap();

    let start = Instant::now();
    write_by(&held, &by, "mac0-0001", "# Acta\n\ndos\n").unwrap();
    let kept = write_over(
        &held,
        &by,
        "mac0-0001",
        "# Acta\n\ntres\n",
        &print_of_text("# Acta\n\ndos\n"),
    )
    .unwrap();

    assert!(start.elapsed() < LOCK_WAIT / 2);
    assert!(kept);
    assert_eq!(read(room.path(), "mac0-0001").unwrap(), "# Acta\n\ntres\n");
}

#[test]
fn writing_over_with_the_lock_in_hand_refuses_a_body_that_moved_as_write_over_does() {
    let room = root();
    let by = crate::history::Writer::now(room.path(), None);
    write(room.path(), "mac0-0001", "# Acta\n\nuno\n").unwrap();
    let held = hold(room.path()).unwrap();

    let kept = write_over(
        &held,
        &by,
        "mac0-0001",
        "# Acta\n\nventana\n",
        &print_of_text("# Acta\n\notro\n"),
    )
    .unwrap();

    assert!(!kept);
    assert_eq!(read(room.path(), "mac0-0001").unwrap(), "# Acta\n\nuno\n");
    drop(held);
    let same = write_over(
        room.path(),
        &by,
        "mac0-0001",
        "# Acta\n\nventana\n",
        &print_of_text("# Acta\n\notro\n"),
    )
    .unwrap();
    assert!(!same);
}

#[test]
fn writing_over_with_the_lock_in_hand_writes_back_a_body_gone_from_the_disk() {
    let room = root();
    let by = crate::history::Writer::now(room.path(), None);
    let held = hold(room.path()).unwrap();

    let kept = write_over(
        &held,
        &by,
        "mac0-0009",
        "# Nueva\n\nviene de la ventana\n",
        &print_of_text("# Vieja\n"),
    )
    .unwrap();

    assert!(kept);
    assert_eq!(
        read(room.path(), "mac0-0009").unwrap(),
        "# Nueva\n\nviene de la ventana\n"
    );
}

#[test]
fn a_writer_waiting_for_the_lock_holds_the_turn_so_nobody_cuts_in_front_of_it() {
    let room = root();
    let theirs = taken_by_someone_else(room.path(), ".lock");

    std::thread::scope(|scope| {
        let waiting = scope.spawn(|| hold(room.path()));

        let turn = std::fs::OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(false)
            .open(room.path().join(".lock.turn"))
            .unwrap();
        let looked_until = Instant::now() + LOCK_WAIT / 2;
        let marked = loop {
            if turn.try_lock().is_err() {
                break true;
            }
            turn.unlock().unwrap();
            if Instant::now() >= looked_until {
                break false;
            }
            std::thread::sleep(Duration::from_millis(5));
        };
        assert!(marked, "nothing marks the one waiting as next");
        assert!(hold_by(room.path(), Instant::now()).is_none());

        theirs.unlock().unwrap();
        assert!(waiting.join().unwrap().is_some());
    });

    assert!(hold_by(room.path(), Instant::now()).is_some());
}

fn quickly_in_hand<T>(room: &Path, work: impl FnOnce(&Alone) -> T) -> T {
    let held = hold(room).unwrap();
    let start = Instant::now();
    let out = work(&held);
    assert!(
        start.elapsed() < LOCK_WAIT / 2,
        "waited {:?} for a lock it already had",
        start.elapsed()
    );
    assert!(
        hold_by(room, Instant::now()).is_none(),
        "the writer let go of a lock that was not its to release"
    );
    out
}

fn after_the_path_the_lock_is_free(room: &Path) {
    let again = hold_by(room, Instant::now());
    assert!(again.is_some(), "the path left the lock taken");
}

#[test]
fn write_by_with_the_lock_in_hand_writes_at_once_and_keeps_the_lock() {
    let room = root();
    let by = crate::history::Writer::now(room.path(), None);
    write(room.path(), "mac0-0001", "# Acta\n\nuno\n").unwrap();

    quickly_in_hand(room.path(), |alone| {
        write_by(alone, &by, "mac0-0001", "# Acta\n\ndos\n").unwrap()
    });

    assert_eq!(read(room.path(), "mac0-0001").unwrap(), "# Acta\n\ndos\n");
    write_by(room.path(), &by, "mac0-0001", "# Acta\n\ntres\n").unwrap();
    assert_eq!(read(room.path(), "mac0-0001").unwrap(), "# Acta\n\ntres\n");
    after_the_path_the_lock_is_free(room.path());
}

#[test]
fn write_over_with_the_lock_in_hand_writes_at_once_and_keeps_the_lock() {
    let room = root();
    let by = crate::history::Writer::now(room.path(), None);
    write(room.path(), "mac0-0001", "# Acta\n\nuno\n").unwrap();

    let kept = quickly_in_hand(room.path(), |alone| {
        write_over(
            alone,
            &by,
            "mac0-0001",
            "# Acta\n\ndos\n",
            &print_of_text("# Acta\n\nuno\n"),
        )
        .unwrap()
    });

    assert!(kept);
    assert_eq!(read(room.path(), "mac0-0001").unwrap(), "# Acta\n\ndos\n");
    let again = write_over(
        room.path(),
        &by,
        "mac0-0001",
        "# Acta\n\ntres\n",
        &print_of_text("# Acta\n\ndos\n"),
    )
    .unwrap();
    assert!(again);
    after_the_path_the_lock_is_free(room.path());
}

#[test]
fn rewrite_with_the_lock_in_hand_rewrites_at_once_and_keeps_the_lock() {
    let room = root();
    let by = crate::history::Writer::now(room.path(), None);
    write(room.path(), "mac0-0001", "# Acta\n\nuno\n").unwrap();

    let made = quickly_in_hand(room.path(), |alone| {
        rewrite(
            alone,
            &by,
            "mac0-0001",
            "# Acta\n\ndos\n",
            &print_of_text("# Acta\n\nuno\n"),
        )
        .unwrap()
    });

    assert_ne!(made, Rewrite::Moved);
    assert_eq!(read(room.path(), "mac0-0001").unwrap(), "# Acta\n\ndos\n");
    let again = rewrite(
        room.path(),
        &by,
        "mac0-0001",
        "# Acta\n\ntres\n",
        &print_of_text("# Acta\n\ndos\n"),
    )
    .unwrap();
    assert_ne!(again, Rewrite::Moved);
    after_the_path_the_lock_is_free(room.path());
}

#[test]
fn append_with_the_lock_in_hand_appends_at_once_and_keeps_the_lock() {
    let room = root();
    let by = crate::history::Writer::now(room.path(), None);
    write(room.path(), "mac0-0001", "# Acta\n\nuno\n").unwrap();

    quickly_in_hand(room.path(), |alone| {
        append(alone, &by, "mac0-0001", "dos\n").unwrap()
    });

    assert!(
        read(room.path(), "mac0-0001")
            .unwrap()
            .contains("uno\n\ndos")
    );
    append(room.path(), &by, "mac0-0001", "tres\n").unwrap();
    assert!(read(room.path(), "mac0-0001").unwrap().contains("tres"));
    after_the_path_the_lock_is_free(room.path());
}

#[test]
fn amend_and_amend_unkept_with_the_lock_in_hand_write_at_once_and_keep_the_lock() {
    let room = root();
    let by = crate::history::Writer::now(room.path(), None);
    write(room.path(), "mac0-0001", "# Acta\n\nuno\n").unwrap();

    let first = quickly_in_hand(room.path(), |alone| {
        amend(alone, &by, "mac0-0001", |was| Some(format!("{was}dos\n"))).unwrap()
    });
    let second = quickly_in_hand(room.path(), |alone| {
        amend_unkept(alone, &by, "mac0-0001", |was| Some(format!("{was}tres\n"))).unwrap()
    });

    assert!(first.is_some() && second.is_some());
    assert_eq!(
        read(room.path(), "mac0-0001").unwrap(),
        "# Acta\n\nuno\ndos\ntres\n"
    );
    amend(room.path(), &by, "mac0-0001", |was| {
        Some(format!("{was}cuatro\n"))
    })
    .unwrap();
    amend_unkept(room.path(), &by, "mac0-0001", |was| {
        Some(format!("{was}cinco\n"))
    })
    .unwrap();
    assert!(read(room.path(), "mac0-0001").unwrap().ends_with("cinco\n"));
    after_the_path_the_lock_is_free(room.path());
}

const BOOK: &str = "# Libro\n\n![Vieja](tisty:doc/mac0-0011)\n";

#[test]
fn relabel_page_with_the_lock_in_hand_renames_at_once_and_keeps_the_lock() {
    let room = root();
    let by = crate::history::Writer::now(room.path(), None);
    write(room.path(), "mac0-0010", BOOK).unwrap();

    let whole = quickly_in_hand(room.path(), |alone| {
        relabel_page(alone, &by, "mac0-0010", "mac0-0011", "Nueva").unwrap()
    });

    assert!(whole.is_some());
    assert!(
        read(room.path(), "mac0-0010")
            .unwrap()
            .contains("![Nueva](tisty:doc/mac0-0011)")
    );
    let back = relabel_page(room.path(), &by, "mac0-0010", "mac0-0011", "Vieja").unwrap();
    assert!(back.is_some());
    after_the_path_the_lock_is_free(room.path());
}

#[test]
fn name_at_end_with_the_lock_in_hand_names_at_once_and_keeps_the_lock() {
    let room = root();
    let by = crate::history::Writer::now(room.path(), None);
    write(room.path(), "mac0-0010", "# Libro\n").unwrap();
    write(room.path(), "mac0-0011", "# Pagina uno\n").unwrap();
    write(room.path(), "mac0-0012", "# Pagina dos\n").unwrap();

    let first = quickly_in_hand(room.path(), |alone| {
        name_at_end(alone, &by, "mac0-0010", &["mac0-0011"]).unwrap()
    });

    assert!(matches!(first, Naming::Wrote { .. }));
    assert!(
        read(room.path(), "mac0-0010")
            .unwrap()
            .contains("![Pagina uno](tisty:doc/mac0-0011)")
    );
    let second = name_at_end(room.path(), &by, "mac0-0010", &["mac0-0012"]).unwrap();
    assert!(matches!(second, Naming::Wrote { .. }));
    after_the_path_the_lock_is_free(room.path());
}

#[test]
fn a_writer_given_a_path_still_waits_for_the_lock_and_gives_up_after_it() {
    let room = root();
    let by = crate::history::Writer::now(room.path(), None);
    write(room.path(), "mac0-0001", "# Acta\n\nuno\n").unwrap();
    let theirs = taken_by_someone_else(room.path(), ".lock");

    let start = Instant::now();
    let refused = write_by(room.path(), &by, "mac0-0001", "# Acta\n\ndos\n");

    assert!(refused.is_err());
    assert!(start.elapsed() >= LOCK_WAIT / 2, "{:?}", start.elapsed());
    assert_eq!(read(room.path(), "mac0-0001").unwrap(), "# Acta\n\nuno\n");
    theirs.unlock().unwrap();
    write_by(room.path(), &by, "mac0-0001", "# Acta\n\ndos\n").unwrap();
}

#[test]
fn a_title_finds_its_headings_whatever_its_case_and_leading_hashes_and_never_inside_a_fence() {
    let body = "# Uno\n## Notas\n```\n## Fenced\n```\n## otro\n## NOTAS\n## #rust\n";

    assert_eq!(super::sections_titled(body, "notas"), vec![1, 3]);
    assert_eq!(super::sections_titled(body, "## Notas"), vec![1, 3]);
    assert_eq!(super::sections_titled(body, "  ## Otro "), vec![2]);
    assert_eq!(super::sections_titled(body, "#rust"), vec![4]);
    assert_eq!(super::sections_titled(body, "## #rust"), vec![4]);
    assert_eq!(super::sections_titled(body, " "), Vec::<usize>::new());
    assert_eq!(super::sections_titled(body, "Fenced"), Vec::<usize>::new());
    assert_eq!(super::sections_titled(body, "Nope"), Vec::<usize>::new());
}

#[test]
fn a_line_of_only_tags_does_not_title_a_document_that_has_words() {
    assert_eq!(titled("#aa #bb\n\n# Título"), "Título");
    assert_eq!(titled("#aa #bb\n# Título\nTexto"), "Título");
}

#[test]
fn a_document_of_only_tags_is_titled_by_them() {
    assert_eq!(titled("#Título"), "Título");
}

#[test]
fn the_tags_closing_a_title_stay_in_its_name_when_it_is_read() {
    assert_eq!(titled("# T #xy"), "T #xy");
}

#[test]
fn trailing_tags_on_the_title_move_to_their_own_line_under_it() {
    assert_eq!(
        super::tags_on_their_line("# T #xy\nTexto").as_deref(),
        Some("# T\n\n#xy\n\nTexto")
    );
    assert_eq!(
        super::tags_on_their_line("# T #xy #zw\n\nTexto").as_deref(),
        Some("# T\n\n#xy #zw\n\nTexto")
    );
    assert_eq!(
        super::tags_on_their_line("# T #xy").as_deref(),
        Some("# T\n\n#xy")
    );
}

#[test]
fn a_first_line_of_only_tags_moves_under_the_next_line_with_words() {
    assert_eq!(
        super::tags_on_their_line("#aa #bb\n# Título\nTexto").as_deref(),
        Some("# Título\n\n#aa #bb\n\nTexto")
    );
    assert_eq!(
        super::tags_on_their_line("#aa #bb\n\n# Título\n\nTexto").as_deref(),
        Some("# Título\n\n#aa #bb\n\nTexto")
    );
}

#[test]
fn tags_that_have_no_title_to_go_under_stay_where_they_are() {
    assert_eq!(super::tags_on_their_line("# T\n\nTexto #xy"), None);
    assert_eq!(super::tags_on_their_line("# T\n\n#xy\n\nTexto"), None);
    assert_eq!(super::tags_on_their_line("#aa #bb"), None);
    assert_eq!(super::tags_on_their_line("#aa #bb\n\n#cc"), None);
    assert_eq!(super::tags_on_their_line("```\n# T #xy\n```"), None);
    assert_eq!(super::tags_on_their_line(""), None);
}

#[test]
fn moving_tags_keeps_the_last_newline_and_the_front_matter_first() {
    assert_eq!(
        super::tags_on_their_line("# T #xy\nTexto\n").as_deref(),
        Some("# T\n\n#xy\n\nTexto\n")
    );
    assert_eq!(
        super::tags_on_their_line("# T #xy\nTexto").as_deref(),
        Some("# T\n\n#xy\n\nTexto")
    );
    let moved = super::tags_on_their_line("---\ntitulo: a\n---\n# T #xy\nTexto\n").unwrap();
    assert!(moved.starts_with("---\ntitulo: a\n---\n"), "{moved:?}");
    assert!(moved.ends_with("# T\n\n#xy\n\nTexto\n"), "{moved:?}");
}

#[test]
fn unknown_icons_are_listed_once_each_in_order() {
    assert_eq!(
        unknown_icons("::dgo:: and ::dog:: and ::dgo::"),
        vec!["dgo"]
    );
    assert_eq!(unknown_icons("::zzz:: ::dgo::"), vec!["zzz", "dgo"]);
}

#[test]
fn an_unknown_icon_in_code_is_not_listed() {
    assert!(unknown_icons("`::dgo::`").is_empty());
    assert!(unknown_icons("```\n::dgo::\n```\n").is_empty());
    assert!(unknown_icons("<!-- ::dgo:: -->").is_empty());
}

fn cjk_papers() -> tempfile::TempDir {
    let room = root();
    for (id, body) in [
        (
            "mac0-0101",
            "# 회의록\n\nTISTY 서버 설정은 다음 주에 정리합니다.\n",
        ),
        (
            "mac0-0102",
            "# 買い物リスト\n\n牛乳とパンを買う。API キーも更新。\n",
        ),
        (
            "mac0-0103",
            "# 项目计划\n\n下周完成数据库迁移和 Tisty 测试。\n",
        ),
        ("mac0-0104", "# Notes\n\nハンバーガーの店は駅の前。\n"),
    ] {
        write(room.path(), id, body).unwrap();
    }
    room
}

fn cjk_ids(room: &tempfile::TempDir, asked: &str) -> Vec<String> {
    let mut ids: Vec<String> = Corpus::default()
        .searching(room.path(), asked, 40, |_| true)
        .into_iter()
        .map(|one| one.id)
        .collect();
    ids.sort();
    ids
}

#[test]
fn cjk_documents_are_found_by_korean_japanese_and_chinese_words_in_title_and_body() {
    let room = cjk_papers();

    for (asked, id) in [
        ("회의록", "mac0-0101"),
        ("서버", "mac0-0101"),
        ("買い物", "mac0-0102"),
        ("牛乳", "mac0-0102"),
        ("项目", "mac0-0103"),
        ("数据库", "mac0-0103"),
        ("ハンバーガー", "mac0-0104"),
    ] {
        assert_eq!(cjk_ids(&room, asked), vec![id.to_string()], "{asked}");
    }
}

#[test]
fn cjk_mixed_with_latin_capitals_is_found_whichever_case_was_typed() {
    let room = cjk_papers();

    for asked in ["tisty 서버", "TISTY 설정", "Tisty 정리"] {
        assert_eq!(
            cjk_ids(&room, asked),
            vec!["mac0-0101".to_string()],
            "{asked}"
        );
    }
    assert_eq!(cjk_ids(&room, "api キー"), vec!["mac0-0102".to_string()]);
    assert_eq!(
        cjk_ids(&room, "tisty"),
        vec!["mac0-0101".to_string(), "mac0-0103".to_string()]
    );
}

#[test]
fn cjk_quoted_phrase_keeps_its_order() {
    let room = cjk_papers();

    assert_eq!(
        cjk_ids(&room, "\"서버 설정\""),
        vec!["mac0-0101".to_string()]
    );
    assert!(cjk_ids(&room, "\"설정 서버\"").is_empty());
}

#[test]
fn cjk_kana_with_dakuten_is_told_from_the_plain_one() {
    let room = cjk_papers();

    assert_eq!(cjk_ids(&room, "パン"), vec!["mac0-0102".to_string()]);
    assert_eq!(cjk_ids(&room, "ハン"), vec!["mac0-0104".to_string()]);
}

#[test]
fn cjk_line_shown_is_the_body_line_that_holds_the_words() {
    let room = cjk_papers();

    let found = Corpus::default().searching(room.path(), "TISTY 설정", 40, |_| true);

    assert_eq!(found[0].line, "TISTY 서버 설정은 다음 주에 정리합니다.");
}

#[test]
fn cjk_long_line_is_cut_around_the_word_and_never_splits_a_syllable() {
    let room = root();
    let before = "가나다라 ".repeat(80);
    let after = " 마바사".repeat(80);
    write(
        room.path(),
        "mac0-0105",
        &format!("# 긴 줄\n\n{before}바늘을 찾았다{after}\n"),
    )
    .unwrap();

    let found = Corpus::default().searching(room.path(), "바늘", 40, |_| true);

    assert_eq!(found.len(), 1);
    let line = cut_around(
        found[0].line.clone(),
        &crate::text::terms("바늘"),
        SAID_AT_MOST,
    );
    assert!(line.contains("바늘을 찾았다"), "{line}");
    assert!(line.starts_with('…') && line.ends_with('…'), "{line}");
    assert_eq!(line.chars().count(), SAID_AT_MOST);
}

fn width_papers() -> tempfile::TempDir {
    let room = root();
    for (id, body) in [
        ("mac0-0201", "# Width\n\nＡＰＩ ｶﾞ ① 한국어 café\n"),
        ("mac0-0202", "# Kana\n\nガ ハン\n"),
    ] {
        write(room.path(), id, body).unwrap();
    }
    room
}

#[test]
fn width_forms_fold_for_documents_but_circled_digits_and_voiced_kana_stay_apart() {
    let room = width_papers();

    for (asked, ids) in [
        ("api", vec!["mac0-0201"]),
        ("1", vec![]),
        ("カ", vec![]),
        ("パン", vec![]),
        ("ハ", vec!["mac0-0202"]),
        ("하", vec!["mac0-0201"]),
        ("cafe", vec!["mac0-0201"]),
    ] {
        assert_eq!(cjk_ids(&room, asked), ids, "{asked}");
    }
}

#[test]
fn what_is_told_of_one_document_is_what_the_whole_listing_tells_of_it() {
    let tmp = tempfile::tempdir().unwrap();
    super::write(tmp.path(), "dev0-0001", "# Uno\n").unwrap();
    super::write(tmp.path(), "dev0-0002", "# Dos\n\nmas texto\n").unwrap();

    let all = super::told_bodies(tmp.path());

    assert_eq!(all.len(), 2);
    for (id, told) in &all {
        assert_eq!(super::told_of(tmp.path(), id).as_ref(), Some(told));
    }
    super::write(tmp.path(), "dev0-0001", "# Uno\n\ncambio\n").unwrap();
    assert_eq!(
        super::told_of(tmp.path(), "dev0-0001"),
        super::told_bodies(tmp.path()).remove("dev0-0001")
    );
}

#[test]
fn a_document_that_is_not_there_tells_nothing() {
    let tmp = tempfile::tempdir().unwrap();
    super::write(tmp.path(), "dev0-0001", "# Uno\n").unwrap();

    assert_eq!(super::told_of(tmp.path(), "dev0-9999"), None);
}
