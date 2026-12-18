//! The window's contracts on Windows, kept on `tisty_platform::Current` so there is one `Current` to name.

mod autostart;
mod chimes;
mod command_reach;
mod distros;
mod file_stamp;
mod global_shortcut;
mod lifecycle;
mod links;
mod notices;
mod pasting;
mod pdf;
mod pictures;
mod plugin_frames;
mod quick_window;
mod shop;
mod sight;
mod spelling;
mod tray;
mod updates;
mod vault;

#[cfg(test)]
#[path = "conformance_test.rs"]
mod conformance_test;
