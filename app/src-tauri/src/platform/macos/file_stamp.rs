use std::fs::Metadata;
use std::os::unix::fs::MetadataExt;
use std::path::Path;

use crate::platform::{Current, FileStamp};

impl FileStamp for Current {
    fn identity(&self, _at: &Path, told: &Metadata) -> String {
        format!("{}.{}", told.ctime(), told.ctime_nsec())
    }
}
