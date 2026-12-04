use std::os::macos::fs::MetadataExt;
use std::path::Path;
use std::process::{Command, Stdio};

use super::System;
use crate::Placeholders;

// Since Sonoma, iCloud, Dropbox and OneDrive on a Mac leave no sidecar, only this flag.
const SF_DATALESS: u32 = 0x4000_0000;

impl Placeholders for System {
    const FETCHES: bool = true;

    fn held_away(&self, at: &Path) -> bool {
        std::fs::metadata(at).is_ok_and(|one| dataless(one.st_flags()))
    }

    fn fetched(&self, at: &Path) -> bool {
        Command::new("/usr/bin/brctl")
            .arg("download")
            .arg(at)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|done| done.success())
    }
}

fn dataless(flags: u32) -> bool {
    flags & SF_DATALESS != 0
}

#[cfg(test)]
#[path = "placeholders_test.rs"]
mod tests;
