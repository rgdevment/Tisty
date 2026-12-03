use super::sight_after_a_resize;
use crate::tray::Unseen;

#[test]
fn the_page_is_told_only_when_what_it_knows_changes() {
    let unseen = Unseen::default();
    assert!(!unseen.turns(true), "a page born seen was told it is");
    assert!(
        unseen.turns(false),
        "a page going out of sight was not told"
    );
    assert!(!unseen.turns(false), "a page out of sight was told again");
    assert!(unseen.turns(true), "a page coming back was not told");
    assert!(!unseen.turns(true), "a page in sight was told again");
}

#[test]
fn a_minimized_window_is_out_of_sight_though_windows_still_lists_it_as_visible() {
    assert_eq!(sight_after_a_resize(true, false), Some(true));
    assert_eq!(sight_after_a_resize(true, true), Some(false));
}

#[test]
fn a_hidden_window_that_is_resized_leaves_its_page_to_whoever_hides_and_shows_it() {
    assert_eq!(sight_after_a_resize(false, false), None);
    assert_eq!(sight_after_a_resize(false, true), None);
}
