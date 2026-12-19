// The Tauri plugins the window is built with, before anything of Tisty's is managed.
pub(crate) fn plugged() -> tauri::Builder<tauri::Wry> {
    let mut building = tauri::Builder::default();
    if tisty_core::paths::profile().is_none() {
        building = building.plugin(tauri_plugin_single_instance::init(|app, argv, cwd| {
            if !crate::viewing::heard(app, &argv, Some(std::path::Path::new(&cwd))) {
                crate::tray::surface(app);
            }
        }));
    }
    building
        .plugin(crate::engine::kept_home())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
}

// What the plugins keep while Tisty runs, managed only where the plugins flag is on.
#[cfg(tisty_flag = "plugins")]
pub(crate) fn hearing(building: tauri::Builder<tauri::Wry>) -> tauri::Builder<tauri::Wry> {
    building
        .manage(crate::plugin_events::Hearing::default())
        .manage(crate::plugin_bridge::Approved::default())
        .manage(crate::answers::plugins::Looking::default())
        .manage(crate::plugin_bridge::Calls::default())
}

#[cfg(not(tisty_flag = "plugins"))]
pub(crate) fn hearing(building: tauri::Builder<tauri::Wry>) -> tauri::Builder<tauri::Wry> {
    building
}
