use std::path::Path;

use tauri_plugin_updater::Update;

use crate::platform::{Current, Updates};
use crate::waking::HUSHED;

impl Updates for Current {
    fn replaceable(&self) -> bool {
        true
    }

    fn mounted(&self, _running: Option<&Path>) -> bool {
        false
    }

    fn translated(&self) -> bool {
        false
    }

    fn returns(&self, seen: bool) -> std::io::Result<()> {
        reopened_with(back_with(seen)).map_err(|why| std::io::Error::other(why.message()))
    }

    fn readied(&self, update: Update, reopens: bool) -> Update {
        update.restart_after_install(reopens)
    }
}

fn back_with(seen: bool) -> &'static str {
    if seen { "" } else { HUSHED }
}

/// A crash, a hang and a reboot are left out: only being closed to be replaced reopens it.
#[allow(unsafe_code)]
fn reopened_with(line: &str) -> windows::core::Result<()> {
    use windows::Win32::System::Recovery::{
        RESTART_NO_CRASH, RESTART_NO_HANG, RESTART_NO_REBOOT, RegisterApplicationRestart,
    };

    // Windows keeps its own copy of the line, so it need not outlive the call.
    unsafe {
        RegisterApplicationRestart(
            &windows::core::HSTRING::from(line),
            RESTART_NO_CRASH | RESTART_NO_HANG | RESTART_NO_REBOOT,
        )
    }
}

#[cfg(test)]
#[path = "updates_test.rs"]
mod tests;
