use tauri::AppHandle;

use crate::booking::Book;

/// The system's notices and the reminders it keeps. What rings and when stays common.
pub trait Notices {
    const MOST: usize;
    const PAGE: Option<&'static str>;
    const SOUNDS: bool;
    fn urgent(&self) -> bool;
    fn book(&self) -> Option<Box<dyn Book>>;
    fn listen(&self, app: &AppHandle);
}
