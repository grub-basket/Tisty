use winreg::RegKey;
use winreg::enums::HKEY_LOCAL_MACHINE;

use super::System;
use crate::Identity;

impl Identity for System {
    fn machine_id(&self) -> Option<String> {
        machine_uid::get().ok()
    }

    fn computer_name(&self) -> Option<String> {
        sysinfo::System::host_name().ok()
    }

    fn os_version(&self) -> String {
        let Ok(key) = RegKey::predef(HKEY_LOCAL_MACHINE)
            .open_subkey(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion")
        else {
            return "Windows".into();
        };
        let name: String = key
            .get_value("ProductName")
            .unwrap_or_else(|_| "Windows".into());
        let build: String = key.get_value("CurrentBuild").unwrap_or_default();
        let display: String = key.get_value("DisplayVersion").unwrap_or_default();
        let revision: u32 = key.get_value("UBR").unwrap_or(0);
        said(name, &build, &display, revision)
    }
}

fn said(name: String, build: &str, display: &str, revision: u32) -> String {
    let eleven = build.parse::<u32>().map(|n| n >= 22000).unwrap_or(false);
    let mut said = if eleven {
        name.replace("Windows 10", "Windows 11")
    } else {
        name
    };
    if !display.is_empty() {
        said.push_str(&format!(" {display}"));
    }
    if !build.is_empty() {
        said.push_str(&format!(" (10.0.{build}.{revision})"));
    }
    said
}

#[cfg(test)]
#[path = "identity_test.rs"]
mod tests;
