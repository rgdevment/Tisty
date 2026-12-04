use tauri::{AppHandle, Manager, Runtime, Window};

use crate::platform::{Current, Sight};

impl Sight for Current {
    fn docked<R: Runtime>(&self, _app: &AppHandle<R>, _shown: bool) {}

    fn undock_unless_seen<R: Runtime>(&self, _app: &AppHandle<R>, _leaving: &str) {}

    /// WebView2 never learns that its window went out of sight, so the main page is told.
    fn page_seen<R: Runtime>(&self, app: &AppHandle<R>, seen: bool) -> bool {
        let (Some(window), Some(unseen)) =
            (app.get_webview_window("main"), app.try_state::<Unseen>())
        else {
            return false;
        };
        if !unseen.turns(seen) {
            return false;
        }
        let page: &tauri::Webview<R> = window.as_ref();
        let _ = match seen {
            true => page.show(),
            false => page.hide(),
        };
        true
    }

    fn page_follows<R: Runtime>(&self, window: &Window<R>) {
        let Some(seen) = sight_after_a_resize(
            window.is_visible().unwrap_or(false),
            window.is_minimized().unwrap_or(false),
        ) else {
            return;
        };
        let app = window.app_handle();
        // Focus that reached the window while its page was hidden never got to the page.
        if self.page_seen(app, seen)
            && seen
            && window.is_focused().unwrap_or(false)
            && let Some(main) = app.get_webview_window("main")
        {
            let page: &tauri::Webview<R> = main.as_ref();
            let _ = page.set_focus();
        }
    }
}

#[derive(Default)]
pub(super) struct Unseen(std::sync::atomic::AtomicBool);

impl Unseen {
    fn turns(&self, seen: bool) -> bool {
        self.0.swap(!seen, std::sync::atomic::Ordering::SeqCst) == seen
    }
}

fn sight_after_a_resize(visible: bool, minimized: bool) -> Option<bool> {
    visible.then_some(!minimized)
}

#[cfg(test)]
#[path = "sight_test.rs"]
mod tests;
