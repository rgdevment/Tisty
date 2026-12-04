use std::path::Path;
use std::sync::mpsc::Sender;

use tauri::webview::PlatformWebview;
use webview2_com::Microsoft::Web::WebView2::Win32::{ICoreWebView2_7, ICoreWebView2Environment6};
use windows::core::{HSTRING, Interface};

use crate::pdf::{SIDE, TOP};
use crate::platform::{Current, Pdf};

impl Pdf for Current {
    #[allow(unsafe_code)]
    fn started(
        &self,
        platform: &PlatformWebview,
        to: &Path,
        (wide, high): (f64, f64),
        done: Sender<bool>,
    ) {
        let told = done.clone();
        let asked = || -> windows::core::Result<()> {
            // SAFETY: live COM objects handed over on their own thread, each call borrowing values that outlive it.
            unsafe {
                let view: ICoreWebView2_7 = platform.controller().CoreWebView2()?.cast()?;
                let made: ICoreWebView2Environment6 = platform.environment().cast()?;
                let settings = made.CreatePrintSettings()?;
                settings.SetPageWidth(wide)?;
                settings.SetPageHeight(high)?;
                settings.SetMarginTop(TOP)?;
                settings.SetMarginBottom(TOP)?;
                settings.SetMarginLeft(SIDE)?;
                settings.SetMarginRight(SIDE)?;
                settings.SetShouldPrintBackgrounds(true)?;
                settings.SetShouldPrintHeaderAndFooter(false)?;
                let handler = webview2_com::PrintToPdfCompletedHandler::create(Box::new(
                    move |result, printed| {
                        let _ = told.send(result.is_ok() && printed);
                        Ok(())
                    },
                ));
                view.PrintToPdf(
                    &HSTRING::from(to.to_string_lossy().as_ref()),
                    &settings,
                    &handler,
                )
            }
        };
        if asked().is_err() {
            let _ = done.send(false);
        }
    }
}
