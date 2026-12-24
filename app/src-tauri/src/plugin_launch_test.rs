use super::*;

fn crashed(home: &Path, loading: &str) {
    let launch = Launch::default();
    launch.begin(home, true);
    launch.loading(loading).unwrap();
}

#[test]
fn two_starts_that_never_finished_leave_community_plugins_out_and_name_the_one_loading() {
    let home = tempfile::tempdir().unwrap();
    crashed(home.path(), "kanban-board");
    crashed(home.path(), "calendar-view");

    let launch = Launch::default();
    launch.begin(home.path(), true);

    assert!(launch.spared().safe);
    let safe = read(home.path()).safe().cloned().unwrap();
    assert_eq!(safe.suspect.as_deref(), Some("calendar-view"));
}

#[test]
fn a_start_is_on_disk_before_any_plugin_is_asked_for() {
    let home = tempfile::tempdir().unwrap();
    let launch = Launch::default();

    launch.begin(home.path(), true);

    assert!(home.path().join(LAUNCHES).exists());
}

#[test]
fn beginning_again_in_the_same_process_counts_nothing() {
    let home = tempfile::tempdir().unwrap();
    let launch = Launch::default();
    for _ in 0..5 {
        launch.begin(home.path(), true);
        launch.loading("kanban-board").unwrap();
    }
    launch.opened().unwrap();

    let next = Launch::default();
    next.begin(home.path(), true);

    assert_eq!(next.spared(), Spared::default());
}

#[test]
fn a_start_that_opened_clears_the_one_that_failed_before() {
    let home = tempfile::tempdir().unwrap();
    crashed(home.path(), "kanban-board");
    let launch = Launch::default();
    launch.begin(home.path(), true);
    launch.loading("kanban-board").unwrap();
    launch.loaded().unwrap();
    launch.opened().unwrap();
    crashed(home.path(), "kanban-board");

    let next = Launch::default();
    next.begin(home.path(), true);

    assert!(!next.spared().safe);
}

#[test]
fn leaving_while_tisty_opens_is_not_a_start_that_failed() {
    let home = tempfile::tempdir().unwrap();
    for _ in 0..3 {
        let launch = Launch::default();
        launch.begin(home.path(), true);
        launch.loading("kanban-board").unwrap();
        launch.left();
    }

    let next = Launch::default();
    next.begin(home.path(), true);

    assert!(!next.spared().safe);
}

#[test]
fn leaving_a_window_one_plugin_has_held_counts_against_it() {
    let home = tempfile::tempdir().unwrap();
    for _ in 0..2 {
        let launch = Launch::default();
        launch.begin(home.path(), true);
        launch.loading("kanban-board").unwrap();
        launch.loading_for(LOADS_WITHIN);
        launch.left();
    }

    let next = Launch::default();
    next.begin(home.path(), true);

    assert!(next.spared().safe);
}

#[test]
fn resuming_brings_back_what_was_left_out_and_the_next_start_keeps_it() {
    let home = tempfile::tempdir().unwrap();
    crashed(home.path(), "kanban-board");
    crashed(home.path(), "kanban-board");
    let launch = Launch::default();
    launch.begin(home.path(), true);

    launch.resume().unwrap();

    assert_eq!(launch.spared(), Spared::default());
    launch.opened().unwrap();
    let next = Launch::default();
    next.begin(home.path(), true);
    assert!(!next.spared().safe);
}

#[test]
fn an_official_that_fails_twice_is_left_out_without_a_safe_start() {
    let home = tempfile::tempdir().unwrap();
    crashed(home.path(), "brainsty");
    crashed(home.path(), "brainsty");

    let launch = Launch::default();
    launch.begin(home.path(), true);

    assert_eq!(
        launch.spared(),
        Spared {
            safe: false,
            without: vec!["brainsty".to_owned()]
        }
    );
}

#[test]
fn starts_with_no_community_plugin_never_come_to_a_safe_one() {
    let home = tempfile::tempdir().unwrap();
    for _ in 0..4 {
        Launch::default().begin(home.path(), false);
    }

    let launch = Launch::default();
    launch.begin(home.path(), true);

    assert!(!launch.spared().safe);
}

#[test]
fn before_a_start_begins_nothing_is_spared_and_nothing_is_written() {
    let launch = Launch::default();

    launch.loading("kanban-board").unwrap();
    launch.opened().unwrap();
    launch.left();

    assert_eq!(launch.spared(), Spared::default());
}

fn ended_held(home: &Path) {
    let launch = Launch::default();
    launch.begin(home, true);
    launch.loading("kanban-board").unwrap();
    launch.loaded().unwrap();
    launch.opened().unwrap();
    launch.held(Some("kanban-board".to_owned())).unwrap();
    launch.left();
}

#[test]
fn a_window_held_after_it_opened_twice_in_a_row_leaves_community_plugins_out() {
    let home = tempfile::tempdir().unwrap();
    ended_held(home.path());
    ended_held(home.path());

    let launch = Launch::default();
    launch.begin(home.path(), true);

    assert!(launch.spared().safe);
    assert!(read(home.path()).failed("kanban-board"));
}

#[test]
fn runs_cut_short_while_the_window_answered_never_leave_a_plugin_out() {
    let home = tempfile::tempdir().unwrap();
    for _ in 0..4 {
        let launch = Launch::default();
        launch.begin(home.path(), true);
        launch.opened().unwrap();
        launch.held(None).unwrap();
        launch.answers().unwrap();
    }

    let launch = Launch::default();
    launch.begin(home.path(), true);

    assert_eq!(launch.spared(), Spared::default());
}
