use crate::platform::{Current, conformance};
use crate::wiring::places::Os;

#[test]
fn file_stamp_keeps_its_contract() {
    let room = tempfile::tempdir().unwrap();
    conformance::file_stamp(&Current, room.path());
}

#[test]
fn links_keeps_its_contract() {
    conformance::links(&Current);
}

#[test]
fn distros_keeps_its_contract() {
    conformance::distros(&Current, Os::Windows);
}

#[test]
fn command_reach_keeps_its_contract() {
    let room = tempfile::tempdir().unwrap();
    conformance::command_reach(&Current, room.path());
}

#[test]
fn pictures_keeps_its_contract() {
    let room = tempfile::tempdir().unwrap();
    conformance::pictures(&Current, room.path());
}

#[test]
fn global_shortcut_keeps_its_contract() {
    conformance::global_shortcut(&Current);
}

#[test]
fn notices_keeps_its_contract() {
    conformance::notices::<Current>();
}

#[test]
fn updates_keeps_its_contract() {
    conformance::updates(&Current);
}

#[test]
fn shop_keeps_its_contract() {
    conformance::shop(&Current);
}

#[test]
fn plugin_frames_keep_their_contract() {
    use crate::platform::PluginFrames;
    conformance::plugin_frames(&Current);
    assert!(!Current.frames_ask_the_window());
    let scheme = crate::plugin_frame::SCHEME;
    assert_eq!(
        Current.scheme_origin(scheme),
        format!("http://{scheme}.localhost")
    );
    assert_eq!(
        Current.scheme_origin_at(scheme, "demo"),
        format!("http://{scheme}.demo.addons.localhost")
    );
    assert!(Current.frames_held_apart());
    assert!(Current.frames_kept_off_the_network());
}
