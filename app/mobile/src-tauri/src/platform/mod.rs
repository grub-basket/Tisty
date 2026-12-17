// Anywhere but a phone the shell only compiles, so the workspace's desktop checks still read it.
#[cfg(target_os = "android")]
#[path = "android/mod.rs"]
mod system;
#[cfg(target_os = "ios")]
#[path = "ios/mod.rs"]
mod system;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
#[path = "elsewhere/mod.rs"]
mod system;

pub use system::{
    NO_SERVICES, NOT_OFFERED, browse, folders, google, google_services, google_token, plugin,
    reach_ready, returned, scanner, secrets, show, sign_in, started,
};
