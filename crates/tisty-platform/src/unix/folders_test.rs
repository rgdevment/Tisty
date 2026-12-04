use std::path::Path;

use crate::{Current, Folders, conformance};

#[test]
fn only_windows_shares_a_home_or_comes_from_a_store() {
    assert_eq!(Current.shared_home(), None);
    assert_eq!(Current.store_home(Path::new("/")), None);
    assert!(!Current.from_the_store(Path::new("/Applications/WindowsApps/Tisty")));
}

#[test]
fn the_folders_sit_in_the_home() {
    let home = Current.home().expect("a home");
    let roots = Current.defaults().expect("roots");
    for at in [&roots.data, &roots.config, &roots.cache] {
        assert!(
            at.starts_with(&home),
            "{} is not in {}",
            at.display(),
            home.display()
        );
    }
}

#[test]
fn the_folders_keep_the_contract() {
    conformance::folders(&Current);
}

#[test]
fn the_old_folder_holds_the_default_store() {
    let roots = Current.defaults().expect("roots");
    let legacy = Current.legacy_home().expect("an old folder");
    assert_eq!(roots.data.parent(), Some(legacy.as_path()));
}
