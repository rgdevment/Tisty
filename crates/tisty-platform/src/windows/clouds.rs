use std::path::{Path, PathBuf};

use super::System;
use crate::CloudFolders;
use crate::contracts::clouds::cloud::{DRIVE, DROPBOX, ICLOUD, ONEDRIVE};
use crate::contracts::clouds::{here, mine, told_by};

impl CloudFolders for System {
    fn ordered(&self) -> Vec<(&'static str, &'static str)> {
        vec![
            (DRIVE, "Google Drive"),
            (ONEDRIVE, "OneDrive"),
            (DROPBOX, "Dropbox"),
            (ICLOUD, "iCloud Drive"),
        ]
    }

    fn found(&self, key: &str, home: &Path) -> Option<PathBuf> {
        match key {
            DRIVE => my_drive(),
            ONEDRIVE => ["OneDrive", "OneDriveConsumer", "OneDriveCommercial"]
                .iter()
                .filter_map(std::env::var_os)
                .map(PathBuf::from)
                .find(|at| at.is_dir()),
            DROPBOX => ["LOCALAPPDATA", "APPDATA"]
                .iter()
                .filter_map(std::env::var_os)
                .map(|at| PathBuf::from(at).join("Dropbox").join("info.json"))
                .find_map(|at| told_by(&at)),
            ICLOUD => here(home.join("iCloudDrive")),
            _ => None,
        }
    }

    fn away(&self, at: &Path) -> bool {
        let said = at.as_os_str().to_string_lossy();
        said.starts_with("\\\\") || said.starts_with("//")
    }
}

fn my_drive() -> Option<PathBuf> {
    let local = PathBuf::from(std::env::var_os("LOCALAPPDATA")?);
    if !local.join("Google").join("DriveFS").is_dir() {
        return None;
    }
    (b'C'..=b'Z').find_map(|letter| mine(&PathBuf::from(format!("{}:\\", letter as char))))
}

#[cfg(test)]
#[path = "clouds_test.rs"]
mod tests;
