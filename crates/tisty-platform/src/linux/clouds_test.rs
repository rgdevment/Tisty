use std::path::Path;

use super::System;
use crate::CloudFolders;

#[test]
fn a_mount_is_away_and_a_home_folder_is_not() {
    for mount in ["/mnt/nas/tasks", "/media/usb/tasks", "/net/nas/tasks"] {
        assert!(System.away(Path::new(mount)), "{mount}");
    }
    assert!(!System.away(Path::new("/home/mario/tasks")));
    assert!(!System.away(Path::new("/mntx/tasks")));
}
