const SYMBOLS: &[(&str, &str)] = &[
    ("Delta", "Δ"),
    ("Gamma", "Γ"),
    ("Lambda", "Λ"),
    ("Leftarrow", "⇐"),
    ("Leftrightarrow", "⇔"),
    ("Omega", "Ω"),
    ("Phi", "Φ"),
    ("Pi", "Π"),
    ("Psi", "Ψ"),
    ("Rightarrow", "⇒"),
    ("Sigma", "Σ"),
    ("Theta", "Θ"),
    ("Upsilon", "Υ"),
    ("Xi", "Ξ"),
    ("alpha", "α"),
    ("approx", "≈"),
    ("beta", "β"),
    ("cap", "∩"),
    ("cdot", "·"),
    ("cdots", "…"),
    ("chi", "χ"),
    ("circ", "∘"),
    ("cup", "∪"),
    ("degree", "°"),
    ("delta", "δ"),
    ("div", "÷"),
    ("dots", "…"),
    ("emptyset", "∅"),
    ("epsilon", "ε"),
    ("equiv", "≡"),
    ("eta", "η"),
    ("exists", "∃"),
    ("forall", "∀"),
    ("gamma", "γ"),
    ("ge", "≥"),
    ("geq", "≥"),
    ("gets", "←"),
    ("in", "∈"),
    ("infty", "∞"),
    ("int", "∫"),
    ("iota", "ι"),
    ("kappa", "κ"),
    ("lambda", "λ"),
    ("land", "∧"),
    ("ldots", "…"),
    ("le", "≤"),
    ("leftarrow", "←"),
    ("leftrightarrow", "↔"),
    ("leq", "≤"),
    ("lor", "∨"),
    ("mp", "∓"),
    ("mu", "μ"),
    ("nabla", "∇"),
    ("ne", "≠"),
    ("neg", "¬"),
    ("neq", "≠"),
    ("notin", "∉"),
    ("nu", "ν"),
    ("omega", "ω"),
    ("partial", "∂"),
    ("phi", "φ"),
    ("pi", "π"),
    ("pm", "±"),
    ("prod", "∏"),
    ("propto", "∝"),
    ("psi", "ψ"),
    ("rho", "ρ"),
    ("rightarrow", "→"),
    ("sigma", "σ"),
    ("sim", "∼"),
    ("subset", "⊂"),
    ("subseteq", "⊆"),
    ("sum", "∑"),
    ("tau", "τ"),
    ("theta", "θ"),
    ("times", "×"),
    ("to", "→"),
    ("upsilon", "υ"),
    ("varepsilon", "ε"),
    ("varphi", "φ"),
    ("xi", "ξ"),
    ("zeta", "ζ"),
];

const WRAPPERS: &[&str] = &[
    "bar",
    "boldsymbol",
    "dot",
    "hat",
    "mathbb",
    "mathbf",
    "mathcal",
    "mathit",
    "mathrm",
    "mathsf",
    "mathtt",
    "operatorname",
    "overline",
    "text",
    "textbf",
    "textit",
    "textrm",
    "tilde",
    "vec",
];

const SPACES: &[&str] = &["quad", "qquad"];
const SILENT: &[&str] = &["left", "right", "displaystyle", "limits", "big", "Big"];

const DOWN: (&str, &str) = (
    "0123456789+-=()aehijklmnoprstuvx",
    "₀₁₂₃₄₅₆₇₈₉₊₋₌₍₎ₐₑₕᵢⱼₖₗₘₙₒₚᵣₛₜᵤᵥₓ",
);
const UP: (&str, &str) = ("0123456789+-=()in", "⁰¹²³⁴⁵⁶⁷⁸⁹⁺⁻⁼⁽⁾ⁱⁿ");

const DEEPEST: usize = 24;
const LONGEST: usize = 4 * 1024;

pub(crate) fn spoken(tex: &str) -> String {
    if tex.len() > LONGEST {
        return tex.to_string();
    }
    let mut reader = Reader {
        chars: tex.chars().collect(),
        at: 0,
        depth: 0,
    };
    let mut out = String::new();
    while reader.at < reader.chars.len() {
        out.push_str(&reader.item());
    }
    out
}

struct Reader {
    chars: Vec<char>,
    at: usize,
    depth: usize,
}

impl Reader {
    fn item(&mut self) -> String {
        let one = self.chars[self.at];
        self.at += 1;
        if self.depth >= DEEPEST {
            return match one {
                '{' | '}' => String::new(),
                _ => one.to_string(),
            };
        }
        self.depth += 1;
        let read = match one {
            '\\' => self.command(),
            '{' => self.group_rest(),
            '}' => String::new(),
            '_' => shifted(&self.argument(), DOWN, '_'),
            '^' => shifted(&self.argument(), UP, '^'),
            '~' => " ".to_string(),
            _ => one.to_string(),
        };
        self.depth -= 1;
        read
    }

    fn group_rest(&mut self) -> String {
        let mut out = String::new();
        while self.at < self.chars.len() && self.chars[self.at] != '}' {
            out.push_str(&self.item());
        }
        self.at = (self.at + 1).min(self.chars.len());
        out
    }

    fn argument(&mut self) -> String {
        while self.chars.get(self.at) == Some(&' ') {
            self.at += 1;
        }
        if self.at >= self.chars.len() {
            return String::new();
        }
        self.item()
    }

    fn command(&mut self) -> String {
        let start = self.at;
        while self
            .chars
            .get(self.at)
            .is_some_and(char::is_ascii_alphabetic)
        {
            self.at += 1;
        }
        if self.at == start {
            let Some(&one) = self.chars.get(self.at) else {
                return String::new();
            };
            self.at += 1;
            return match one {
                ',' | ';' | ':' | ' ' | '\\' => " ".to_string(),
                '!' => String::new(),
                _ => one.to_string(),
            };
        }
        let name: String = self.chars[start..self.at].iter().collect();
        let spaced = self.chars.get(self.at) == Some(&' ');
        while self.chars.get(self.at) == Some(&' ') {
            self.at += 1;
        }
        let gap = if spaced { " " } else { "" };
        if let Ok(found) = SYMBOLS.binary_search_by_key(&name.as_str(), |(key, _)| key) {
            let symbol = SYMBOLS[found].1;
            let greek = symbol
                .chars()
                .all(|one| ('\u{370}'..='\u{3ff}').contains(&one));
            return format!("{symbol}{}", if greek { "" } else { gap });
        }
        match name.as_str() {
            "frac" | "dfrac" | "tfrac" => {
                let over = self.argument();
                let under = self.argument();
                format!("{}/{}", wrapped(&over), wrapped(&under))
            }
            "sqrt" => format!("√{}", wrapped(&self.argument())),
            "begin" | "end" => {
                self.argument();
                String::new()
            }
            known if WRAPPERS.contains(&known) => self.argument(),
            known if SPACES.contains(&known) => " ".to_string(),
            known if SILENT.contains(&known) => String::new(),
            _ => format!("{name}{gap}"),
        }
    }
}

fn wrapped(said: &str) -> String {
    if said.chars().count() > 1 && said.chars().any(|one| " +-−±·×/".contains(one)) {
        format!("({said})")
    } else {
        said.to_string()
    }
}

fn shifted(said: &str, (from, to): (&str, &str), mark: char) -> String {
    let moved: Option<String> = said
        .chars()
        .map(|one| {
            from.chars()
                .position(|key| key == one)
                .and_then(|at| to.chars().nth(at))
        })
        .collect();
    match moved {
        Some(done) if !done.is_empty() => done,
        _ if said.chars().count() > 1 => format!("{mark}({said})"),
        _ => format!("{mark}{said}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_symbols_stay_in_order_to_be_found() {
        assert!(SYMBOLS.windows(2).all(|pair| pair[0].0 < pair[1].0));
    }

    #[test]
    fn a_formula_reads_as_the_symbols_it_draws() {
        assert_eq!(spoken(r"a = \Delta v / \Delta t"), "a = Δv / Δt");
        assert_eq!(spoken(r"\mathrm{H_2SO_4}"), "H₂SO₄");
        assert_eq!(spoken(r"x_{max} + y^{2n}"), "xₘₐₓ + y²ⁿ");
        assert_eq!(spoken(r"\frac{a+b}{2}"), "(a+b)/2");
        assert_eq!(spoken(r"\sqrt{x}\,\unknown"), "√x unknown");
        assert_eq!(spoken(r"\left( 5\% \right)"), "( 5% )");
        assert_eq!(spoken(r"a^"), "a^");
        assert_eq!(spoken("x}{"), "x");
        assert_eq!(spoken(r"x_{\mathrm{total}}"), "xₜₒₜₐₗ");
        assert_eq!(spoken(r"x_{bc}"), "x_(bc)");
        assert_eq!(spoken(r"\hat{x} \begin{pmatrix} a \end{pmatrix}"), "x  a ");
    }

    #[test]
    fn a_formula_nested_past_reason_reads_without_running_out_of_stack() {
        for deep in ["^".repeat(4000), "{".repeat(4000), r"\frac".repeat(800)] {
            let said = spoken(&deep);
            assert!(said.len() <= deep.len() * 4, "{}", said.len());
        }
        let long = "{".repeat(10_000);
        assert_eq!(spoken(&long), long);
    }
}
