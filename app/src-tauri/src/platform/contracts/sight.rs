use tauri::{AppHandle, Runtime, Window};

/// What the system needs to know when the window goes or comes back. Showing and hiding stay common.
pub trait Sight {
    fn docked<R: Runtime>(&self, app: &AppHandle<R>, shown: bool);
    fn undock_unless_seen<R: Runtime>(&self, app: &AppHandle<R>, leaving: &str);
    /// `true` only when what the page knows changed.
    fn page_seen<R: Runtime>(&self, app: &AppHandle<R>, seen: bool) -> bool;
    fn page_follows<R: Runtime>(&self, window: &Window<R>);
}
