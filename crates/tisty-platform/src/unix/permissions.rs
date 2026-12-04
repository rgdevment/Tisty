use std::fs::{File, OpenOptions};
use std::io;
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::Path;

use crate::{Current, Permissions};

const FOLDER_ALONE: u32 = 0o700;
const FILE_ALONE: u32 = 0o600;

impl Permissions for Current {
    fn ours_alone(&self, at: &Path) -> io::Result<()> {
        let mode = match at.is_dir() {
            true => FOLDER_ALONE,
            false => FILE_ALONE,
        };
        std::fs::set_permissions(at, std::fs::Permissions::from_mode(mode))
    }

    fn key_alone(&self, at: &Path) -> io::Result<()> {
        self.ours_alone(at)
    }

    fn tucked(&self, _home: &Path) -> io::Result<()> {
        Ok(())
    }

    fn made_private(&self, at: &Path) -> io::Result<File> {
        OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(FILE_ALONE)
            .open(at)
    }
}
