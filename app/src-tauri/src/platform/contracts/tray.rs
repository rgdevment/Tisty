use tauri::image::Image;
use tauri::tray::TrayIcon;
use tauri::{AppHandle, Runtime};

/// The tray's icon. The menu, its words and what a click does stay common.
pub trait Tray {
    fn art(&self, dark: bool) -> Option<Image<'static>>;
    fn dressed<R: Runtime>(&self, tray: &TrayIcon<R>);
    fn dark_bar(&self) -> bool;
    /// Comes back at once, and repaints on the main thread.
    fn follow_bar<R: Runtime>(&self, app: AppHandle<R>);
}
