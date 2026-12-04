use std::path::{Path, PathBuf};

use crate::{Current, Folders, conformance};

#[test]
fn only_windows_shares_a_home_or_comes_from_a_store() {
    assert_eq!(Current.shared_home(), None);
    assert_eq!(Current.store_home(Path::new("/")), None);
    assert!(!Current.from_the_store(Path::new("/Applications/WindowsApps/Tisty")));
}

#[test]
fn the_folders_sit_in_the_home_or_where_xdg_says() {
    let home = Current.home().expect("a home");
    let roots = Current.defaults().expect("roots");
    let moved = |var: &str| std::env::var_os(var).map(PathBuf::from);
    for (at, var) in [
        (&roots.data, "XDG_DATA_HOME"),
        (&roots.config, "XDG_CONFIG_HOME"),
        (&roots.cache, "XDG_CACHE_HOME"),
    ] {
        let there = moved(var).is_some_and(|dir| at.starts_with(dir));
        assert!(
            at.starts_with(&home) || there,
            "{} is not in {} nor in {var}",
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
