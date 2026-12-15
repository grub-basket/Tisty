use tisty_core::arriving::tidied;
use tisty_core::docs::speaks;

fn plain(said: &str) -> String {
    let out = tidied(said);
    assert!(
        speaks(&out.body).is_ok(),
        "what came out is still refused: {:?} -> {:?} ({:?})",
        said,
        out.body,
        speaks(&out.body)
    );
    out.body
}

#[test]
fn front_matter_from_an_exported_note_comes_in_as_it_was_written() {
    let said = "---\ntitle: Reunion\ntags: [a, b]\n---\n\n# Reunion\n\nlo dicho\n";
    let out = tidied(said);
    assert_eq!(out.body, said);
    assert!(out.changed.is_empty(), "{:?}", out.changed);

    let out = tidied("---\nnota: <b>x</b>\n---\n\nun <b>fuerte</b>\n");
    assert_eq!(out.body, "---\nnota: <b>x</b>\n---\n\nun **fuerte**\n");
}

#[test]
fn html_that_markdown_can_say_is_said_in_markdown() {
    assert_eq!(
        plain("Un <b>fuerte</b> y un <i>suave</i> y <code>codigo</code>."),
        "Un **fuerte** y un *suave* y `codigo`.\n"
    );
    assert_eq!(plain("Algo <strong>asi</strong>."), "Algo **asi**.\n");
    assert_eq!(plain("Algo <del>fuera</del>."), "Algo ~~fuera~~.\n");
}

#[test]
fn html_that_markdown_cannot_say_is_dropped_rather_than_left_to_be_destroyed() {
    let out = tidied("<div class=\"callout\">Aviso</div>\n");

    assert_eq!(out.body, "Aviso\n");
    assert!(speaks(&out.body).is_ok());
    assert!(out.changed.contains(&"HTML with nothing markdown can say"));
}

#[test]
fn the_tags_an_older_tisty_wrote_come_in_its_own_words() {
    let said = "Un <mark data-pen=\"blue\">azul</mark> y un <u>subrayado</u>.\n";

    let out = tidied(said);

    assert_eq!(out.body, "Un ==azul=={blue} y un ++subrayado++.\n");
    assert_eq!(
        out.changed,
        ["what an older Tisty wrote, in its own words now"]
    );
}

#[test]
fn the_standard_forms_the_language_adopts_come_in_as_they_were_written() {
    for said in [
        "Hola <!-- oculto --> y &amp; y &nbsp;fin\n",
        "Ver [el sitio][uno] y [otro][dos].\n\n[uno]: https://a.example\n[dos]: <https://b.example>\n",
        "Antes\n\n$$\n\\int_0^1 x\n$$\n\nDespues\n",
        "$$a^2 + b^2$$\n",
        "Ver esta formula $$x=1$$ en el medio.\n",
        "```js showLineNumbers title=\"a.js\"\nconst a = 1;\n```\n",
        "- # Revisar la duda\n- * No deberia mostrar eso\n1. > citado\n",
        "Antes\n\n<!--\noculto\n-->\n\nDespues\n",
        "Antes <!-- <b>borrador</b> --> y\n\n<!--\n<div>viejo</div>\n-->\n",
        "esto es &amp;amp; y listo\n",
        "Antes\n\n  ```sh\ngit cherry-pick <uno> <dos>\n```\n\nDespues\n",
    ] {
        assert!(speaks(said).is_ok(), "{said:?} is the premise");
        let out = tidied(said);
        assert_eq!(out.body, said, "nothing to fix is nothing to touch");
        assert!(out.changed.is_empty(), "{:?}", out.changed);
    }
}

#[test]
fn a_line_break_written_as_a_tag_stops_being_one() {
    assert_eq!(
        plain("una<br>otra<br />tercera"),
        "una\\\notra\\\ntercera\n"
    );
}

#[test]
fn a_fence_keeps_every_byte_it_holds() {
    let said = "```js\nconst a = \"<b>no</b> &amp; $$\";\n```\n";

    let out = tidied(said);

    assert_eq!(out.body, said, "a fence is not text to be tidied");
    assert!(out.changed.is_empty());
}

#[test]
fn a_document_that_was_already_plain_comes_out_untouched() {
    let said = "# Compras\n\n- leche\n- pan\n\n| a | b |\n| --- | --- |\n| 1 | 2 |\n";

    let out = tidied(said);

    assert_eq!(out.body, said);
    assert!(out.changed.is_empty(), "{:?}", out.changed);
}

#[test]
fn everything_it_hands_back_is_something_tisty_will_take() {
    for said in [
        "---\na: b\n---\n<div><b>hola</b> &amp; <!-- x --></div>\n",
        "$$x$$ y <br> y [a][b]\n\n[b]: https://x.example\n",
        "<span style=\"color:red\">rojo</span> y <mark>amarillo</mark>\n",
        "# t\n\n<table><tr><td>a</td></tr></table>\n",
    ] {
        let out = tidied(said);
        assert!(
            speaks(&out.body).is_ok(),
            "{said:?} came out as {:?}, still refused for {:?}",
            out.body,
            speaks(&out.body)
        );
    }
}

#[test]
fn a_fence_written_in_that_tisty_already_takes_is_left_where_it_was() {
    let said = "Antes\n\n  ```json\n  {\"a\": 1}\n```\n\nDespues\n";

    let out = tidied(said);

    assert_eq!(out.body, said, "nothing to fix is nothing to touch");
    assert!(out.changed.is_empty());
}

#[test]
fn a_bullet_whose_words_merely_start_with_a_dash_is_left_alone() {
    let said = "- -5 grados
- #hashtag suelto
";

    let out = tidied(said);

    assert_eq!(out.body, said);
    assert!(out.changed.is_empty(), "{:?}", out.changed);
}

#[test]
fn a_run_of_code_left_open_is_shut_rather_than_read_as_html() {
    let out = tidied(
        "El comienzo es `<?php
",
    );

    assert_eq!(
        out.body,
        "El comienzo es `<?php`
"
    );
    assert!(speaks(&out.body).is_ok());
    assert!(out.changed.contains(&"a run of code left open"));
}

#[test]
fn a_card_is_what_names_a_page_and_a_link_to_it_is_a_mention() {
    let said = "[Marzo](tisty:doc/ab12-0002)";
    let card = "![Marzo](tisty:doc/ab12-0002)";

    assert!(
        tisty_core::refs::papers(said).is_empty(),
        "a sentence that points at a page is not the page's place in the book"
    );
    assert_eq!(
        tisty_core::refs::papers(card),
        vec!["ab12-0002".to_string()],
        "the shape Tisty writes, which the window draws as a card"
    );
    assert_eq!(
        tisty_core::refs::extract(said).len(),
        1,
        "the mention is still a reference, and still keeps what it points at"
    );
}

#[test]
fn what_is_written_between_backticks_is_not_tidied() {
    for said in [
        "Escribe `images/<id>.png` en la plantilla.

<div>fuera</div>
",
        "Usa `<b>bold</b>` como ejemplo.

<div>fuera</div>
",
        "Pon `<!-- nota -->` ahi.

<div>fuera</div>
",
        "El literal `a &amp; b` va tal cual.

<div>fuera</div>
",
    ] {
        let out = tidied(said);
        let kept = said.split('`').nth(1).unwrap();
        assert!(
            out.body.contains(kept),
            "{said:?} lost {kept:?}: {:?}",
            out.body
        );
        assert!(speaks(&out.body).is_ok());
    }
}

#[test]
fn a_reference_named_inside_a_run_of_code_is_left_as_it_reads() {
    let out = tidied(
        "Ejemplo: `[texto][uno]` y de verdad [texto][uno].

[uno]: https://a.example

<div>x</div>
",
    );

    assert!(out.body.contains("`[texto][uno]`"), "{:?}", out.body);
    assert!(
        out.body.contains("[uno]: https://a.example"),
        "{:?}",
        out.body
    );
}

#[test]
fn the_blank_lines_a_code_block_holds_are_its_own() {
    let said = "<div>x</div>

```python
def a():
    pass


def b():
    pass
```
";

    let out = tidied(said);

    assert!(
        out.body.contains(
            "pass


def b()"
        ),
        "{:?}",
        out.body
    );
}

#[test]
fn a_document_tisty_already_takes_comes_back_byte_for_byte() {
    for said in [
        "# Sin salto final",
        "# Uno



muchas lineas en blanco
",
        "- uno
- dos",
    ] {
        assert!(speaks(said).is_ok(), "{said:?} is the premise");
        let out = tidied(said);
        assert_eq!(out.body, said, "nothing to fix is nothing to touch");
        assert!(out.changed.is_empty());
    }
}

#[test]
fn a_rule_that_merely_looks_like_front_matter_keeps_what_is_under_it() {
    let said = "---

Un parrafo de verdad.

---

Otro despues del corte.

<div>x</div>
";

    let out = tidied(said);

    assert!(out.body.contains("Un parrafo de verdad"), "{:?}", out.body);
    assert!(!out.changed.contains(&"front matter"));
}

#[test]
fn a_type_with_angle_brackets_is_not_a_tag() {
    let out = tidied(
        "Vec<String> es un tipo

<div>x</div>
",
    );

    assert!(out.body.contains("Vec<String>"), "{:?}", out.body);
}

#[test]
fn a_tag_after_a_wide_space_is_fenced_rather_than_splitting_a_letter() {
    let said = tisty_core::arriving::tidied("uno\u{a0}<div> dos");

    assert!(said.body.contains("div"), "{}", said.body);
}

#[test]
fn a_colour_or_an_icon_tisty_has_not_got_comes_in_as_what_it_can_say() {
    let made = tidied("un ==dato=={silver} y ::nope:: con ::dog plaid:: y `::nope::`\n");
    assert_eq!(made.body, "un ==dato== y nope con ::dog:: y `::nope::`\n");
    assert!(
        made.changed
            .contains(&"a colour or an icon Tisty does not have")
    );
    assert!(tisty_core::docs::speaks(&made.body).is_ok());
}

#[test]
fn obsidian_forms_come_in_as_the_language_says_them() {
    let said = "> [!info]- Ojo\n> texto\n\nver [[Plan|el plan]] y ![[foto.png|300]] %%nota%%\n\n%%\nlargo\n%%\n\n`[[x|y]] %%no%%`\n\n```\n[[a|b]] %%c%%\n```\n";

    let out = tidied(said);

    assert_eq!(
        out.body,
        "> [!NOTE] Ojo\n> texto\n\nver [[Plan]] y ![foto.png](<foto.png>) <!--nota-->\n\n<!--\nlargo\n-->\n\n`[[x|y]] %%no%%`\n\n```\n[[a|b]] %%c%%\n```\n"
    );
    for what in [
        "callouts written the Obsidian way",
        "comments written the Obsidian way",
        "links to a note under another name",
        "files embedded the Obsidian way",
    ] {
        assert!(out.changed.contains(&what), "{what}: {:?}", out.changed);
    }
    assert!(speaks(&out.body).is_ok(), "{:?}", out.body);
}

#[test]
fn what_is_already_tisty_passes_the_obsidian_step_untouched() {
    for said in [
        "> [!TIP]\n> riega\n",
        "> [!warning] Ojo\n> x\n",
        "ver [[Plan]] y [[#2]]\n",
        "> [!raro] queda como cita\n",
    ] {
        let out = tidied(said);
        assert_eq!(out.body, said);
        assert!(out.changed.is_empty(), "{said:?} {:?}", out.changed);
    }
    assert_eq!(
        tidied("> [!bug]+\n> falla\n").body,
        "> [!CAUTION]\n> falla\n"
    );
}

#[test]
fn a_page_of_html_comes_in_as_the_tisty_language() {
    let html = r#"<html><head><style>p{}</style><script>x()</script></head><body>
<h2>Plan</h2>
<p>Un <strong>dato</strong>, <em>otro</em>, <u>subrayado</u> y <a href="https://x.y">un enlace</a>.</p>
<ul><li>uno</li><li>dos</li></ul>
<p><mark>amarillo</mark> <mark style="background-color:#bbf7d0">verde</mark> <span style="color:#dc2626">rojo</span> <span style="color:#000">negro</span></p>
<details><summary>Más  datos</summary><p>adentro</p></details>
<table><tr><th>a</th><th>b</th></tr><tr><td>1</td><td>2</td></tr></table>
</body></html>"#;

    let said = tidied(&tisty_core::arriving::from_html(html)).body;

    for piece in [
        "## Plan",
        "[un enlace](https://x.y)",
        "uno",
        ":::details Más datos",
        "adentro",
    ] {
        assert!(said.contains(piece), "{piece:?} missing from {said}");
    }
    assert!(speaks(&said).is_ok(), "{:?}", speaks(&said));
}

#[test]
fn a_table_drawn_in_a_terminal_comes_in_as_a_table() {
    let said = "Esta semana\n\n┌────────┬──────┐\n│ Tarea  │ Para │\n├────────┼──────┤\n│ Pagar  │ Lunes│\n│ la luz │      │\n├────────┼──────┤\n│ Comprar│ Mié  │\n└────────┴──────┘\n\nfin";

    let out = tisty_core::arriving::from_plain(said).unwrap();

    assert_eq!(
        out,
        "Esta semana\n\n| Tarea | Para |\n| --- | --- |\n| Pagar la luz | Lunes |\n| Comprar | Mié |\n\nfin"
    );
    assert!(speaks(&out).is_ok());
}

#[test]
fn lines_that_read_like_code_come_in_fenced_and_prose_is_left_alone() {
    let code =
        "use tisty_core::Paths;\n\nfn kept(body: &str) -> String {\n    retargeted(body)\n}\n";
    assert_eq!(
        tisty_core::arriving::from_plain(code).as_deref(),
        Some(
            "```rust\nuse tisty_core::Paths;\n\nfn kept(body: &str) -> String {\n    retargeted(body)\n}\n```"
        )
    );
    let quoting = "fn a() {\n    let b = \"```x```\";\n}\n";
    let out = tisty_core::arriving::from_plain(quoting).unwrap();
    assert!(
        out.starts_with("````rust\n") && out.ends_with("\n````"),
        "{out}"
    );
    let script = "const a = (b) => {\n  return b + 1;\n};\n";
    assert!(
        tisty_core::arriving::from_plain(script)
            .unwrap()
            .starts_with("```javascript\n")
    );
    let plain = "x = {\n  a;\n  b;\n}\n";
    assert!(
        tisty_core::arriving::from_plain(plain)
            .unwrap()
            .starts_with("```\n")
    );
    for prose in [
        "Hola, ¿cómo estás?\nTodo bien por acá.\nNos vemos mañana.",
        "- leche\n- pan\n- huevos {grandes}",
        "una línea; otra",
    ] {
        assert_eq!(tisty_core::arriving::from_plain(prose), None, "{prose:?}");
    }
}

#[test]
fn what_the_html_review_found_comes_in_right() {
    let from = tisty_core::arriving::from_html;
    let wrapped = from(r#"<form id="aspnetForm"><h1>Intranet</h1><p>texto</p></form>"#);
    assert!(
        wrapped.contains("# Intranet") && wrapped.contains("texto"),
        "{wrapped}"
    );
}

#[test]
fn what_the_plain_text_review_found_comes_in_right() {
    let from = tisty_core::arriving::from_plain;
    assert_eq!(from(".\n├── src\n│   └── main.rs\n└── Cargo.toml"), None);
    assert_eq!(
        from("Querida Ana;\nte escribo desde casa,\nnos vemos el lunes."),
        None
    );
    assert_eq!(
        from("┌───┬───┐\n│ a │ b │\n├───┼───┤\n│ 1 │ 3 │\n│ 2 │ 4 │\n└───┴───┘").as_deref(),
        Some("| a | b |\n| --- | --- |\n| 1 | 3 |\n| 2 | 4 |")
    );
    assert_eq!(
        from("┏━━━┳━━━┓\n┃ a ┃ b ┃\n┣━━━╋━━━┫\n┃ 1 ┃ 2 ┃\n┗━━━┻━━━┛").as_deref(),
        Some("| a | b |\n| --- | --- |\n| 1 | 2 |")
    );
}

#[test]
fn a_letter_a_diagram_and_a_bare_table_come_in_as_what_they_are() {
    let from = tisty_core::arriving::from_plain;
    assert_eq!(from("Hi team,\nlet me know what you think,\nthanks."), None);
    assert_eq!(
        from("┌─────┐   ┌─────┐\n│ API │──▶│ DB  │\n└─────┘   └─────┘"),
        None,
        "boxes drawn side by side are a drawing, not a table"
    );
    assert_eq!(
        from("┌───┬───┐\n│ a │ b │\n│ c │ d │\n└───┴───┘").as_deref(),
        Some("| a | b |\n| --- | --- |\n| c | d |")
    );
}

#[test]
fn a_picture_inside_the_page_and_a_clear_colour_leave_nothing_behind() {
    let said = tisty_core::arriving::from_html(
        r#"<p>Foto <img src="data:image/png;base64,AAAA" alt="logo"> y <span style="background-color: rgba(255, 255, 0, 0)">nada</span> y <span style="color: rgb(100%, 0%, 0%)">rojo</span></p>"#,
    );
    assert!(!said.contains("data:"), "{said}");
    assert!(said.contains("logo"), "{said}");
}

fn titles(all: &[(&str, &str)]) -> tisty_core::arriving::Titles {
    let docs: Vec<tisty_core::docs::Doc> = all
        .iter()
        .map(|(id, title)| tisty_core::docs::Doc {
            id: (*id).to_string(),
            title: (*title).to_string(),
        })
        .collect();
    tisty_core::arriving::Titles::of(&docs)
}

#[test]
fn a_note_named_by_title_links_the_one_document_that_bears_it() {
    let here = titles(&[("D1", "Plan de Rina"), ("D2", "Vacunas"), ("D3", "Vacunas")]);
    let out = tisty_core::arriving::tidied_among(
        "ver [[plan de rina]], [[Notas/Plan de Rina#Hoy|el plan]] y [[Vacunas]]\n\n![[Plan de Rina]]\n\n![[Otra nota]]\n\n![[foto.png]]\n",
        &here,
    );
    assert_eq!(
        out.body,
        "ver [plan de rina](tisty:doc/D1), [el plan](tisty:doc/D1) y [[Vacunas]]\n\n![Plan de Rina](tisty:doc/D1)\n\n[[Otra nota]]\n\n![foto.png](<foto.png>)\n"
    );
    for said in [
        "notes named by title, now linked to the document that bears it",
        "notes named by a title more than one document bears, left as references",
        "notes embedded by a title no document here bears, left as references",
        "files embedded the Obsidian way",
    ] {
        assert!(
            out.changed.contains(&said),
            "{said} was not told: {:?}",
            out.changed
        );
    }
}

#[test]
fn a_title_with_brackets_keeps_them_as_words_and_code_is_never_touched() {
    let here = titles(&[("D1", "Acta [borrador]")]);
    let out = tisty_core::arriving::tidied_among(
        "[[Acta [borrador]]] y [[Acta [borrador]|acta]] `[[Acta [borrador]]]`\n",
        &here,
    );
    assert!(
        out.body.ends_with("`[[Acta [borrador]]]`\n"),
        "{:?}",
        out.body
    );
    let plain = tisty_core::arriving::tidied_among("[[Sin Igual]]\n", &here);
    assert_eq!(plain.body, "[[Sin Igual]]\n");
    let dotted = titles(&[("D9", "Reunión 2024.10")]);
    let met = tisty_core::arriving::tidied_among("[[Reunión 2024.10]]\n", &dotted);
    assert_eq!(met.body, "[Reunión 2024.10](tisty:doc/D9)\n");
}

#[test]
fn a_page_break_written_the_latex_way_becomes_the_rule_that_ends_a_sheet() {
    let out = tisty_core::arriving::tidied("Uno\n\\newpage\nDos\n\n```tex\n\\pagebreak\n```\n");
    assert_eq!(out.body, "Uno\n\n---\n\nDos\n\n```tex\n\\pagebreak\n```\n");
    assert!(out.changed.contains(&"page breaks written the LaTeX way"));
    let indented = tisty_core::arriving::tidied("- Uno\n  \\newpage\n\n    \\pagebreak\n");
    assert!(!indented.body.contains("---"), "{:?}", indented.body);
}

#[test]
fn a_page_ended_by_a_style_in_html_comes_in_as_a_rule() {
    for html in [
        "<p>Uno</p><div style=\"page-break-after: always\"></div><p>Dos</p>",
        "<p>Uno</p><p style=\"break-before: page\">Dos</p>",
        "<p style=\"page-break-after:always\">Uno</p><p>Dos</p>",
    ] {
        let said = tisty_core::arriving::from_html(html);
        let (one, two) = (said.find("Uno").unwrap(), said.find("Dos").unwrap());
        let rule = said.find("---").expect("the sheet's end is kept");
        assert!(one < rule && rule < two, "{said:?}");
    }
    assert!(!tisty_core::arriving::from_html("<p style=\"color:red\">Uno</p>").contains("---"));
    let nested = tisty_core::arriving::from_html(
        "<DIV style=\"page-break-after:always\"><div>Uno</div><pre>dos</pre>Tres</DIV><p>Cuatro</p>",
    );
    let rule = nested.find("---").expect("the sheet's end is kept");
    assert!(
        nested.find("Tres").unwrap() < rule && rule < nested.find("Cuatro").unwrap(),
        "{nested:?}"
    );
}

#[test]
fn a_coloured_span_becomes_the_nearest_pen_and_leaves_no_half_behind() {
    let out = tidied(
        "un <span style=\"color:#d33\">rojo</span>, un <span style=\"background-color: #fff3a0\">fondo</span>, un <font color=\"#2a6\">verde</font> y <span class=\"x\">nada</span>.",
    );
    assert!(out.body.contains("==rojo=={red}"), "{}", out.body);
    assert!(out.body.contains("==fondo=="), "{}", out.body);
    assert!(out.body.contains("==verde=={green}"), "{}", out.body);
    assert!(out.body.contains(" y nada."), "{}", out.body);
    assert!(
        !out.body.contains("span") && !out.body.contains("font"),
        "{}",
        out.body
    );
    assert!(
        out.changed
            .contains(&"a colour turned into the nearest pen"),
        "{:?}",
        out.changed
    );
    assert!(speaks(&out.body).is_ok());
}

#[test]
fn an_older_tistys_icon_span_is_not_taken_for_a_colour() {
    let said = plain("la <span data-ico=\"star\"></span> brilla");
    assert!(said.contains("::star::"), "{said}");
}

// One paste per case, split by a line of `~`: what was copied, `=>`, and the table it becomes or `-` for none.
const SEPARATED: &str = "Servicio\tPrecio\tActiva
Spotify\t6490\tsí
Netflix | 4K\t9990\tno
=>
| Servicio | Precio {number} | Activa |
| --- | --- | --- |
| Spotify | 6490 | sí |
| Netflix \\| 4K | 9990 | no |
~
nombre,ciudad,monto
Ana,\"Santiago, Chile\",100
\"Luis \"\"Lucho\"\"\",Lima,200
=>
| nombre | ciudad | monto {number} |
| --- | --- | --- |
| Ana | Santiago, Chile | 100 |
| Luis \"Lucho\" | Lima | 200 |
~
Hola, Juan, qué tal
Chao, Pedro
=>
-
~
Hola, Juan
Chao, Pedro
Nos vemos, Ana
=>
-
~
a,b,c
d,\"e,f
g,h,i
=>
-
~
uno\tdos
=>
-
~
foo(a, b, c);
bar(d, e, f);
baz(g, h, i);
=>
-
~
\treturn a;
\treturn b;
=>
-
~
Nombre,Monto (USD),Fecha
Ana,100,2026-11-14
Luis,200,2026-11-20
=>
| Nombre | Monto (USD) {number} | Fecha {date} |
| --- | --- | --- |
| Ana | 100 | 2026-11-14 |
| Luis | 200 | 2026-11-20 |
~
p = Point(1, 2, 3)
q = Point(4, 5, 6)
r = Point(7, 8, 9)
=>
-
~
nombre,enlace,clave
Ana,https://x.com/?id=4,abc==
Luis,https://x.com/?id=5,def=
=>
| nombre | enlace {url} | clave |
| --- | --- | --- |
| Ana | https://x.com/?id=4 | abc== |
| Luis | https://x.com/?id=5 | def= |
~
let a = [1, 2, 3];
let b = [4, 5, 6];
let c = [7, 8, 9];
=>
-
~
\tEne\tFeb
Ventas\t10\t20
Gastos\t5\t7
=>
|  | Ene {number} | Feb {number} |
| --- | --- | --- |
| Ventas | 10 | 20 |
| Gastos | 5 | 7 |";

#[test]
fn rows_copied_from_a_spreadsheet_as_plain_text_come_in_as_a_table() {
    for case in SEPARATED.split("\n~\n") {
        let (copied, expected) = case.split_once("\n=>\n").expect(case);
        let made = tisty_core::arriving::from_plain(copied);
        if expected == "-" {
            assert!(
                made.as_deref().is_none_or(|one| !one.starts_with("| ")),
                "{case}"
            );
        } else {
            assert_eq!(made.as_deref(), Some(expected), "{case}");
            assert!(speaks(expected).is_ok(), "{case}");
        }
    }
}

#[test]
fn double_colons_that_name_no_icon_keep_every_word() {
    let said = "con ::dos puntos:: y ::rocket orange::\n";

    let made = tidied(said);
    assert_eq!(made.body, said);
    assert!(made.changed.is_empty(), "{:?}", made.changed);
    assert_eq!(tisty_core::arriving::arrived(said).body, said);
    assert!(speaks(said).is_ok());
    assert!(tisty_core::docs::unknown_icons(said).is_empty());

    let pasted =
        tisty_core::arriving::from_pasted_html("<p>con ::dos puntos:: y ::rocket orange::</p>");
    let pasted = tidied(&pasted).body;
    assert!(
        pasted.contains("::dos puntos::") && pasted.contains("::rocket orange::"),
        "{pasted:?}"
    );
}

#[test]
fn an_unknown_icon_alone_and_a_known_one_in_a_foreign_colour_still_mend_as_before() {
    assert_eq!(tidied("llamar ::nope:: hoy\n").body, "llamar nope hoy\n");
    assert_eq!(
        tidied("el ::dog plaid:: duerme\n").body,
        "el ::dog:: duerme\n"
    );
    assert_eq!(
        speaks("llamar ::nope:: hoy"),
        Err("an icon name it does not know")
    );
    assert_eq!(
        speaks("el ::dog plaid:: duerme"),
        Err("a colour outside the palette")
    );
}

#[test]
fn a_formula_with_tags_inside_is_left_as_written() {
    for said in [
        "Una $a<b>c</b>$ aqui\n",
        "$$\na<b>c</b>\n$$\n",
        "Antes\n\n$$\nx<sup>2</sup> + ::nope:: \n$$\n\nDespues\n",
        "En linea $$x<sup>2</sup>$$ y $y<i>z</i>$.\n",
    ] {
        let made = tidied(said);
        assert_eq!(made.body, said);
        assert!(made.changed.is_empty(), "{said:?}: {:?}", made.changed);
        assert_eq!(tisty_core::arriving::arrived(said).body, said);
        assert!(speaks(said).is_err(), "{said:?}");
    }
}

#[test]
fn speaks_reads_a_tag_in_a_formula_as_html_as_it_always_did() {
    for said in [
        "x <!-- $a --> <script>alert(1)</script>$b",
        "<u>\n$a <img src=x onerror=alert(1)> <script>alert(1)</script> b$",
        "$a\nb$x <kbd>k</kbd> y$",
        "$$a$<kbd>k</kbd>$",
        "$$\na $ <kbd>k</kbd>\n$$",
        "<http://x/$a> <script>alert(1)</script>$c",
        "[t](u \"a$b\") <kbd>k</kbd> c$d",
        "| a | b |\n|---|---|\n| $a | <kbd>k</kbd> | b$ |",
        "$a<script>alert(1)</script>$",
    ] {
        assert_eq!(speaks(said), Err("HTML"), "{said:?}");
    }
}

#[test]
fn a_dollar_that_opens_no_formula_does_not_hide_html_from_speaks() {
    for said in [
        "precio $5 y <b>x</b>",
        "un $ suelto <b>x</b> y $",
        "sin cerrar $a<b>c</b>",
        "\\$a<b>c</b>$",
        "`$` <b>x</b> `$`",
        "`a $` <b>x</b> $",
        "$5 <b>x</b> $10",
        "$$\n<div>x</div>\n\nmas $$\n",
        "$$\n<div>x</div>\n$$\n",
        "```\n$$\n```\n<div>x</div>\n$$\n",
        "$$\n# <b>t</b>\n$$\n",
        "$$\n- <b>t</b>\n$$\n",
        "> $$\n> <b>t</b>\n> $$\n",
        "$$\na $$ <b>x</b>\n$$\n",
        "$a <b>x</b> $b$",
        "{$a<b>x</b>}$",
        "US$5 <b>x</b> $a$",
        "<div>x</div>",
    ] {
        assert_eq!(speaks(said), Err("HTML"), "{said:?}");
    }
}

const TABLE: &str =
    "<table>\n<tr><th>Mes</th><th>Ventas</th></tr>\n<tr><td>Enero</td><td>10</td></tr>\n</table>";

const PRE: &str = "<pre><code class=\"language-rust\">fn main() {}\n\nlet a = 1;\n</code></pre>";

#[test]
fn a_table_or_a_pre_written_in_html_comes_in_as_it_would_pasted() {
    for html in [
        TABLE,
        PRE,
        "<table><tr><td>Ventas</td><td>10</td></tr><tr><td>Gastos</td><td>5</td></tr></table>",
        "<table><tr><td colspan=\"2\">junta</td></tr><tr><td>a</td><td>b</td></tr></table>",
    ] {
        let made = plain(&format!("# Informe\n\n{html}\n\nFin\n"));
        let pasted = tisty_core::arriving::from_pasted_html(html);
        assert_eq!(
            made,
            format!("# Informe\n\n{}\n\nFin\n", pasted.trim()),
            "{html:?}"
        );
    }
    assert!(plain(TABLE).starts_with("| Mes"), "{:?}", plain(TABLE));
    assert!(plain(PRE).starts_with("```rust\nfn main() {}\n\nlet a = 1;"));
}

#[test]
fn a_table_split_by_a_blank_line_or_inside_a_quote_stays_one_table() {
    let split = "<table>\n<tr><th>Mes</th><th>Ventas</th></tr>\n\n<tr><td>Enero</td><td>10</td></tr>\n</table>\n";
    assert_eq!(plain(split), plain(TABLE));

    let quoted: String = TABLE.lines().map(|one| format!("> {one}\n")).collect();
    let wanted: String = plain(TABLE)
        .lines()
        .map(|one| match one.is_empty() {
            true => ">\n".to_string(),
            false => format!("> {one}\n"),
        })
        .collect();
    assert_eq!(plain(&quoted), wanted);
}

#[test]
fn a_break_inside_a_cell_written_in_html_comes_in_in_tistys_words() {
    let made = plain(
        "<table><tr><th>a</th><th>b</th></tr><tr><td>uno<br>dos</td><td>c</td></tr></table>\n",
    );
    assert!(!made.contains("<br"), "{made:?}");
}

#[test]
fn a_fold_written_in_html_comes_in_as_the_language_folds() {
    assert_eq!(
        plain("<details>\n<summary>Más</summary>\n\nDentro **x**\n\n</details>\n"),
        ":::details Más\n\nDentro **x**\n\n:::\n"
    );
    assert!(
        plain("<details>\n<summary><b>Más</b></summary>\n\nx\n\n</details>\n")
            .starts_with(":::details **Más**\n")
    );
    let one_line = "<details><summary>Más</summary>Dentro</details>";
    assert_eq!(
        plain(&format!("{one_line}\n")).trim(),
        tisty_core::arriving::from_pasted_html(one_line).trim()
    );
}

#[test]
fn a_tag_the_language_cannot_say_keeps_both_its_ends() {
    let made = plain("a <foo>b\nc</foo> d\n");
    assert!(
        made.contains("`<foo>`") && made.contains("`</foo>`"),
        "{made:?}"
    );
}

#[test]
fn a_link_that_runs_a_script_arrives_as_its_words_alone() {
    let made = tisty_core::arriving::arrived(
        "Un [x **y**](javascript:alert(1)) y [r][d] y <javascript:alert(1)> y [ok](https://e.com) y `[c](javascript:c)`\n\n[d]: javascript:void(0)\n",
    );
    let body = made.body;
    assert!(speaks(&body).is_ok(), "{body:?}");
    assert!(body.ends_with("`\n"), "{body:?}");
    for gone in ["**](", "]: javascript", "<javascript", "[r]"] {
        assert!(!body.contains(gone), "{gone} in {body:?}");
    }
    for kept in [
        "Un x **y** y r y",
        "[ok](https://e.com)",
        "`[c](javascript:c)`",
    ] {
        assert!(body.contains(kept), "{kept} not in {body:?}");
    }
}

#[test]
fn a_comment_or_an_instruction_in_html_keeps_its_words() {
    let made = tidied("<!-- uno --> <span>dos</span>\n").body;
    assert!(
        made.contains("<!-- uno -->") && made.contains("dos"),
        "{made:?}"
    );
    for said in ["<?php echo 1; ?>\n", "<?xml version=\"1.0\"?>\n"] {
        assert_eq!(tidied(said).body, said);
    }
}

#[test]
fn a_long_line_of_dollars_that_never_shut_is_read_in_one_pass() {
    let said = "$a ".repeat(200_000);
    let started = std::time::Instant::now();
    assert!(speaks(&said).is_ok());
    assert!(started.elapsed() < std::time::Duration::from_secs(5));
}

#[test]
fn a_fold_or_a_scripted_link_inside_a_quote_keeps_its_words() {
    assert_eq!(
        plain("> <details>\n> <summary>Más</summary>\n>\n> dentro\n>\n> </details>\n"),
        "> :::details Más\n>\n> dentro\n>\n> :::\n"
    );
    let made = tisty_core::arriving::arrived("> Ver [`a]b` c](javascript:x)\n").body;
    assert_eq!(made, "> Ver `a]b` c\n");
}

#[test]
fn many_empty_tags_apart_and_a_dateline_in_a_file_stay_in_their_place() {
    let images = "<img src=\"a.png\">\n\n".repeat(2_000);
    let started = std::time::Instant::now();
    let made = plain(&images);
    assert!(started.elapsed() < std::time::Duration::from_secs(5));
    assert_eq!(made.matches("![](a.png)").count(), 2_000);

    let dated = "Antes\n\n<h1 class=\"title\">T</h1><p class=\"dateline\" data-day=\"2026-01-02\">2 de enero</p>\n\nDespues\n";
    let made = plain(dated);
    assert!(!made.contains("date:"), "{made:?}");
    assert!(made.starts_with("Antes"), "{made:?}");
}

#[test]
fn a_link_that_runs_a_script_pasted_as_plain_text_arrives_as_its_words() {
    let made =
        tisty_core::arriving::from_text("Ver [x **y**](javascript:alert(1)) y [ok](https://e.com)");
    assert_eq!(made.as_deref(), Some("Ver x **y** y [ok](https://e.com)"));
    let made =
        tisty_core::arriving::from_text("Un [r][d] y <vbscript:x>\n\n[d]: javascript:void(0)\n");
    let made = made.expect("a script link is mended");
    assert!(
        !made.contains("script:x>") && !made.contains("javascript"),
        "{made:?}"
    );
    assert_eq!(tisty_core::arriving::from_text("`[c](javascript:c)`"), None);
}

#[test]
fn a_break_written_as_a_tag_in_the_markdown_view_stays_a_break() {
    assert_eq!(plain("Uno<br>dos\n"), "Uno\\\ndos\n");
    assert_eq!(
        plain("| a | b |\n| - | - |\n| x<br>y | z |\n"),
        "| a | b |\n| - | - |\n| x y | z |\n"
    );
    let mended: Vec<String> = tisty_core::mending::mends("Uno<br>dos\n")
        .into_iter()
        .map(|one| one.fixed)
        .collect();
    assert_eq!(mended, ["Uno\\\ndos"]);
}

#[test]
fn a_break_inside_a_formula_is_part_of_the_formula() {
    for said in ["Una $a<br>b$ aqui\n", "$$\na<br>b\n$$\n"] {
        assert_eq!(tisty_core::arriving::arrived(said).body, said);
        assert_eq!(tisty_core::arriving::from_text(said), None, "{said:?}");
    }
    let mixed = tidied("$a<br>b$ y <div>x</div> y c<br>d\n").body;
    assert!(mixed.starts_with("$a<br>b$"), "{mixed:?}");
    assert!(mixed.contains("c\\\nd"), "{mixed:?}");
}

fn read_as_maths(text: &str) -> Vec<String> {
    fn walked(blocks: &[tisty_markdown::Block], text: &str, out: &mut Vec<String>) {
        for block in blocks {
            out.extend(
                block
                    .spans
                    .iter()
                    .filter(|span| span.mark == tisty_markdown::Mark::Math)
                    .map(|span| text[span.at.clone()].to_string()),
            );
            walked(&block.inner, text, out);
        }
    }
    let mut out = Vec::new();
    walked(
        tisty_markdown::read_with_maths(text).blocks(),
        text,
        &mut out,
    );
    out
}

#[test]
fn a_formula_arrives_where_the_reader_reads_one_and_html_beside_it_is_said() {
    for said in [
        "$a\nb$x <kbd>k</kbd> y$\n",
        "$$a$<kbd>k</kbd>$\n",
        "$$\na $ <kbd>k</kbd>\n$$\n",
        "Una $a<b>c</b>$ y <b>d</b>\n",
    ] {
        let maths = read_as_maths(said);
        let pasted = tisty_core::arriving::from_text(said).unwrap_or_else(|| said.to_string());
        for formula in &maths {
            assert!(
                pasted.contains(formula.as_str()),
                "{said:?}: {formula:?} lost in {pasted:?}"
            );
        }
        for made in [tisty_core::arriving::arrived(said).body, tidied(said).body] {
            for formula in &maths {
                assert!(
                    made.contains(formula.as_str()),
                    "{said:?}: {formula:?} lost in {made:?}"
                );
            }
            assert!(!made.contains("<kbd>"), "{said:?}: {made:?}");
        }
    }
    assert_eq!(read_as_maths("Una $a<b>c</b>$ y <b>d</b>"), ["$a<b>c</b>$"]);
}

#[test]
fn a_long_document_of_formulas_is_tidied_in_one_pass() {
    let said = "$x$ y <b>z</b>\n".repeat(20_000);
    let started = std::time::Instant::now();
    let made = tidied(&said).body;
    assert!(started.elapsed() < std::time::Duration::from_secs(10));
    assert_eq!(made.matches("$x$ y **z**").count(), 20_000);
}
