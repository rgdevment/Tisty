use crate::platform::{Current, PluginFrames};

// Measured by `tests/isolation_macos.rs` in WKWebView: every frame holds the window's message handlers, and Tauri counts
// the plugin scheme as the app, so a sandboxed frame handed the invoke key reaches a command; and the navigation rule is
// asked about every frame without saying which, so it cannot let plugin frames in and keep the window out. No plugin loads.
impl PluginFrames for Current {
    fn frames_held_apart(&self) -> bool {
        false
    }

    // WebKit serves a registered scheme as the scheme itself, and matches neither `*` nor 'self' to it in an opaque frame.
    fn scheme_origin(&self, scheme: &str) -> String {
        format!("{scheme}://localhost")
    }
}
