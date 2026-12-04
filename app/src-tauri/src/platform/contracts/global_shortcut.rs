use tauri::{AppHandle, Runtime};
use tauri_plugin_global_shortcut::Shortcut;

use crate::quick_keys::Door;

/// The shortcut that opens the quick window. Choosing between what was asked and what is free stays common.
pub trait GlobalShortcut {
    /// The two doors never offer the same combination.
    fn offered(&self, door: Door) -> Vec<(&'static str, Shortcut)>;
    /// `true` is "taken, and pressing it quickens the tray"; `false` is "in use", and the next one is tried.
    fn take<R: Runtime>(&self, app: &AppHandle<R>, door: Door, combo: Shortcut) -> bool;
}
