#![allow(unsafe_code)]

use std::cell::OnceCell;

use webview2_com::Microsoft::Web::WebView2::Win32::{
    ICoreWebView2_4, ICoreWebView2Frame, ICoreWebView2Frame2,
};
use webview2_com::{FrameCreatedEventHandler, FrameNavigationStartingEventHandler, take_pwstr};
use windows::core::{Interface, PWSTR};

use crate::platform::{Current, PluginFrames};

impl PluginFrames for Current {
    fn frames_held_apart(&self) -> bool {
        true
    }

    // It is started with no name it can resolve.
    fn frames_kept_off_the_network(&self) -> bool {
        true
    }

    // WebView2 asks about a frame apart from the window, and Tauri listens to the window's question alone.
    fn frames_ask_the_window(&self) -> bool {
        false
    }

    // WebView2 serves a registered scheme behind `http://<scheme>.localhost`.
    fn scheme_origin(&self, scheme: &str) -> String {
        format!("http://{scheme}.localhost")
    }

    // Wry hands over whatever begins with `http://<scheme>.`, and the window's policy lets in what ends in
    // `.addons.localhost`, where no page of Tisty's is served.
    fn scheme_origin_at(&self, scheme: &str, place: &str) -> String {
        format!("http://{scheme}.{place}.addons.localhost")
    }

    // Each has a process apart from the window's.
    fn frames_hold_the_window(&self) -> bool {
        false
    }

    // The window's policy names Tisty's own pages for the frames it makes itself, and a frame may go wherever it names.
    fn frames_stay(
        &self,
        webview: &tauri::webview::PlatformWebview,
        scheme: &str,
        lost: Box<dyn Fn()>,
    ) -> Result<(), String> {
        holds(webview, format!("http://{scheme}."), lost).map_err(|why| why.to_string())
    }
}

fn holds(
    webview: &tauri::webview::PlatformWebview,
    served: String,
    lost: Box<dyn Fn()>,
) -> windows::core::Result<()> {
    let created = FrameCreatedEventHandler::create(Box::new(move |_, args| {
        let Some(args) = args else {
            return Ok(());
        };
        let frame = unsafe { args.Frame() }.inspect_err(|_| lost())?;
        match held(&frame, &served) {
            // One that closed before it was told of has no page to leave.
            Err(_) if is_gone(&frame) => Ok(()),
            said => said.inspect_err(|_| lost()),
        }
    }));
    unsafe {
        let core: ICoreWebView2_4 = webview.controller().CoreWebView2()?.cast()?;
        core.add_FrameCreated(&created, &mut 0)
    }
}

fn is_gone(frame: &ICoreWebView2Frame) -> bool {
    let mut gone = Default::default();
    unsafe { frame.IsDestroyed(&mut gone) }.is_ok() && gone.as_bool()
}

fn held(frame: &ICoreWebView2Frame, served: &str) -> windows::core::Result<()> {
    let frame: ICoreWebView2Frame2 = frame.cast()?;
    let opened = OnceCell::new();
    let served = served.to_owned();
    let leaving = FrameNavigationStartingEventHandler::create(Box::new(move |_, args| {
        let Some(args) = args else {
            return Ok(());
        };
        let mut address = PWSTR::null();
        unsafe { args.Uri(&mut address)? };
        let is_plugins = take_pwstr(address).starts_with(&served);
        if opened.set(is_plugins).is_err() && opened.get() == Some(&true) {
            unsafe { args.SetCancel(true)? };
        }
        Ok(())
    }));
    unsafe { frame.add_NavigationStarting(&leaving, &mut 0) }
}
