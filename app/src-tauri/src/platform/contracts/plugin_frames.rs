/// Keeping a plugin's frame away from the window's IPC, so plugins may load at all.
pub trait PluginFrames {
    /// Whether a sandboxed frame is proved to reach no command here. Asked before the first window: what keeps it so may
    /// have to be put in place, and where that fails the answer is `false` and no plugin loads.
    fn frames_held_apart(&self) -> bool;
    /// Where the engine serves a scheme Tauri registers: a plugin's policy names its own whole.
    fn scheme_origin(&self, scheme: &str) -> String;
}
