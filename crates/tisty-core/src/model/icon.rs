pub use tisty_markdown::vocab::ICONS;

/// How many of ICONS each family takes, in order: the window rules the picker off these cuts.
pub const FAMILIES: &[(&str, usize)] = &[
    ("home", 105),
    ("table", 62),
    ("work", 70),
    ("dev", 106),
    ("gear", 51),
    ("account", 65),
    ("talk", 40),
    ("file", 63),
    ("body", 81),
    ("money", 78),
    ("away", 103),
    ("study", 101),
    ("media", 50),
    ("wild", 89),
    ("thing", 91),
    ("symbol", 226),
];

const MARK_AT_MOST: usize = 8;

/// How many near names a refusal or a search offers for one Tisty does not draw.
pub const NEAR_AT_MOST: usize = 6;

/// Each family by name with the names it holds, cut from ICONS in order.
pub fn families() -> impl Iterator<Item = (&'static str, &'static [&'static str])> {
    FAMILIES.iter().scan(0, |from, (family, many)| {
        let held = ICONS.get(*from..*from + many).unwrap_or_default();
        *from += many;
        Some((*family, held))
    })
}

pub fn family(name: &str) -> Option<&'static [&'static str]> {
    families()
        .find(|(family, _)| family.eq_ignore_ascii_case(name.trim()))
        .map(|(_, held)| held)
}

/// The names nearest to one Tisty does not draw: those holding it or held in it first, then
/// those a letter or two away (one for a short word), each once.
pub fn near(key: &str, at_most: usize) -> Vec<&'static str> {
    let key = key.trim().to_lowercase();
    if key.is_empty() {
        return Vec::new();
    }
    let reach = if key.chars().count() <= 4 { 1 } else { 2 };
    let mut ranked: Vec<(usize, usize, &str)> = ICONS
        .iter()
        .enumerate()
        .filter_map(|(at, name)| {
            let apart = if name.contains(key.as_str()) || (key.contains(name) && name.len() > 2) {
                0
            } else {
                apart(&key, name)
            };
            (apart <= reach).then_some((apart, at, *name))
        })
        .collect();
    ranked.sort();
    ranked
        .into_iter()
        .take(at_most)
        .map(|(_, _, name)| name)
        .collect()
}

// How many letters one word must change to become the other, two swapped letters counting once.
fn apart(one: &str, other: &str) -> usize {
    let a: Vec<char> = one.chars().collect();
    let b: Vec<char> = other.chars().collect();
    let mut grid = vec![vec![0usize; b.len() + 1]; a.len() + 1];
    for (i, row) in grid.iter_mut().enumerate() {
        row[0] = i;
    }
    for (j, cell) in grid[0].iter_mut().enumerate() {
        *cell = j;
    }
    for i in 1..=a.len() {
        for j in 1..=b.len() {
            let cost = usize::from(a[i - 1] != b[j - 1]);
            let mut best = (grid[i - 1][j] + 1)
                .min(grid[i][j - 1] + 1)
                .min(grid[i - 1][j - 1] + cost);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                best = best.min(grid[i - 2][j - 2] + 1);
            }
            grid[i][j] = best;
        }
    }
    grid[a.len()][b.len()]
}

pub fn known(key: &str) -> bool {
    kept(key).is_some()
}

pub fn kept(key: &str) -> Option<String> {
    if let Some(named) = ICONS.iter().copied().find(|named| *named == key) {
        return Some(named.to_string());
    }
    a_mark(key).then(|| key.to_string())
}

pub fn a_mark(key: &str) -> bool {
    let many = key.chars().count();
    if many == 0 || many > MARK_AT_MOST {
        return false;
    }
    if key.chars().any(|one| one as u32 == 0x20E3) {
        return keyed(key);
    }
    key.chars().next().is_some_and(drawn) && key.chars().all(|one| drawn(one) || joins(one))
}

fn keyed(key: &str) -> bool {
    let capped = |one: char| one.is_ascii_digit() || one == '#' || one == '*';
    key.chars().next().is_some_and(capped) && key.chars().all(|one| capped(one) || joins(one))
}

fn drawn(one: char) -> bool {
    matches!(one as u32,
        0x00A9 | 0x00AE | 0x203C | 0x2049 | 0x2122 | 0x2139
        | 0x2194..=0x21AA | 0x231A..=0x231B | 0x2328
        | 0x23CF..=0x23FA | 0x24C2 | 0x25AA..=0x25FE
        | 0x2600..=0x27BF | 0x2934..=0x2935 | 0x2B00..=0x2BFF
        | 0x3030 | 0x303D | 0x3297 | 0x3299
        | 0x1F000..=0x1FAFF)
}

fn joins(one: char) -> bool {
    matches!(one as u32, 0xFE0F | 0x200D | 0x20E3 | 0x1F3FB..=0x1F3FF | 0xE0020..=0xE007F)
}

#[cfg(test)]
#[path = "icon_test.rs"]
mod tests;
