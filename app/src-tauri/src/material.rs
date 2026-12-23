use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, PoisonError};

use tauri::{AppHandle, Manager, Runtime, WebviewWindow};
use tisty_core::witness::{self, Fact, channel};

use crate::platform::{Current, Material};
use crate::to_window::ToWindow;

/// The windows that take the system's material, and whether each has it now.
#[derive(Default)]
pub(crate) struct Laid {
    windows: Mutex<HashMap<String, bool>>,
    // Kept apart from the session, whose lock the window's thread must never wait for.
    chosen: AtomicBool,
}

impl Laid {
    fn held(&self) -> std::sync::MutexGuard<'_, HashMap<String, bool>> {
        self.windows.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn has(&self, label: &str) -> bool {
        self.held().get(label).copied().unwrap_or(false)
    }

    /// `true` only when the page has something new to hear; a window that left is not brought back.
    fn turns(&self, label: &str, laid: bool) -> bool {
        self.held()
            .get_mut(label)
            .is_some_and(|was| std::mem::replace(was, laid) != laid)
    }
}

pub(crate) fn begun<R: Runtime>(main: &WebviewWindow<R>) {
    let app = main.app_handle();
    let on = crate::held(&app.state::<Mutex<crate::Session>>())
        .config
        .translucent();
    app.state::<Laid>().chosen.store(on, Ordering::Release);
    joined(main);
    Current.follow_welcome(app.clone());
}

pub(crate) fn chosen<R: Runtime>(app: &AppHandle<R>, on: bool) {
    app.state::<Laid>().chosen.store(on, Ordering::Release);
    settle(app);
}

pub(crate) fn joined<R: Runtime>(window: &WebviewWindow<R>) {
    let app = window.app_handle();
    let label = window.label().to_string();
    app.state::<Laid>().held().insert(label.clone(), false);
    let gone = app.clone();
    window.on_window_event(move |event| {
        if matches!(event, tauri::WindowEvent::Destroyed) {
            gone.state::<Laid>().held().remove(&label);
        }
    });
    settle(app);
}

pub(crate) fn settle<R: Runtime>(app: &AppHandle<R>) {
    let on_main = app.clone();
    let _ = app.run_on_main_thread(move || {
        let all = on_main.state::<Laid>();
        let wanted = all.chosen.load(Ordering::Acquire) && Current.welcome();
        let labels: Vec<String> = all.held().keys().cloned().collect();
        for label in labels {
            if let Some(window) = on_main.get_webview_window(&label) {
                settled(&window, wanted);
            }
        }
    });
}

fn settled<R: Runtime>(window: &WebviewWindow<R>, wanted: bool) {
    let held = window.state::<Laid>();
    if wanted == held.has(window.label()) {
        return;
    }
    let laid = wanted
        && Current
            .lay(window)
            .inspect_err(|why| {
                witness::warn(
                    channel::WINDOW,
                    "the window stays opaque: the system gave no material",
                    &[("why", Fact::Why(why.clone()))],
                );
            })
            .is_ok();
    if held.turns(window.label(), laid) {
        let _ = ToWindow::Material(laid).to(window, window.label());
    }
}

/// What a page asks as it starts: it paints itself opaque until this says otherwise.
#[tauri::command]
pub fn material_laid(window: WebviewWindow) -> bool {
    window.state::<Laid>().has(window.label())
}

/// Said by a page already painted opaque, so nobody sees the window with nothing behind it.
#[tauri::command]
pub fn material_covered(window: WebviewWindow) {
    let on_main = window.clone();
    let _ = window.run_on_main_thread(move || {
        if !on_main.state::<Laid>().has(on_main.label()) {
            Current.lift(&on_main);
        }
    });
}

#[cfg(test)]
#[path = "material_test.rs"]
mod tests;
