use crate::platform::{Current, PluginFrames};

impl PluginFrames for Current {
    fn frames_held_apart(&self) -> bool {
        true
    }
}
