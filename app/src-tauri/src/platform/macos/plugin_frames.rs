use crate::platform::{Current, PluginFrames};

// WebKit keeps no frame apart on its own: `frame_guard` does, and `tests/isolation_macos.rs` proves it in a real window,
// with a run that leaves the guard out and sees a frame reach a command.
impl PluginFrames for Current {
    fn frames_held_apart(&self) -> bool {
        super::frame_guard::installed()
    }

    fn frames_kept_off_the_network(&self) -> bool {
        super::frame_guard::hints_held()
    }

    // A document's page is a frame, so what it loads is asked about; `frame_guard` answers first for a plugin's.
    fn frames_ask_the_window(&self) -> bool {
        true
    }

    // WebKit serves a registered scheme as the scheme itself, and matches neither `*` nor 'self' to it in an opaque frame.
    fn scheme_origin(&self, scheme: &str) -> String {
        format!("{scheme}://localhost")
    }

    // The scheme's one host is all WebKit is told of, and no address there has a process of its own.
    fn scheme_origin_at(&self, scheme: &str, _: &str) -> String {
        self.scheme_origin(scheme)
    }

    fn frames_hold_the_window(&self) -> bool {
        true
    }

    // The window stops a frame that loads a second page.
    fn frames_stay(
        &self,
        _: &tauri::webview::PlatformWebview,
        _: &str,
        _: Box<dyn Fn()>,
    ) -> Result<(), String> {
        Ok(())
    }
}
