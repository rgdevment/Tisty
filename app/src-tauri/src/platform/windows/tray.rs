use tauri::image::Image;
use tauri::tray::TrayIcon;
use tauri::{AppHandle, Runtime};

use crate::platform::{Current, Tray};

const ON_DARK: &[u8] = include_bytes!("../../../icons/tray/tray-windows/on-dark-32.png");
const ON_LIGHT: &[u8] = include_bytes!("../../../icons/tray/tray-windows/on-light-32.png");
pub(super) const THEMES: &str = r"Software\Microsoft\Windows\CurrentVersion\Themes";
pub(super) const PERSONALIZE: &str =
    r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";

impl Tray for Current {
    fn art(&self, dark: bool) -> Option<Image<'static>> {
        Image::from_bytes(for_bar(dark)).ok()
    }

    fn dressed<R: Runtime>(&self, _tray: &TrayIcon<R>) {}

    fn dark_bar(&self) -> bool {
        winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER)
            .open_subkey(PERSONALIZE)
            .and_then(|key| key.get_value::<u32, _>("SystemUsesLightTheme"))
            .map(|light| light == 0)
            .unwrap_or(true)
    }

    // A taskbar-only theme change raises no ThemeChanged; Themes is watched since Personalize may not exist yet.
    fn follow_bar<R: Runtime>(&self, app: AppHandle<R>) {
        std::thread::spawn(move || {
            let Ok(key) =
                winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER).open_subkey(THEMES)
            else {
                return;
            };
            // Themes also hears the wallpaper and the accent, so only a turned taskbar repaints.
            let mut dark = Current.dark_bar();
            while changed(&key) {
                // Windows writes a theme as a burst of values, so the bar is read once it has settled.
                std::thread::sleep(std::time::Duration::from_millis(250));
                let now = Current.dark_bar();
                if now == dark {
                    continue;
                }
                dark = now;
                let painted = app.clone();
                let _ = app.run_on_main_thread(move || crate::tray::repaint(&painted));
            }
        });
    }
}

fn for_bar(dark: bool) -> &'static [u8] {
    if dark { ON_DARK } else { ON_LIGHT }
}

/// Blocks until anything under `key` is written or made; false once it can no longer be watched.
#[allow(unsafe_code)]
pub(super) fn changed(key: &winreg::RegKey) -> bool {
    use windows::Win32::System::Registry::{
        HKEY, REG_NOTIFY_CHANGE_LAST_SET, REG_NOTIFY_CHANGE_NAME, RegNotifyChangeKeyValue,
    };

    // The handle stays open while `key` is borrowed, and a synchronous wait takes no event.
    unsafe {
        RegNotifyChangeKeyValue(
            HKEY(key.raw_handle() as _),
            true,
            REG_NOTIFY_CHANGE_NAME | REG_NOTIFY_CHANGE_LAST_SET,
            None,
            false,
        )
    }
    .is_ok()
}

#[cfg(test)]
#[path = "tray_test.rs"]
mod tests;
