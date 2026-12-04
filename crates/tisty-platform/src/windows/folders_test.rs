use std::path::Path;

use super::System;
use crate::{Folders, STORE_PACKAGE, conformance};

#[test]
fn a_copy_under_windows_apps_is_the_stores() {
    let packaged = Path::new(r"C:\Program Files\WindowsApps\Tisty_x64\tisty.exe");
    assert!(System.from_the_store(packaged));
    assert!(!System.from_the_store(Path::new(r"C:\Tools\tisty.exe")));
}

#[test]
fn the_store_copy_is_found_under_its_own_package_or_another_of_ours() {
    let room = tempfile::tempdir().unwrap();
    let local = room.path();
    assert_eq!(System.store_home(local), None, "no package, no copy");

    let other = local.join(r"Packages\rgdevment.Tisty_other\LocalCache\Local\tisty");
    std::fs::create_dir_all(&other).unwrap();
    assert_eq!(System.store_home(local), Some(other));

    let exact = local
        .join("Packages")
        .join(STORE_PACKAGE)
        .join(r"LocalCache\Local\tisty");
    std::fs::create_dir_all(&exact).unwrap();
    assert_eq!(
        System.store_home(local),
        Some(exact),
        "its own package first"
    );
}

#[test]
fn a_package_of_someone_else_is_not_ours() {
    let room = tempfile::tempdir().unwrap();
    let stranger = room
        .path()
        .join(r"Packages\Someone.Else_x\LocalCache\Local\tisty");
    std::fs::create_dir_all(&stranger).unwrap();
    assert_eq!(System.store_home(room.path()), None);
}

#[test]
fn every_install_shares_one_home_in_the_profile() {
    let shared = System.shared_home().expect("Windows has a profile");
    assert_eq!(shared, System.home().unwrap().join(".tisty"));
}

#[test]
fn the_folders_keep_the_contract() {
    conformance::folders(&System);
}
