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
}

impl Changed {
    pub fn all() -> Self {
        Self::default()
    }

    pub fn of(plugin: &str) -> Self {
        Self {
            plugin: Some(plugin.to_owned()),
            taken: None,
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

pub fn tell(app: &AppHandle, asker: &str, changed: Changed) {
    let others = told_of(&app.state::<Views>(), asker);
    let word = ToWindow::PluginsChanged(changed);
    for label in others {
        let _ = word.to(app, &label);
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
