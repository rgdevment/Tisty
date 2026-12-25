use std::collections::BTreeMap;

use super::*;

fn contents(version: &str, code: &str) -> BTreeMap<String, Vec<u8>> {
    let manifest = format!(
        r#"{{"id":"brainsty","name":"Brain","version":"{version}","api":"1.0.0","description":"A board.","author":{{"name":"Ana","url":"https://example.com"}},"repository":"https://example.com/kanban","license":"MIT","tisty":">=1.0.0","platforms":["windows","macos","linux"],"permissions":[{{"id":"links.read","why":"It needs it.","required":true}},{{"id":"docs.locked","why":"It needs it.","required":false}}],"contributes":{{}}}}"#
    );
    let mut all = BTreeMap::new();
    all.insert("manifest.json".to_owned(), manifest.into_bytes());
    all.insert("view.js".to_owned(), code.as_bytes().to_vec());
    all
}

fn package(version: &str, code: &str) -> Package {
    Package::from_contents(contents(version, code)).unwrap()
}

fn settled(package: &Package, current: Option<&Installed>, removed: bool) -> Settled {
    let print = package.print();
    settle(package, &[("brainsty", &print)], before(current, removed))
}

fn before(current: Option<&Installed>, removed: bool) -> Before<'_> {
    match (removed, current) {
        (true, _) => Before::Removed,
        (false, Some(was)) => Before::Installed(was),
        (false, None) => Before::Never,
    }
}

fn installed(version: &str, code: &str) -> Installed {
    match settled(&package(version, code), None, false) {
        Settled::Installed(record) => record,
        other => panic!("{other:?}"),
    }
}

fn granted(record: &Installed) -> Vec<&str> {
    record.granted.iter().map(|one| one.id.as_str()).collect()
}

#[test]
fn a_first_copy_installs_with_all_it_asks_for_approved() {
    let record = installed("1.0.0", "a");

    assert_eq!(record.id, "brainsty");
    assert!(record.is_official());
    assert_eq!(record.sealed_by, None);
    assert_eq!(granted(&record), vec!["links.read", "docs.locked"]);
}

#[test]
fn a_copy_laid_down_again_with_its_record_lost_takes_only_what_it_requires() {
    let copy = package("1.0.0", "a");
    let print = copy.print();

    let Settled::Installed(record) = settle(&copy, &[("brainsty", &print)], Before::Lost) else {
        panic!("not installed");
    };
    assert_eq!(granted(&record), vec!["links.read"]);
}

#[test]
fn every_optional_is_approved_the_first_time() {
    let mut all = contents("1.0.0", "a");
    let manifest = String::from_utf8(all["manifest.json"].clone()).unwrap();
    let wider = manifest.replace(
        r#"{"id":"docs.locked""#,
        r#"{"id":"platform.wsl","why":"It needs it.","required":false},{"id":"docs.locked""#,
    );
    assert_ne!(manifest, wider);
    all.insert("manifest.json".to_owned(), wider.into_bytes());

    let Settled::Installed(record) = settled(&Package::from_contents(all).unwrap(), None, false)
    else {
        panic!("not installed");
    };
    assert_eq!(
        granted(&record),
        vec!["links.read", "platform.wsl", "docs.locked"]
    );
}

#[test]
fn a_new_optional_pauses_the_update_until_the_person_answers() {
    let was = installed("1.0.0", "a");
    let mut all = contents("1.1.0", "b");
    let manifest = String::from_utf8(all["manifest.json"].clone()).unwrap();
    let wider = manifest.replace(
        r#"{"id":"docs.locked""#,
        r#"{"id":"platform.wsl","why":"It needs it.","required":false},{"id":"docs.locked""#,
    );
    assert_ne!(manifest, wider);
    all.insert("manifest.json".to_owned(), wider.into_bytes());

    let Settled::Paused(paused) = settled(&Package::from_contents(all).unwrap(), Some(&was), false)
    else {
        panic!("not paused");
    };
    assert_eq!(paused.asks.len(), 1);
    assert_eq!(paused.asks[0].id, "platform.wsl");
    assert_eq!(granted(&paused.record), vec!["links.read", "docs.locked"]);
}

#[test]
fn a_copy_the_person_removed_never_comes_back() {
    let was = installed("1.0.0", "a");

    assert_eq!(
        settled(&package("1.0.0", "a"), None, true),
        Settled::Declined
    );
    assert_eq!(
        settled(&package("2.0.0", "b"), Some(&was), true),
        Settled::Declined
    );
}

#[test]
fn the_same_copy_again_is_current() {
    let was = installed("1.0.0", "a");

    assert_eq!(
        settled(&package("1.0.0", "a"), Some(&was), false),
        Settled::Current
    );
}

#[test]
fn a_newer_copy_updates_and_keeps_on_and_off_what_the_person_left_so() {
    let on = installed("1.0.0", "a");
    let mut off = on.clone();
    off.granted.retain(|one| one.id != "docs.locked");

    for (was, kept) in [
        (on, vec!["links.read", "docs.locked"]),
        (off, vec!["links.read"]),
    ] {
        let Settled::Updated(record) = settled(&package("1.1.0", "b"), Some(&was), false) else {
            panic!("not updated");
        };
        assert_eq!(record.version, "1.1.0");
        assert_eq!(granted(&record), kept);
    }
}

#[test]
fn a_tisty_from_before_puts_its_own_copy_back_with_what_the_person_left_on_and_off() {
    let on = installed("2.0.0", "b");
    let mut off = on.clone();
    off.granted.retain(|one| one.id != "docs.locked");

    for (was, kept) in [
        (on, vec!["links.read", "docs.locked"]),
        (off, vec!["links.read"]),
    ] {
        let copy = package("1.0.0", "a");
        let Settled::Updated(record) = settled(&copy, Some(&was), false) else {
            panic!("not put back");
        };
        assert_eq!(record.version, "1.0.0");
        assert_eq!(record.print, copy.print());
        assert_eq!(granted(&record), kept);
    }
}

#[test]
fn other_bytes_under_the_same_version_are_refused_not_kept_quiet() {
    let was = installed("1.0.0", "a");

    assert_eq!(
        settled(&package("1.0.0", "b"), Some(&was), false),
        Settled::Refused(Refusal::NotNewer("1.0.0".to_owned()))
    );
}

#[test]
fn a_newer_copy_that_requires_a_new_permission_pauses_instead_of_updating() {
    let was = installed("1.0.0", "a");
    let mut all = contents("1.1.0", "b");
    all.insert(
        "manifest.json".to_owned(),
        br#"{"id":"brainsty","name":"Brain","version":"1.1.0","api":"1.0.0","description":"A board.","author":{"name":"Ana","url":"https://example.com"},"repository":"https://example.com/kanban","license":"MIT","tisty":">=1.0.0","platforms":["windows","macos","linux"],"permissions":[{"id":"links.read","why":"It needs it.","required":true},{"id":"docs.read","why":"It needs it.","required":true}],"contributes":{}}"#.to_vec(),
    );
    let package = Package::from_contents(all).unwrap();

    let Settled::Paused(paused) = settled(&package, Some(&was), false) else {
        panic!("not paused");
    };
    assert_eq!(paused.record.version, "1.1.0");
    assert!(paused.asks.iter().any(|one| one.id == "docs.read"));
}

#[test]
fn only_the_very_copy_tisty_was_built_with_is_its_own() {
    let (copy, was) = (package("1.0.0", "a"), installed("1.0.0", "a"));
    let print = copy.print();
    let refused = Settled::Refused(Refusal::ReservedId("brainsty".to_owned()));
    let mut one_more = contents("1.0.0", "a");
    one_more.insert("more.js".to_owned(), b"b".to_vec());
    let others = [
        package("1.0.0", "b"),
        package("1.1.0", "a"),
        Package::from_contents(one_more).unwrap(),
    ];

    for other in &others {
        for current in [None, Some(&was)] {
            assert_eq!(
                settle(other, &[("brainsty", &print)], before(current, false)),
                refused
            );
        }
    }
    for prints in [&[][..], &[("mermaid", print.as_str())], &[("brainsty", "")]] {
        assert_eq!(settle(&copy, prints, Before::Never), refused);
    }
    assert_eq!(settle(&copy, &[], Before::Removed), Settled::Declined);
}

#[test]
fn a_print_answers_for_nothing_outside_the_reserved_ids() {
    let copy = crate::samples::package("kanban-board", "1.0.0", b"x");
    let print = copy.print();

    assert_eq!(
        settle(&copy, &[("kanban-board", &print)], Before::Never),
        Settled::Refused(Refusal::ReservedId("kanban-board".to_owned()))
    );
}

#[test]
fn the_same_files_installed_before_change_who_answers_for_them_and_nothing_else() {
    let own = installed("1.0.0", "a");
    let was = Installed {
        provenance: Provenance::Reviewed,
        granted: Vec::new(),
        ..own.clone()
    };

    let again = settled(&package("1.0.0", "a"), Some(&was), false);

    let expected = Installed {
        provenance: own.provenance,
        ..was
    };
    assert_eq!(again, Settled::Updated(expected));
}

fn diary(version: &str, open_required: bool) -> Package {
    let manifest = format!(
        r#"{{"id":"diary","name":"Diary","version":"{version}","api":"1.0.0","description":"A diary.","author":{{"name":"Ana","url":"https://example.com"}},"repository":"https://example.com/diary","license":"MIT","tisty":">=1.0.0","platforms":["windows","macos","linux"],"permissions":[{{"id":"links.read","why":"It needs it.","required":true}},{{"id":"ui.open","why":"It needs it.","required":{open_required}}}],"contributes":{{}}}}"#
    );
    let mut all = contents(version, version);
    all.insert("manifest.json".to_owned(), manifest.into_bytes());
    Package::from_contents(all).unwrap()
}

fn diary_settled(package: &Package, current: Option<&Installed>) -> Installed {
    let print = package.print();
    match settle(package, &[("diary", &print)], before(current, false)) {
        Settled::Installed(record) | Settled::Updated(record) => record,
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_first_diary_may_open_todays_page_without_asking() {
    let record = diary_settled(&diary("1.0.0", false), None);

    assert_eq!(granted(&record), vec!["links.read", "ui.open"]);
}

#[test]
fn who_had_the_diary_open_pages_when_it_had_to_keeps_it_once_it_is_optional() {
    let was = diary_settled(&diary("1.0.0", true), None);

    let record = diary_settled(&diary("1.1.0", false), Some(&was));

    assert_eq!(record.version, "1.1.0");
    assert_eq!(granted(&record), vec!["links.read", "ui.open"]);
}

#[test]
fn who_turned_off_the_diary_opening_pages_finds_it_off_after_an_update() {
    let mut was = diary_settled(&diary("1.0.0", false), None);
    was.granted.retain(|one| one.id != "ui.open");

    let record = diary_settled(&diary("1.1.0", false), Some(&was));

    assert_eq!(record.version, "1.1.0");
    assert_eq!(granted(&record), vec!["links.read"]);
}

#[test]
fn the_officials_missing_from_a_build_are_named_in_order() {
    assert_eq!(
        lacking(["ideas", "brainsty"], Some("1")),
        ["agents", "diagrams", "diary"]
    );
    assert_eq!(lacking([], Some("1")), OFFICIALS);
}

#[test]
fn no_official_is_missing_when_all_are_there_in_any_order() {
    let all = ["ideas", "diary", "diagrams", "brainsty", "agents"];

    assert!(lacking(all, Some("1")).is_empty());
}

#[test]
fn a_strange_id_does_not_count_for_any_official() {
    assert_eq!(
        lacking(
            ["agents", "brainsty", "diagrams", "diary", "kanban"],
            Some("1")
        ),
        ["ideas"]
    );
}

#[test]
fn a_build_not_asked_for_all_of_them_goes_on_without_any() {
    for asked in [None, Some("")] {
        assert!(lacking([], asked).is_empty(), "{asked:?}");
    }
}

#[test]
fn the_officials_are_the_ids_kept_for_tisty_without_its_own() {
    let mut kept: Vec<&str> = crate::RESERVED_IDS
        .iter()
        .copied()
        .filter(|id| *id != "tisty")
        .collect();
    kept.sort_unstable();
    let mut officials = OFFICIALS;
    officials.sort_unstable();

    assert_eq!(kept, officials);
}

fn from_the_index(version: &str, code: &str) -> Installed {
    Installed {
        sealed_by: Some("a".repeat(64)),
        ..installed(version, code)
    }
}

fn settled_over(package: &Package, was: &Installed, opens: bool) -> Settled {
    let print = package.print();
    settle_over(package, &[("brainsty", &print)], was, || opens)
}

#[test]
fn a_start_never_puts_an_older_copy_over_one_the_index_brought() {
    let was = from_the_index("2.0.0", "b");

    for copy in [package("1.0.0", "a"), package("2.0.0", "a")] {
        assert_eq!(settled(&copy, Some(&was), false), Settled::Current);
        assert_eq!(settled_over(&copy, &was, true), Settled::Current);
    }
    let same = package("2.0.0", "b");
    assert_eq!(settled_over(&same, &was, true), Settled::Current);
}

#[test]
fn a_newer_copy_of_the_installer_takes_the_place_of_one_the_index_brought_and_asks_as_ever() {
    let mut was = from_the_index("1.0.0", "a");
    was.granted.retain(|one| one.id != "docs.locked");

    let Settled::Updated(record) = settled_over(&package("1.1.0", "b"), &was, true) else {
        panic!("not updated");
    };

    assert_eq!(record.version, "1.1.0");
    assert_eq!(record.sealed_by, None);
    assert_eq!(granted(&record), ["links.read"]);
    was.declared.retain(|one| one.id != "docs.locked");
    let asks = settled_over(&package("1.1.0", "b"), &was, true);
    assert!(matches!(asks, Settled::Paused(_)), "{asks:?}");
}

#[test]
fn one_the_index_brought_that_no_longer_opens_here_gives_way_to_the_copy_of_the_installer() {
    let mut was = from_the_index("2.0.0", "b");
    was.granted.retain(|one| one.id != "docs.locked");

    for version in ["1.0.0", "2.0.0"] {
        let copy = package(version, "a");
        let Settled::Updated(record) = settled_over(&copy, &was, false) else {
            panic!("{version} not put back");
        };

        assert_eq!(record.version, version);
        assert_eq!(record.print, copy.print());
        assert_eq!(record.sealed_by, None);
        assert_eq!(granted(&record), ["links.read"]);
    }
}

#[test]
fn the_copy_that_comes_back_waits_too_for_what_was_never_approved() {
    let mut was = from_the_index("2.0.0", "b");
    was.granted.retain(|one| one.id != "docs.locked");
    was.declared.retain(|one| one.id != "docs.locked");

    let Settled::Paused(paused) = settled_over(&package("1.0.0", "a"), &was, false) else {
        panic!("let in unasked");
    };

    assert_eq!(paused.asks.len(), 1);
    assert_eq!(paused.asks[0].id, "docs.locked");
}

#[test]
fn whether_it_opens_is_asked_only_when_an_older_copy_would_take_its_place() {
    let print = |copy: &Package| copy.print();
    for (was, copy) in [
        (from_the_index("1.0.0", "a"), package("1.1.0", "b")),
        (from_the_index("1.0.0", "a"), package("1.0.0", "a")),
        (installed("1.0.0", "a"), package("1.0.0", "a")),
    ] {
        settle_over(&copy, &[("brainsty", &print(&copy))], &was, || {
            panic!("asked for {}", was.version)
        });
    }
}
