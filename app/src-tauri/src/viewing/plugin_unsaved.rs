use std::sync::Mutex;

use tauri::{AppHandle, Manager, Runtime};
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons, MessageDialogKind};

use super::plugin_window::open_one;
use crate::plugin_bridge::Approved;
use crate::viewing::{self, Shown, Views};
use crate::{Session, native};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Leaving {
    Window,
    Tisty,
}

impl Leaving {
    const fn words(self) -> (&'static str, &'static str) {
        match self {
            Self::Window => ("pluginUnsavedClose", "pluginUnsavedCloseYes"),
            Self::Tisty => ("pluginUnsavedQuit", "pluginUnsavedQuitYes"),
        }
    }
}

pub(crate) fn unsaved_by(views: &Views, label: &str) -> Option<String> {
    match viewing::shown_in(views, label) {
        Ok(Shown::Block(fenced)) if viewing::is_unsaved(views, label) => Some(fenced.plugin),
        _ => None,
    }
}

pub(crate) fn let_go(views: &Views, label: &str) {
    if let Ok(mut shown) = views.shown.lock() {
        shown.remove(label);
    }
    viewing::mark_unsaved(views, label, false);
}

fn asking(views: &Views, label: &str, leaving: Leaving) -> bool {
    views.asking.lock().is_ok_and(|mut held| {
        let Some(kept) = held.get_mut(label) else {
            held.insert(label.to_owned(), leaving);
            return true;
        };
        if leaving == Leaving::Tisty {
            *kept = leaving;
        }
        false
    })
}

pub(crate) fn asked(views: &Views, label: &str) -> Option<Leaving> {
    views.asking.lock().ok()?.remove(label)
}

pub(crate) fn asks_first<R: Runtime>(app: &AppHandle<R>, label: &str, leaving: Leaving) -> bool {
    let views = app.state::<Views>();
    let Some(plugin) = unsaved_by(&views, label) else {
        return false;
    };
    let Some(window) = app.get_webview_window(label) else {
        let_go(&views, label);
        return false;
    };
    crate::diagramming::brought(&window);
    if !asking(&views, label, leaving) {
        return true;
    }
    let lang = viewing::lang_of(app);
    let named = open_one(&app.state::<Mutex<Session>>(), &plugin)
        .ok()
        .map(|open| open.named_in(lang).to_owned())
        .or_else(|| Some(app.state::<Approved>().record(&plugin)?.name))
        .unwrap_or(plugin);
    let (question, yes) = leaving.words();
    let (app, label) = (app.clone(), label.to_owned());
    window
        .dialog()
        .message(native::with(lang, question, &[("name", &named)]))
        .title("Tisty")
        .kind(MessageDialogKind::Warning)
        .parent(&window)
        .buttons(MessageDialogButtons::OkCancelCustom(
            native::text(lang, yes).into(),
            native::text(lang, "pluginUnsavedStay").into(),
        ))
        .show(move |leaves| answered(&app, &label, leaves));
    true
}

fn answered<R: Runtime>(app: &AppHandle<R>, label: &str, leaves: bool) {
    let views = app.state::<Views>();
    let leaving = asked(&views, label);
    if !leaves {
        return;
    }
    let_go(&views, label);
    if let Some(window) = app.get_webview_window(label) {
        let _ = window.destroy();
    }
    if leaving == Some(Leaving::Tisty) {
        crate::desktop::parting(app);
    }
}

#[cfg(test)]
#[path = "plugin_unsaved_test.rs"]
mod tests;
