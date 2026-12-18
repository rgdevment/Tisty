use super::*;

fn crash(launches: &mut Launches, loading: &str) {
    launches.begin(true);
    launches.loading(loading);
}

#[test]
fn a_clean_start_then_opened_keeps_loading_plugins() {
    let mut launches = Launches::default();
    assert_eq!(launches.begin(true), Start::WithPlugins);
    launches.opened();
    assert_eq!(launches.begin(true), Start::WithPlugins);
}

#[test]
fn one_crash_still_starts_with_plugins() {
    let mut launches = Launches::default();
    crash(&mut launches, "a");
    assert_eq!(launches.begin(true), Start::WithPlugins);
    assert!(launches.safe().is_none());
}

#[test]
fn two_crashes_in_a_row_go_safe_naming_the_last_plugin_loading() {
    let mut launches = Launches::default();
    crash(&mut launches, "a");
    crash(&mut launches, "b");
    let expected = Safe {
        suspect: Some("b".to_owned()),
    };
    assert_eq!(launches.begin(true), Start::Safe(expected.clone()));
    assert_eq!(launches.safe(), Some(&expected));
}

#[test]
fn crashes_without_plugins_never_count() {
    let mut launches = Launches::default();
    for _ in 0..5 {
        launches.begin(false);
        launches.loading("a");
    }
    assert_eq!(launches.begin(true), Start::WithPlugins);
}

#[test]
fn a_successful_open_between_crashes_resets_the_count() {
    let mut launches = Launches::default();
    crash(&mut launches, "a");
    launches.begin(true);
    launches.opened();
    crash(&mut launches, "b");
    assert_eq!(launches.begin(true), Start::WithPlugins);
}

#[test]
fn once_safe_it_stays_safe_until_resumed() {
    let mut launches = Launches::default();
    crash(&mut launches, "a");
    crash(&mut launches, "b");
    assert!(matches!(launches.begin(true), Start::Safe(_)));
    launches.opened();
    assert!(matches!(launches.begin(true), Start::Safe(_)));
    assert!(matches!(launches.begin(true), Start::Safe(_)));
    launches.opened();
    assert!(launches.safe().is_some());

    launches.resume();

    assert!(launches.safe().is_none());
    assert_eq!(launches.begin(true), Start::WithPlugins);
}

#[test]
fn in_safe_mode_loading_records_nothing() {
    let mut launches = Launches::default();
    crash(&mut launches, "a");
    crash(&mut launches, "b");
    launches.begin(true);
    launches.loading("c");
    launches.begin(true);
    assert_eq!(
        launches.safe(),
        Some(&Safe {
            suspect: Some("b".to_owned())
        })
    );
}

#[test]
fn unreadable_bytes_give_the_default() {
    assert_eq!(Launches::read(b"garbage"), Launches::default());
    assert_eq!(Launches::read(b""), Launches::default());
}

#[test]
fn what_is_written_reads_back() {
    let mut launches = Launches::default();
    crash(&mut launches, "a");
    crash(&mut launches, "b");
    launches.begin(true);
    assert_eq!(Launches::read(&launches.written()), launches);
}

#[test]
fn many_crashes_saturate_instead_of_overflowing() {
    let mut launches = Launches::default();
    for _ in 0..600 {
        crash(&mut launches, "a");
    }
    assert!(matches!(launches.begin(true), Start::Safe(_)));
}

#[test]
fn a_crash_after_every_plugin_loaded_names_no_suspect() {
    let mut launches = Launches::default();
    for _ in 0..2 {
        launches.begin(true);
        launches.loading("kanban");
        launches.loaded();
    }

    assert_eq!(launches.begin(true), Start::Safe(Safe { suspect: None }));
}
