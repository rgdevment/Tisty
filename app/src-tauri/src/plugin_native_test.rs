use tisty_plugin::record::{REMOVED, TURNED_OFF};

use super::*;

fn marked(plugins: &Path, mark: &str, id: &str) {
    std::fs::create_dir_all(plugins.join(mark)).unwrap();
    std::fs::write(plugins.join(mark).join(id), b"").unwrap();
}

#[test]
fn an_official_goes_when_the_person_turns_it_off_or_removes_it_and_comes_back_with_its_mark() {
    for mark in [TURNED_OFF, REMOVED] {
        let plugins = tempfile::tempdir().unwrap();
        assert!(!went_where(true, plugins.path(), "diary"));

        marked(plugins.path(), mark, "diary");
        assert!(went_where(true, plugins.path(), "diary"));
        assert!(!went_where(true, plugins.path(), "ideas"));

        std::fs::remove_file(plugins.path().join(mark).join("diary")).unwrap();
        assert!(!went_where(true, plugins.path(), "diary"));
    }
}

#[test]
fn where_no_plugin_can_run_none_went_whatever_the_person_did_before() {
    let plugins = tempfile::tempdir().unwrap();
    marked(plugins.path(), TURNED_OFF, "brainsty");
    marked(plugins.path(), REMOVED, "agents");

    assert!(!went_where(false, plugins.path(), "brainsty"));
    assert!(!went_where(false, plugins.path(), "agents"));
}

#[test]
fn a_build_without_plugins_loses_nothing_of_its_own() {
    let plugins = tempfile::tempdir().unwrap();
    marked(plugins.path(), REMOVED, AGENTS);

    assert_eq!(went(plugins.path(), AGENTS), plugins_run_here());
    assert!(cfg!(tisty_flag = "plugins") || !plugins_run_here());
}

#[cfg(tisty_flag = "plugins")]
#[test]
fn the_window_is_told_each_official_that_went_and_never_one_that_tisty_stopped() {
    use tisty_plugin::health::{Fault, HEALTH, Marks};

    let plugins = tempfile::tempdir().unwrap();
    let mut marks = Marks::default();
    marks.stop("diary", Fault::Silent);
    std::fs::write(plugins.path().join(HEALTH), marks.written()).unwrap();
    marked(plugins.path(), TURNED_OFF, "brainsty");
    marked(plugins.path(), REMOVED, "ideas");
    marked(plugins.path(), TURNED_OFF, "kanban-board");

    let told = match plugins_run_here() {
        true => vec!["brainsty", "ideas"],
        false => Vec::new(),
    };
    assert_eq!(all_that_went(plugins.path()), told);
}

#[cfg(tisty_flag = "plugins")]
#[test]
fn each_official_goes_only_by_the_hand_of_the_person_and_never_where_it_cannot_run() {
    use tisty_plugin::health::{Fault, HEALTH, Marks};

    for id in crate::plugin_bundled::OFFICIALS {
        let plugins = tempfile::tempdir().unwrap();
        assert!(!went_where(true, plugins.path(), id), "{id} running");

        let mut marks = Marks::default();
        marks.stop(id, Fault::Silent);
        std::fs::write(plugins.path().join(HEALTH), marks.written()).unwrap();
        assert!(!went_where(true, plugins.path(), id), "{id} stopped");

        for mark in [TURNED_OFF, REMOVED] {
            marked(plugins.path(), mark, id);
            assert!(went_where(true, plugins.path(), id), "{id} {mark}");
            assert!(
                !went_where(false, plugins.path(), id),
                "{id} {mark}, no plugin runs"
            );
            std::fs::remove_file(plugins.path().join(mark).join(id)).unwrap();
        }
    }
}

#[test]
fn an_id_no_plugin_can_have_never_went_whatever_lies_where_it_points() {
    let plugins = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(plugins.path().join(REMOVED)).unwrap();
    std::fs::write(plugins.path().join("kept"), b"").unwrap();

    for id in ["../kept", "", "nul"] {
        assert!(!went_where(true, plugins.path(), id), "{id}");
    }
}
