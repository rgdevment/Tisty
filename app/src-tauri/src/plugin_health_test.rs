use std::collections::BTreeMap;

use tisty_plugin::approved::is_turned_off;
use tisty_plugin::health::FAILURES_BEFORE_STOP;
use tisty_plugin::manifest::Reach;
use tisty_plugin::record::{Grant, Installed};
use tisty_plugin::trust::Provenance;

use super::*;

fn record(id: &str) -> Installed {
    let grant = Grant {
        id: "tasks.read".to_owned(),
        required: true,
        reach: Reach::Everything,
        within: None,
    };
    Installed {
        id: id.to_owned(),
        name: "Kanban".to_owned(),
        version: "1.0.0".to_owned(),
        api: "1.0.0".to_owned(),
        print: "abc".to_owned(),
        provenance: Provenance::Reviewed,
        sealed_by: None,
        declared: vec![grant.clone()],
        granted: vec![grant],
        guides: BTreeMap::new(),
        linked: Vec::new(),
        stated: tisty_plugin::runs::Stated::default(),
    }
}

fn opened(id: &str) -> (Approved, Live) {
    let approved = Approved::default();
    assert!(approved.open(record(id)));
    let live = Live::default();
    assert!(live.open(id, std::path::PathBuf::from("x")));
    (approved, live)
}

#[test]
fn a_plugin_keeps_its_place_until_its_third_failure_in_a_row_and_then_leaves_bridge_and_frames() {
    let cache = tempfile::tempdir().unwrap();
    let (approved, live) = opened("kanban-board");
    let warding = Warding::default();

    for _ in 1..FAILURES_BEFORE_STOP {
        let said = told(
            &warding,
            cache.path(),
            &approved,
            Some(&live),
            ("kanban-board", "main"),
            Fault::Silent,
        );
        assert_eq!(said, Told::Again);
        assert!(approved.record("kanban-board").is_some());
    }
    let said = told(
        &warding,
        cache.path(),
        &approved,
        Some(&live),
        ("kanban-board", "main"),
        Fault::Silent,
    );

    assert_eq!(said, Told::Stopped);
    assert!(approved.record("kanban-board").is_none());
    assert!(live.folder("kanban-board").is_none());
    assert_eq!(
        marks(cache.path()).stopped("kanban-board"),
        Some(Fault::Silent)
    );
}

#[test]
fn a_mark_names_the_fault_that_stopped_it_and_keeps_the_others() {
    let cache = tempfile::tempdir().unwrap();
    let warding = Warding::default();
    for (id, fault) in [
        ("kanban-board", Fault::Flooded),
        ("calendar-view", Fault::Navigated),
    ] {
        let (approved, live) = opened(id);
        for _ in 0..FAILURES_BEFORE_STOP {
            told(
                &warding,
                cache.path(),
                &approved,
                Some(&live),
                (id, "main"),
                fault,
            );
        }
    }

    let kept = marks(cache.path());
    assert_eq!(kept.stopped("kanban-board"), Some(Fault::Flooded));
    assert_eq!(kept.stopped("calendar-view"), Some(Fault::Navigated));
}

#[test]
fn one_whose_process_ends_twice_is_stopped_and_marked_as_one_that_does_not_answer() {
    let cache = tempfile::tempdir().unwrap();
    let warding = Warding::default();
    let fell = |id, window, (approved, live): &(Approved, Live)| {
        told(
            &warding,
            cache.path(),
            approved,
            Some(live),
            (id, window),
            Fault::Fallen,
        )
    };

    let kanban = opened("kanban-board");
    assert_eq!(fell("kanban-board", "main", &kanban), Told::Restored);
    assert_eq!(marks(cache.path()).stopped("kanban-board"), None);
    assert_eq!(fell("kanban-board", "main", &kanban), Told::Stopped);
    assert!(kanban.0.record("kanban-board").is_none());
    assert_eq!(
        marks(cache.path()).stopped("kanban-board"),
        Some(Fault::Silent)
    );

    let ideas = opened("ideas");
    assert_eq!(fell("ideas", "main", &ideas), Told::Restored);
    assert_eq!(fell("ideas", "block-1", &ideas), Told::Restored);
    assert!(ideas.0.record("ideas").is_some());
    assert_eq!(fell("ideas", "main", &ideas), Told::Stopped);
    assert!(ideas.0.record("ideas").is_none());
}

#[test]
fn an_official_comes_back_once_from_the_installer_before_it_is_stopped() {
    let cache = tempfile::tempdir().unwrap();
    let (approved, live) = opened("brainsty");
    let warding = Warding::default();
    let mut said = Vec::new();

    for _ in 0..2 * FAILURES_BEFORE_STOP {
        said.push(told(
            &warding,
            cache.path(),
            &approved,
            Some(&live),
            ("brainsty", "main"),
            Fault::Silent,
        ));
    }

    let at = usize::from(FAILURES_BEFORE_STOP) - 1;
    assert_eq!(said[at], Told::Restored);
    assert_eq!(said.last(), Some(&Told::Stopped));
    assert!(said[..at].iter().all(|one| *one == Told::Again));
}

#[test]
fn where_no_frame_is_served_a_stop_still_leaves_the_bridge_and_is_marked() {
    let cache = tempfile::tempdir().unwrap();
    let (approved, _) = opened("kanban-board");
    let warding = Warding::default();

    for _ in 0..FAILURES_BEFORE_STOP {
        told(
            &warding,
            cache.path(),
            &approved,
            None,
            ("kanban-board", "main"),
            Fault::Unreadable,
        );
    }

    assert!(approved.record("kanban-board").is_none());
    assert_eq!(
        marks(cache.path()).stopped("kanban-board"),
        Some(Fault::Unreadable)
    );
}

#[test]
fn marks_in_a_cache_that_holds_none_are_empty() {
    let cache = tempfile::tempdir().unwrap();

    assert_eq!(marks(cache.path()), Marks::default());
}

#[test]
fn a_plugin_turned_on_again_in_the_same_run_starts_from_no_failures() {
    let cache = tempfile::tempdir().unwrap();
    let warding = Warding::default();
    let (approved, live) = opened("kanban-board");
    for _ in 0..FAILURES_BEFORE_STOP {
        told(
            &warding,
            cache.path(),
            &approved,
            Some(&live),
            ("kanban-board", "main"),
            Fault::Silent,
        );
    }
    let (approved, live) = opened("kanban-board");

    let said = told(
        &warding,
        cache.path(),
        &approved,
        Some(&live),
        ("kanban-board", "main"),
        Fault::Silent,
    );

    assert_eq!(said, Told::Again);
    assert!(approved.record("kanban-board").is_some());
}

#[test]
fn a_plugin_turned_on_again_loses_its_mark_and_keeps_the_others() {
    let cache = tempfile::tempdir().unwrap();
    let warding = Warding::default();
    for id in ["kanban-board", "calendar-view"] {
        let (approved, live) = opened(id);
        for _ in 0..FAILURES_BEFORE_STOP {
            told(
                &warding,
                cache.path(),
                &approved,
                Some(&live),
                (id, "main"),
                Fault::Silent,
            );
        }
    }

    assert!(cleared(cache.path(), "kanban-board").unwrap());
    assert!(!cleared(cache.path(), "kanban-board").unwrap());

    let kept = marks(cache.path());
    assert_eq!(kept.stopped("kanban-board"), None);
    assert_eq!(kept.stopped("calendar-view"), Some(Fault::Silent));
}

#[test]
fn a_stopped_plugin_the_person_turns_on_loses_its_mark_and_is_not_stopped_by_one_more_failure() {
    let cache = tempfile::tempdir().unwrap();
    let warding = Warding::default();
    let (approved, live) = opened("kanban-board");
    for _ in 0..FAILURES_BEFORE_STOP {
        told(
            &warding,
            cache.path(),
            &approved,
            Some(&live),
            ("kanban-board", "main"),
            Fault::Silent,
        );
    }
    assert_eq!(
        marks(cache.path()).stopped("kanban-board"),
        Some(Fault::Silent)
    );

    assert!(cleared(cache.path(), "kanban-board").unwrap());
    forgotten(&warding, "kanban-board");

    assert_eq!(marks(cache.path()).stopped("kanban-board"), None);
    let (approved, live) = opened("kanban-board");
    let said = told(
        &warding,
        cache.path(),
        &approved,
        Some(&live),
        ("kanban-board", "main"),
        Fault::Silent,
    );
    assert_eq!(said, Told::Again);
    assert_eq!(marks(cache.path()).stopped("kanban-board"), None);
    assert!(approved.record("kanban-board").is_some());
}

#[test]
fn a_stopped_plugin_turned_on_again_needs_three_new_failures_to_stop() {
    let cache = tempfile::tempdir().unwrap();
    let warding = Warding::default();
    let (approved, live) = opened("kanban-board");
    for _ in 0..FAILURES_BEFORE_STOP {
        told(
            &warding,
            cache.path(),
            &approved,
            Some(&live),
            ("kanban-board", "main"),
            Fault::Silent,
        );
    }
    assert!(cleared(cache.path(), "kanban-board").unwrap());
    forgotten(&warding, "kanban-board");
    let (approved, live) = opened("kanban-board");

    for _ in 1..FAILURES_BEFORE_STOP {
        let said = told(
            &warding,
            cache.path(),
            &approved,
            Some(&live),
            ("kanban-board", "main"),
            Fault::Silent,
        );
        assert_eq!(said, Told::Again);
    }
    let said = told(
        &warding,
        cache.path(),
        &approved,
        Some(&live),
        ("kanban-board", "main"),
        Fault::Silent,
    );

    assert_eq!(said, Told::Stopped);
}

#[test]
fn a_window_that_missed_the_stop_is_told_to_let_go_until_the_person_turns_it_on() {
    let cache = tempfile::tempdir().unwrap();
    let records = cache.path().join(tisty_plugin::record::RECORDS);
    std::fs::create_dir_all(&records).unwrap();
    std::fs::write(
        records.join("kanban-board.json"),
        serde_json::to_vec(&record("kanban-board")).unwrap(),
    )
    .unwrap();
    marked(cache.path(), "kanban-board", Fault::Silent).unwrap();

    assert_eq!(not_open(cache.path(), "kanban-board"), Ok(Told::Stopped));
    assert_eq!(not_open(cache.path(), "never-installed"), Ok(Told::Stopped));

    assert!(cleared(cache.path(), "kanban-board").unwrap());
    assert_eq!(
        not_open(cache.path(), "kanban-board"),
        Err("denied".to_owned())
    );
}

fn kept_record(cache: &Path, id: &str) {
    let records = cache.join(tisty_plugin::record::RECORDS);
    std::fs::create_dir_all(&records).unwrap();
    let said = serde_json::to_vec(&record(id)).unwrap();
    std::fs::write(records.join(format!("{id}.json")), said).unwrap();
}

#[test]
fn only_a_failure_or_a_withdrawal_is_tisty_stopping_it() {
    let home = tempfile::tempdir().unwrap();
    let cache = home.path();
    let approved = Approved::default();
    kept_record(cache, "kanban-board");
    assert!(!stopped_by_tisty(cache, &approved, "kanban-board"));

    marked(cache, "kanban-board", Fault::Silent).unwrap();
    assert!(stopped_by_tisty(cache, &approved, "kanban-board"));
    assert!(cleared(cache, "kanban-board").unwrap());
    assert!(!stopped_by_tisty(cache, &approved, "kanban-board"));

    let directory: Directory = serde_json::from_value(serde_json::json!({
        "issued": 5, "entries": [], "withdrawn": [{
            "id": "kanban-board", "versions": ["*"], "reason": "security",
            "why": "It sent the titles of tasks away.", "on": "2026-12-21"
        }]
    }))
    .unwrap();
    withdrawn(cache, vec![record("kanban-board")], &directory).unwrap();
    assert!(stopped_by_tisty(cache, &approved, "kanban-board"));

    std::fs::remove_dir_all(cache.join(tisty_plugin::record::RECORDS)).unwrap();
    assert!(!stopped_by_tisty(cache, &approved, "kanban-board"));
}

#[test]
fn one_a_new_list_leaves_out_was_stopped_by_tisty_and_one_the_person_closed_was_not() {
    let home = tempfile::tempdir().unwrap();
    let cache = home.path();
    kept_record(cache, "kanban-board");
    let by_tisty = |approved: &Approved| stopped_by_tisty(cache, approved, "kanban-board");
    let nothing = || Vec::<Installed>::new();

    let (approved, _) = opened("kanban-board");
    approved.keep(nothing());
    assert!(by_tisty(&approved));
    approved.keep([record("kanban-board")]);
    assert!(!by_tisty(&approved));

    approved.catch_up(|_| None);
    assert!(by_tisty(&approved));

    let (approved, _) = opened("kanban-board");
    assert_eq!(approved.close_community(), ["kanban-board"]);
    approved.keep(nothing());
    assert!(!by_tisty(&approved));

    let (approved, _) = opened("kanban-board");
    let taken_back = |kept: &Installed| {
        let mut now = kept.clone();
        now.granted.clear();
        Some(now)
    };
    approved.catch_up(taken_back);
    assert!(approved.record("kanban-board").is_none());
    assert!(!by_tisty(&approved));
}

#[test]
fn clearing_a_cache_with_no_marks_writes_nothing() {
    let cache = tempfile::tempdir().unwrap();

    assert!(!cleared(cache.path(), "kanban-board").unwrap());
    assert!(!cache.path().join(HEALTH).exists());
}

#[test]
fn a_forgotten_official_comes_back_from_the_installer_once_more() {
    let cache = tempfile::tempdir().unwrap();
    let warding = Warding::default();
    let (approved, live) = opened("brainsty");
    for _ in 1..FAILURES_BEFORE_STOP {
        told(
            &warding,
            cache.path(),
            &approved,
            Some(&live),
            ("brainsty", "main"),
            Fault::Silent,
        );
    }
    let said = told(
        &warding,
        cache.path(),
        &approved,
        Some(&live),
        ("brainsty", "main"),
        Fault::Silent,
    );
    assert_eq!(said, Told::Restored);

    forgotten(&warding, "brainsty");
    for _ in 1..FAILURES_BEFORE_STOP {
        told(
            &warding,
            cache.path(),
            &approved,
            Some(&live),
            ("brainsty", "main"),
            Fault::Silent,
        );
    }
    let said = told(
        &warding,
        cache.path(),
        &approved,
        Some(&live),
        ("brainsty", "main"),
        Fault::Silent,
    );

    assert_eq!(said, Told::Restored);
}

#[test]
fn one_plugin_stopping_leaves_the_others_in_the_bridge_and_the_frames() {
    let cache = tempfile::tempdir().unwrap();
    let (approved, live) = opened("kanban-board");
    assert!(approved.open(record("calendar-view")));
    assert!(live.open("calendar-view", std::path::PathBuf::from("y")));
    let warding = Warding::default();

    for _ in 0..FAILURES_BEFORE_STOP {
        told(
            &warding,
            cache.path(),
            &approved,
            Some(&live),
            ("kanban-board", "main"),
            Fault::Silent,
        );
    }

    assert!(approved.record("calendar-view").is_some());
    assert!(live.folder("calendar-view").is_some());
    assert_eq!(marks(cache.path()).stopped("calendar-view"), None);
}

#[test]
fn an_answered_call_in_between_keeps_a_plugin_from_ever_being_stopped() {
    let cache = tempfile::tempdir().unwrap();
    let (approved, live) = opened("kanban-board");
    let warding = Warding::default();

    for _ in 0..FAILURES_BEFORE_STOP * 3 {
        for _ in 1..FAILURES_BEFORE_STOP {
            let said = told(
                &warding,
                cache.path(),
                &approved,
                Some(&live),
                ("kanban-board", "main"),
                Fault::Silent,
            );
            assert_eq!(said, Told::Again);
        }
        warding
            .0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .worked("kanban-board");
    }

    assert!(approved.record("kanban-board").is_some());
    assert_eq!(marks(cache.path()).stopped("kanban-board"), None);
}

#[test]
fn a_mark_file_that_does_not_read_is_replaced_by_the_next_stop() {
    let cache = tempfile::tempdir().unwrap();
    std::fs::write(cache.path().join(HEALTH), b"{broken").unwrap();
    let (approved, live) = opened("kanban-board");
    let warding = Warding::default();

    for _ in 0..FAILURES_BEFORE_STOP {
        told(
            &warding,
            cache.path(),
            &approved,
            Some(&live),
            ("kanban-board", "main"),
            Fault::Navigated,
        );
    }

    assert_eq!(
        marks(cache.path()).stopped("kanban-board"),
        Some(Fault::Navigated)
    );
}

#[test]
fn an_official_stopped_after_its_installer_copy_is_marked_and_leaves_the_bridge() {
    let cache = tempfile::tempdir().unwrap();
    let (approved, live) = opened("brainsty");
    let warding = Warding::default();
    let mut all = Vec::new();

    for _ in 0..FAILURES_BEFORE_STOP * 2 {
        all.push(told(
            &warding,
            cache.path(),
            &approved,
            Some(&live),
            ("brainsty", "main"),
            Fault::Silent,
        ));
    }

    assert_eq!(all.iter().filter(|one| **one == Told::Restored).count(), 1);
    assert_eq!(all.last(), Some(&Told::Stopped));
    assert!(approved.record("brainsty").is_none());
    assert_eq!(marks(cache.path()).stopped("brainsty"), Some(Fault::Silent));
}

#[test]
fn a_pause_and_a_stop_leave_each_other_be_and_a_removal_takes_both() {
    let cache = tempfile::tempdir().unwrap();
    marked(cache.path(), "brainsty", Fault::Silent).unwrap();
    marked(cache.path(), "kanban-board", Fault::Flooded).unwrap();
    assert!(paused(cache.path(), "brainsty", true).unwrap());
    assert!(!paused(cache.path(), "brainsty", true).unwrap());

    assert!(cleared(cache.path(), "brainsty").unwrap());
    assert!(marks(cache.path()).is_paused("brainsty"));

    marked(cache.path(), "brainsty", Fault::Silent).unwrap();
    assert!(unmarked(cache.path(), "brainsty").unwrap());
    let left = marks(cache.path());
    assert!(left.stopped("brainsty").is_none() && !left.is_paused("brainsty"));
    assert_eq!(left.stopped("kanban-board"), Some(Fault::Flooded));
}

#[test]
fn nothing_is_written_for_an_official_that_never_waited() {
    let cache = tempfile::tempdir().unwrap();
    assert!(!paused(cache.path(), "brainsty", false).unwrap());
    assert!(!cache.path().join(HEALTH).exists());
}

#[test]
fn marks_set_at_the_same_time_are_all_kept() {
    let cache = tempfile::tempdir().unwrap();
    std::thread::scope(|room| {
        for one in 0..8 {
            let home = cache.path();
            room.spawn(move || {
                paused(home, &format!("p{one}"), true).unwrap();
                marked(home, &format!("s{one}"), Fault::Silent).unwrap();
            });
        }
    });
    let all = marks(cache.path());
    for one in 0..8 {
        assert!(all.is_paused(&format!("p{one}")), "p{one}");
        assert!(all.stopped(&format!("s{one}")).is_some(), "s{one}");
    }
}

#[test]
fn marks_that_do_not_read_are_written_anew_at_the_next_start() {
    let cache = tempfile::tempdir().unwrap();
    std::fs::write(cache.path().join(HEALTH), b"cut sho").unwrap();
    assert_eq!(Marks::under(cache.path()), None);

    assert!(!paused(cache.path(), "brainsty", false).unwrap());

    assert_eq!(Marks::under(cache.path()), Some(Marks::default()));
}

#[test]
fn marks_that_cannot_be_opened_are_left_as_they_are() {
    let cache = tempfile::tempdir().unwrap();
    std::fs::create_dir(cache.path().join(HEALTH)).unwrap();

    assert!(paused(cache.path(), "brainsty", true).is_err());

    assert!(cache.path().join(HEALTH).is_dir());
}

#[test]
fn a_plugin_the_person_turns_off_leaves_the_bridge_and_the_frames_at_once_and_the_rest_stay() {
    let cache = tempfile::tempdir().unwrap();
    let (approved, live) = opened("kanban-board");
    assert!(approved.open(record("clock")));
    assert!(live.open("clock", std::path::PathBuf::from("y")));

    turned_off(cache.path(), &approved, Some(&live), "kanban-board").unwrap();

    assert!(approved.record("kanban-board").is_none());
    assert!(live.folder("kanban-board").is_none());
    assert!(approved.record("clock").is_some());
    assert!(live.folder("clock").is_some());
    assert!(is_turned_off(cache.path(), "kanban-board"));
    assert!(!is_turned_off(cache.path(), "clock"));

    cleared(cache.path(), "kanban-board").unwrap();
    assert!(!is_turned_off(cache.path(), "kanban-board"));
}

#[test]
fn a_plugin_turned_off_stays_off_when_the_health_marks_are_lost_and_a_removal_forgets_it() {
    let cache = tempfile::tempdir().unwrap();
    let (approved, _) = opened("kanban-board");
    turned_off(cache.path(), &approved, None, "kanban-board").unwrap();
    std::fs::write(cache.path().join(HEALTH), b"{").unwrap();

    paused(cache.path(), "agents", false).unwrap();

    let read = marks(cache.path());
    assert!(tisty_plugin::approved::keeps_shut(
        cache.path(),
        &read,
        &record("kanban-board")
    ));

    unmarked(cache.path(), "kanban-board").unwrap();
    assert!(!is_turned_off(cache.path(), "kanban-board"));
}

#[test]
fn an_id_no_plugin_can_have_never_reaches_a_file() {
    let cache = tempfile::tempdir().unwrap();
    let marks = cache.path().join(TURNED_OFF);
    let inside = marks.join("deeper");
    std::fs::create_dir_all(&inside).unwrap();
    let kept = [cache.path().join("kept"), inside.join("kept")];
    for file in &kept {
        std::fs::write(file, b"").unwrap();
    }
    let whole = kept[0].to_str().unwrap();
    let (approved, _) = opened("clock");

    for id in [
        "../kept",
        "..\\kept",
        "deeper/kept",
        "deeper\\kept",
        whole,
        "",
        "nul",
    ] {
        assert!(!is_turned_off(cache.path(), id), "{id}");
        cleared(cache.path(), id).unwrap();
        unmarked(cache.path(), id).unwrap();
        assert!(
            turned_off(cache.path(), &approved, None, id).is_err(),
            "{id}"
        );
    }

    assert!(kept.iter().all(|file| file.exists()));
    assert_eq!(std::fs::read_dir(&marks).unwrap().count(), 1);
}
