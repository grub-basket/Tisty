use std::path::Path;

use super::System;
use crate::CloudFolders;

// A phone reaches its cloud through the provider, never through a folder it mounts.
impl CloudFolders for System {
    fn away(&self, _at: &Path) -> bool {
        false
    }
}
