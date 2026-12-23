use std::time::Duration;

use tauri::{AppHandle, Runtime, WebviewWindow};

use super::tray::{PERSONALIZE, THEMES, changed};
use crate::platform::{Current, Material};

const CONTRAST: &str = r"Control Panel\Accessibility\HighContrast";
// HCF_HIGHCONTRASTON, which Windows keeps written as decimal text.
const CONTRAST_ON: u32 = 1;

// Mica came with the first Windows 11.
const MICA_SINCE: u32 = 22_000;

impl Material for Current {
    fn offers(&self) -> bool {
        super::notices::build().is_some_and(mica_on)
    }

    fn welcome(&self) -> bool {
        let person = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER);
        let clear = person
            .open_subkey(PERSONALIZE)
            .and_then(|key| key.get_value::<u32, _>("EnableTransparency"))
            .ok();
        let contrast = person
            .open_subkey(CONTRAST)
            .and_then(|key| key.get_value::<String, _>("Flags"))
            .ok();
        welcomed(clear, contrast.as_deref())
    }

    fn lay<R: Runtime>(&self, window: &WebviewWindow<R>) -> Result<(), String> {
        window_vibrancy::apply_mica(window, None).map_err(|why| why.to_string())
    }

    fn lift<R: Runtime>(&self, window: &WebviewWindow<R>) {
        let _ = window_vibrancy::clear_mica(window);
    }

    fn follow_welcome<R: Runtime>(&self, app: AppHandle<R>) {
        for key in [THEMES, CONTRAST] {
            let app = app.clone();
            std::thread::spawn(move || followed(&app, key));
        }
    }
}

fn followed<R: Runtime>(app: &AppHandle<R>, key: &str) {
    let Ok(key) = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER).open_subkey(key) else {
        return;
    };
    let mut welcome = Current.welcome();
    while changed(&key) {
        std::thread::sleep(Duration::from_millis(250));
        let now = Current.welcome();
        if now != welcome {
            welcome = now;
            crate::material::settle(app);
        }
    }
}

fn mica_on(build: u32) -> bool {
    build >= MICA_SINCE
}

fn welcomed(clear: Option<u32>, contrast: Option<&str>) -> bool {
    let contrasted = contrast
        .and_then(|flags| flags.trim().parse::<u32>().ok())
        .is_some_and(|flags| flags & CONTRAST_ON != 0);
    clear != Some(0) && !contrasted
}

#[cfg(test)]
#[path = "material_test.rs"]
mod tests;
