use tauri::{Runtime, WebviewWindow};

/// Bringing and putting away the quick window.
pub trait QuickWindow {
    /// The window is visible afterwards.
    fn bring<R: Runtime>(&self, window: &WebviewWindow<R>) {
        let _ = window.as_ref().show();
        let _ = window.center();
        let _ = window.show();
        let _ = window.set_focus();
    }

    /// Neither the window nor its page draws afterwards.
    fn tuck<R: Runtime>(&self, window: &WebviewWindow<R>) {
        let _ = window.hide();
        let _ = window.as_ref().hide();
    }
}
