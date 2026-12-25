use std::collections::BTreeMap;

use super::*;
use crate::samples::{SAMPLES, list, package, sample};

fn kanban() -> Package {
    package("kanban-board", "1.0.0", b"x")
}

fn record(id: &str, package: &Package, provenance: Provenance) -> Installed {
    Installed {
        id: id.to_owned(),
        name: "Kanban".to_owned(),
        version: "1.0.0".to_owned(),
        api: "1.0.0".to_owned(),
        print: package.print(),
        provenance,
        sealed_by: None,
        declared: Vec::new(),
        granted: Vec::new(),
        guides: BTreeMap::new(),
        linked: Vec::new(),
        stated: crate::runs::Stated::default(),
    }
}

fn backing(keys: &str, seal: &str) -> Backing {
    Backing {
        keys: sample(keys).clone(),
        seal: sample(seal).clone(),
    }
}

fn holds(provenance: Provenance, kept: Option<&Backing>, keys: &Keys) -> bool {
    let against = Against {
        roots: Some(&SAMPLES.roots),
        keys: Some(keys),
        prints: &[],
    };
    backs(
        &record("kanban-board", &kanban(), provenance),
        &kanban(),
        kept,
        &against,
    )
}

#[test]
fn a_kept_seal_backs_what_it_says_and_no_more() {
    let keys = list("list");
    let (listed, reviewed) = (backing("list", "listed"), backing("list", "reviewed"));

    assert!(holds(Provenance::Listed, Some(&listed), &keys));
    assert!(holds(Provenance::Reviewed, Some(&reviewed), &keys));
    assert!(!holds(Provenance::Reviewed, Some(&listed), &keys));
    assert!(!holds(Provenance::Listed, None, &keys));
}

#[test]
fn it_goes_on_backing_once_the_key_was_changed_or_ran_out() {
    let changed = Keys {
        serial: 9,
        until: 1,
        community: Some(SAMPLES.next.clone()),
        officials: None,
        revoked: Vec::new(),
        packages: Vec::new(),
    };

    assert!(holds(
        Provenance::Listed,
        Some(&backing("list", "listed")),
        &changed
    ));
}

#[test]
fn a_key_taken_back_backs_nothing_it_sealed() {
    assert!(!holds(
        Provenance::Listed,
        Some(&backing("list", "listed")),
        &list("rotated")
    ));
}

#[test]
fn only_a_list_a_root_signed_and_the_key_it_names_count() {
    let keys = list("list");
    for (named, seal) in [
        ("list-ed25519", "listed-ed25519"),
        ("not-a-root", "sealed-again"),
        ("list", "sealed-again"),
        ("list", "not-its-own"),
        ("list", "index"),
        ("list", "posing"),
    ] {
        let kept = backing(named, seal);
        assert!(
            !holds(Provenance::Listed, Some(&kept), &keys),
            "{named} {seal}"
        );
    }
}

#[test]
fn a_package_changed_since_is_backed_by_nothing() {
    let (keys, kept) = (list("list"), backing("list", "listed"));
    let against = Against {
        roots: Some(&SAMPLES.roots),
        keys: Some(&keys),
        prints: &[],
    };
    let changed = package("kanban-board", "1.0.0", b"y");
    for provenance in [Provenance::Loose, Provenance::Listed] {
        let as_it_was = record("kanban-board", &kanban(), provenance);
        assert!(!backs(&as_it_was, &changed, Some(&kept), &against));
    }
    let rewritten = record("kanban-board", &changed, Provenance::Listed);
    assert!(!backs(&rewritten, &changed, Some(&kept), &against));
}

#[test]
fn a_name_its_manifest_does_not_say_is_backed_by_nothing() {
    let against = Against {
        roots: None,
        keys: None,
        prints: &[],
    };
    let mut renamed = record("kanban-board", &kanban(), Provenance::Loose);
    assert!(backs(&renamed, &kanban(), None, &against));
    renamed.name = "Agents".to_owned();
    assert!(!backs(&renamed, &kanban(), None, &against));
}

#[test]
fn a_loose_plugin_claims_no_seal_and_one_of_tistys_own_needs_its_print() {
    assert!(holds(Provenance::Loose, None, &list("list")));

    let brain = package("brainsty", "1.0.0", b"x");
    let print = brain.print();
    let own = |provenance, prints: Prints<'_>, kept: Option<&Backing>| {
        let against = Against {
            roots: Some(&SAMPLES.roots),
            keys: None,
            prints,
        };
        backs(
            &record("brainsty", &brain, provenance),
            &brain,
            kept,
            &against,
        )
    };
    let posing = backing("list", "posing");

    assert!(own(
        Provenance::ReviewedToChangeTisty,
        &[("brainsty", &print)],
        None
    ));
    assert!(!own(
        Provenance::ReviewedToChangeTisty,
        &[("ideas", &print)],
        None
    ));
    assert!(!own(Provenance::ReviewedToChangeTisty, &[], Some(&posing)));
    for provenance in [Provenance::Loose, Provenance::Listed, Provenance::Reviewed] {
        assert!(!own(provenance, &[("brainsty", &print)], Some(&posing)));
    }
    let kanban = kanban();
    let against = Against {
        roots: None,
        keys: None,
        prints: &[("kanban-board", &kanban.print())],
    };
    let claiming = record("kanban-board", &kanban, Provenance::ReviewedToChangeTisty);
    assert!(!backs(&claiming, &kanban, None, &against));
}

#[test]
fn an_id_that_starts_as_tisty_s_own_is_not_backed_as_loose() {
    let later = package("tisty-notes", "1.0.0", b"x");
    let print = later.print();
    let held = |provenance, prints: Prints<'_>| {
        let against = Against {
            roots: None,
            keys: None,
            prints,
        };
        backs(
            &record("tisty-notes", &later, provenance),
            &later,
            None,
            &against,
        )
    };

    assert!(!held(Provenance::Loose, &[("tisty-notes", &print)]));
    assert!(held(
        Provenance::ReviewedToChangeTisty,
        &[("tisty-notes", &print)]
    ));
}

#[test]
fn a_theme_that_lost_its_contrast_does_not_unback_what_was_approved() {
    let faded = Package::from_contents(BTreeMap::from([(
        "manifest.json".to_owned(),
        String::from_utf8(kanban().manifest().to_vec())
            .unwrap()
            .replacen('{', r##"{"theme":{"light":{"bg":"#ffffff","panel":"#ffffff","rail":"#ffffff","desk":"#ffffff","sheet":"#ffffff","ink":"#ffffff","soft":"#57575c","faint":"#67676b","accent":"#0060e3"}},"##, 1)
            .into_bytes(),
    )]))
    .unwrap();
    let against = Against {
        roots: None,
        keys: None,
        prints: &[],
    };

    assert!(backs(
        &record("kanban-board", &faded, Provenance::Loose),
        &faded,
        None,
        &against
    ));
}

#[test]
fn it_is_kept_beside_the_record_and_goes_with_it() {
    let home = tempfile::tempdir().unwrap();
    let kanban = backing("list", "listed");
    assert_eq!(kept(home.path(), "kanban-board"), None);

    keep(home.path(), "kanban-board", Some(&kanban)).unwrap();
    assert_eq!(kept(home.path(), "kanban-board"), Some(kanban));
    assert_eq!(kept(home.path(), "other"), None);

    keep(home.path(), "kanban-board", None).unwrap();
    keep(home.path(), "kanban-board", None).unwrap();
    assert_eq!(kept(home.path(), "kanban-board"), None);
}

#[test]
fn what_is_kept_badly_backs_nothing() {
    let home = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(home.path().join(BACKINGS)).unwrap();
    for bytes in [b"{".to_vec(), vec![b' '; BACKING_AT_MOST + 1]] {
        std::fs::write(at(home.path(), "kanban-board"), bytes).unwrap();
        assert_eq!(kept(home.path(), "kanban-board"), None);
    }
}

#[test]
fn the_list_in_force_is_the_newest_a_root_signed() {
    let home = tempfile::tempdir().unwrap();
    let serial = |built: Option<&Sealed>| {
        keys::in_force(home.path(), &SAMPLES.roots, built).map(|(keys, _)| keys.serial)
    };
    assert_eq!(serial(None), None);
    assert_eq!(serial(Some(sample("list"))), Some(1));

    let put = |name: &str| {
        let said = serde_json::to_vec(sample(name)).unwrap();
        std::fs::write(home.path().join(keys::KEPT_LIST), said).unwrap();
    };
    put("rotated");
    assert_eq!(serial(Some(sample("list"))), Some(2));
    assert_eq!(serial(Some(sample("later"))), Some(4));
    put("not-a-root");
    assert_eq!(serial(Some(sample("list"))), Some(1));
}

#[test]
fn a_judge_opens_the_keys_once_and_never_for_tistys_own() {
    let home = tempfile::tempdir().unwrap();
    let (kanban, brain) = (kanban(), package("brainsty", "1.0.0", b"x"));
    let print = brain.print();
    let prints = [("brainsty", print.as_str())];
    keep(
        home.path(),
        "kanban-board",
        Some(&backing("list", "listed")),
    )
    .unwrap();
    let judge = Judge::with(
        home.path(),
        &prints,
        Some(&SAMPLES.roots),
        Some(sample("list")),
    );

    let official = record("brainsty", &brain, Provenance::ReviewedToChangeTisty);
    assert!(judge.backs(&official, &brain));
    assert!(judge.keys.get().is_none());
    assert!(judge.backs(&record("kanban-board", &kanban, Provenance::Loose), &kanban));

    let listed = record("kanban-board", &kanban, Provenance::Listed);
    let raised = record("kanban-board", &kanban, Provenance::Reviewed);
    assert!(judge.backs(&listed, &kanban));
    assert!(!judge.backs(&raised, &kanban));
    assert!(judge.keys.get().is_some());
}

#[test]
fn a_package_taken_back_is_backed_no_more_and_another_of_the_same_key_goes_on() {
    let kept = backing("list", "listed");
    let taking = |print: String| Keys {
        packages: vec![print],
        ..list("list")
    };

    let another = package("kanban-board", "1.0.1", b"x").print();
    for (provenance, kept) in [(Provenance::Listed, Some(&kept)), (Provenance::Loose, None)] {
        assert!(!holds(provenance, kept, &taking(kanban().print())));
        assert!(holds(provenance, kept, &taking(another.clone())));
    }
}

// Every kept seal over every list in force: one of Tisty's own opens with no print only by the key that answers for it.
#[test]
fn a_kept_seal_of_tistys_own_key_backs_it_until_the_key_or_the_package_is_taken_back() {
    let brain = package("brainsty", "1.0.0", b"x");
    let own = |provenance, kept: &Backing, now: &Keys| {
        let against = Against {
            roots: Some(&SAMPLES.roots),
            keys: Some(now),
            prints: &[],
        };
        backs(
            &record("brainsty", &brain, provenance),
            &brain,
            Some(kept),
            &against,
        )
    };
    let (official, now) = (Provenance::ReviewedToChangeTisty, list("naming-officials"));
    let kept = backing("naming-officials", "own");

    assert!(own(official, &kept, &now));
    let run_out = Keys {
        until: 1,
        ..now.clone()
    };
    assert!(own(official, &kept, &run_out), "it does not run out");
    assert!(own(
        official,
        &backing("officials-rotated", "own-sealed-again"),
        &list("officials-rotated")
    ));

    assert!(!own(official, &kept, &list("officials-rotated")), "revoked");
    let taken_back = Keys {
        packages: vec![brain.print()],
        ..now.clone()
    };
    assert!(!own(official, &kept, &taken_back), "taken back");
    for (keys, seal) in [
        ("list", "own"),
        ("list", "posing"),
        ("naming-officials", "posing"),
        ("naming-officials", "own-listed"),
        ("naming-officials", "own-far-ahead"),
        ("naming-officials", "own-later"),
        ("naming-officials", "own-over-another"),
        ("naming-officials", "own-sealed-again"),
        ("not-a-root", "own"),
    ] {
        assert!(
            !own(official, &backing(keys, seal), &now),
            "{seal} of {keys}"
        );
    }
    for less in [Provenance::Loose, Provenance::Listed, Provenance::Reviewed] {
        assert!(!own(less, &kept, &now), "{less:?}");
    }
}

#[test]
fn tistys_own_key_backs_no_plugin_of_the_community() {
    let kept = backing("naming-officials", "own-over-another");
    for provenance in [
        Provenance::Listed,
        Provenance::Reviewed,
        Provenance::ReviewedToChangeTisty,
    ] {
        assert!(!holds(provenance, Some(&kept), &list("naming-officials")));
    }
}

#[test]
fn a_judge_asks_the_kept_seal_only_of_an_official_this_tisty_was_not_built_with() {
    let home = tempfile::tempdir().unwrap();
    let brain = package("brainsty", "1.0.0", b"x");
    let own = record("brainsty", &brain, Provenance::ReviewedToChangeTisty);
    let judge = || {
        Judge::with(
            home.path(),
            &[("brainsty", "another")],
            Some(&SAMPLES.roots),
            Some(sample("naming-officials")),
        )
    };

    assert!(!judge().backs(&own, &brain));
    keep(
        home.path(),
        "brainsty",
        Some(&backing("naming-officials", "own")),
    )
    .unwrap();
    assert!(judge().backs(&own, &brain));
    let list = home.path().join(keys::KEPT_LIST);
    std::fs::create_dir(&list).unwrap();
    assert!(judge().backs(&own, &brain), "a list that does not open");
    std::fs::remove_dir(&list).unwrap();
    for damaged in ["", "{", "{}"] {
        std::fs::write(&list, damaged).unwrap();
        assert!(judge().backs(&own, &brain), "a damaged list: {damaged}");
    }
    std::fs::write(
        &list,
        serde_json::to_vec(sample("officials-rotated")).unwrap(),
    )
    .unwrap();
    assert!(!judge().backs(&own, &brain));
}
