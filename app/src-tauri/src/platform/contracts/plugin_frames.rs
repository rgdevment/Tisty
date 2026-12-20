/// Whether a sandboxed frame is proved to stay away from the window's IPC here, so plugins may load at all.
pub trait PluginFrames {
    fn frames_held_apart(&self) -> bool;
    /// Where the engine serves a scheme Tauri registers: a plugin's policy names its own whole.
    fn scheme_origin(&self, scheme: &str) -> String;
}
