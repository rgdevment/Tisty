use std::os::windows::fs::MetadataExt;
use std::path::Path;

use super::System;
use crate::Placeholders;

const OFFLINE: u32 = 0x0000_1000;
const REPARSE_POINT: u32 = 0x0000_0400;
const RECALL_ON_OPEN: u32 = 0x0004_0000;
const RECALL_ON_DATA_ACCESS: u32 = 0x0040_0000;

impl Placeholders for System {
    fn held_away(&self, at: &Path) -> bool {
        let Ok(told) = std::fs::symlink_metadata(at) else {
            return false;
        };
        if told.file_type().is_symlink() {
            return std::fs::metadata(at).is_ok_and(|one| marked(one.file_attributes()));
        }
        marked(told.file_attributes())
    }
}

fn marked(attributes: u32) -> bool {
    attributes & (OFFLINE | RECALL_ON_DATA_ACCESS) != 0
        || attributes & (REPARSE_POINT | RECALL_ON_OPEN) == REPARSE_POINT | RECALL_ON_OPEN
}

#[cfg(test)]
#[path = "placeholders_test.rs"]
mod tests;
