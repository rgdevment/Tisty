use std::path::Path;

use super::System;
use crate::CloudFolders;

impl CloudFolders for System {
    fn away(&self, at: &Path) -> bool {
        ["/mnt", "/media", "/net"]
            .iter()
            .any(|mount| at.starts_with(mount))
    }
}

#[cfg(test)]
#[path = "clouds_test.rs"]
mod tests;
