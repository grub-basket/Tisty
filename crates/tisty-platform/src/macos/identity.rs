use std::path::Path;
use std::process::{Command, Stdio};

use super::System;
use crate::Identity;

impl Identity for System {
    fn machine_id(&self) -> Option<String> {
        machine_uid::get().ok()
    }

    // The name the Mac shows in Sharing, not the network hostname with dashes and `.local`.
    fn computer_name(&self) -> Option<String> {
        let out = Command::new("/usr/sbin/scutil")
            .args(["--get", "ComputerName"])
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .output()
            .ok()?;
        out.status
            .success()
            .then(|| String::from_utf8_lossy(&out.stdout).into_owned())
    }

    fn user_name(&self) -> Option<String> {
        let name = std::env::var("USER").ok().filter(|one| !one.is_empty());
        name.or_else(|| {
            let home = std::env::var("HOME").ok()?;
            Path::new(&home)
                .file_name()
                .and_then(|one| one.to_str())
                .map(str::to_owned)
        })
    }

    fn os_version(&self) -> String {
        let plist = std::fs::read_to_string("/System/Library/CoreServices/SystemVersion.plist")
            .unwrap_or_default();
        match after(&plist, "<key>ProductVersion</key>") {
            Some(version) => format!("macOS {version}"),
            None => "macOS".into(),
        }
    }
}

fn after(plist: &str, key: &str) -> Option<String> {
    let rest = plist.split_once(key)?.1;
    let open = rest.find("<string>")? + "<string>".len();
    let shut = rest[open..].find("</string>")? + open;
    Some(rest[open..shut].trim().to_string())
}

#[cfg(test)]
#[path = "identity_test.rs"]
mod tests;
