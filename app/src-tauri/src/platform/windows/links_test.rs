use windows::Win32::UI::Shell::ASSOCSTR_EXECUTABLE;

use super::{answered_by, associated};
use crate::platform::{Current, Links};

#[test]
fn a_scheme_a_packaged_app_declares_has_a_handler() {
    assert!(
        Current.handles("ms-settings"),
        "a scheme only a packaged app answers for, as a Store LinkUnbound does, was said to have none"
    );
}

#[test]
fn the_open_with_picker_is_not_a_handler() {
    assert!(answered_by(
        Some(r"C:\Program Files\LinkUnbound\linkunbound-shell.exe"),
        None
    ));
    assert!(answered_by(
        None,
        Some("rgdevment.LinkUnbound-BrowserPicker_kdjgfdc2rb3gc!LinkUnbound")
    ));
    assert!(
        !answered_by(Some(r"C:\WINDOWS\system32\OpenWith.exe"), None),
        "the picker Windows offers when nothing answers was taken for an app"
    );
    assert!(!answered_by(
        Some(r"c:\windows\SYSTEM32\openwith.EXE"),
        None
    ));
    assert!(!answered_by(None, None));
}

#[test]
fn a_scheme_left_undecided_is_not_taken_for_one_that_has_an_app() {
    assert!(
        !answered_by(Some(r"C:\WINDOWS\system32\OpenWith.exe"), Some("Undecided")),
        "mailto and tel on a machine with no default answer exactly this, and wrapping a link for \
         them shows the «look for an app» dialog the probe exists to avoid"
    );
}

#[test]
fn only_a_package_counts_where_no_executable_answers() {
    assert!(answered_by(
        None,
        Some("AppX1h1kv4gmb0dpfenf5p98f1a1d3btwnwj")
    ));
    assert!(answered_by(
        None,
        Some("appxfvdy2xs18pcp2dv99rrcxe3kqmx56dq6")
    ));
    assert!(
        !answered_by(None, Some("linkunbound")),
        "a protocol key left with no command answers with its own name, and that is no app"
    );
    assert!(!answered_by(None, Some("Undecided")));
    assert!(!answered_by(None, Some("App")));
}

#[test]
fn the_machine_never_takes_the_picker_for_a_handler() {
    let executable = associated("mailto", ASSOCSTR_EXECUTABLE);
    let picked = executable
        .as_deref()
        .and_then(|one| std::path::Path::new(one).file_name())
        .and_then(|leaf| leaf.to_str())
        .is_some_and(|leaf| leaf.eq_ignore_ascii_case("OpenWith.exe"));
    if picked {
        assert!(
            !Current.handles("mailto"),
            "the shell sends mailto to the picker here, so nothing answers it"
        );
    }
}
