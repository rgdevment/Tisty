#![allow(unsafe_code)]

use std::cell::{OnceCell, RefCell};
use std::rc::Rc;

use webview2_com::Microsoft::Web::WebView2::Win32::{
    COREWEBVIEW2_PROCESS_FAILED_KIND_FRAME_RENDER_PROCESS_EXITED,
    COREWEBVIEW2_PROCESS_KIND_RENDERER, ICoreWebView2_4, ICoreWebView2Environment8,
    ICoreWebView2Frame, ICoreWebView2Frame2, ICoreWebView2ProcessFailedEventArgs,
    ICoreWebView2ProcessFailedEventArgs2,
};
use webview2_com::{
    FrameCreatedEventHandler, FrameNavigationStartingEventHandler, ProcessFailedEventHandler,
    ProcessInfosChangedEventHandler, take_pwstr,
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
    let fell: Rc<dyn Fn(Vec<String>)> = fell.into();
    let unnamed = fell.clone();
    let ended = ProcessFailedEventHandler::create(Box::new(move |_, args| {
        let Some(args) = args else {
            return Ok(());
        };
        let mut addresses = fallen(&args)?;
        addresses.retain(|one| one.starts_with(&served));
        if !addresses.is_empty() {
            fell(addresses);
        }
        Ok(())
    }));
    unsafe {
        let core = webview.controller().CoreWebView2()?;
        core.add_ProcessFailed(&ended, &mut 0)?;
    }
    // A process that held only frames inside the page of another ends without a ProcessFailed.
    let was = RefCell::new(Vec::new());
    let changed = ProcessInfosChangedEventHandler::create(Box::new(move |made, _| {
        let Some(made) = made else {
            return Ok(());
        };
        if lost_one(&mut was.borrow_mut(), renderers(&made.cast()?)?) {
            unnamed(Vec::new());
        }
        Ok(())
    }));
    unsafe {
        let made: ICoreWebView2Environment8 = webview.environment().cast()?;
        made.add_ProcessInfosChanged(&changed, &mut 0)
    }
}

fn renderers(made: &ICoreWebView2Environment8) -> windows::core::Result<Vec<i32>> {
    let mut ids = Vec::new();
    unsafe {
        let all = made.GetProcessInfos()?;
        let mut count = 0;
        all.Count(&mut count)?;
        for at in 0..count {
            let one = all.GetValueAtIndex(at)?;
            let (mut kind, mut id) = (Default::default(), 0);
            one.Kind(&mut kind)?;
            one.ProcessId(&mut id)?;
            if kind == COREWEBVIEW2_PROCESS_KIND_RENDERER {
                ids.push(id);
            }
        }
    }
    Ok(ids)
}

// While a window closes the list may come empty for a moment, though the others still run.
fn lost_one(was: &mut Vec<i32>, now: Vec<i32>) -> bool {
    if now.is_empty() {
        return false;
    }
    let lost = was.iter().any(|id| !now.contains(id));
    *was = now;
    lost
}

fn fallen(args: &ICoreWebView2ProcessFailedEventArgs) -> windows::core::Result<Vec<String>> {
    let mut kind = Default::default();
    unsafe { args.ProcessFailedKind(&mut kind)? };
    if kind != COREWEBVIEW2_PROCESS_FAILED_KIND_FRAME_RENDER_PROCESS_EXITED {
        return Ok(Vec::new());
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
    Ok(addresses)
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
