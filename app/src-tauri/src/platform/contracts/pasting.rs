use tauri::AppHandle;

/// Pasting when the page's menu asks for it. It never pastes into another application.
pub trait Pasting {
    fn pasted_plainly(&self, app: &AppHandle);
    /// `false` is "paste it yourself", and the page does.
    fn menu_pasted(&self, app: &AppHandle, plainly: bool) -> bool;
}
