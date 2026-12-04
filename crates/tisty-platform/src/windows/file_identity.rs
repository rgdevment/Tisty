use std::fs::Metadata;
use std::io;
use std::path::Path;

use super::System;
use crate::FileIdentity;
use crate::contracts::file_identity::mark;

impl FileIdentity for System {
    type Twin = same_file::Handle;

    fn told_apart(&self, at: &Path) -> Option<String> {
        let held = winapi_util::Handle::from_path_any(at).ok()?;
        let one = winapi_util::file::information(&held).ok()?;
        mark(one.volume_serial_number(), one.file_index())
    }

    fn twin(&self, _told: &Metadata, at: &Path) -> io::Result<same_file::Handle> {
        same_file::Handle::from_path(at)
    }
}
