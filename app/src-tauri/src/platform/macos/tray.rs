use tauri::image::Image;
use tauri::tray::TrayIcon;
use tauri::{AppHandle, Runtime};

use crate::platform::{Current, Tray};
use crate::tray::kept;

const MACOS: &[u8] = include_bytes!("../../../icons/tray/tray-macos/menubarTemplate@2x.png");

impl Tray for Current {
    fn art(&self, _dark: bool) -> Option<Image<'static>> {
        Image::from_bytes(MACOS).ok()
    }

    fn dressed<R: Runtime>(&self, tray: &TrayIcon<R>) {
        kept(
            tray.set_icon_templated(self.art(true)),
            "the tray icon would not be a template",
        );
    }

    fn dark_bar(&self) -> bool {
        true
    }

    fn follow_bar<R: Runtime>(&self, _app: AppHandle<R>) {}
}
