use objc2::runtime::{AnyObject, Sel};
use objc2::{class, msg_send, sel};
use tauri::AppHandle;
use tisty_core::witness::{self, Fact, channel};

use crate::platform::{Current, Pasting};

impl Pasting for Current {
    fn pasted_plainly(&self, app: &AppHandle) {
        if let Err(e) = app.run_on_main_thread(pasted_here) {
            witness::warn(
                channel::WINDOW,
                "the paste without formatting never reached the window",
                &[("why", Fact::Why(e.to_string()))],
            );
        }
    }

    fn menu_pasted(&self, app: &AppHandle, _plainly: bool) -> bool {
        let sent = app.run_on_main_thread(pasted_here);
        if let Err(e) = &sent {
            witness::warn(
                channel::WINDOW,
                "the menu's paste never reached the window",
                &[("why", Fact::Why(e.to_string()))],
            );
        }
        sent.is_ok()
    }
}

fn pasted_here() {
    asked_of_the_focus(sel!(paste:));
}

/// On the main thread, with one of AppKit's own editing actions.
#[allow(unsafe_code)]
pub(super) fn asked_of_the_focus(action: Sel) {
    // The responder chain holds the page that has the focus, so the action lands there: a paste, with every type the clipboard has.
    unsafe {
        let shared: *mut AnyObject = msg_send![class!(NSApplication), sharedApplication];
        if shared.is_null() {
            return;
        }
        let nobody: *mut AnyObject = std::ptr::null_mut();
        let _: bool = msg_send![shared, sendAction: action, to: nobody, from: nobody];
    }
}
