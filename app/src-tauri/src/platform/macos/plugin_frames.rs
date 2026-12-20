use crate::platform::{Current, PluginFrames};

// WebKit keeps no frame apart on its own: `frame_guard` does, and `tests/isolation_macos.rs` proves it in a real window,
// with a run that leaves the guard out and sees a frame reach a command.
impl PluginFrames for Current {
    fn frames_held_apart(&self) -> bool {
        super::frame_guard::installed()
    }

    // WebKit serves a registered scheme as the scheme itself, and matches neither `*` nor 'self' to it in an opaque frame.
    fn scheme_origin(&self, scheme: &str) -> String {
        format!("{scheme}://localhost")
    }
}
