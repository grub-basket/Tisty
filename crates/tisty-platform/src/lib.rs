//! What Tisty needs from the system it runs on, one contract per capability, and the one place that picks the system.

mod contracts;
mod outcome;

pub use contracts::clouds::{CloudFolders, cloud};
pub use contracts::facts::Facts;
pub use contracts::file_identity::FileIdentity;
pub use contracts::folders::{
    Folders, Roots, STORE_PACKAGE, STORE_PACKAGE_PREFIX, under_windows_apps,
};
pub use contracts::identity::Identity;
pub use contracts::interpreters::{Interpreters, on_path};
pub use contracts::permissions::Permissions;
pub use contracts::placeholders::Placeholders;
pub use contracts::processes::Processes;
pub use outcome::{Error, Support};

#[cfg(any(test, feature = "testing"))]
pub mod conformance;
#[cfg(any(test, feature = "testing"))]
pub mod fake;

#[cfg(any(windows, test))]
mod plain;
#[cfg(target_os = "windows")]
#[path = "windows/mod.rs"]
mod system;
#[cfg(target_os = "macos")]
#[path = "macos/mod.rs"]
mod system;
#[cfg(all(unix, not(any(target_vendor = "apple", target_os = "android"))))]
#[path = "linux/mod.rs"]
mod system;
#[cfg(target_os = "android")]
#[path = "android/mod.rs"]
mod system;
#[cfg(target_os = "ios")]
#[path = "ios/mod.rs"]
mod system;
// Built for the tests too, so a computer proves what a phone keeps.
#[cfg(any(target_os = "android", target_os = "ios", test))]
#[path = "phone/installed.rs"]
pub mod installed;
#[cfg(unix)]
mod unix;

pub use system::System as Current;
