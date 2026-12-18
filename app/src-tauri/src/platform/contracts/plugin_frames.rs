/// Whether a sandboxed frame is proved to stay away from the window's IPC here, so plugins may load at all.
pub trait PluginFrames {
    fn frames_held_apart(&self) -> bool;
}
