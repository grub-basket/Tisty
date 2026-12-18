use super::*;

fn doc(paper: Paper) -> DocCard {
    DocCard {
        file: "f2".into(),
        words: "Huerta".into(),
        paper,
        blurb: "Tomates · riego".into(),
        more: false,
    }
}

fn open_task(steps: Vec<Step>) -> Task {
    Task {
        title: "Llevar a Rina al veterinario".into(),
        standing: Standing::Open,
        list: Some("Casa".into()),
        date: None,
        deadline: None,
        closed: None,
        steps,
        parts: None,
    }
}

fn cited(task: Option<Task>, acting: bool) -> String {
    let card = TaskCard {
        id: "01JC".into(),
        words: "Rina & co".into(),
        task,
        acting,
    };
    task_card(&card, words("es"))
}

#[test]
fn a_document_card_opens_its_document_and_says_what_it_holds() {
    let drawn = doc_card(
        &doc(Paper::Doc {
            title: "Huerta".into(),
        }),
        words("en"),
    );
    assert!(drawn.starts_with(
        r#"<span class="doc-card is-doc" contenteditable="false" tabindex="0" role="link" data-doc="f2"><span class="card-tile"><svg class="glyph""#
    ));
    assert!(drawn.contains(
        r#"<span class="card-name">Huerta</span><span class="card-blurb">Tomates · riego</span>"#
    ));
    assert!(drawn.ends_with(
        r#"<span class="card-meta"><span class="kind">Document</span><span class="card-go">›</span></span></span>"#
    ));
}

#[test]
fn a_page_card_says_where_it_stands_among_the_pages() {
    let drawn = doc_card(
        &doc(Paper::Page {
            title: "Riego".into(),
            at: 2,
            of: 5,
        }),
        words("es"),
    );
    assert!(drawn.contains(r#"class="doc-card is-page""#));
    assert!(drawn.contains(BOOK));
    assert!(drawn.contains(r#"<span class="chip">Página 2 de 5</span>"#));
}

#[test]
fn an_archived_card_still_opens_and_says_so() {
    let drawn = doc_card(
        &doc(Paper::Away {
            title: "Huerta".into(),
        }),
        words("es"),
    );
    assert!(drawn.contains(r#"data-doc="f2""#));
    assert!(drawn.contains(ARCHIVE));
    assert!(drawn.contains(r#"<span class="chip away">Archivado</span>"#));
}

#[test]
fn a_card_to_its_own_document_and_a_gone_one_open_nothing() {
    let itself = doc_card(&doc(Paper::Itself { title: " ".into() }), words("en"));
    assert!(itself.starts_with(r#"<span class="doc-card is-self" contenteditable="false"><span"#));
    assert!(itself.contains(r#"<span class="card-name">Untitled</span><span class="card-blurb">This very document</span>"#));
    assert!(!itself.contains("card-go"));
    let gone = doc_card(&doc(Paper::Gone), words("es"));
    assert!(gone.starts_with(r#"<span class="doc-card is-gone" contenteditable="false"><span"#));
    assert!(gone.contains(r#"<span class="card-name">Huerta</span><span class="card-blurb">Ese documento no está en esta máquina</span>"#));
    assert!(gone.contains(r#"<span class="chip gone">Ya no está</span>"#));
}

#[test]
fn a_page_being_written_gives_each_card_its_more_button() {
    let card = DocCard {
        more: true,
        ..doc(Paper::Doc {
            title: "<Huerta>".into(),
        })
    };
    let drawn = doc_card(&card, words("es"));
    assert!(drawn.contains(r#"<span class="card-name">&lt;Huerta&gt;</span>"#));
    assert!(drawn.contains(
        r#"<button type="button" class="card-more" data-asked="more" data-target="tisty:doc/f2" aria-label="Más sobre esta tarjeta" title="Más sobre esta tarjeta">⋯</button><span class="card-go">›</span>"#
    ));
}

#[test]
fn an_open_task_card_names_its_list_and_leaves_its_days_to_the_window() {
    let task = Task {
        date: Some(When {
            at: "2026-11-20T00:00:00".into(),
            timed: false,
        }),
        deadline: Some(When {
            at: "2026-11-21T18:30:00".into(),
            timed: true,
        }),
        ..open_task(Vec::new())
    };
    let drawn = cited(Some(task), false);
    assert!(drawn.starts_with(
        r#"<span class="doc-card is-task is-open" contenteditable="false" tabindex="0" role="link" data-task="01JC">"#
    ));
    assert!(drawn.contains(
        r#"<span class="card-blurb">Casa · <time datetime="2026-11-20T00:00:00" data-say="when"></time> · vence <time datetime="2026-11-21T18:30:00" data-say="when" data-timed></time></span>"#
    ));
    assert!(drawn.contains(r#"<span class="card-meta"><span class="kind">Tarea</span><span class="card-go">›</span></span>"#));
    assert!(!drawn.contains("button"));
}

#[test]
fn a_window_that_can_mark_the_task_gets_its_circle_and_step_boxes() {
    let steps = vec![
        Step {
            id: "s1".into(),
            text: "Pedir **hora**".into(),
            done: true,
            said: false,
        },
        Step {
            id: "s2".into(),
            text: "Llevar la cartilla".into(),
            done: false,
            said: false,
        },
    ];
    let drawn = cited(Some(open_task(steps)), true);
    assert!(drawn.contains(
        r#"<button type="button" data-asked="taskDone" data-task="01JC" aria-label="Marcarla hecha" class="card-check" title="Marcarla hecha"><svg"#
    ));
    assert!(drawn.contains(
        r#"<button type="button" data-asked="taskSteps" data-task="01JC" aria-label="1 de 2 pasos" class="chip card-unfold" aria-expanded="false">1 de 2 pasos</button>"#
    ));
    assert!(drawn.contains(
        r#"<span class="card-step is-done"><button type="button" data-asked="taskStep" data-task="01JC" aria-label="Pedir hora" class="card-step-box" data-step="s1" role="checkbox" aria-checked="true"></button><span class="card-step-words">Pedir <strong>hora</strong></span></span>"#
    ));
    assert!(drawn.contains(r#"data-step="s2" role="checkbox" aria-checked="false">"#));
}

#[test]
fn a_step_an_agent_said_done_is_counted_apart_on_the_card() {
    let step = |id: &str, done: bool, said: bool| Step {
        id: id.into(),
        text: format!("paso {id}"),
        done,
        said,
    };
    let drawn = cited(
        Some(open_task(vec![
            step("s1", true, false),
            step("s2", false, true),
            step("s3", false, false),
        ])),
        true,
    );
    assert!(
        drawn.contains(r#"aria-expanded="false">1 de 3 pasos · 1 por confirmar</button>"#),
        "{drawn}"
    );
    let plain = cited(Some(open_task(vec![step("s1", true, false)])), true);
    assert!(!plain.contains("por confirmar"), "{plain}");
}

#[test]
fn a_window_that_only_reads_shows_the_steps_without_boxes_to_press() {
    let steps = vec![Step {
        id: "s1".into(),
        text: "Pedir hora".into(),
        done: false,
        said: false,
    }];
    let drawn = cited(Some(open_task(steps)), false);
    assert!(!drawn.contains("taskDone"));
    assert!(drawn.contains(r#"<span class="card-step"><span class="card-step-box"></span><span class="card-step-words">Pedir hora</span></span>"#));
}

#[test]
fn a_closed_task_says_how_it_ended_and_when() {
    let task = Task {
        standing: Standing::Dropped,
        closed: Some("2026-11-17T23:14:00Z".into()),
        parts: Some((1, 3)),
        ..open_task(Vec::new())
    };
    let drawn = cited(Some(task), true);
    assert!(drawn.starts_with(
        r#"<span class="doc-card is-task is-closed" contenteditable="false" tabindex="0""#
    ));
    assert!(drawn.contains(DONE));
    assert!(!drawn.contains("taskDone"));
    assert!(drawn.contains(
        r#"Casa · cerrada el <time datetime="2026-11-17T23:14:00Z" data-say="day"></time>"#
    ));
    assert!(drawn.contains(
        r#"<span class="chip">1 de 3 partes</span><span class="chip here">No se hará</span>"#
    ));
}

#[test]
fn a_task_that_is_not_here_keeps_its_words_and_opens_nothing() {
    let drawn = cited(None, true);
    assert_eq!(
        drawn,
        format!(
            r#"<span class="doc-card is-task is-gone" contenteditable="false" data-task="01JC"><span class="card-tile">{}</span><span class="card-name">Rina &amp; co</span><span class="card-blurb">Esa tarea no está en esta máquina</span><span class="card-meta"></span></span>"#,
            glyph(TODO)
        )
    );
}

#[test]
fn the_words_follow_the_language_spoken() {
    assert_eq!(words("es-CL").done, "Hecha");
    assert_eq!(words("en-US").done, "Done");
    assert_eq!(words("").done, "Done");
}

#[test]
fn a_step_is_drawn_as_a_line_of_the_page() {
    assert_eq!(step_html("Pedir *hora*"), "Pedir <em>hora</em>");
    assert_eq!(step_html(""), "");
}

#[test]
fn a_blurb_reads_the_words_under_the_title() {
    let body = "# Huerta\n\n## Riego\n> Cada ::sun:: mañana\n- tomates ::leaf green::\n* * *\nfin";
    assert_eq!(
        blurb(body),
        "Riego · Cada :sun: mañana · tomates :leaf: · fin"
    );
    assert_eq!(blurb("Solo título"), "");
    assert_eq!(
        blurb("t\n:: no es :: un ícono ::x y::"),
        ":: no es :: un ícono :x:"
    );
    assert_eq!(
        blurb("t\n:::a::: ::b-1 X:: ::c::d::"),
        "::a:: ::b-1 X:: :c:d::"
    );
}

#[test]
fn a_blurb_stops_where_the_window_cut_it() {
    let long = format!("t\n{}", "a".repeat(200));
    assert_eq!(blurb(&long).len(), 160);
    let faces = format!("t\n{}", "😀".repeat(100));
    assert_eq!(blurb(&faces).chars().count(), 80);
}

#[test]
fn an_example_card_is_drawn_by_the_words_it_was_written_with() {
    let drawn = doc_card(&DocCard::example("ab12-0001", "Viajes & más"), words("es"));
    assert!(drawn.contains(r#"data-doc="ab12-0001""#));
    assert!(drawn.contains(
        r#"<span class="card-name">Viajes &amp; más</span><span class="card-blurb"></span>"#
    ));
    assert!(drawn.contains(r#"<span class="kind">Documento</span>"#));
    assert!(!drawn.contains("card-more"));
}

#[test]
fn a_blurb_skips_the_properties_and_the_title_of_the_guide() {
    let body = "---\nlang: es\n---\n# ¿Qué es Tisty?\n\nComencé a desarrollar Tisty para resolver un problema personal, y fui viendo que ese problema no era solo mío: a todos les pasaba, y cada uno lo resolvía a su manera.\n\nEsta es una guía básica. En ella encontrarás qué puedes hacer con Tisty.\n";
    let said = blurb(body);
    assert!(said.starts_with("Comencé a desarrollar Tisty"));
    assert!(!said.contains("lang"));
    assert!(!said.contains("¿Qué es Tisty?"));
}

#[test]
fn a_blurb_drops_the_photo_of_the_page_and_goes_on_with_the_next_paragraph() {
    let body = "# Rina\n\nEsta hoja es una página de la guía. No está aquí para contarte nada de Tisty: está para que veas por dentro lo que la sección anterior te explicaba.\n\n![Rina sentada en su silla, mirando a la cámara](rina.jpg)\n\nFíjate en tres cosas que solo se ven estando dentro de una.\n\nArriba tienes de qué documento es esta página y en qué lugar va, con flechas a sus hermanas.\n";
    let said = blurb(body);
    assert!(!said.contains("!["));
    assert!(!said.contains("rina.jpg"));
    assert_eq!(
        said,
        "Esta hoja es una página de la guía. No está aquí para contarte nada de Tisty: está para que veas por dentro lo que la sección anterior te explicaba. · Fíjate en"
    );
}

#[test]
fn a_blurb_skips_the_title_after_properties_and_a_blank_line() {
    assert_eq!(blurb("---\nlang: es\n---\n\n# Título\n\nTexto"), "Texto");
}

#[test]
fn a_blurb_keeps_the_first_line_when_the_properties_carry_the_title() {
    assert_eq!(
        blurb("---\ntitle: X\n---\nPrimera línea\n\nSegunda"),
        "Primera línea · Segunda"
    );
}

#[test]
fn a_blurb_reads_links_as_their_words() {
    assert_eq!(
        blurb("t\nVe a [la guía](guia.md) y a [otra][ref] hoy"),
        "Ve a la guía y a otra hoy"
    );
}

#[test]
fn a_blurb_drops_images_in_the_middle_of_a_sentence() {
    assert_eq!(blurb("t\nMira ![foto](a.jpg) esto"), "Mira  esto");
}

#[test]
fn a_blurb_drops_an_image_that_is_a_link() {
    assert_eq!(blurb("t\nAntes [![a](b)](c) después"), "Antes  después");
}

#[test]
fn a_blurb_keeps_an_escaped_bracket_literal() {
    assert_eq!(blurb("t\n\\[x](y)"), "[x](y)");
}

#[test]
fn a_blurb_keeps_task_boxes_footnotes_and_loose_brackets() {
    assert_eq!(blurb("t\n- [ ] tarea"), "[ ] tarea");
    assert_eq!(blurb("t\n- [x] hecha"), "[x] hecha");
    assert_eq!(blurb("t\nDato[^1] aquí"), "Dato[^1] aquí");
    assert_eq!(blurb("t\nabre [ sin cerrar"), "abre [ sin cerrar");
    assert_eq!(blurb("t\nsolo [texto] suelto"), "solo [texto] suelto");
}

#[test]
fn a_blurb_consumes_a_url_with_nested_parentheses() {
    assert_eq!(blurb("t\nVer [a](https://x.org/A_(b)) fin"), "Ver a fin");
}

#[test]
fn a_blurb_never_stops_inside_an_image() {
    let long = format!("t\n{}![una foto](ruta/larga.jpg) fin", "a".repeat(150));
    let said = blurb(&long);
    assert!(!said.contains("!["));
    assert_eq!(said, format!("{} fin", "a".repeat(150)));
}

#[test]
fn a_blurb_reads_a_line_of_unclosed_brackets_without_slowing_down() {
    let body = format!("t\n{}texto", "[".repeat(200_000));
    assert_eq!(blurb(&body), "[".repeat(160));
}

#[test]
fn a_blurb_reads_deeply_nested_links_without_slowing_down() {
    let body = format!("t\n{}x{}", "[".repeat(100_000), "](x)".repeat(100_000));
    assert_eq!(blurb(&body), "x");
}

#[test]
fn a_blurb_reads_a_link_after_an_escaped_backslash() {
    assert_eq!(blurb("t\nC:\\\\[doc](x) fin"), "C:\\doc fin");
}

#[test]
fn a_blurb_keeps_the_bang_before_a_link_as_the_page_shows_it() {
    assert_eq!(blurb("t\nHola\\![sitio](u)"), "Hola!sitio");
}

#[test]
fn a_blurb_ignores_a_byte_order_mark_and_a_blank_line_before_the_title() {
    assert_eq!(blurb("\u{feff}\n# Huerta\nRiego"), "Riego");
}

#[test]
fn a_blurb_skips_the_second_block_of_an_agent_card() {
    let body = "---\nagent: claude/skill/pdf/SKILL.md\ntitle: claude · pdf/SKILL.md\n---\n---\nname: x\ndescription: y\n---\n# Título\nCuerpo";
    assert_eq!(blurb(body), "Título · Cuerpo");
    let plain = "---\nagent: claude/skill/pdf/SKILL.md\n---\n---\nname: x\ndescription: y\n---\n# Título\nCuerpo";
    assert_eq!(blurb(plain), "Cuerpo");
}

#[test]
fn a_blurb_reads_a_link_that_holds_an_image() {
    assert_eq!(blurb("t\n[ver ![a](b) más](c) fin"), "ver  más fin");
}

#[test]
fn a_blurb_reads_bold_and_highlight_without_their_marks() {
    let diary = "# Diciembre\n\n### Martes 1\n\n**2026-12-01 20:37** · Seed\n\n- **Family**: [Vista de cocina](tisty:task/01A) quedó `recetario-familiar` bloqueada";
    assert_eq!(
        blurb(diary),
        "Martes 1 · 2026-12-01 20:37 · Seed · Family: Vista de cocina quedó recetario-familiar bloqueada"
    );
    let cut = format!(
        "t\n{} ==No quiero responder por el trabajo de otros.== fin",
        "a".repeat(120)
    );
    let said = blurb(&cut);
    assert!(!said.contains("=="), "{said}");
    assert!(
        said.ends_with("No quiero responder por el trabajo de o"),
        "{said}"
    );
    assert_eq!(
        blurb("t\n==verde=={green} y ++bajo++ y ~~no~~"),
        "verde y bajo y no"
    );
}

#[test]
fn a_blurb_reads_a_line_that_starts_with_bold() {
    assert_eq!(
        blurb("t\n**Importante** revisar el riego"),
        "Importante revisar el riego"
    );
}

#[test]
fn a_blurb_reads_bold_and_emphasis_nested() {
    assert_eq!(blurb("t\n***todo*** el huerto"), "todo el huerto");
}

#[test]
fn a_blurb_keeps_an_unpaired_highlight_mark_as_written() {
    assert_eq!(blurb("t\nx == y no es resaltado"), "x == y no es resaltado");
}

#[test]
fn a_blurb_closes_a_highlight_that_spans_the_cut() {
    let body = format!("t\n{} =={}== fin", "a".repeat(150), "b".repeat(30));
    let said = blurb(&body);
    assert!(!said.contains('='), "{said}");
    assert_eq!(said, format!("{} {}", "a".repeat(150), "b".repeat(9)));
}

#[test]
fn every_language_has_every_word_and_one_nearest_when_it_has_none() {
    for (code, _, _) in LOCALES {
        let one = words(code);
        for said in [
            one.kind_doc,
            one.untitled,
            one.itself,
            one.gone_doc,
            one.here,
            one.away,
            one.gone,
            one.page_of,
            one.more,
            one.kind_task,
            one.task_away,
            one.finish,
            one.parts,
            one.steps,
            one.waiting,
            one.done,
            one.dropped,
            one.due,
            one.closed_on,
        ] {
            assert!(!said.is_empty(), "{code} lacks a word");
        }
    }
    assert_eq!(words("es-CL").kind_doc, "Documento");
    assert_eq!(words("xx").kind_doc, "Document");
}

#[test]
fn a_blurb_shows_marks_left_as_typed_without_their_backslash() {
    let said = blurb("# T\n\n\\- uno \\#etiqueta \\$x^2$ \\*\\*a** \\`b` \\[c](d)\n\n\\## dos\n");
    assert_eq!(said, "- uno #etiqueta $x^2$ **a** `b` [c](d) · ## dos");
}

#[test]
fn a_blurb_leaves_out_code_fences_and_reads_the_words_after_them() {
    let body = "# Generador\n\n```js title=\"construir.mjs\"\nimport { build } from \"vite\";\n```\n\nLuego se corre.";
    assert_eq!(blurb(body), "Luego se corre.");
}

#[test]
fn a_blurb_leaves_out_math_blocks_html_rules_and_front_matter() {
    let body =
        "# T\n\n```math\nx^2\n```\n\n$$\na = b\nc\n$$\n\n<div>\nhtml\n</div>\n\n---\n\nPalabras.";
    assert_eq!(blurb(body), "Palabras.");
    let front = "---\ntitle: x\n---\n# T\n\nDespués.";
    assert_eq!(blurb(front), "T · Después.");
}

#[test]
fn a_blurb_shows_inline_math_without_its_dollars_and_a_callout_without_its_marker() {
    let body = "# Cuaderno\n\nLa velocidad es $v = d/t$ siempre.\n\n```math\nE = mc^2\n```\n\n$$\na = b\n$$\n\n> [!TIP] Usa unidades.";
    assert_eq!(
        blurb(body),
        "La velocidad es v = d/t siempre. · Usa unidades."
    );
}

#[test]
fn a_blurb_reads_table_rows_as_cells_and_drops_the_rule_line() {
    let body = "# T\n\n| Nombre | Edad |\n| --- | ---: |\n| Ana | 30 |";
    assert_eq!(blurb(body), "Nombre · Edad · Ana · 30");
}

#[test]
fn an_escaped_pipe_stays_in_its_cell_on_a_card() {
    let body = "# T\n\n| x | y |\n| --- | --- |\n| a \\| b | c |";
    assert_eq!(blurb(body), "x · y · a | b · c");
}

#[test]
fn a_marker_in_a_plain_paragraph_is_not_a_callout_and_stays() {
    assert_eq!(
        blurb("# T\n\n[!IMPORTANTE] leer antes"),
        "[!IMPORTANTE] leer antes"
    );
}

#[test]
fn a_blurb_never_cuts_a_long_line_though_it_reads_only_the_first_eight_kilobytes() {
    let long = "a".repeat(20_000);
    let body = format!("# T\n\n{long}\n\nfin");
    assert_eq!(blurb(&body).len(), 160);
    let tail = format!("# T\n\n{}\nlejos", "palabra\n".repeat(2000));
    assert!(!blurb(&tail).contains("lejos"));
}

#[test]
fn a_blurb_reads_a_formula_as_its_symbols_and_not_its_commands() {
    assert_eq!(
        blurb("# Cinemática\n\nLa aceleración es $a = \\Delta v / \\Delta t$ siempre."),
        "La aceleración es a = Δv / Δt siempre."
    );
    assert_eq!(
        blurb("# Q\n\n$\\mathrm{H_2SO_4} \\rightarrow 2\\mathrm{H}^+$ y $x^{2}$"),
        "H₂SO₄ → 2H⁺ y x²"
    );
    assert_eq!(blurb("# Q\n\n$\\frac{a}{b} \\le \\alpha$"), "a/b ≤ α");
}

#[test]
fn a_blurb_reads_inline_code_without_its_backticks() {
    assert_eq!(
        blurb("# T\n\nCorre `npm test` y ``a ` b`` luego"),
        "Corre npm test y a ` b luego"
    );
}
