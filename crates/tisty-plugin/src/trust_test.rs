use super::*;
use crate::admit;
use crate::samples::{SAMPLES, UNTIL, list, package, seal};

const NOW: u64 = UNTIL - 1;

fn check_at(package: &Package, by: &str, keys: &str, now: u64) -> Result<Vouched, Refusal> {
    let keys = list(keys);
    let trust = Trust {
        keys: Some(&keys),
        now,
    };
    vouched(package, Some(&seal(by)), trust)
}

fn fault(package: &Package, by: &str, keys: &str) -> SealFault {
    match check_at(package, by, keys, NOW) {
        Err(Refusal::Seal(fault)) => fault,
        other => panic!("expected a seal fault, got {other:?}"),
    }
}

fn kanban() -> Package {
    package("kanban-board", "1.0.0", b"x")
}

fn brain() -> Package {
    package("brainsty", "1.0.0", b"x")
}

#[test]
fn a_package_with_no_seal_is_loose() {
    let keys = list("list");
    let trust = Trust {
        keys: Some(&keys),
        now: NOW,
    };

    assert_eq!(
        vouched(&kanban(), None, trust),
        Ok(Provenance::Loose.into())
    );
}

#[test]
fn the_communitys_key_says_listed_or_reviewed_and_is_remembered() {
    for (by, provenance) in [
        ("listed", Provenance::Listed),
        ("reviewed", Provenance::Reviewed),
    ] {
        assert_eq!(
            check_at(&kanban(), by, "list", NOW),
            Ok(Vouched {
                provenance,
                by: SAMPLES.community.print()
            })
        );
    }
}

// Every key over every kind of id: a seal holds only where the key is the one that answers for that id.
#[test]
fn each_key_answers_for_its_own_ids_and_for_no_other() {
    let later = package("tisty-notes", "1.0.0", b"x");
    let officials = SAMPLES.officials.print();
    let own = |by: &Option<String>| Vouched {
        provenance: Provenance::ReviewedToChangeTisty,
        by: by.clone(),
    };
    for (package, by, keys, said) in [
        (brain(), "own", "naming-officials", Ok(own(&officials))),
        (
            later.clone(),
            "own-later",
            "naming-officials",
            Ok(own(&officials)),
        ),
        (
            brain(),
            "own-sealed-again",
            "officials-rotated",
            Ok(own(&SAMPLES.next_officials.print())),
        ),
        (brain(), "own", "officials-rotated", Err(SealFault::Revoked)),
        (
            brain(),
            "own-sealed-again",
            "naming-officials",
            Err(SealFault::Broken),
        ),
        (
            brain(),
            "own-listed",
            "naming-officials",
            Err(SealFault::Reserved),
        ),
        (
            brain(),
            "own-far-ahead",
            "naming-officials",
            Err(SealFault::Another),
        ),
        (
            brain(),
            "own-later",
            "naming-officials",
            Err(SealFault::Another),
        ),
        (
            brain(),
            "posing",
            "naming-officials",
            Err(SealFault::Broken),
        ),
        (later, "listed", "naming-officials", Err(SealFault::Broken)),
        (brain(), "posing", "list", Err(SealFault::NoKey)),
        (brain(), "own", "list", Err(SealFault::NoKey)),
        (
            kanban(),
            "own-over-another",
            "naming-officials",
            Err(SealFault::Broken),
        ),
        (
            kanban(),
            "own-over-another",
            "officials-rotated",
            Err(SealFault::Revoked),
        ),
    ] {
        assert_eq!(
            check_at(&package, by, keys, NOW),
            said.map_err(Refusal::Seal),
            "{by} with {keys}"
        );
    }
}

#[test]
fn a_seal_of_tistys_own_runs_out_and_is_taken_back_like_any_other() {
    assert_eq!(
        check_at(&brain(), "own", "naming-officials", UNTIL + 1),
        Err(Refusal::Seal(SealFault::Expired))
    );
    let keys = Keys {
        packages: vec![brain().print()],
        ..list("naming-officials")
    };
    let trust = Trust {
        keys: Some(&keys),
        now: NOW,
    };
    assert_eq!(
        vouched(&brain(), Some(&seal("own")), trust),
        Err(Refusal::Seal(SealFault::TakenBack))
    );
}

#[test]
fn a_reserved_id_with_no_seal_of_tistys_is_let_in_by_nothing_less() {
    for id in ["brainsty", "tisty-notes"] {
        for provenance in [Provenance::Loose, Provenance::Listed, Provenance::Reviewed] {
            assert_eq!(
                admit(&package(id, "1.0.0", b"x"), provenance),
                Err(Refusal::ReservedId(id.to_owned()))
            );
        }
    }
}

#[test]
fn a_seal_an_ed25519_key_signed_is_refused_even_if_a_list_named_that_key() {
    assert_eq!(
        fault(&kanban(), "listed-ed25519", "list"),
        SealFault::Broken
    );
    let mut keys = list("list");
    keys.community = Some(SAMPLES.ed25519.clone());
    let trust = Trust {
        keys: Some(&keys),
        now: NOW,
    };
    assert_eq!(
        vouched(&kanban(), Some(&seal("listed-ed25519")), trust),
        Err(Refusal::Seal(SealFault::Broken))
    );
}

#[test]
fn a_seal_is_only_of_its_id_its_version_and_its_files() {
    assert_eq!(
        fault(&package("kanban-bored", "1.0.0", b"x"), "listed", "list"),
        SealFault::Another
    );
    assert_eq!(
        fault(&package("kanban-board", "1.0.1", b"x"), "listed", "list"),
        SealFault::Another
    );
    assert_eq!(
        fault(&package("kanban-board", "1.0.0", b"y"), "listed", "list"),
        SealFault::Another
    );
}

#[test]
fn a_key_past_its_time_seals_nothing() {
    assert_eq!(
        check_at(&kanban(), "listed", "list", UNTIL + 1),
        Err(Refusal::Seal(SealFault::Expired))
    );
}

#[test]
fn once_its_key_is_revoked_a_seal_is_worth_nothing_until_it_is_signed_again() {
    assert_eq!(fault(&kanban(), "listed", "rotated"), SealFault::Revoked);
    assert_eq!(
        check_at(&kanban(), "sealed-again", "rotated", NOW),
        Ok(Vouched {
            provenance: Provenance::Listed,
            by: SAMPLES.next.print()
        })
    );
    assert_eq!(fault(&kanban(), "sealed-again", "list"), SealFault::Broken);
}

#[test]
fn with_no_list_no_seal_holds() {
    let trust = Trust {
        keys: None,
        now: NOW,
    };

    assert_eq!(
        vouched(&kanban(), Some(&seal("listed")), trust),
        Err(Refusal::Seal(SealFault::NoKey))
    );
}

#[test]
fn a_seal_that_cannot_be_read_never_passes_for_none() {
    let keys = list("list");
    let trust = Trust {
        keys: Some(&keys),
        now: NOW,
    };
    let old = br#"{"level":"reviewed","signed":{"certificate":{"root":"a","share":"b","since":"2026-01-01T00:00:00Z","sig":"c"},"sig":"d"}}"#;
    let long = vec![b' '; SEAL_AT_MOST + 1];
    for bad in [&b""[..], b"{}", b"not json", old, &long] {
        assert_eq!(
            vouched(&kanban(), Some(bad), trust),
            Err(Refusal::Seal(SealFault::Unreadable))
        );
    }
}

#[test]
fn only_a_review_to_change_tisty_lets_a_plugin_change_it() {
    let rule = |id| crate::permission::rule_of(id).unwrap();

    assert!(Provenance::Loose.allows(rule("tasks.write")));
    assert!(Provenance::Loose.allows(rule("network.fetch")));
    assert!(Provenance::Loose.allows(rule("processes.run")));
    assert!(!Provenance::Loose.allows(rule("docs.protect")));
    assert!(!Provenance::Loose.allows(rule("settings.tisty")));
    assert!(Provenance::Listed.allows(rule("network.fetch")));
    assert!(Provenance::Listed.allows(rule("mcp.guard")));
    assert!(!Provenance::Listed.allows(rule("docs.protect")));
    assert!(!Provenance::Listed.allows(rule("settings.tisty")));
    assert!(Provenance::Reviewed.allows(rule("mcp.guard")));
    assert!(!Provenance::Reviewed.allows(rule("docs.protect")));
    assert!(Provenance::ReviewedToChangeTisty.allows(rule("docs.protect")));
    assert!(Provenance::Loose < Provenance::Listed);
    assert!(Provenance::Reviewed < Provenance::ReviewedToChangeTisty);
}

#[test]
fn a_package_taken_back_is_refused_though_the_key_that_sealed_it_goes_on() {
    let keys = Keys {
        packages: vec![kanban().print()],
        ..list("list")
    };
    let trust = Trust {
        keys: Some(&keys),
        now: NOW,
    };

    for sealed in [Some(seal("listed")), None] {
        assert_eq!(
            vouched(&kanban(), sealed.as_deref(), trust),
            Err(Refusal::Seal(SealFault::TakenBack)),
            "leaving its seal out does not bring it back"
        );
    }
}

#[cfg(feature = "officials")]
#[test]
fn whoever_signs_tistys_own_takes_no_other_plugin() {
    let keys = list("naming-officials");
    let trust = Trust {
        keys: Some(&keys),
        now: NOW,
    };

    assert_eq!(
        vouched_own(&brain(), &seal("own"), trust),
        vouched(&brain(), Some(&seal("own")), trust)
    );
    assert!(vouched(&kanban(), Some(&seal("reviewed")), trust).is_ok());
    assert_eq!(
        vouched_own(&kanban(), &seal("reviewed"), trust),
        Err(Refusal::Seal(SealFault::Another))
    );
}
