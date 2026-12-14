use std::path::Path;

use super::*;
use crate::wiring::places::Os;
use tisty_core::hook_table::ALL;

const PAGES: [(&str, &str); 2] = [
    (
        "AGENTS-Folder",
        include_str!("../../../../docs/help/AGENTS-Folder.md"),
    ),
    (
        "Carpeta-AGENTS",
        include_str!("../../../../docs/help/Carpeta-AGENTS.md"),
    ),
];

fn place(home: &Path, os: Os) -> Place {
    Place {
        distro: None,
        os,
        home: home.to_path_buf(),
        config: home.join(".config"),
        dsh: home.join(".dsh"),
        appdata: Some(home.join("AppData").join("Roaming")),
        local: None,
        bins: Vec::new(),
        command: "/opt/tisty".to_string(),
        open: true,
        packaged: false,
        mount: String::new(),
        copilot: None,
    }
}

fn steps(at: &Path) -> Vec<String> {
    at.components()
        .map(|one| one.as_os_str().to_string_lossy().into_owned())
        .collect()
}

fn said_in_help(kind: Kind, place: &Place) -> String {
    let file = kind.file(place).expect("every hook client has a file");
    // Copilot's hooks are every `*.json` in the folder of the file Tisty writes.
    let file = match kind {
        Kind::Copilot => file.parent().expect("a folder").to_path_buf(),
        _ => file,
    };
    let appdata = place.appdata.as_deref().expect("appdata");
    if let Ok(rest) = file.strip_prefix(appdata) {
        return format!("%APPDATA%\\{}", steps(rest).join("\\"));
    }
    let rest = file
        .strip_prefix(&place.home)
        .expect("under the home folder");
    let folder_mark = if kind == Kind::Copilot { "/" } else { "" };
    format!("~/{}{folder_mark}", steps(rest).join("/"))
}

fn named_in_full(kind: Kind, place: &Place) -> String {
    let file = kind.file(place).expect("every hook client has a file");
    let appdata = place.appdata.as_deref().expect("appdata");
    if let Ok(rest) = file.strip_prefix(appdata) {
        return format!("`%APPDATA%\\{}`", steps(rest).join("\\"));
    }
    let rest = file
        .strip_prefix(&place.home)
        .expect("under the home folder");
    format!("`~/{}`", steps(rest).join("/"))
}

#[test]
fn the_privacy_policy_names_every_hook_file_tisty_reads() {
    let policy = include_str!("../../../../PRIVACY.md");
    let home = Path::new("/h");
    for os in [Os::Linux, Os::Windows] {
        let place = place(home, os);
        for kind in ALL {
            let named = named_in_full(kind, &place);
            assert!(
                policy.contains(&named),
                "PRIVACY.md does not name {named}, the hook file of {kind:?}"
            );
        }
    }
}

#[test]
fn the_agents_folder_help_names_every_hook_file_tisty_reads() {
    let home = Path::new("/h");
    for os in [Os::Linux, Os::Windows] {
        let place = place(home, os);
        for kind in ALL {
            let named = format!("`{}`", said_in_help(kind, &place));
            for (page, text) in PAGES {
                assert!(
                    text.contains(&named),
                    "{page} does not name {named}, the hook file of {kind:?}"
                );
            }
        }
    }
}
