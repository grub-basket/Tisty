// The language the dictionary carries every other into.
pub(crate) const ENGLISH: &str = "en";

struct Teller {
    code: &'static str,
    tells: Vec<&'static str>,
    marks: &'static str,
}

// A language that wrote no little words of its own would read English's, so it is left out: it tells nothing.
fn tellers() -> &'static [Teller] {
    static MADE: std::sync::LazyLock<Vec<Teller>> = std::sync::LazyLock::new(|| {
        let own = crate::i18n::found(crate::i18n::FALLBACK, "spoken.tells");
        crate::i18n::languages()
            .filter_map(|code| {
                let tells = crate::i18n::found(code, "spoken.tells")?;
                (code == crate::i18n::FALLBACK || Some(tells) != own).then(|| Teller {
                    code,
                    tells: tells.split_whitespace().collect(),
                    marks: crate::i18n::found(code, "spoken.marks").unwrap_or_default(),
                })
            })
            .collect()
    });
    &MADE
}

/// The code of a language whose little words are known, when the text names one.
pub(crate) fn known(code: &str) -> Option<&'static str> {
    tellers()
        .iter()
        .find(|one| one.code == code)
        .map(|one| one.code)
}

// The words that say nothing tell the language, so the round reads them before they are dropped.
pub(crate) fn guessed(texts: &[&str]) -> Option<&'static str> {
    let scores: Vec<usize> = tellers()
        .iter()
        .map(|teller| {
            texts
                .iter()
                .flat_map(|text| text.split(|one: char| !one.is_alphanumeric()))
                .filter(|word| {
                    teller
                        .tells
                        .iter()
                        .any(|one| one.eq_ignore_ascii_case(word))
                })
                .count()
        })
        .collect();
    let best = scores.iter().copied().max().unwrap_or(0);
    let leaders: Vec<&Teller> = tellers()
        .iter()
        .zip(&scores)
        .filter_map(|(teller, score)| (*score == best).then_some(teller))
        .collect();
    if let [only] = leaders.as_slice()
        && best > 0
    {
        return Some(only.code);
    }
    // A tie is settled by a mark only one of the tied languages writes with.
    let marked: Vec<&Teller> = leaders
        .into_iter()
        .filter(|teller| {
            texts
                .iter()
                .any(|text| text.chars().any(|one| teller.marks.contains(one)))
        })
        .collect();
    match marked.as_slice() {
        [only] => Some(only.code),
        _ => None,
    }
}

#[cfg(test)]
#[path = "spoken_test.rs"]
mod tests;
