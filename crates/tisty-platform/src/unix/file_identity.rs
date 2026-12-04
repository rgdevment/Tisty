use std::fs::Metadata;
use std::io;
use std::os::unix::fs::MetadataExt;
use std::path::Path;

use crate::contracts::file_identity::mark;
use crate::{Current, FileIdentity};

impl FileIdentity for Current {
    type Twin = (u64, u64);

    fn told_apart(&self, at: &Path) -> Option<String> {
        let one = std::fs::metadata(at).ok()?;
        mark(one.dev(), one.ino())
    }

    fn twin(&self, told: &Metadata, _at: &Path) -> io::Result<(u64, u64)> {
        Ok((told.dev(), told.ino()))
    }
}
