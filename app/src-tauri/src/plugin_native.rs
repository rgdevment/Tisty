use std::path::Path;

use tisty_plugin::approved::{is_removed, is_turned_off};

use crate::platform::{Current, PluginFrames};

pub const AGENTS: &str = "agents";

/// Where no frame is held apart from the window no plugin opens, and what Tisty does on its own goes on.
pub fn plugins_run_here() -> bool {
    cfg!(tisty_flag = "plugins") && Current.frames_held_apart()
}

/// The person turned this official off or removed it, so what is its own goes with it. One that Tisty stopped,
/// paused or cannot run did not go: Tisty's own part goes on in its place.
pub fn went(plugins: &Path, id: &str) -> bool {
    went_where(plugins_run_here(), plugins, id)
}

fn went_where(plugins_run: bool, plugins: &Path, id: &str) -> bool {
    plugins_run && (is_turned_off(plugins, id) || is_removed(plugins, id))
}

/// The officials that went, for the window to leave out what is their own.
#[cfg(tisty_flag = "plugins")]
#[tauri::command]
pub fn officials_went(
    session: tauri::State<'_, std::sync::Mutex<crate::Session>>,
) -> Vec<&'static str> {
    let plugins = crate::held(&session).paths.plugins();
    all_that_went(&plugins)
}

#[cfg(tisty_flag = "plugins")]
fn all_that_went(plugins: &Path) -> Vec<&'static str> {
    crate::plugin_bundled::OFFICIALS
        .into_iter()
        .filter(|id| went(plugins, id))
        .collect()
}

#[cfg(test)]
#[path = "plugin_native_test.rs"]
mod tests;
