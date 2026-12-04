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

#[allow(unsafe_code)]
fn pasted_here() {
    use objc2::runtime::AnyObject;
    use objc2::{class, msg_send, sel};

    // The responder chain holds the page that has the focus, so the paste lands there with every type the clipboard has.
    unsafe {
        let shared: *mut AnyObject = msg_send![class!(NSApplication), sharedApplication];
        if shared.is_null() {
            return;
        }
        let nobody: *mut AnyObject = std::ptr::null_mut();
        let _: bool = msg_send![shared, sendAction: sel!(paste:), to: nobody, from: nobody];
    }
}
