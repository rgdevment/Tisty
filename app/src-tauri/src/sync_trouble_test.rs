use super::{said, said_carrying};
use tisty_carrier::Trouble;
use tisty_core::Paths;

#[test]
fn a_provider_s_own_words_stay_in_the_log_and_the_window_says_a_sentence_of_its_own() {
    let _alone = ALONE.lock().unwrap_or_else(|e| e.into_inner());
    let refusal = said(Trouble::Broke(
        "Google Drive refused: 400 badRequest Invalid Value".into(),
    ));

    assert_eq!(refusal.code, "syncFailed");
    assert_eq!(
        refusal.name, None,
        "English from the provider reached a window that may speak Spanish"
    );
}

#[test]
fn a_document_that_holds_the_push_back_is_named_by_its_title() {
    let _alone = ALONE.lock().unwrap_or_else(|e| e.into_inner());
    let tmp = tempfile::tempdir().unwrap();
    let paths = Paths::new(tmp.path().join("data"), tmp.path().join("config"));
    std::fs::create_dir_all(paths.docs()).unwrap();
    tisty_core::docs::write(
        &paths.docs(),
        "dev_a-0001",
        "# Plan de viaje\n\nlo escrito\n",
    )
    .unwrap();

    let doc = said_carrying(
        &paths,
        Trouble::StuckOn {
            name: "docs/dev_a-0001.md".into(),
            why: "landed with other bytes".into(),
        },
        None,
    );
    let history = said_carrying(
        &paths,
        Trouble::StuckOn {
            name: "store/dev_a/0001.tisty".into(),
            why: "landed with another hash".into(),
        },
        None,
    );

    assert_eq!(doc.code, "syncStuckDoc");
    assert_eq!(doc.name.as_deref(), Some("Plan de viaje"));
    assert_eq!(history.code, "syncStuckHistory");
    assert_eq!(
        history.name,
        Some(tisty_core::config::nicknamed("dev_a")),
        "a path of the store reached the window"
    );
}

#[test]
fn a_spent_day_is_said_as_what_it_is() {
    let _alone = ALONE.lock().unwrap_or_else(|e| e.into_inner());
    let spent = said(Trouble::CloudSpent {
        provider: "Google Drive".into(),
    });

    assert_eq!(spent.code, "cloudSpent");
}

#[test]
fn a_round_left_for_later_that_moved_nothing_is_not_said_to_have_just_synced() {
    use crate::answers::storing::synced_now;
    let waiting = |reason| tisty_carrier::Deferred {
        reason,
        left: 1,
        retry_after: None,
        names: Vec::new(),
        cause: None,
    };

    let offline = waiting(tisty_carrier::Reason::Offline);
    let unsent = waiting(tisty_carrier::Reason::Unsent);

    assert!(!synced_now(Some(&offline), false, 0, false));
    assert!(synced_now(Some(&offline), false, 1, false));
    assert!(synced_now(Some(&offline), false, 0, true));
    assert!(
        synced_now(Some(&unsent), false, 0, false),
        "a round that ran whole and only left an attachment here did sync"
    );
    assert!(
        !synced_now(None, true, 0, false),
        "a round stopped by a full cloud or a stuck file was said to have synced"
    );
    assert!(!synced_now(Some(&unsent), true, 0, false));
    assert!(synced_now(None, false, 0, false));
}

use crate::LOG_ALONE as ALONE;

fn diary_of(trouble: Trouble, last_ok: Option<jiff::Timestamp>) -> String {
    let _alone = ALONE.lock().unwrap_or_else(|e| e.into_inner());
    let tmp = tempfile::tempdir().unwrap();
    let paths = Paths::new(tmp.path().join("data"), tmp.path().join("config"));
    let at = tmp.path().join("tisty.log");
    tisty_core::witness::keeps(at.clone(), true);

    said_carrying(&paths, trouble, last_ok);

    std::fs::read_to_string(&at).unwrap_or_default()
}

fn the_minute() -> jiff::Timestamp {
    "2026-12-08T14:35:20Z".parse().unwrap()
}

#[test]
fn a_stop_after_a_good_round_says_the_minute_of_that_round() {
    let diary = diary_of(Trouble::Broke("it broke".into()), Some(the_minute()));

    let line = diary
        .lines()
        .find(|line| line.contains("a sync could not be finished"))
        .unwrap_or_else(|| panic!("{diary}"));
    assert!(line.contains("last_ok=2026-12-08T14:35Z"), "{line}");
}

#[test]
fn a_stop_without_any_good_round_says_never() {
    let diary = diary_of(Trouble::Broke("it broke".into()), None);

    assert!(diary.contains("last_ok=never"), "{diary}");
}

#[test]
fn a_stop_through_said_alone_has_no_last_ok() {
    let _alone = ALONE.lock().unwrap_or_else(|e| e.into_inner());
    let tmp = tempfile::tempdir().unwrap();
    let at = tmp.path().join("tisty.log");
    tisty_core::witness::keeps(at.clone(), true);

    // Its own words name its line, so a stop another part of the app logs here cannot pass for it.
    said(Trouble::Broke("it broke alone".into()));

    let diary = std::fs::read_to_string(&at).unwrap_or_default();
    let line = diary
        .lines()
        .find(|line| line.contains("it broke alone"))
        .unwrap_or_else(|| panic!("{diary}"));
    assert!(line.contains("a sync could not be finished"), "{line}");
    assert!(!line.contains("last_ok"), "{line}");
}

#[test]
fn the_places_and_names_a_stop_was_about_never_reach_the_log() {
    for trouble in [
        Trouble::NotThere("G:/CANARIO/shared".into()),
        Trouble::Emptied("G:/CANARIO/shared".into()),
        Trouble::StuckOn {
            name: "docs/CANARIO.md".into(),
            why: "landed with other bytes".into(),
        },
        Trouble::CloudElsewhere {
            provider: "Google Drive".into(),
            found: "CANARIO@example.com".into(),
        },
    ] {
        let diary = diary_of(trouble, Some(the_minute()));

        assert!(diary.contains("last_ok=2026-12-08T14:35Z"), "{diary}");
        assert!(!diary.contains("CANARIO"), "{diary}");
    }
}
