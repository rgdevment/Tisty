use std::os::windows::fs::MetadataExt;
use std::path::Path;

use super::System;
use crate::Placeholders;
use crate::plain::attributes::marked;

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

#[cfg(test)]
#[path = "placeholders_test.rs"]
mod tests;
