use std::io::Read;
use std::path::Path;

const TEXT_KINDS: [&str; 14] = [
    "md", "markdown", "txt", "text", "csv", "tsv", "json", "jsonl", "yaml", "yml", "xml", "html",
    "htm", "log",
];

const CHUNK: usize = 64 * 1024;
const MARK: char = '\u{feff}';

pub fn kind_of(leaf: &str) -> String {
    match leaf.rsplit_once('.') {
        Some((_, kind)) if !kind.is_empty() => kind.to_ascii_lowercase(),
        _ => "file".into(),
    }
}

pub fn read_as_text(leaf: &str) -> bool {
    TEXT_KINDS.contains(&kind_of(leaf).as_str())
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Part {
    pub text: String,
    pub skipped: usize,
    pub more: bool,
    pub broken_at: Option<usize>,
}

/// Read a part at a time, so an attached CSV of any size never sits whole in memory.
pub fn part(at: &Path, skip: usize, take: usize) -> std::io::Result<Part> {
    let mut file = std::fs::File::open(at)?;
    let mut part = Part::default();
    let mut held: Vec<u8> = Vec::with_capacity(CHUNK);
    let mut chunk = vec![0u8; CHUNK];
    let mut seen = 0usize;
    let mut taken = 0usize;
    let mut first = true;
    loop {
        let read = file.read(&mut chunk)?;
        if read == 0 {
            if !held.is_empty() {
                part.broken_at = Some(seen);
            }
            return Ok(part);
        }
        held.extend_from_slice(&chunk[..read]);
        let (good, broken) = match std::str::from_utf8(&held) {
            Ok(all) => (all, false),
            Err(cut) => {
                let good = std::str::from_utf8(&held[..cut.valid_up_to()]).unwrap_or_default();
                (good, cut.error_len().is_some())
            }
        };
        let used = good.len();
        for one in good.chars() {
            if std::mem::take(&mut first) && one == MARK {
                continue;
            }
            if seen < skip {
                seen += 1;
                part.skipped += 1;
            } else if taken < take {
                part.text.push(one);
                seen += 1;
                taken += 1;
            } else {
                part.more = true;
                return Ok(part);
            }
        }
        if broken {
            part.broken_at = Some(seen);
            return Ok(part);
        }
        held.drain(..used);
    }
}

#[cfg(test)]
#[path = "attached_text_test.rs"]
mod tests;
