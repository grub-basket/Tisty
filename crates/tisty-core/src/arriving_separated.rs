// Fewer rows than this are as likely a sentence with commas in it as a table.
const CSV_ROWS: usize = 3;
const CSV_FIELDS: usize = 3;

/// Rows copied out of a spreadsheet as plain text, a tab between their cells, as a Markdown table.
pub fn tabbed_table(text: &str) -> Option<String> {
    let lines: Vec<&str> = text.trim_matches('\n').lines().collect();
    tabbed(&lines)
        .or_else(|| quoted_tabbed(text))
        .map(|rows| drawn(&rows))
}

// Excel quotes a cell that holds a line break, a tab or a quote, and doubles the quotes inside it.
fn quoted_tabbed(text: &str) -> Option<Vec<Vec<String>>> {
    let text = text.replace("\r\n", "\n");
    let text = text.trim_matches('\n');
    if !text.contains('"') || text.lines().all(|one| one.starts_with('\t')) {
        return None;
    }
    let mut rows = vec![vec![String::new()]];
    let mut chars = text.chars().peekable();
    while let Some(one) = chars.next() {
        let row = rows.last_mut()?;
        let field = row.last_mut()?;
        match one {
            '"' if field.is_empty() => {
                loop {
                    match chars.next()? {
                        '"' if chars.peek() == Some(&'"') => {
                            chars.next();
                            field.push('"');
                        }
                        '"' => break,
                        inside => field.push(inside),
                    }
                }
                if chars
                    .peek()
                    .is_some_and(|next| !matches!(next, '\t' | '\n'))
                {
                    return None;
                }
            }
            '\t' => row.push(String::new()),
            '\n' => rows.push(vec![String::new()]),
            _ => field.push(one),
        }
    }
    let wide = rows.first()?.len();
    (rows.len() >= 2 && wide >= 2 && rows.iter().all(|one| one.len() == wide)).then_some(rows)
}

/// Rows written as CSV, a comma between their cells and quotes around a cell that holds one.
pub fn comma_table(text: &str) -> Option<String> {
    let lines: Vec<&str> = text.trim_matches('\n').lines().collect();
    commas(&lines).map(|rows| drawn(&rows))
}

// Every line opening on a tab is indented code; a head alone may, over a spreadsheet's empty corner.
fn tabbed(lines: &[&str]) -> Option<Vec<Vec<String>>> {
    if lines.iter().all(|one| one.starts_with('\t')) {
        return None;
    }
    let tabs = lines.first()?.matches('\t').count();
    let even =
        lines.len() >= 2 && tabs > 0 && lines.iter().all(|one| one.matches('\t').count() == tabs);
    even.then(|| {
        lines
            .iter()
            .map(|one| one.split('\t').map(str::to_string).collect())
            .collect()
    })
}

fn commas(lines: &[&str]) -> Option<Vec<Vec<String>>> {
    if lines.len() < CSV_ROWS {
        return None;
    }
    if lines.iter().any(|one| called(one) || opens_a_block(one)) {
        return None;
    }
    let rows: Vec<Vec<String>> = lines.iter().map(|one| fields(one)).collect::<Option<_>>()?;
    let wide = rows.first()?.len();
    (wide >= CSV_FIELDS && rows.iter().all(|one| one.len() == wide)).then_some(rows)
}

// A list, a heading or a quote whose lines carry commas is still what its marks say it is.
fn opens_a_block(line: &str) -> bool {
    let flat = line.trim_start();
    super::pasted::itemed(line)
        || flat.starts_with("# ")
        || flat.starts_with("> ")
        || flat.starts_with(['•', '◦', '▪', '‣'])
}

// A line that opens on a call, `foo(a, b)`, is code; a bracket in a heading, `Monto (USD)`, is not.
fn called(line: &str) -> bool {
    let line = line.trim();
    line.find('(').is_some_and(|at| {
        at > 0
            && line[..at]
                .chars()
                .all(|one| one.is_alphanumeric() || "_.:".contains(one))
    })
}

// A field in quotes may hold commas, and two quotes in a row are one; a quote left open is not a CSV line.
fn fields(line: &str) -> Option<Vec<String>> {
    let mut all = vec![String::new()];
    let mut quoted = false;
    let mut chars = line.chars().peekable();
    while let Some(one) = chars.next() {
        let field = all.last_mut()?;
        match one {
            '"' if quoted && chars.peek() == Some(&'"') => {
                field.push('"');
                chars.next();
            }
            '"' if quoted || field.trim().is_empty() => quoted = !quoted,
            ',' if !quoted => all.push(String::new()),
            // Code's punctuation outside quotes says these are lines of code that happen to hold commas.
            '{' | '}' | ';' if !quoted => return None,
            // Code spaces its `=`; data glues it, as in `?id=4` or `abc==`.
            '=' if !quoted
                && (field.ends_with(char::is_whitespace)
                    || chars.peek().is_some_and(|next| next.is_whitespace())) =>
            {
                return None;
            }
            _ => field.push(one),
        }
    }
    (!quoted).then_some(all)
}

fn drawn(rows: &[Vec<String>]) -> String {
    let cell = |said: &str| {
        said.lines()
            .map(str::trim)
            .filter(|one| !one.is_empty())
            .collect::<Vec<_>>()
            .join(" ")
            .replace('|', "\\|")
    };
    let mut said: Vec<Vec<String>> = rows
        .iter()
        .map(|row| row.iter().map(|one| cell(one)).collect())
        .collect();
    if let Some((head, body)) = said.split_first_mut() {
        tisty_markdown::typed_pasted(head, body);
    }
    let mut out = Vec::new();
    for (at, row) in said.iter().enumerate() {
        out.push(format!("| {} |", row.join(" | ")));
        if at == 0 {
            out.push(format!("|{}", " --- |".repeat(row.len())));
        }
    }
    out.join("\n")
}
