use tauri::{AppHandle, Manager, Runtime, Window};

use crate::platform::{Current, Sight};
use crate::tray::kept;

impl Sight for Current {
    /// The activation policy, not tao's Dock hiding, which drops Cmd+H and skips a hide right after a show.
    fn docked<R: Runtime>(&self, app: &AppHandle<R>, shown: bool) {
        kept(
            app.set_activation_policy(match shown {
                true => tauri::ActivationPolicy::Regular,
                false => tauri::ActivationPolicy::Accessory,
            }),
            "the Dock icon would not change",
        );
    }

    /// A window on its way out may still be listed as visible, so it is named and left out.
    fn undock_unless_seen<R: Runtime>(&self, app: &AppHandle<R>, leaving: &str) {
        // Quitting tears the windows down, and a message after the event loop is gone makes tao panic.
        if app
            .try_state::<crate::desktop::Leaving>()
            .is_some_and(|it| it.0.load(std::sync::atomic::Ordering::SeqCst))
        {
            return;
        }
        let seen = app.webview_windows().iter().any(|(label, window)| {
            label != leaving
                && label != "quick"
                && (window.is_visible().unwrap_or(false) || window.is_minimized().unwrap_or(false))
        });
        if !seen {
            self.docked(app, false);
        }
    }

    fn page_seen<R: Runtime>(&self, _app: &AppHandle<R>, _seen: bool) -> bool {
        false
    }

    fn page_follows<R: Runtime>(&self, _window: &Window<R>) {}
}
