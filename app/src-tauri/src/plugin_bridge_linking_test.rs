use std::path::Path;

pub fn link(target: &Path, at: &Path) -> bool {
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    proves(made(target, at), std::env::var_os("CI").is_some())
}

fn made(target: &Path, at: &Path) -> bool {
    #[cfg(unix)]
    return std::os::unix::fs::symlink(target, at).is_ok();
    #[cfg(windows)]
    return match target.is_dir() {
        true => std::os::windows::fs::symlink_dir(target, at).is_ok() || junction(target, at),
        false => std::os::windows::fs::symlink_file(target, at).is_ok(),
    };
}

// A junction needs no privilege on Windows and follows as a link does; mklink takes what follows a / for a switch.
#[cfg(windows)]
fn junction(target: &Path, at: &Path) -> bool {
    std::process::Command::new("cmd")
        .args(["/c", "mklink", "/J"])
        .args([at, target].map(|one| one.components().collect::<std::path::PathBuf>()))
        .output()
        .is_ok_and(|ran| ran.status.success())
}

// A test with no link to follow proves nothing, so where it counts it fails instead of passing.
fn proves(made: bool, counts: bool) -> bool {
    assert!(
        made || !counts,
        "no link could be made, so nothing was proved"
    );
    if !made {
        eprintln!("skipped: no link could be made here, so nothing was proved");
    }
    made
}

#[test]
fn a_link_that_was_made_is_followed_by_its_test_anywhere() {
    assert!(proves(true, true));
    assert!(proves(true, false));
}

#[test]
fn a_link_that_could_not_be_made_only_skips_its_test_outside_ci() {
    assert!(!proves(false, false));
}

#[test]
#[should_panic(expected = "nothing was proved")]
fn a_link_that_could_not_be_made_fails_its_test_in_ci() {
    proves(false, true);
}
