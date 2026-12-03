use tauri::{Runtime, WebviewWindow};

/// Bringing and putting away the quick window.
pub trait QuickWindow {
    /// The window is visible afterwards.
    fn bring<R: Runtime>(&self, window: &WebviewWindow<R>);
    /// Neither the window nor its page draws afterwards.
    fn tuck<R: Runtime>(&self, window: &WebviewWindow<R>);
}
