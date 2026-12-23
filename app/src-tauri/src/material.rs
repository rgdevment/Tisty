use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use tauri::{AppHandle, Manager, Runtime, WebviewWindow};
use tisty_core::witness::{self, Fact, channel};

use crate::platform::{Current, Material};
use crate::to_window::ToWindow;

/// The system's material behind the main window, the only one with sides to show it.
#[derive(Default)]
pub(crate) struct Backing {
    // Kept apart from the session, whose lock the window's thread must never wait for.
    chosen: AtomicBool,
    laid: AtomicBool,
}

impl Backing {
    fn wanted(&self, welcome: bool) -> bool {
        self.chosen.load(Ordering::Acquire) && welcome
    }

    fn is_laid(&self) -> bool {
        self.laid.load(Ordering::Acquire)
    }
}

pub(crate) fn begun<R: Runtime>(main: &WebviewWindow<R>) {
    let app = main.app_handle();
    let on = crate::held(&app.state::<Mutex<crate::Session>>())
        .config
        .translucent();
    chosen(app, on);
    Current.follow_welcome(app.clone());
}

pub(crate) fn chosen<R: Runtime>(app: &AppHandle<R>, on: bool) {
    app.state::<Backing>().chosen.store(on, Ordering::Release);
    settle(app);
}

pub(crate) fn settle<R: Runtime>(app: &AppHandle<R>) {
    let on_main = app.clone();
    let _ = app.run_on_main_thread(move || {
        if let Some(main) = on_main.get_webview_window("main") {
            settled(&main, &on_main.state::<Backing>());
        }
    });
}

fn settled<R: Runtime>(main: &WebviewWindow<R>, backing: &Backing) {
    let wanted = backing.wanted(Current.offers() && Current.welcome());
    if wanted == backing.is_laid() {
        return;
    }
    if wanted && let Err(why) = Current.lay(main) {
        witness::warn(
            channel::WINDOW,
            "the window stays opaque: the system gave no material",
            &[("why", Fact::Why(why))],
        );
        return;
    }
    backing.laid.store(wanted, Ordering::Release);
    let _ = ToWindow::Material(wanted).to(main, main.label());
}

/// Whether Settings has anything to offer here.
#[tauri::command]
pub fn material_offered() -> bool {
    Current.offers()
}

/// What the page asks as it starts: it paints itself opaque until this says otherwise.
#[tauri::command]
pub fn material_laid(backing: tauri::State<'_, Backing>) -> bool {
    backing.is_laid()
}

/// Said by the page once painted opaque, so nobody sees the window with nothing behind it.
#[tauri::command]
pub fn material_covered(app: AppHandle) {
    let on_main = app.clone();
    let _ = app.run_on_main_thread(move || {
        if !on_main.state::<Backing>().is_laid()
            && let Some(main) = on_main.get_webview_window("main")
        {
            Current.lift(&main);
        }
    });
}

#[cfg(test)]
#[path = "material_test.rs"]
mod tests;
