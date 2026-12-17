// Anywhere but a phone the shell only compiles, so the workspace's desktop checks still read it.
#[cfg(target_os = "android")]
#[path = "android/mod.rs"]
mod system;
#[cfg(not(target_os = "android"))]
#[path = "elsewhere/mod.rs"]
mod system;

pub use system::{folders, plugin, reach_ready, scanner, secrets, show, started};
