use tisty_core::arriving::{arrived, from_pasted_html};

// What a copy from Tisty puts in its html face, block by block, as another app hands it back.
const COPIED: [(&str, &str); 13] = [
    (
        r#"Texto con **negrita**, *cursiva*, `código` y un [enlace](https://tisty.app)."#,
        r#"<h1>Ida y vuelta</h1><p>Antes</p><p>Texto con <strong>negrita</strong>, <em>cursiva</em>, <code>código</code> y un <a href="https://tisty.app">enlace</a>.</p>"#,
    ),
    (
        r#"## Sección"#,
        r#"<h1>Ida y vuelta</h1><p>Antes</p><h2>Sección</h2>"#,
    ),
    (
        r#"- uno
- dos
  - anidado"#,
        r#"<h1>Ida y vuelta</h1><p>Antes</p><ul><li>uno</li><li>dos<ul><li>anidado</li></ul></li></ul>"#,
    ),
    (
        r#"1. uno
2. dos"#,
        r#"<h1>Ida y vuelta</h1><p>Antes</p><ol><li>uno</li><li>dos</li></ol>"#,
    ),
    (
        r#"- [ ] pendiente
- [x] hecha"#,
        r#"<h1>Ida y vuelta</h1><p>Antes</p><ul><li>☐ pendiente</li><li>☑ hecha</li></ul>"#,
    ),
    (
        r#"> Una cita"#,
        r#"<h1>Ida y vuelta</h1><p>Antes</p><blockquote><p>Una cita</p></blockquote>"#,
    ),
    (
        r#"> [!NOTE]
> Un aviso"#,
        r#"<h1>Ida y vuelta</h1><p>Antes</p><blockquote><p><strong>Note</strong></p><p>Un aviso</p></blockquote>"#,
    ),
    (
        r#"| A | B |
| :-- | :-- |
| 1 | 2 |"#,
        r#"<h1>Ida y vuelta</h1><p>Antes</p><table><thead><tr><th style="text-align:left">A</th><th style="text-align:left">B</th></tr></thead><tbody><tr><td style="text-align:left">1</td><td style="text-align:left">2</td></tr></tbody></table>"#,
    ),
    (
        r#"```js
const a = 1;
```"#,
        r#"<h1>Ida y vuelta</h1><p>Antes</p><pre><code class="language-js">const a = 1;
</code></pre>"#,
    ),
    (
        r#"```text
una línea de código que sigue y sigue una línea de código que sigue y sigue una línea de código que sigue y sigue una línea de código que sigue y sigue una línea de código que sigue y sigue una línea de código que sigue y sigue
```"#,
        r#"<h1>Ida y vuelta</h1><p>Antes</p><pre><code class="language-text">una línea de código que sigue y sigue una línea de código que sigue y sigue una línea de código que sigue y sigue una línea de código que sigue y sigue una línea de código que sigue y sigue una línea de código que sigue y sigue
</code></pre>"#,
    ),
    (
        r#"```mermaid
graph TD
  A --> B
```"#,
        r#"<h1>Ida y vuelta</h1><p>Antes</p><pre><code class="language-mermaid">graph TD
  A --&gt; B</code></pre>"#,
    ),
    (
        r#"```widget
<div class="grid"><div class="stat"><small>Ingresos</small><b>1.240</b></div></div>
```"#,
        r#"<h1>Ida y vuelta</h1><p>Antes</p><pre><code class="language-widget">&lt;div class="grid"&gt;&lt;div class="stat"&gt;&lt;small&gt;Ingresos&lt;/small&gt;&lt;b&gt;1.240&lt;/b&gt;&lt;/div&gt;&lt;/div&gt;</code></pre>"#,
    ),
    (
        r#"$$
x^2 + y^2
$$"#,
        r#"<h1>Ida y vuelta</h1><p>Antes</p><p><math display="block" alttext="x^2 + y^2"><msup><mi>x</mi><mn>2</mn></msup><mo>+</mo><msup><mi>y</mi><mn>2</mn></msup></math></p>"#,
    ),
];

#[test]
fn each_block_copied_from_tisty_comes_back_through_its_html_as_written() {
    for (block, html) in COPIED {
        let back = arrived(&from_pasted_html(html)).body;
        assert_eq!(
            back.trim(),
            format!("# Ida y vuelta\n\nAntes\n\n{block}"),
            "{html}"
        );
    }
}

// A fold comes back in Tisty's own fence for it, which the page draws as the same fold.
#[test]
fn a_nested_fold_copied_from_tisty_comes_back_as_the_same_folds() {
    let html = "<details><summary>Afuera</summary><p>Lo de afuera.</p><details><summary>Adentro</summary><p>Lo de adentro.</p></details></details>";
    let back = arrived(&from_pasted_html(html)).body;
    assert_eq!(
        back.trim(),
        ":::details Afuera\n\nLo de afuera.\n\n:::details Adentro\n\nLo de adentro.\n\n:::\n\n:::"
    );
}

#[test]
fn a_table_leans_as_its_head_says_and_never_as_a_spreadsheet_leans_its_cells() {
    let html = r#"<table><thead><tr><th align="center">A</th><th style="text-align: right">B</th><th>C</th></tr></thead><tbody><tr><td align="left">1</td><td>2</td><td align="right">3</td></tr></tbody></table>"#;
    let back = arrived(&from_pasted_html(html)).body;
    assert!(back.contains("| :-: | --: | - |"), "{back}");
}
