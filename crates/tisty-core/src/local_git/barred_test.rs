use super::*;

#[test]
fn a_refusal_for_another_owner_gives_the_command_git_suggests() {
    let said = "fatal: detected dubious ownership in repository at '/Volumes/Disk/repo'\nTo add an exception for this directory, call:\n\n\tgit config --global --add safe.directory /Volumes/Disk/repo\n";
    assert_eq!(
        allowing(said, Path::new("/Volumes/Disk/repo")).as_deref(),
        Some("git config --global --add safe.directory /Volumes/Disk/repo")
    );
}

#[test]
fn the_old_wording_of_the_refusal_gives_the_command_too() {
    let said = "fatal: unsafe repository ('/srv/repo' is owned by someone else)\nTo add an exception for this directory, call:\n\n\tgit config --global --add safe.directory /srv/repo\n";
    assert_eq!(
        allowing(said, Path::new("/srv/repo")).as_deref(),
        Some("git config --global --add safe.directory /srv/repo")
    );
}

#[test]
fn a_path_with_spaces_is_quoted_in_the_command() {
    let said = "fatal: detected dubious ownership in repository at '/Volumes/My Disk/repo'\n\tgit config --global --add safe.directory /Volumes/My Disk/repo\n";
    assert_eq!(
        allowing(said, Path::new("/Volumes/My Disk/repo")).as_deref(),
        Some("git config --global --add safe.directory \"/Volumes/My Disk/repo\"")
    );
}

#[test]
fn a_path_git_already_quoted_is_kept_as_it_is() {
    let said = "fatal: detected dubious ownership in repository at '//server/share/repo'\n\tgit config --global --add safe.directory '%(prefix)///server/share/repo'\n";
    assert_eq!(
        allowing(said, Path::new("//server/share/repo")).as_deref(),
        Some("git config --global --add safe.directory '%(prefix)///server/share/repo'")
    );
}

#[test]
fn another_failure_gives_no_command() {
    let said = "fatal: not a git repository (or any of the parent directories): .git\n";
    assert_eq!(allowing(said, Path::new("/x")), None);
    assert_eq!(allowing("", Path::new("/x")), None);
}

#[test]
fn a_refusal_without_the_suggested_line_falls_back_to_the_root_with_forward_slashes() {
    let said = "fatal: detected dubious ownership in repository at 'C:/work/repo'\n";
    assert_eq!(
        allowing(said, Path::new(r"C:\work\repo")).as_deref(),
        Some("git config --global --add safe.directory C:/work/repo")
    );
}

#[test]
fn an_empty_suggestion_falls_back_to_the_root() {
    let said = "fatal: detected dubious ownership\n\tgit config --global --add safe.directory \n";
    assert_eq!(
        allowing(said, Path::new("/srv/repo")).as_deref(),
        Some("git config --global --add safe.directory /srv/repo")
    );
}

#[test]
fn a_readable_folder_is_not_shut() {
    let dir = tempfile::tempdir().unwrap();
    assert!(!shut(dir.path(), false));
    assert!(!shut(dir.path(), true));
}

#[test]
fn an_unreadable_folder_is_not_shut_off_macos() {
    let dir = tempfile::tempdir().unwrap();
    assert!(!shut(&dir.path().join("missing"), false));
    assert!(!shut(&dir.path().join("missing"), true));
}

#[cfg(unix)]
#[test]
fn a_folder_with_no_permissions_is_shut_on_macos_only() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let locked = dir.path().join("locked");
    std::fs::create_dir(&locked).unwrap();
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o000)).unwrap();
    let readable = std::fs::read_dir(&locked).is_ok();
    let (on_mac, elsewhere) = (shut(&locked, true), shut(&locked, false));
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o755)).unwrap();
    if readable {
        return; // running as root: nothing is denied
    }
    assert!(on_mac);
    assert!(!elsewhere);
}

fn repo_here() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let out = std::process::Command::new("git")
        .args(["init", "-q"])
        .current_dir(dir.path())
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    dir
}

#[test]
fn a_repo_git_refuses_for_its_owner_gives_the_command_naming_that_folder() {
    let dir = repo_here();
    // A CI runner may trust every folder in its system or global config; this git reads neither.
    let no_config = dir.path().join("no-gitconfig");
    let got = other_owner_with(
        dir.path(),
        &[
            ("GIT_TEST_ASSUME_DIFFERENT_OWNER", OsStr::new("1")),
            ("GIT_CONFIG_NOSYSTEM", OsStr::new("1")),
            ("GIT_CONFIG_GLOBAL", no_config.as_os_str()),
            ("GIT_CONFIG_COUNT", OsStr::new("0")),
            ("GIT_CONFIG_PARAMETERS", OsStr::new("")),
        ],
    );
    let got = got.expect("git refused the folder");
    assert!(
        got.starts_with("git config --global --add safe.directory "),
        "{got}"
    );
    let name = dir.path().file_name().unwrap().to_str().unwrap();
    assert!(got.contains(name), "{got}");
}

#[test]
fn a_repo_git_reads_gives_no_command() {
    let dir = repo_here();
    assert_eq!(other_owner_with(dir.path(), &[]), None);
}

#[test]
fn a_path_with_a_single_quote_is_wrapped_in_double_quotes() {
    let said = "fatal: detected dubious ownership in repository at '/Volumes/o'brien/repo'\n\tgit config --global --add safe.directory /Volumes/o'brien/repo\n";
    assert_eq!(
        allowing(said, Path::new("/x")).as_deref(),
        Some("git config --global --add safe.directory \"/Volumes/o'brien/repo\"")
    );
}

#[test]
fn a_path_with_a_dollar_is_wrapped_in_single_quotes() {
    let said = "fatal: detected dubious ownership in repository at '/srv/$repo'\n\tgit config --global --add safe.directory /srv/$repo\n";
    assert_eq!(
        allowing(said, Path::new("/x")).as_deref(),
        Some("git config --global --add safe.directory '/srv/$repo'")
    );
}
