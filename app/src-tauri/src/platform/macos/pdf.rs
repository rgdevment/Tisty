use std::path::Path;
use std::sync::mpsc::Sender;

use objc2::msg_send;
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2_app_kit::{
    NSPrintInfo, NSPrintJobSavingURL, NSPrintOperation, NSPrintSaveJob, NSPrintingPaginationMode,
    NSWindow,
};
use objc2_foundation::{NSSize, NSString, NSURL};
use tauri::webview::PlatformWebview;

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
        let info = NSPrintInfo::new();
        info.setPaperSize(NSSize::new(wide * 72.0, high * 72.0));
        info.setTopMargin(TOP * 72.0);
        info.setBottomMargin(TOP * 72.0);
        info.setLeftMargin(SIDE * 72.0);
        info.setRightMargin(SIDE * 72.0);
        info.setHorizontalPagination(NSPrintingPaginationMode::Fit);
        info.setVerticalPagination(NSPrintingPaginationMode::Automatic);
        info.setVerticallyCentered(false);
        let url = NSURL::fileURLWithPath(&NSString::from_str(&to.to_string_lossy()));
        // SAFETY: the live WKWebView and NSWindow on the main thread, and AppKit's own keys for the job.
        unsafe {
            info.setJobDisposition(NSPrintSaveJob);
            let saving: &AnyObject = &url;
            info.dictionary().insert(NSPrintJobSavingURL, saving);
            let view = &*(platform.inner() as *const AnyObject);
            let window = &*(platform.ns_window() as *const NSWindow);
            let operation: Retained<NSPrintOperation> =
                msg_send![view, printOperationWithPrintInfo: &*info];
            operation.setShowsPrintPanel(false);
            operation.setShowsProgressPanel(false);
            // WebKit prints only through the modal call; run on its own, it writes blank sheets.
            operation.runOperationModalForWindow_delegate_didRunSelector_contextInfo(
                window,
                None,
                None,
                std::ptr::null_mut(),
            );
        }
        let to = to.to_path_buf();
        std::thread::spawn(move || {
            let _ = done.send(landed(&to));
        });
    }
}

// The modal call tells its end only to a delegate, so the file settling on disk is the answer.
fn landed(to: &Path) -> bool {
    let mut last = None;
    for _ in 0..240 {
        std::thread::sleep(std::time::Duration::from_millis(250));
        let now = std::fs::metadata(to).ok().map(|one| one.len());
        if now.is_some_and(|bytes| bytes > 0) && now == last {
            return true;
        }
        last = now;
    }
    false
}
