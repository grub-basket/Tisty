use tisty_markdown::{Toward, to_standard, to_tisty};

fn alone(text: &str) -> String {
    to_standard(text, &|_| None)
}

#[test]
fn a_reader_outside_tisty_gets_what_markdown_can_say_and_the_tags_any_reader_passes_over() {
    assert_eq!(
        alone("Un ==azul=={blue}, ==amarillo==, ++sub++ y ::flag red::"),
        "Un <mark data-pen=\"blue\">azul</mark>, <mark>amarillo</mark>, <ins>sub</ins> y <span data-ico=\"flag\" data-hue=\"red\">:flag:</span>"
    );
    let linked = "![p](plano-0006bf09.png) y [web](https://x.y)";
    assert_eq!(alone(linked), linked);
}

#[test]
fn what_a_person_wrote_as_code_or_plain_markdown_reaches_the_reader_untouched() {
    let teaching = "Así se subraya:\n\n```\n++hola++\n```\n\ny `==así==`";
    assert_eq!(alone(teaching), teaching);
    let whole = "# Título\n\n**fuerte** y *suave*\n\n- uno\n- dos\n\n| a | b |\n| --- | --- |\n| 1 | 2 |\n\nsi a < b entonces";
    assert_eq!(alone(whole), whole);
}

#[test]
fn what_goes_out_comes_back_in_tisty_words_but_the_underline() {
    let body = "==azul=={blue} y ==sí== y ::star:: y ![p](plano-0006bf09.png)";
    assert_eq!(to_tisty(&alone(body)), body);
}

#[test]
fn a_single_line_break_stays_a_break() {
    assert_eq!(alone("uno\ndos\\\ntres"), "uno\\\ndos\\\ntres");
}

#[test]
fn colon_callouts_and_folds_become_the_forms_github_reads() {
    assert_eq!(
        alone(":::tip\n\nOjo con esto.\n\n:::"),
        "> [!TIP]\n>\n> Ojo con esto.\n>"
    );
    assert_eq!(
        alone(":::details Más\n\nAdentro.\n\n:::"),
        "<details>\n<summary>Más</summary>\n\nAdentro.\n\n</details>"
    );
    assert_eq!(
        alone(":::tip\n\nOjo con esto.\n\n:::\n\nDespués."),
        "> [!TIP]\n>\n> Ojo con esto.\n>\n\nDespués."
    );
    assert_eq!(
        alone(":::details Más\n\nAdentro.\n\n:::\n\nDespués."),
        "<details>\n<summary>Más</summary>\n\nAdentro.\n\n</details>\n\nDespués."
    );
    assert_eq!(
        alone("> [!NOTE] Antes de salir\n> Lleva agua."),
        "> [!NOTE]\n> Antes de salir\\\n> Lleva agua."
    );
}

#[test]
fn another_document_is_a_link_where_it_travels_and_its_words_where_it_does_not() {
    let body = "[[Viaje]] y [plan](tisty:doc/abc.md)\n\n![Capítulo](tisty:doc/def.md)";
    let toward = |to: Toward| match to {
        Toward::Ref("Viaje") => Some("02 Viaje.md".to_string()),
        Toward::Doc("def.md") => Some("01 Capítulo.md".to_string()),
        _ => None,
    };
    assert_eq!(
        to_standard(body, &toward),
        "[Viaje](<02 Viaje.md>) y plan\n\n[Capítulo](<01 Capítulo.md>)"
    );
    assert_eq!(
        to_standard("Ver [hoteles](tisty:doc/def.md#hoteles).", &toward),
        "Ver [hoteles](<01 Capítulo.md#hoteles>)."
    );
}

#[test]
fn emoji_go_out_as_their_glyph() {
    assert_eq!(alone("listo :tada:"), "listo 🎉");
}

#[test]
fn every_tag_of_the_document_lands_in_its_front_matter() {
    assert_eq!(
        alone("Sobre #viaje y #casa"),
        "---\ntags: [viaje, casa]\n---\n\nSobre #viaje y #casa"
    );
    assert_eq!(
        alone("---\ntitle: Plan\ntags:\n  - casa\n---\nSobre #viaje"),
        "---\ntitle: Plan\ntags: [casa, viaje]\n---\nSobre #viaje"
    );
}

#[test]
fn a_task_s_card_goes_out_as_its_words() {
    assert_eq!(
        alone("Antes:\n\n![Empacar los libros](tisty:task/01J00000000000000000000000)"),
        "Antes:\n\nEmpacar los libros"
    );
}

#[test]
fn a_diagram_fenced_as_mmd_goes_out_as_mermaid_for_the_places_that_draw_it() {
    assert_eq!(
        alone("```mmd\ngraph TD; A-->B\n```\n"),
        "```mermaid\ngraph TD; A-->B\n```\n"
    );
    let named = "```mermaid\ngraph TD; A-->B\n```\n";
    assert_eq!(alone(named), named);
}

#[test]
fn only_the_word_mmd_turns_into_mermaid_never_letters_inside_a_title() {
    assert_eq!(
        alone("```title=\"commd\" mmd\ngraph TD; A-->B\n```\n"),
        "```title=\"commd\" mermaid\ngraph TD; A-->B\n```\n"
    );
}

#[test]
fn a_run_of_spaces_inside_words_goes_out_with_the_spaces_after_the_first_as_nbsp() {
    assert_eq!(alone("uno   dos"), "uno &nbsp;&nbsp;dos");
    assert_eq!(alone("# Un   título"), "# Un &nbsp;&nbsp;título");
    assert_eq!(alone("uno  dos y tres"), "uno &nbsp;dos y tres");
    assert_eq!(alone("a **b  c** d"), "a **b &nbsp;c** d");
}

#[test]
fn a_run_of_spaces_stays_as_written_where_it_means_something_else() {
    for (kept, out) in [
        ("x `a   b` y", "x `a   b` y"),
        ("```\na   b\n```", "```\na   b\n```"),
        ("- uno   dos", "- uno   dos"),
        ("1.   uno", "1.   uno"),
        ("#   Título", "#   Título"),
        ("[a   b](https://x.y)", "[a   b](https://x.y)"),
        ("uno\n   dos", "uno\\\n   dos"),
        ("    codigo   aqui", "    codigo   aqui"),
        ("uno  \ndos", "uno  \ndos"),
        ("uno   ", "uno   "),
    ] {
        assert_eq!(alone(kept), out, "{kept:?}");
    }
}

// What a CommonMark reader makes of a text, with each single line break read as a break, as Tisty reads it.
fn meaning(text: &str, breaks: bool) -> Vec<String> {
    use pulldown_cmark::{Event, Options, Parser, Tag};
    let options = Options::ENABLE_TABLES
        | Options::ENABLE_TASKLISTS
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_GFM
        | Options::ENABLE_FOOTNOTES;
    let mut said: Vec<String> = Vec::new();
    let mut words = String::new();
    for event in Parser::new_ext(text, options) {
        let one = match event {
            Event::Text(part) => {
                words.push_str(&part.replace('\u{a0}', " "));
                continue;
            }
            Event::SoftBreak if breaks => "break".to_string(),
            Event::SoftBreak => " ".to_string(),
            Event::HardBreak => "break".to_string(),
            Event::Start(Tag::Link { dest_url, .. }) => format!("link {dest_url}"),
            other => format!("{other:?}"),
        };
        if !words.is_empty() {
            said.push(std::mem::take(&mut words));
        }
        said.push(one);
    }
    said
}

#[test]
fn a_text_goes_out_saying_what_tisty_shows_even_where_a_backslash_would_change_it() {
    for text in [
        "## foo ##\n  ###   bar    ###\n",
        "__\nfoo bar__\n",
        "a *\nb* c\n",
        ";\n* \n%\n",
        "| Table | Header |\n|-------|--------|\n| Table | Body   |\n|\n| Not   | Enough |\n",
        "| Table | Header |\n|-------|--------|\n| Table | Body   |\n|\t\n| Not   | Enough |\n",
        "> [foo   bar]: /url\n>\n> [foo\n> bar]\n",
        "[first\n    -\nsecond]: https://example.com\n\n[first\n    -\nsecond]\n",
        "[^foo\n]: https://rust-lang.org\n\n[^foo\n]\n",
        "[\n ]\n\n[\n ]: /uri\n",
        "**fuerte**\nsigue y _suave_\notra\n",
    ] {
        assert_eq!(
            meaning(&alone(text), false),
            meaning(text, true),
            "{text:?} went out as {:?}",
            alone(text)
        );
    }
}

#[test]
fn a_break_goes_out_as_a_backslash_wherever_that_reads_the_same() {
    assert_eq!(alone("**fuerte**\nsigue"), "**fuerte**\\\nsigue");
    assert_eq!(alone("a_b\nc *d*\ne"), "a_b\\\nc *d*\\\ne");
    assert_eq!(alone("[a](b)\nc"), "[a](b)\\\nc");
}
