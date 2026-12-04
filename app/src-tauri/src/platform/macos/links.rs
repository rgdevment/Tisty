use objc2_app_kit::NSWorkspace;
use objc2_foundation::{NSString, NSURL};

use crate::platform::{Current, Links};

impl Links for Current {
    // Calendar, the app an Apple calendar file opens in, is only on a Mac.
    const CALENDAR_APP: Option<&'static str> = Some("Calendar");

    fn handles(&self, scheme: &str) -> bool {
        NSURL::URLWithString(&NSString::from_str(&format!("{scheme}://open"))).is_some_and(
            |probe| {
                NSWorkspace::sharedWorkspace()
                    .URLForApplicationToOpenURL(&probe)
                    .is_some()
            },
        )
    }
}
