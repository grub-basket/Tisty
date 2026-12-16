use std::borrow::Cow;

use math_core::{LatexToMathML, MathCoreConfig, MathDisplay};

const AT_MOST: usize = 8 * 1024;

pub fn mathml(latex: &str, block: bool) -> Option<String> {
    if latex.trim().is_empty() || latex.len() > AT_MOST {
        return None;
    }
    let config = MathCoreConfig {
        ignore_unknown_commands: true,
        ..Default::default()
    };
    let display = if block {
        MathDisplay::Block
    } else {
        MathDisplay::Inline
    };
    crate::guarded(|| {
        let converter = LatexToMathML::new(config, Vec::new()).ok()?;
        converter
            .convert_with_local_state(&unspaced(latex), display)
            .ok()
            .map(|done| written_in(&done.mathml, latex))
    })
}

// The formula keeps the TeX it was written in for a copy to carry; `alttext` would be read aloud instead of the formula.
fn written_in(mathml: &str, latex: &str) -> String {
    match mathml.strip_prefix("<math") {
        Some(rest) => format!(
            "<math data-tex=\"{}\"{rest}",
            crate::inline::escaped(latex.trim())
        ),
        None => mathml.to_string(),
    }
}

// math-core reads the space after a line break, `\\[4pt]`, as words, so the measure is left out.
fn unspaced(latex: &str) -> Cow<'_, str> {
    if !latex.contains("\\") {
        return Cow::Borrowed(latex);
    }
    let mut out = String::with_capacity(latex.len());
    let mut rest = latex;
    while let Some(at) = rest.find('\\') {
        let run = rest[at..].len() - rest[at..].trim_start_matches('\\').len();
        out.push_str(&rest[..at + run]);
        rest = &rest[at + run..];
        if run.is_multiple_of(2)
            && let Some(after) = measured(rest)
        {
            rest = after;
        }
    }
    out.push_str(rest);
    Cow::Owned(out)
}

fn measured(said: &str) -> Option<&str> {
    let inside = said.trim_start_matches([' ', '\t']).strip_prefix('[')?;
    let (size, after) = inside.split_once(']')?;
    let size = size.trim();
    let number = size.trim_start_matches(['-', '+']);
    let digits = number.len()
        - number
            .trim_start_matches(|one: char| one.is_ascii_digit() || one == '.')
            .len();
    let unit = number[digits..].trim();
    let signs = size.len() - number.len();
    let known = [
        "pt", "mm", "cm", "in", "ex", "em", "mu", "bp", "pc", "dd", "cc", "sp", "px",
    ];
    let counted = number[..digits].bytes().any(|one| one.is_ascii_digit());
    (counted && signs <= 1 && known.contains(&unit)).then_some(after)
}
