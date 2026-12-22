use tauri::AppHandle;

use crate::booking::Book;

#[cfg(tisty_flag = "plugins")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shows {
    Yes,
    Off,
    #[allow(
        dead_code,
        reason = "only macOS asks the person before the first notice"
    )]
    Unasked,
}

#[cfg(tisty_flag = "plugins")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice {
    #[allow(dead_code, reason = "only Windows brings a press back by an address")]
    pub id: String,
    pub plugin: String,
    pub heading: String,
    pub text: String,
}

/// The system's notices and the reminders it keeps. What rings and when stays common.
pub trait Notices {
    const MOST: usize;
    const PAGE: Option<&'static str>;
    const SOUNDS: bool;
    fn urgent(&self) -> bool;
    fn book(&self) -> Option<Box<dyn Book>>;
    fn listen(&self, app: &AppHandle);
    #[cfg(tisty_flag = "plugins")]
    fn shows(&self) -> Shows;
    #[cfg(tisty_flag = "plugins")]
    fn ask(&self);
    #[cfg(tisty_flag = "plugins")]
    fn show(&self, notice: &Notice) -> bool;
    #[cfg(tisty_flag = "plugins")]
    fn withdraw(&self, plugins: &[String]);
}
