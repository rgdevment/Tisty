// What the window holds for its plugins while it runs; without the plugins flag it holds nothing.
#[cfg(tisty_flag = "plugins")]
pub fn hearing(building: tauri::Builder<tauri::Wry>) -> tauri::Builder<tauri::Wry> {
    building
        .manage(crate::plugin_events::Hearing::default())
        .manage(crate::plugin_bridge::Approved::default())
        .manage(crate::plugin_bridge::Calls::default())
}

#[cfg(not(tisty_flag = "plugins"))]
pub fn hearing(building: tauri::Builder<tauri::Wry>) -> tauri::Builder<tauri::Wry> {
    building
}
