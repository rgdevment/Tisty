use tauri::{AppHandle, RunEvent, WebviewWindow};

/// What each system needs at each moment of the app's life. Leaving stays common.
pub trait Lifecycle {
    /// On the main thread.
    fn started(&self, app: &AppHandle);
    /// On the main thread.
    fn window_made(&self, window: &WebviewWindow);
    /// Inside the event loop: it never blocks.
    fn ran(&self, app: &AppHandle, event: &RunEvent);
    fn lowered(&self);
}
