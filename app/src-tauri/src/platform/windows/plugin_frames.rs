#![allow(unsafe_code)]

use std::cell::OnceCell;

use webview2_com::Microsoft::Web::WebView2::Win32::{
    COREWEBVIEW2_PROCESS_FAILED_KIND_FRAME_RENDER_PROCESS_EXITED, ICoreWebView2_4,
    ICoreWebView2Frame, ICoreWebView2Frame2, ICoreWebView2ProcessFailedEventArgs,
    ICoreWebView2ProcessFailedEventArgs2,
};
use webview2_com::{
    FrameCreatedEventHandler, FrameNavigationStartingEventHandler, ProcessFailedEventHandler,
    take_pwstr,
};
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
        holds(webview, served_at(scheme), lost).map_err(|why| why.to_string())
    }

    fn frames_fall(
        &self,
        webview: &tauri::webview::PlatformWebview,
        scheme: &str,
        fell: Box<dyn Fn(Vec<String>)>,
    ) -> Result<(), String> {
        hears_falls(webview, served_at(scheme), fell).map_err(|why| why.to_string())
    }
}

fn served_at(scheme: &str) -> String {
    format!("http://{scheme}.")
}

fn hears_falls(
    webview: &tauri::webview::PlatformWebview,
    served: String,
    fell: Box<dyn Fn(Vec<String>)>,
) -> windows::core::Result<()> {
    let ended = ProcessFailedEventHandler::create(Box::new(move |_, args| {
        let Some(args) = args else {
            return Ok(());
        };
        if let Some(mut addresses) = fallen(&args)? {
            addresses.retain(|one| one.starts_with(&served));
            fell(addresses);
        }
        Ok(())
    }));
    unsafe {
        let core = webview.controller().CoreWebView2()?;
        core.add_ProcessFailed(&ended, &mut 0)
    }
}

fn fallen(
    args: &ICoreWebView2ProcessFailedEventArgs,
) -> windows::core::Result<Option<Vec<String>>> {
    let mut kind = Default::default();
    unsafe { args.ProcessFailedKind(&mut kind)? };
    if kind != COREWEBVIEW2_PROCESS_FAILED_KIND_FRAME_RENDER_PROCESS_EXITED {
        return Ok(None);
    }
    let mut addresses = Vec::new();
    let mut more = Default::default();
    unsafe {
        let args: ICoreWebView2ProcessFailedEventArgs2 = args.cast()?;
        let frames = args.FrameInfosForFailedProcess()?.GetIterator()?;
        frames.HasCurrent(&mut more)?;
        while more.as_bool() {
            let mut address = PWSTR::null();
            frames.GetCurrent()?.Source(&mut address)?;
            addresses.push(bare(&take_pwstr(address)));
            frames.MoveNext(&mut more)?;
        }
    }
    Ok(Some(addresses))
}

// What follows the path is the page's own to change, and may hold anything.
fn bare(address: &str) -> String {
    address
        .split(['?', '#'])
        .next()
        .unwrap_or_default()
        .to_owned()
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

#[cfg(test)]
#[path = "plugin_frames_test.rs"]
mod tests;
