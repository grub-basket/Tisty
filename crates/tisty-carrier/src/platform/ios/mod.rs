//! iOS keeps a person's tokens sealed beside the app, under a key its Keychain never lets out.

/// What the carrier hands out on iOS: the shell brings the `Seal` its Keychain plugin opens.
pub mod exports {
    pub use crate::platform::sealed::{Seal, Sealed as SealedTokens};
}
