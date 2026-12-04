use std::path::Path;

use super::System;
use crate::CloudFolders;
use crate::contracts::clouds::cloud::DRIVE;

#[test]
fn a_share_is_away_and_a_local_disk_is_not() {
    assert!(System.away(Path::new(r"\\nas\tasks")));
    assert!(System.away(Path::new("//nas/tasks")));
    assert!(!System.away(Path::new(r"D:\tasks")));
}

#[test]
fn google_drive_comes_first_on_windows() {
    assert_eq!(System.ordered().first().map(|(key, _)| *key), Some(DRIVE));
}
