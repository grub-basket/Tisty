//! Where this system keeps a person's tokens: the one place in the carrier that asks which system it runs on.

#[cfg(any(target_os = "android", test))]
#[path = "android/sealed.rs"]
mod sealed;
#[cfg(target_os = "windows")]
#[path = "windows/mod.rs"]
mod system;
#[cfg(target_os = "macos")]
#[path = "macos/mod.rs"]
mod system;
#[cfg(all(unix, not(any(target_os = "macos", target_os = "android"))))]
#[path = "linux/mod.rs"]
mod system;
#[cfg(target_os = "android")]
#[path = "android/mod.rs"]
mod system;
#[cfg(all(unix, not(target_os = "android")))]
mod unix;

pub use system::exports;
