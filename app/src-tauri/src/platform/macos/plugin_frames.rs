use crate::platform::{Current, PluginFrames};

// WKWebView hands every frame's messages to the IPC with the frame's URL: unproved, so no plugin loads.
impl PluginFrames for Current {
    fn frames_held_apart(&self) -> bool {
        false
    }
}
