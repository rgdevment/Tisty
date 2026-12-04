use super::{bundle_of, names, wake_at, written};
use std::path::{Path, PathBuf};

fn app(at: &str) -> PathBuf {
    PathBuf::from(at)
}

#[test]
fn the_bundle_is_the_folder_the_binary_sits_inside() {
    assert_eq!(
        bundle_of(Path::new("/Applications/Tisty.app/Contents/MacOS/Tisty")),
        Some(app("/Applications/Tisty.app"))
    );
}

#[test]
fn a_binary_that_lives_in_no_bundle_offers_nothing() {
    assert!(bundle_of(Path::new("/Users/someone/code/target/debug/tisty-gui")).is_none());
}

#[test]
fn the_plist_opens_the_bundle_that_wrote_it_and_keeps_it_quiet() {
    let text = written(&app("/Applications/Tisty.app"));

    assert!(text.contains("<string>/Applications/Tisty.app</string>"));
    assert!(text.contains("<string>--hushed</string>"));
    assert!(text.contains("<key>RunAtLoad</key>"));
}

#[test]
fn a_plist_that_opens_a_copy_somewhere_else_is_not_this_one() {
    let text = written(&app("/Users/someone/Applications/Tisty.app"));

    assert!(names(&text, &app("/Users/someone/Applications/Tisty.app")));
    assert!(!names(&text, &app("/Applications/Tisty.app")));
}

#[test]
fn the_agent_is_written_where_launchd_reads_and_taken_back_out() {
    let home = tempfile::tempdir().unwrap();
    let at = home
        .path()
        .join("Library/LaunchAgents/dev.rgdevment.tisty.plist");
    let bundle = app("/Applications/Tisty.app");

    wake_at(&bundle, &at, true).unwrap();
    assert!(names(&std::fs::read_to_string(&at).unwrap(), &bundle));

    wake_at(&bundle, &at, false).unwrap();
    assert!(!at.exists());
}

#[test]
fn taking_out_an_agent_that_was_never_written_is_not_a_failure() {
    let home = tempfile::tempdir().unwrap();
    let at = home
        .path()
        .join("Library/LaunchAgents/dev.rgdevment.tisty.plist");

    assert!(wake_at(&app("/Applications/Tisty.app"), &at, false).is_ok());
}

#[test]
fn a_folder_named_with_an_ampersand_survives_the_plist() {
    let at = app("/Applications/Work & Play/Tisty.app");
    let text = written(&at);

    assert!(text.contains("Work &amp; Play"));
    assert!(names(&text, &at));
}

#[test]
fn autostart_keeps_its_contract() {
    let home = tempfile::tempdir().unwrap();
    let bundle = app("/Applications/Tisty.app");
    let plist = home.path().join("LaunchAgents").join("tisty.plist");
    crate::platform::conformance::autostart(
        |wanted| wake_at(&bundle, &plist, wanted),
        || std::fs::read_to_string(&plist).is_ok_and(|text| names(&text, &bundle)),
    );
}
