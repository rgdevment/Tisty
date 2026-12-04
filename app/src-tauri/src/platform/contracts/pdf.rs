use std::path::Path;
use std::sync::mpsc::Sender;

use tauri::webview::PlatformWebview;

/// Printing the page to a file. Sheet sizes and margins stay common.
pub trait Pdf {
    /// Called inside `with_webview`, on the main thread. `done` hears exactly once, and `true` only with the whole file on disk.
    fn started(&self, webview: &PlatformWebview, to: &Path, sheet: (f64, f64), done: Sender<bool>);
}
