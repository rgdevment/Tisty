use super::*;

#[test]
fn the_material_is_welcome_until_the_person_turns_it_off() {
    assert!(welcomed(Some(1), Some("126")));
    assert!(welcomed(None, None), "a fresh account has neither value");
    assert!(!welcomed(Some(0), Some("126")));
}

#[test]
fn a_contrast_theme_leaves_no_material() {
    assert!(!welcomed(Some(1), Some("127")));
    assert!(!welcomed(None, Some(" 1 ")));
    assert!(welcomed(Some(1), Some("not a number")));
}

#[test]
fn windows_10_is_offered_no_material() {
    assert!(!mica_on(19_045));
    assert!(mica_on(22_000));
    assert!(mica_on(26_300));
}
