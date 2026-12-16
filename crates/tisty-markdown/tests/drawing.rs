#![cfg(feature = "math")]

use tisty_markdown::math;

#[test]
fn a_formula_from_the_guide_becomes_mathml_the_system_draws() {
    let block = math::mathml(r"\sum_{i=1}^{n} i = \frac{n(n+1)}{2}", true).expect("a formula");
    assert!(block.starts_with("<math"));
    assert!(block.contains("display=\"block\""));
    let inline = math::mathml(r"x^2", false).expect("a formula");
    assert!(!inline.contains("display=\"block\""));
}

#[test]
fn a_formula_that_cannot_be_read_draws_nothing() {
    assert_eq!(math::mathml(r"\frac{1}{", true), None);
    assert_eq!(math::mathml("   ", true), None);
    assert_eq!(math::mathml(&"x".repeat(9 * 1024), true), None);
}

#[test]
fn words_inside_a_formula_never_become_markup() {
    let said = math::mathml(r"\text{<script>alert(1)</script>}", true).expect("a formula");
    assert!(!said.contains("<script"));
}

#[test]
fn the_spacing_measure_after_a_line_break_is_left_out_of_the_formula() {
    for latex in [
        r"\begin{aligned} a &= 1 \\[4pt] b &= 2 \end{aligned}",
        r"\begin{aligned} a &= 1 \\ [2 mm] b &= 2 \end{aligned}",
        r"\begin{aligned} a &= 1 \\[-1.5em] b &= 2 \end{aligned}",
    ] {
        let said = drawn(&math::mathml(latex, true).expect("a formula"));
        assert!(
            !said.contains("<mtext") && !said.contains("<mi>pt<") && !said.contains("<mi>m</mi>"),
            "{said}"
        );
        assert!(!said.contains('['), "{said}");
        assert_eq!(said.matches("<mtr").count(), 2, "{said}");
    }
}

#[test]
fn a_bracket_that_is_not_a_measure_stays_in_the_formula() {
    let said = math::mathml(r"a \\[x] b", false).expect("a formula");
    assert!(said.contains('[') && said.contains('x'), "{said}");
    let odd = math::mathml(r"a \\\[4pt] b", false);
    assert!(
        odd.as_ref().is_none_or(|said| said.contains("4")),
        "{odd:?}"
    );
    let apart = math::mathml("a \\\\\n[4pt] b", false).expect("a formula");
    assert!(apart.contains('['), "{apart}");
}

#[test]
fn only_a_real_measure_after_a_line_break_is_dropped() {
    for latex in [r"a \\[.pt] b", r"a \\[--4pt] b"] {
        let said = math::mathml(latex, false).expect("a formula");
        assert!(said.contains('['), "{latex}: {said}");
    }
    for latex in [r"a \\[4pt] b", r"a \\[-1.5em] b"] {
        let said = drawn(&math::mathml(latex, false).expect("a formula"));
        assert!(!said.contains('['), "{latex}: {said}");
    }
}

// What the formula draws, past the TeX it keeps in `data-tex`.
fn drawn(said: &str) -> String {
    said.split_once('>')
        .map_or(said, |(_, rest)| rest)
        .to_string()
}

#[test]
fn a_formula_keeps_the_tex_it_was_written_in() {
    let said = math::mathml(r"x < \frac{1}{2}", true).expect("a formula");
    assert!(
        said.starts_with(r#"<math data-tex="x &lt; \frac{1}{2}""#),
        "{said}"
    );
}
