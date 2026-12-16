const KINDS: [&str; 6] = ["note", "tip", "important", "warning", "caution", "idea"];

// A copy from Tisty draws a task's box as a glyph and says a callout's kind as its quote's first bold line.
pub(super) fn signed(said: &str) -> String {
    let lines: Vec<&str> = said.split('\n').collect();
    let mut out: Vec<String> = Vec::with_capacity(lines.len());
    let mut fence: Option<&str> = None;
    let mut at = 0;
    while at < lines.len() {
        let line = lines[at];
        at += 1;
        let flat = line.trim_start();
        let mark = ["```", "~~~"].into_iter().find(|one| flat.starts_with(one));
        match (fence, mark) {
            (Some(open), Some(mark)) if mark == open => fence = None,
            (None, Some(mark)) => fence = Some(mark),
            _ => {}
        }
        if fence.is_some() || mark.is_some() {
            out.push(line.to_string());
            continue;
        }
        let before = out.last().map_or("", String::as_str);
        let callout = called(line).filter(|(quote, _)| !opens_with(before, quote));
        if let Some((quote, kind)) = callout {
            let next = lines.get(at).copied().unwrap_or_default();
            let more = lines.get(at + 1).is_some_and(|one| opens_with(one, &quote));
            if next.trim_end() == quote.trim_end() && more {
                out.push(format!("{quote}[!{}]", kind.to_ascii_uppercase()));
                at += 1;
                continue;
            }
        }
        out.push(boxed(line));
    }
    out.join("\n")
}

fn opens_with(line: &str, quote: &str) -> bool {
    line.trim_start().starts_with(quote.trim())
}

fn called(line: &str) -> Option<(String, &'static str)> {
    let flat = line.trim_start();
    let words = flat.trim_start_matches(['>', ' ']);
    if words.len() == flat.len() {
        return None;
    }
    let quote = &line[..line.len() - words.len()];
    let name = ["**", "__"]
        .into_iter()
        .find_map(|bold| words.trim_end().strip_prefix(bold)?.strip_suffix(bold))?;
    let kind = KINDS
        .into_iter()
        .find(|one| one.eq_ignore_ascii_case(name.trim()))?;
    Some((quote.to_string(), kind))
}

fn boxed(line: &str) -> String {
    let flat = line.trim_start();
    let digits = flat.len()
        - flat
            .trim_start_matches(|one: char| one.is_ascii_digit())
            .len();
    let rest = match digits {
        0 => flat.strip_prefix(['-', '*', '+']),
        _ => flat[digits..].strip_prefix(['.', ')']),
    };
    let Some(words) = rest.filter(|one| one.starts_with(' ')).map(str::trim_start) else {
        return line.to_string();
    };
    let mut letters = words.chars();
    let ticked = match letters.next() {
        Some('☐') => "[ ]",
        Some('☑' | '☒') => "[x]",
        _ => return line.to_string(),
    };
    let after = letters.as_str();
    if !after.starts_with(' ') {
        return line.to_string();
    }
    format!("{}{ticked}{after}", &line[..line.len() - words.len()])
}

#[cfg(test)]
#[path = "arriving_signs_test.rs"]
mod tests;
