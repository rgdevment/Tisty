use std::sync::{Mutex, PoisonError};

use tauri::{AppHandle, Manager};
use tisty_plugin::approved;

use crate::diagramming::brought;
use crate::to_window::ToWindow;
use crate::viewing::{self, Shown, Views};
use crate::{Answer, Refusal, Session, held};

const MAIN: &str = "main";

#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize)]
pub struct Changed {
    pub plugin: Option<String>,
    pub taken: Option<String>,
    pub stopped: bool,
}

impl Changed {
    pub fn all() -> Self {
        Self::default()
    }

    pub fn of(plugin: &str) -> Self {
        Self {
            plugin: Some(plugin.to_owned()),
            ..Self::default()
        }
    }

    pub fn stopped(plugin: &str) -> Self {
        Self {
            stopped: true,
            ..Self::of(plugin)
        }
    }

    pub fn taken(plugin: &str, pattern: &str) -> Self {
        Self {
            taken: Some(pattern.to_owned()),
            ..Self::of(plugin)
        }
    }
}

fn setup_in(views: &Views, label: &str) -> Option<String> {
    match viewing::shown_in(views, label) {
        Ok(Shown::Plugin { id, .. }) => Some(id),
        _ => None,
    }
}

fn may(views: &Views, label: &str, plugin: Option<&str>) -> bool {
    label == MAIN || plugin.is_some_and(|id| setup_in(views, label).as_deref() == Some(id))
}

fn opens(views: &Views, label: &str, plugin: &str) -> bool {
    label == MAIN
        || matches!(
            viewing::shown_in(views, label),
            Ok(Shown::Block(fenced)) if fenced.plugin == plugin
        )
}

pub fn main_or_its_blocks(window: &tauri::WebviewWindow, plugin: &str) -> Answer<()> {
    opens(&window.state::<Views>(), window.label(), plugin)
        .then_some(())
        .ok_or_else(|| Refusal::of("notAllowed"))
}

pub fn main_or_its_own(window: &tauri::WebviewWindow, plugin: &str) -> Answer<()> {
    judged(&window.state::<Views>(), window.label(), Some(plugin))
}

pub fn main_or_any_setup(window: &tauri::WebviewWindow) -> Answer<()> {
    let own = setup_in(&window.state::<Views>(), window.label());
    judged(&window.state::<Views>(), window.label(), own.as_deref())
}

fn judged(views: &Views, label: &str, plugin: Option<&str>) -> Answer<()> {
    may(views, label, plugin)
        .then_some(())
        .ok_or_else(|| Refusal::of("notAllowed"))
}

fn told_of(views: &Views, asker: &str) -> Vec<String> {
    let Ok(shown) = views.shown.lock() else {
        return Vec::new();
    };
    let setups = shown
        .iter()
        .filter(|(_, one)| matches!(one, Shown::Plugin { .. }))
        .map(|(label, _)| label.clone());
    std::iter::once(MAIN.to_owned())
        .chain(setups)
        .filter(|label| label != asker)
        .collect()
}

fn blocks_of(views: &Views, plugin: &str) -> Vec<String> {
    let Ok(shown) = views.shown.lock() else {
        return Vec::new();
    };
    shown
        .iter()
        .filter(|(_, one)| matches!(one, Shown::Block(fenced) if fenced.plugin == plugin))
        .map(|(label, _)| label.clone())
        .collect()
}

// The window that counted the last failure hears it too: its own list of plugins is told by nothing else.
fn told_stopped(views: &Views, plugin: &str) -> Vec<String> {
    let mut all = told_of(views, "");
    all.extend(blocks_of(views, plugin));
    all
}

fn said(app: &AppHandle, labels: Vec<String>, changed: Changed) {
    let word = ToWindow::PluginsChanged(changed);
    for label in labels {
        let _ = word.to(app, &label);
    }
}

pub fn tell(app: &AppHandle, asker: &str, changed: Changed) {
    said(app, told_of(&app.state::<Views>(), asker), changed);
}

/// Every window lets go of the frames it holds of it: one left hung would stop it again once it is turned on.
pub fn tell_stopped(app: &AppHandle, plugin: &str) {
    let labels = told_stopped(&app.state::<Views>(), plugin);
    said(app, labels, Changed::stopped(plugin));
}

/// Another version took its place: every window but the asker, which let go of its frames before asking, starts them anew.
pub fn tell_replaced(app: &AppHandle, asker: &str, plugin: &str) {
    let mut labels = told_stopped(&app.state::<Views>(), plugin);
    labels.retain(|label| label != asker);
    said(app, labels, Changed::stopped(plugin));
}

/// Told once its frames may load, so a window of its blocks that had stopped opens it again.
pub fn tell_open<'a>(app: &AppHandle, plugins: impl IntoIterator<Item = &'a str>) {
    for plugin in plugins {
        let labels = blocks_of(&app.state::<Views>(), plugin);
        said(app, labels, Changed::of(plugin));
    }
}

pub fn closed(app: &AppHandle, plugin: &str) {
    let label = viewing::showing(
        &app.state::<Views>(),
        |one| matches!(one, Shown::Plugin { id, .. } if id == plugin),
    );
    if let Some(window) = label.and_then(|label| app.get_webview_window(&label)) {
        let _ = window.destroy();
    }
}

#[tauri::command(async)]
pub fn plugin_configure(
    app: AppHandle,
    window: tauri::WebviewWindow,
    session: tauri::State<'_, Mutex<Session>>,
    views: tauri::State<'_, Views>,
    id: String,
    permission: Option<String>,
) -> Answer<()> {
    if !opens(&views, window.label(), &id) {
        return Err(Refusal::of("notAllowed"));
    }
    let cache = held(&session).paths.plugins();
    let record = approved::record(&cache, &id).ok_or_else(|| Refusal::of("gone"))?;
    let _one = views
        .setups_opening
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    let open = viewing::showing(
        &views,
        |one| matches!(one, Shown::Plugin { id: shown, .. } if *shown == id),
    );
    let shown = Shown::Plugin {
        name: crate::answers::plugins::name_of(&app, &session, &record),
        id: record.id,
        permission: permission.clone(),
    };
    match open.and_then(|label| app.get_webview_window(&label)) {
        Some(window) => {
            viewing::reshow(&views, window.label(), shown);
            let _ = ToWindow::PluginPermission(permission).to(&app, window.label());
            brought(&window);
        }
        None => viewing::open(&app, shown),
    }
    Ok(())
}

#[cfg(test)]
#[path = "plugin_setup_test.rs"]
mod tests;
