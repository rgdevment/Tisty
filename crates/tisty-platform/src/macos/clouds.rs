use std::path::Path;

use super::System;
use crate::CloudFolders;

impl CloudFolders for System {
    fn away(&self, at: &Path) -> bool {
        at.starts_with("/Volumes")
    }
}

#[cfg(test)]
#[path = "clouds_test.rs"]
mod tests;
