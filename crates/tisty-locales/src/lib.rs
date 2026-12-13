use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

pub const FALLBACK: &str = "en";
pub const PLURAL_FORMS: [&str; 6] = ["zero", "one", "two", "few", "many", "other"];

pub struct Language {
    pub code: String,
    pub name: String,
    pub said: BTreeMap<String, String>,
}

pub struct Resolved {
    pub code: String,
    pub name: String,
    pub said: Vec<(String, String, String)>,
}

pub fn emit(groups: &[&str]) {
    let manifest = std::env::var("CARGO_MANIFEST_DIR").expect("cargo sets CARGO_MANIFEST_DIR");
    let dir = locales_above(Path::new(&manifest)).unwrap_or_else(|why| panic!("{why}"));
    // The whole folder, so a new language is noticed; an edit under `app/` reruns this too.
    println!("cargo::rerun-if-changed={}", dir.display());
    let languages = read(&dir, groups).unwrap_or_else(|why| panic!("\n{why}\n"));
    let out = std::env::var("OUT_DIR").expect("cargo sets OUT_DIR");
    std::fs::write(
        Path::new(&out).join("locales.rs"),
        tables(&resolve(&languages)),
    )
    .expect("OUT_DIR is writable");
}

pub fn locales_above(start: &Path) -> Result<PathBuf, String> {
    start
        .ancestors()
        .map(|one| one.join("locales"))
        .find(|one| one.join(FALLBACK).join("meta.json").is_file())
        .ok_or_else(|| {
            format!(
                "no locales/{FALLBACK}/meta.json in {} or any folder above it",
                start.display()
            )
        })
}

pub fn is_code(code: &str) -> bool {
    let mut parts = code.split('-');
    let language = parts.next().unwrap_or_default();
    if !(2..=3).contains(&language.len()) || !language.bytes().all(|one| one.is_ascii_lowercase()) {
        return false;
    }
    let mut rest: Vec<&str> = parts.collect();
    if let Some(script) = rest.first()
        && script.len() == 4
    {
        let mut letters = script.bytes();
        let first = letters.next().is_some_and(|one| one.is_ascii_uppercase());
        if !first || !letters.all(|one| one.is_ascii_lowercase()) {
            return false;
        }
        rest.remove(0);
    }
    match rest.as_slice() {
        [] => true,
        [region] => {
            (region.len() == 2 && region.bytes().all(|one| one.is_ascii_uppercase()))
                || (region.len() == 3 && region.bytes().all(|one| one.is_ascii_digit()))
        }
        _ => false,
    }
}

pub fn chain(code: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut at = code.to_string();
    loop {
        out.push(at.clone());
        match at.rfind('-') {
            Some(cut) => at.truncate(cut),
            None => break,
        }
    }
    if !out.iter().any(|one| one == FALLBACK) {
        out.push(FALLBACK.to_string());
    }
    out
}

pub fn plural_of(key: &str) -> Option<(&str, &str)> {
    let (base, form) = key.rsplit_once('_')?;
    (!base.is_empty() && PLURAL_FORMS.contains(&form)).then_some((base, form))
}

pub fn variables(text: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let mut rest = text;
    while let Some(open) = rest.find("{{") {
        let Some(close) = rest[open + 2..].find("}}") else {
            break;
        };
        out.insert(rest[open + 2..open + 2 + close].trim().to_string());
        rest = &rest[open + 2 + close + 2..];
    }
    out
}

fn has_single_braces(text: &str) -> bool {
    let bytes = text.as_bytes();
    bytes.iter().enumerate().any(|(at, one)| {
        if *one != b'{' || bytes.get(at + 1) == Some(&b'{') || (at > 0 && bytes[at - 1] == b'{') {
            return false;
        }
        let rest = &text[at + 1..];
        let Some(close) = rest.find('}') else {
            return false;
        };
        let name = rest[..close].trim();
        let mut letters = name.chars();
        let after_close = rest.as_bytes().get(close + 1) != Some(&b'}');
        after_close
            && letters
                .next()
                .is_some_and(|first| first.is_ascii_alphabetic() || first == '_')
            && letters.all(|one| one.is_ascii_alphanumeric() || one == '_' || one == '.')
    })
}

fn is_camel(name: &str) -> bool {
    let mut letters = name.chars();
    letters.next().is_some_and(|one| one.is_ascii_lowercase())
        && letters.all(|one| one.is_ascii_alphanumeric())
}

pub fn read(dir: &Path, groups: &[&str]) -> Result<Vec<Language>, String> {
    let shown = |code: &str, rest: &str| format!("locales/{code}/{rest}");
    let mut problems: Vec<String> = Vec::new();
    let english_files = json_files(&dir.join(FALLBACK).join("shell"))
        .map_err(|why| format!("{}: {why}", shown(FALLBACK, "shell")))?;
    for group in groups {
        if !english_files.contains(&format!("{group}.json")) {
            problems.push(format!(
                "{}: missing. Every group a crate reads must be in English first.",
                shown(FALLBACK, &format!("shell/{group}.json"))
            ));
        }
    }
    let entries = std::fs::read_dir(dir).map_err(|why| format!("{}: {why}", dir.display()))?;
    let mut folders: Vec<(String, PathBuf)> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .map(|path| {
            let code = path
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or_default()
                .to_string();
            (code, path)
        })
        .collect();
    folders.sort_by(|a, b| (a.0 != FALLBACK, &a.0).cmp(&(b.0 != FALLBACK, &b.0)));
    let mut languages = Vec::new();
    for (code, path) in folders {
        if !path.join("meta.json").is_file() {
            problems.push(format!(
                "{}: missing. A language folder needs it, with the language's name.",
                shown(&code, "meta.json")
            ));
            continue;
        }
        if !is_code(&code) {
            problems.push(format!(
                "locales/{code}: a language folder is named by its code, like fr, pt-BR or zh-Hant."
            ));
            continue;
        }
        let name = match meta_name(&path.join("meta.json")) {
            Ok(name) => name,
            Err(why) => {
                problems.push(format!("{}: {why}", shown(&code, "meta.json")));
                String::new()
            }
        };
        let files = match json_files(&path.join("shell")) {
            Ok(files) => files,
            Err(why) => {
                problems.push(format!("{}: {why}", shown(&code, "shell")));
                continue;
            }
        };
        for file in english_files.difference(&files) {
            problems.push(format!(
                "{}: missing. Copy it from locales/{FALLBACK}/shell/{file}; it may hold just {{}}.",
                shown(&code, &format!("shell/{file}"))
            ));
        }
        for file in files.difference(&english_files) {
            problems.push(format!(
                "{}: English has no such file. Remove it, or add it to English first.",
                shown(&code, &format!("shell/{file}"))
            ));
        }
        let mut said = BTreeMap::new();
        for group in groups {
            let file = path.join("shell").join(format!("{group}.json"));
            if !file.is_file() {
                continue;
            }
            let at = shown(&code, &format!("shell/{group}.json"));
            match std::fs::read_to_string(&file) {
                Ok(raw) => {
                    if let Err(why) = group_texts(group, &raw, &mut said) {
                        problems.push(format!("{at}: {why}"));
                    }
                }
                Err(why) => problems.push(format!("{at}: cannot be read: {why}")),
            }
        }
        languages.push(Language { code, name, said });
    }
    match languages.first() {
        Some(first) if first.code == FALLBACK => {
            let english = first.said.clone();
            for one in &languages {
                problems.extend(mismatches(&english, one));
            }
        }
        _ => problems.push(format!("locales/{FALLBACK}/meta.json is missing")),
    }
    match problems.is_empty() {
        true => Ok(languages),
        false => Err(problems.join("\n")),
    }
}

fn json_files(dir: &Path) -> Result<BTreeSet<String>, String> {
    let entries = std::fs::read_dir(dir).map_err(|_| "the folder is missing".to_string())?;
    Ok(entries
        .filter_map(Result::ok)
        .filter(|entry| entry.path().is_file())
        .filter_map(|entry| entry.file_name().to_str().map(str::to_string))
        .filter(|name| name.ends_with(".json"))
        .collect())
}

fn meta_name(path: &Path) -> Result<String, String> {
    let raw = std::fs::read_to_string(path).map_err(|why| format!("cannot be read: {why}"))?;
    let tree: serde_json::Value = serde_json::from_str(raw.trim_start_matches('\u{feff}'))
        .map_err(|why| format!("is not valid JSON: {why}"))?;
    match tree.get("name").and_then(serde_json::Value::as_str) {
        Some(name) if !name.trim().is_empty() => Ok(name.to_string()),
        _ => Err("needs \"name\", the language's name in itself, like \"Français\".".to_string()),
    }
}

pub fn group_texts(
    group: &str,
    raw: &str,
    out: &mut BTreeMap<String, String>,
) -> Result<(), String> {
    let tree: serde_json::Value = serde_json::from_str(raw.trim_start_matches('\u{feff}'))
        .map_err(|why| format!("is not valid JSON: {why}"))?;
    if !tree.is_object() {
        return Err("must start with { and hold keys".to_string());
    }
    flattened(&tree, group, out)
}

fn flattened(
    node: &serde_json::Value,
    at: &str,
    out: &mut BTreeMap<String, String>,
) -> Result<(), String> {
    match node {
        serde_json::Value::Object(fields) => fields
            .iter()
            .try_for_each(|(key, value)| flattened(value, &format!("{at}.{key}"), out)),
        serde_json::Value::String(text) => {
            out.insert(at.to_string(), text.clone());
            Ok(())
        }
        _ => Err(format!(
            "«{}» must be one text in quotes; several ways to say it go in that same text, separated by commas",
            at.split_once('.').map_or(at, |(_, key)| key)
        )),
    }
}

fn english_for<'a>(english: &'a BTreeMap<String, String>, key: &str) -> Option<&'a String> {
    english.get(key).or_else(|| {
        let (base, _) = plural_of(key)?;
        english.get(&format!("{base}_other"))
    })
}

fn mismatches(english: &BTreeMap<String, String>, one: &Language) -> Vec<String> {
    let mut out = Vec::new();
    for (key, text) in &one.said {
        let (group, inner) = key.split_once('.').unwrap_or((key, key));
        let at = format!("locales/{}/shell/{group}.json", one.code);
        let Some(reference) = english_for(english, key) else {
            out.push(format!(
                "{at}: «{inner}» does not exist in English. Check its spelling, or remove it."
            ));
            continue;
        };
        let mut wanted = variables(reference);
        let mut found = variables(text);
        if plural_of(key).is_some_and(|(_, form)| form != "other") {
            wanted.remove("count");
            found.remove("count");
        }
        for name in wanted.difference(&found) {
            out.push(format!(
                "{at}: «{inner}» is missing {{{{{name}}}}}, which English uses. Keep it, spelled the same."
            ));
        }
        for name in found.difference(&wanted) {
            out.push(format!(
                "{at}: «{inner}» uses {{{{{name}}}}}, which English does not. Remove it, or spell it as English does."
            ));
        }
        if has_single_braces(text) {
            out.push(format!(
                "{at}: «{inner}» uses single braces. A variable goes in double braces, like {{{{name}}}}."
            ));
        }
        if one.code == FALLBACK {
            for name in found.iter().filter(|name| !is_camel(name)) {
                out.push(format!(
                    "{at}: «{inner}» uses {{{{{name}}}}}; a variable is one camelCase word, like {{{{userName}}}}."
                ));
            }
        }
    }
    out
}

fn family(english: &BTreeMap<String, String>, key: &str) -> String {
    match plural_of(key) {
        Some((base, _)) if english.contains_key(&format!("{base}_other")) => format!("{base}_"),
        _ => key.to_string(),
    }
}

type Families<'a> = BTreeMap<String, Vec<(&'a String, &'a String)>>;

pub fn resolve(languages: &[Language]) -> Vec<Resolved> {
    let Some(english) = languages
        .iter()
        .find(|one| one.code == FALLBACK)
        .map(|one| &one.said)
    else {
        return Vec::new();
    };
    let grouped: BTreeMap<&str, Families> = languages
        .iter()
        .map(|one| {
            let mut families = Families::new();
            for (key, text) in &one.said {
                families
                    .entry(family(english, key))
                    .or_default()
                    .push((key, text));
            }
            (one.code.as_str(), families)
        })
        .collect();
    let names: BTreeSet<String> = english.keys().map(|key| family(english, key)).collect();
    languages
        .iter()
        .map(|one| {
            let links: Vec<(&str, &Families)> = chain(&one.code)
                .iter()
                .filter_map(|code| grouped.get_key_value(code.as_str()))
                .map(|(code, families)| (*code, families))
                .collect();
            let mut said = Vec::new();
            for name in &names {
                let giver = links
                    .iter()
                    .find_map(|(code, families)| families.get(name).map(|keys| (*code, keys)));
                if let Some((code, keys)) = giver {
                    for (key, text) in keys {
                        said.push(((*key).clone(), (*text).clone(), code.to_string()));
                    }
                }
            }
            said.sort();
            Resolved {
                code: one.code.clone(),
                name: one.name.clone(),
                said,
            }
        })
        .collect()
}

pub const HEADER: &str = "pub(crate) type Texts = &'static [(&'static str, &'static str, &'static str)];\n\npub(crate) const LOCALES: &[(&str, &str, Texts)] = &[\n";

pub fn tables(languages: &[Resolved]) -> String {
    let mut out = String::from(HEADER);
    for one in languages {
        let _ = writeln!(out, "    ({:?}, {:?}, &[", one.code, one.name);
        for (key, text, rules) in &one.said {
            let _ = writeln!(out, "        ({key:?}, {text:?}, {rules:?}),");
        }
        out.push_str("    ]),\n");
    }
    out.push_str("];\n");
    out
}

#[cfg(test)]
#[path = "lib_test.rs"]
mod tests;
