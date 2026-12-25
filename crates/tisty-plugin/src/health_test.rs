use super::*;

#[test]
fn a_plugin_keeps_going_until_its_failures_in_a_row_reach_the_limit() {
    let mut health = Health::default();
    for _ in 1..FAILURES_BEFORE_STOP {
        assert_eq!(health.failed("kanban"), Failed::Again);
    }

    assert_eq!(health.failed("kanban"), Failed::Stopped);
}

#[test]
fn a_call_that_works_starts_the_count_again() {
    let mut health = Health::default();
    for _ in 1..FAILURES_BEFORE_STOP {
        health.failed("kanban");
    }
    health.worked();

    assert_eq!(health.failed("kanban"), Failed::Again);
}

#[test]
fn an_official_that_keeps_failing_brings_back_the_copy_in_the_installer() {
    let mut health = Health::default();
    for _ in 1..FAILURES_BEFORE_STOP {
        health.failed("agents");
    }

    assert_eq!(health.failed("agents"), Failed::BundledBack);
}

#[test]
fn one_whose_id_starts_as_tisty_s_own_is_brought_back_as_an_official() {
    let mut health = Health::default();
    for _ in 1..FAILURES_BEFORE_STOP {
        health.failed("tisty-notes");
    }

    assert_eq!(health.failed("tisty-notes"), Failed::BundledBack);
}

#[test]
fn an_official_whose_installer_copy_keeps_failing_is_stopped() {
    let mut health = Health::default();
    for _ in 1..FAILURES_BEFORE_STOP {
        health.failed("agents");
    }
    assert_eq!(health.failed("agents"), Failed::BundledBack);
    for _ in 1..FAILURES_BEFORE_STOP {
        assert_eq!(health.failed("agents"), Failed::Again);
    }

    assert_eq!(health.failed("agents"), Failed::Stopped);
}

#[test]
fn a_plugin_whose_process_ended_opens_again_once_and_stops_the_second_time() {
    let at = Instant::now();
    let mut ward = Ward::default();

    for id in ["kanban", "agents"] {
        assert_eq!(ward.fell(id, "main", at), Some(Failed::BundledBack));
        ward.worked(id);
        assert_eq!(ward.fell(id, "main", at), Some(Failed::Stopped));
    }
}

#[test]
fn a_process_two_windows_showed_ends_once() {
    let at = Instant::now();
    let mut ward = Ward::default();
    assert_eq!(ward.fell("agents", "main", at), Some(Failed::BundledBack));

    let soon = at + ONE_FALL / 2;
    assert_eq!(ward.fell("agents", "block-1", soon), None);
    assert_eq!(
        ward.fell("diary", "block-1", soon),
        Some(Failed::BundledBack)
    );
    assert_eq!(
        ward.fell("agents", "block-1", at + ONE_FALL),
        Some(Failed::Stopped)
    );
}

#[test]
fn each_plugin_keeps_its_own_count() {
    let mut ward = Ward::default();
    for _ in 1..FAILURES_BEFORE_STOP {
        assert_eq!(ward.failed("kanban"), Failed::Again);
    }
    assert_eq!(ward.failed("calendar"), Failed::Again);

    assert_eq!(ward.failed("kanban"), Failed::Stopped);
}

#[test]
fn a_call_answered_in_time_starts_that_plugin_s_count_again() {
    let mut ward = Ward::default();
    for _ in 1..FAILURES_BEFORE_STOP {
        ward.failed("kanban");
    }
    ward.worked("kanban");
    ward.worked("never-failed");

    assert_eq!(ward.failed("kanban"), Failed::Again);
}

#[test]
fn a_plugin_turned_on_again_starts_with_no_failures_and_its_installer_copy_once_more() {
    let mut ward = Ward::default();
    for _ in 1..FAILURES_BEFORE_STOP {
        ward.failed("brainsty");
    }
    assert_eq!(ward.failed("brainsty"), Failed::BundledBack);
    ward.forget("brainsty");
    for _ in 1..FAILURES_BEFORE_STOP {
        ward.failed("brainsty");
    }

    assert_eq!(ward.failed("brainsty"), Failed::BundledBack);
}

#[test]
fn a_mark_names_its_fault_until_the_plugin_is_turned_on_again() {
    let mut marks = Marks::default();
    marks.stop("kanban", Fault::Silent);

    let kept = Marks::read(&marks.written());
    assert_eq!(kept.stopped("kanban"), Some(Fault::Silent));
    assert_eq!(kept.stopped("calendar"), None);
    let mut kept = kept;
    assert!(kept.again("kanban"));
    assert!(!kept.again("kanban"));
    assert_eq!(kept.stopped("kanban"), None);
}

#[test]
fn marks_that_do_not_read_are_none() {
    assert_eq!(Marks::read(b"not json"), Marks::default());
    assert_eq!(
        Marks::read(br#"{"stopped":{"kanban":"bored"}}"#),
        Marks::default()
    );
}

#[test]
fn each_fault_is_named_as_it_is_written() {
    for fault in [
        Fault::Silent,
        Fault::Unreadable,
        Fault::Flooded,
        Fault::Navigated,
    ] {
        let said = serde_json::to_value(fault).unwrap();
        assert_eq!(Fault::named(said.as_str().unwrap()), Some(fault));
    }
    assert_eq!(Fault::named("fallen"), Some(Fault::Fallen));
    let mut marks = Marks::default();
    marks.stop("kanban", Fault::Fallen);
    assert_eq!(Marks::read(&marks.written()), marks);
    assert_eq!(marks.stopped("kanban"), Some(Fault::Silent));
    for other in ["", "denied", "busy", "timeout", "Silent"] {
        assert_eq!(Fault::named(other), None, "{other}");
    }
}

#[test]
fn a_pause_is_kept_beside_what_stopped_and_each_goes_alone() {
    let mut marks = Marks::default();
    marks.stop("brainsty", Fault::Silent);
    assert!(marks.pause("brainsty", true));
    assert!(!marks.pause("brainsty", true));

    let mut kept = Marks::read(&marks.written());
    assert!(kept.is_paused("brainsty") && !kept.is_paused("agents"));
    assert!(kept.again("brainsty"));
    assert!(kept.is_paused("brainsty"));
    assert!(kept.pause("brainsty", false));
    assert!(!kept.pause("brainsty", false));
    assert_eq!(kept, Marks::default());
}

#[test]
fn marks_that_are_there_and_do_not_read_are_told_from_having_none() {
    let home = tempfile::tempdir().unwrap();
    assert_eq!(Marks::under(home.path()), Some(Marks::default()));

    std::fs::write(home.path().join(HEALTH), br#"{"stopped":{}}"#).unwrap();
    assert_eq!(Marks::under(home.path()), Some(Marks::default()));

    std::fs::write(home.path().join(HEALTH), b"cut sho").unwrap();
    assert_eq!(Marks::under(home.path()), None);

    std::fs::remove_file(home.path().join(HEALTH)).unwrap();
    std::fs::create_dir(home.path().join(HEALTH)).unwrap();
    assert_eq!(Marks::under(home.path()), None);
}

fn installed(id: &str, version: &str) -> Installed {
    Installed {
        id: id.to_owned(),
        name: "Kanban".to_owned(),
        version: version.to_owned(),
        api: "1.0.0".to_owned(),
        print: "abc".to_owned(),
        provenance: crate::trust::Provenance::Listed,
        sealed_by: None,
        declared: Vec::new(),
        granted: Vec::new(),
        guides: BTreeMap::new(),
        linked: Vec::new(),
        stated: crate::runs::Stated::default(),
    }
}

fn withdrawing(id: &str, reason: Reason, on: &str) -> Directory {
    Directory {
        issued: 5,
        entries: Vec::new(),
        abouts: None,
        withdrawn: vec![crate::directory::Withdrawn {
            id: id.to_owned(),
            versions: vec!["1.0.0".to_owned()],
            reason,
            why: "It sent the titles of tasks away.".to_owned(),
            on: on.to_owned(),
        }],
    }
}

#[test]
fn a_withdrawn_version_stays_out_until_the_person_turns_it_on_and_is_not_paused_twice() {
    let kanban = installed("kanban-board", "1.0.0");
    let directory = withdrawing("kanban-board", Reason::Security, "2026-12-21");
    let mut marks = Marks::default();

    assert!(marks.withdraw(&kanban, &directory));
    assert!(!marks.withdraw(&kanban, &directory));
    let mut kept = Marks::read(&marks.written());
    assert!(kept.keeps_out(&kanban));
    let said = kept.withdrawn(&kanban).unwrap();
    assert_eq!(said.reason, Reason::Security);
    assert_eq!(said.why, "It sent the titles of tasks away.");

    assert!(kept.turn_on("kanban-board"));
    assert!(!kept.turn_on("kanban-board"));
    let mut kept = Marks::read(&kept.written());
    assert!(!kept.withdraw(&kanban, &directory));
    assert!(!kept.keeps_out(&kanban));

    let later = withdrawing("kanban-board", Reason::Security, "2027-01-02");
    assert!(kept.withdraw(&kanban, &later));
    assert!(kept.keeps_out(&kanban));
    assert!(kept.forget("kanban-board"));
    assert_eq!(kept, Marks::default());
}

#[test]
fn another_version_or_another_reason_pauses_nothing_and_tistys_own_may_be_paused() {
    let mut marks = Marks::default();
    let security = withdrawing("kanban-board", Reason::Security, "2026-12-21");
    let author = withdrawing("kanban-board", Reason::Author, "2026-12-21");
    let own = withdrawing("brainsty", Reason::Security, "2026-12-21");

    assert!(!marks.withdraw(&installed("kanban-board", "1.1.0"), &security));
    assert!(!marks.withdraw(&installed("kanban-board", "1.0.0"), &author));
    assert_eq!(marks, Marks::default());
    let brain = Installed {
        provenance: crate::trust::Provenance::ReviewedToChangeTisty,
        ..installed("brainsty", "1.0.0")
    };
    assert!(brain.is_official());
    assert!(marks.withdraw(&brain, &own));
    assert!(marks.turn_on("brainsty") && !marks.keeps_out(&brain));
}

#[test]
fn a_newer_version_opens_though_the_one_before_was_withdrawn() {
    let mut marks = Marks::default();
    let directory = withdrawing("kanban-board", Reason::Terms, "2026-12-21");
    assert!(marks.withdraw(&installed("kanban-board", "1.0.0"), &directory));

    assert!(!marks.keeps_out(&installed("kanban-board", "1.1.0")));
}
