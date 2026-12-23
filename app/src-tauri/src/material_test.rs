use super::*;

#[test]
fn a_window_hears_only_what_changed() {
    let laid = Laid::default();
    laid.held().insert("main".into(), false);
    assert!(!laid.turns("main", false));
    assert!(laid.turns("main", true));
    assert!(laid.has("main"));
    assert!(!laid.turns("main", true));
    assert!(laid.turns("main", false));
    assert!(!laid.has("main"));
}

#[test]
fn a_window_that_left_is_neither_told_nor_kept() {
    let laid = Laid::default();
    assert!(!laid.turns("view-1", true));
    assert!(!laid.has("view-1"));
}
