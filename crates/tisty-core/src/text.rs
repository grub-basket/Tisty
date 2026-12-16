pub fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn plainly(text: &str) -> String {
    composed(
        &text
            .chars()
            .filter(|c| {
                !c.is_control() && !matches!(*c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
            })
            .collect::<String>(),
    )
    .trim()
    .chars()
    .take(120)
    .collect()
}

/// A title only of spaces and marks that draw nothing names nothing, so it reads as untitled.
pub fn title_said(text: &str) -> String {
    let said = plainly(text);
    match said.chars().all(drawn_blank) {
        true => String::new(),
        false => said,
    }
}

fn drawn_blank(c: char) -> bool {
    c.is_whitespace()
        || matches!(
            c,
            '\u{00ad}'
                | '\u{034f}'
                | '\u{200b}'..='\u{200d}'
                | '\u{2060}'..='\u{2064}'
                | '\u{206a}'..='\u{206f}'
                | '\u{fe00}'..='\u{fe0f}'
                | '\u{e0000}'..='\u{e007f}'
                | '\u{feff}'
                | '\u{180e}'
                | '\u{115f}'
                | '\u{1160}'
                | '\u{3164}'
                | '\u{ffa0}'
                | '\u{2800}'
        )
}

pub fn folded(text: &str) -> String {
    use unicode_normalization::UnicodeNormalization;
    // Only the width forms take NFKC, which would also read `①` as `1`.
    let mut wide = String::with_capacity(text.len());
    for one in text.chars() {
        match one as u32 {
            0x3000 | 0xFF01..=0xFFEE => wide.extend(one.to_string().nfkc()),
            _ => wide.push(one),
        }
    }
    let mut out = String::with_capacity(wide.len());
    for one in wide
        .to_lowercase()
        .nfd()
        .filter(|c| !matches!(*c as u32, 0x0300..=0x036F))
    {
        match out
            .chars()
            .next_back()
            .and_then(|before| voiced(before, one))
        {
            Some(kana) => {
                out.pop();
                out.push(kana);
            }
            None => out.push(one),
        }
    }
    out
}

fn voiced(kana: char, mark: char) -> Option<char> {
    let kana_with_dakuten =
        matches!(kana as u32, 0x3040..=0x30FF) && matches!(mark, '\u{3099}' | '\u{309A}');
    kana_with_dakuten
        .then(|| unicode_normalization::char::compose(kana, mark))
        .flatten()
}

pub const TERMS_AT_MOST: usize = 12;

pub fn terms(query: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut word = String::new();
    let mut quoted = false;

    for c in folded(query).chars() {
        match c {
            '"' | '\u{201c}' | '\u{201d}' => {
                if !word.is_empty() {
                    found.push(std::mem::take(&mut word));
                }
                quoted = !quoted;
            }
            c if c.is_whitespace() && !quoted => {
                if !word.is_empty() {
                    found.push(std::mem::take(&mut word));
                }
            }
            c => word.push(c),
        }
        if found.len() >= TERMS_AT_MOST {
            return found;
        }
    }
    if !word.is_empty() {
        found.push(word);
    }
    found
}

pub use tisty_markdown::tags::composed;

pub fn subject(title: &str) -> String {
    let plain = |one: char| !one.is_alphanumeric();
    let bare = title.trim_matches(plain);
    let bare = without_ticket(bare).map_or(bare, |rest| rest.trim_matches(plain));
    one_line(&folded(bare))
}

fn without_ticket(title: &str) -> Option<&str> {
    let letters = title.chars().take_while(char::is_ascii_uppercase).count();
    let rest = title[letters..].strip_prefix('-')?;
    let digits = rest.chars().take_while(char::is_ascii_digit).count();
    let after = &rest[digits..];
    (letters >= 2
        && digits > 0
        && after
            .chars()
            .next()
            .is_none_or(|one| !one.is_alphanumeric()))
    .then_some(after)
}

#[cfg(test)]
#[path = "text_test.rs"]
mod tests;

// Words that say nothing of a subject would make every title and folder look alike.
const EMPTY: [&str; 20] = [
    "and", "for", "the", "with", "from", "into", "por", "con", "del", "para", "los", "las", "una",
    "que", "sin", "sus", "como", "este", "esta", "entre",
];

/// Every word, numbers and short ones too, so markup around them decides nothing.
pub fn worded(said: &str) -> String {
    folded(said)
        .split(|one: char| !one.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn telling(said: &str) -> Vec<String> {
    folded(said)
        .split(|one: char| !one.is_alphanumeric())
        .filter(|one| one.chars().count() >= 3)
        .filter(|one| !one.chars().all(|c| c.is_ascii_digit()))
        .filter(|one| !EMPTY.contains(one))
        .map(str::to_string)
        .collect()
}
