use std::path::{Path, PathBuf};

pub const FILE: &str = "features.toml";
pub const OVERRIDE: &str = "TISTY_FLAGS";
pub const CFG: &str = "tisty_flag";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Flag {
    pub name: String,
    pub on: bool,
}

// Strict on purpose: `app/src/flagsFile.ts` must read the file the same way, held to `fixtures/flags`.
pub fn parse(text: &str) -> Result<Vec<Flag>, String> {
    let mut flags: Vec<Flag> = Vec::new();
    let mut commented = false;
    for (at, raw) in text
        .strip_prefix('\u{feff}')
        .unwrap_or(text)
        .lines()
        .enumerate()
    {
        let line = bare(raw);
        let number = at + 1;
        if line.is_empty() {
            commented = false;
            continue;
        }
        if let Some(comment) = line.strip_prefix('#') {
            commented = !bare(comment).is_empty();
            continue;
        }
        let Some((name, value)) = line.split_once('=') else {
            return Err(format!(
                "line {number}: expected `name = true` or `name = false`"
            ));
        };
        let (name, value) = (bare(name), bare(value));
        if !named(name) {
            return Err(format!(
                "line {number}: `{name}` is no flag name; use lowercase letters, digits and `_`"
            ));
        }
        let on = match value {
            "true" => true,
            "false" => false,
            _ => return Err(format!("line {number}: `{name}` must be `true` or `false`")),
        };
        if !commented {
            return Err(format!(
                "line {number}: `{name}` needs a comment right above it on what it turns off and why"
            ));
        }
        if flags.iter().any(|one| one.name == name) {
            return Err(format!("line {number}: `{name}` is set twice"));
        }
        flags.push(Flag {
            name: name.to_string(),
            on,
        });
        commented = false;
    }
    Ok(flags)
}

// ASCII only: Rust's and JavaScript's `trim` disagree past it.
fn bare(text: &str) -> &str {
    text.trim_matches(|one: char| one.is_ascii_whitespace())
}

fn named(name: &str) -> bool {
    let mut letters = name.chars();
    letters
        .next()
        .is_some_and(|first| first.is_ascii_lowercase())
        && letters.all(|one| one.is_ascii_lowercase() || one.is_ascii_digit() || one == '_')
}

// `name` turns a flag on and `-name` turns it off, so CI can build either way.
pub fn turned_on(mut flags: Vec<Flag>, wanted: Option<&str>) -> Result<Vec<Flag>, String> {
    for name in wanted
        .unwrap_or_default()
        .split(',')
        .map(str::trim)
        .filter(|one| !one.is_empty())
    {
        let (name, on) = match name.strip_prefix('-') {
            Some(off) => (off.trim(), false),
            None => (name, true),
        };
        let Some(flag) = flags.iter_mut().find(|one| one.name == name) else {
            return Err(format!(
                "{OVERRIDE} names `{name}`, which {FILE} does not hold"
            ));
        };
        flag.on = on;
    }
    Ok(flags)
}

pub fn above(start: &Path) -> Result<PathBuf, String> {
    start
        .ancestors()
        .map(|one| one.join(FILE))
        .find(|one| one.is_file())
        .ok_or_else(|| format!("no {FILE} in {} or any folder above it", start.display()))
}

pub fn emit() {
    let manifest = std::env::var("CARGO_MANIFEST_DIR").expect("cargo sets CARGO_MANIFEST_DIR");
    let file = above(Path::new(&manifest)).unwrap_or_else(|why| panic!("\n{why}\n"));
    println!("cargo::rerun-if-changed={}", file.display());
    println!("cargo::rerun-if-env-changed={OVERRIDE}");
    let text = std::fs::read_to_string(&file)
        .unwrap_or_else(|why| panic!("\n{} could not be read: {why}\n", file.display()));
    let flags = parse(&text)
        .and_then(|flags| turned_on(flags, std::env::var(OVERRIDE).ok().as_deref()))
        .unwrap_or_else(|why| panic!("\n{}: {why}\n", file.display()));
    let names: Vec<String> = flags.iter().map(|one| format!("{:?}", one.name)).collect();
    println!(
        "cargo::rustc-check-cfg=cfg({CFG}, values({}))",
        names.join(", ")
    );
    for flag in flags.iter().filter(|one| one.on) {
        println!("cargo::rustc-cfg={CFG}={:?}", flag.name);
    }
}

#[cfg(test)]
#[path = "lib_test.rs"]
mod tests;
