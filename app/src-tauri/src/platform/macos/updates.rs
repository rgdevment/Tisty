use std::path::Path;

use tauri_plugin_updater::Update;

use crate::platform::{Current, Updates};

impl Updates for Current {
    fn replaceable(&self) -> bool {
        std::env::current_exe()
            .ok()
            .and_then(|exe| super::autostart::bundle_of(&exe))
            .and_then(|bundle| bundle.parent().map(Path::to_path_buf))
            .is_some_and(|folder| {
                let probe = folder.join(format!(".tisty-{}", std::process::id()));
                let wrote = std::fs::write(&probe, b"").is_ok();
                let _ = std::fs::remove_file(&probe);
                wrote
            })
    }

    /// A copy running from the mounted disk image cannot replace itself: the volume is read only, and
    /// the plugin only finds that out after the whole download.
    fn mounted(&self, running: Option<&Path>) -> bool {
        running.is_some_and(|at| at.starts_with("/Volumes/") || at.starts_with("/private/tmp/"))
    }

    /// Whether this process runs translated by Rosetta. Only an Apple Silicon Mac carries the key, so
    /// an Intel one answers with an error, which reads as no.
    #[allow(unsafe_code)]
    fn translated(&self) -> bool {
        unsafe extern "C" {
            fn sysctlbyname(
                name: *const std::ffi::c_char,
                oldp: *mut std::ffi::c_void,
                oldlenp: *mut usize,
                newp: *mut std::ffi::c_void,
                newlen: usize,
            ) -> std::ffi::c_int;
        }
        let mut yes: std::ffi::c_int = 0;
        let mut len = size_of::<std::ffi::c_int>();
        let rc = unsafe {
            sysctlbyname(
                c"sysctl.proc_translated".as_ptr(),
                (&raw mut yes).cast(),
                &raw mut len,
                std::ptr::null_mut(),
                0,
            )
        };
        rc == 0 && yes == 1
    }

    fn returns(&self, _seen: bool) -> std::io::Result<()> {
        Ok(())
    }

    fn readied(&self, update: Update, _reopens: bool) -> Update {
        update
    }
}

#[cfg(test)]
#[path = "updates_test.rs"]
mod tests;
