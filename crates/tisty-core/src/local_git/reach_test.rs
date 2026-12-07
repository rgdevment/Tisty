use super::*;

fn runnable_file(dir: &Path, name: &str) -> PathBuf {
    let at = dir.join(name);
    std::fs::write(&at, "x").unwrap();
    at
}

fn joined(dirs: &[&Path]) -> std::ffi::OsString {
    std::env::join_paths(dirs).unwrap()
}

#[test]
fn the_first_directory_in_order_holding_the_program_wins() {
    let first = tempfile::tempdir().unwrap();
    let second = tempfile::tempdir().unwrap();
    let wanted = runnable_file(first.path(), "tisty-tool");
    runnable_file(second.path(), "tisty-tool");
    let path = joined(&[first.path(), second.path()]);
    assert_eq!(first_on(&path, "tisty-tool"), Some(wanted));
}

#[test]
fn a_later_directory_is_used_when_the_first_lacks_the_program() {
    let first = tempfile::tempdir().unwrap();
    let second = tempfile::tempdir().unwrap();
    let wanted = runnable_file(second.path(), "tisty-tool");
    let path = joined(&[first.path(), second.path()]);
    assert_eq!(first_on(&path, "tisty-tool"), Some(wanted));
}

#[test]
fn relative_directories_on_the_path_are_skipped() {
    let path = joined(&[Path::new("relative-dir"), Path::new(".")]);
    assert_eq!(first_on(&path, "Cargo.toml"), None);
}

#[test]
fn a_directory_named_like_the_program_is_skipped() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir(dir.path().join("tisty-tool")).unwrap();
    let path = joined(&[dir.path()]);
    assert_eq!(first_on(&path, "tisty-tool"), None);
}

#[test]
fn nothing_is_found_when_no_directory_holds_the_program() {
    let dir = tempfile::tempdir().unwrap();
    let path = joined(&[dir.path()]);
    assert_eq!(first_on(&path, "tisty-tool"), None);
}

#[test]
fn only_the_shim_path_is_the_shim() {
    let shim = Path::new(SHIM);
    assert!(is_shim(Path::new("/usr/bin/git"), shim));
    assert!(!is_shim(Path::new("/usr/local/bin/git"), shim));
    assert!(!is_shim(Path::new("/opt/homebrew/bin/git"), shim));
    assert!(!is_shim(Path::new("/usr/bin/git2"), shim));
}

#[test]
fn no_selected_folder_means_no_tools() {
    assert!(!has_tools(None));
    assert!(!has_tools(Some("")));
}

#[test]
fn a_selected_folder_without_git_inside_means_no_tools() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("usr").join("bin")).unwrap();
    assert!(!has_tools(Some(dir.path().to_str().unwrap())));
}

#[test]
fn a_selected_folder_holding_git_means_tools() {
    let dir = tempfile::tempdir().unwrap();
    let bin = dir.path().join("usr").join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    std::fs::write(bin.join("git"), "x").unwrap();
    assert!(has_tools(Some(dir.path().to_str().unwrap())));
}

#[test]
fn a_program_that_does_not_exist_is_absent() {
    assert!(absent("tisty-no-such-program-4f9c2b7e"));
}

#[test]
fn git_is_not_absent_where_the_tests_run() {
    assert!(!absent("git"));
}

#[test]
fn git_is_not_missing_where_the_tests_run() {
    assert!(!missing());
}

#[test]
fn no_git_on_the_path_is_not_startable() {
    let dir = tempfile::tempdir().unwrap();
    let path = joined(&[dir.path()]);
    assert!(!judged(Some(&path), Path::new(SHIM), || true));
}

#[test]
fn a_git_that_is_not_the_shim_is_startable_without_asking_for_tools() {
    let dir = tempfile::tempdir().unwrap();
    runnable_file(dir.path(), "git");
    let path = joined(&[dir.path()]);
    assert!(judged(Some(&path), Path::new(SHIM), || panic!(
        "tools are only asked about for the shim"
    )));
}

#[test]
fn the_shim_is_startable_only_with_tools() {
    let dir = tempfile::tempdir().unwrap();
    let shim = runnable_file(dir.path(), "git");
    let path = joined(&[dir.path()]);
    assert!(judged(Some(&path), &shim, || true));
    assert!(!judged(Some(&path), &shim, || false));
}

#[test]
fn the_shim_reached_through_another_spelling_is_still_the_shim() {
    let dir = tempfile::tempdir().unwrap();
    let shim = runnable_file(dir.path(), "git");
    let other = dir.path().join(".").join("git");
    assert!(is_shim(&other, &shim));
}

#[test]
fn startable_settles_on_one_answer() {
    assert_eq!(startable(), startable());
}
