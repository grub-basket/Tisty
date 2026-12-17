//! Android keeps a person's tokens sealed beside the app, under a key its Keystore never lets out.

/// What the carrier hands out on Android: the shell brings the `Seal` its Keystore plugin opens.
pub mod exports {
    pub use crate::platform::sealed::{Seal, Sealed as SealedTokens};
}
