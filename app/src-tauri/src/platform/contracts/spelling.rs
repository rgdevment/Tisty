use tauri::{AppHandle, WebviewWindow};

use crate::spelling::Spelled;

/// Asking the system's spelling checker. Which words are asked and how many guesses show stay common.
pub trait Spelling {
    /// Picks the thread the checker needs; `spelled` and `learned` are only called inside it.
    fn run_there(&self, app: &AppHandle, job: impl FnOnce() + Send + 'static) -> Option<()>;
    fn spelled(&self, word: &str, tongue: Option<&str>) -> Spelled;
    fn learned(&self, word: &str, tongue: Option<&str>) -> bool;
    fn proofread(&self, window: &WebviewWindow);
}
