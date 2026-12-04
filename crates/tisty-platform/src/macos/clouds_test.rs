use std::path::Path;

use super::System;
use crate::CloudFolders;

#[test]
fn a_mounted_volume_is_away_and_a_home_folder_is_not() {
    assert!(System.away(Path::new("/Volumes/nas/tasks")));
    assert!(!System.away(Path::new("/Users/mario/tasks")));
}
