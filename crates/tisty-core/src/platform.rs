use std::path::PathBuf;

use tisty_platform::{Current, Interpreters};

pub use tisty_platform::on_path;

pub const POWERSHELL_ARGS: &[&str] = Current::POWERSHELL_ARGS;

pub fn powershell() -> Option<PathBuf> {
    Current.powershell()
}

pub fn bash() -> Option<PathBuf> {
    Current.bash()
}

pub fn python() -> Option<(PathBuf, Vec<String>)> {
    Current.python()
}

pub fn node() -> Option<PathBuf> {
    on_path("node")
}

pub fn wsl() -> Option<PathBuf> {
    Current.wsl()
}

#[cfg(test)]
#[path = "platform_test.rs"]
mod tests;
