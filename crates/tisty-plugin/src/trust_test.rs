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

#[test]
fn no_seal_makes_a_plugin_tistys_own() {
    assert_eq!(fault(&brain(), "posing", "list"), SealFault::Reserved);
    for provenance in [Provenance::Loose, Provenance::Listed, Provenance::Reviewed] {
        assert_eq!(
            admit(&brain(), provenance),
            Err(Refusal::ReservedId("brainsty".to_owned()))
        );
    }
}

#[test]
fn an_id_that_starts_as_tisty_s_own_takes_no_seal() {
    let later = package("tisty-notes", "1.0.0", b"x");

    assert_eq!(fault(&later, "listed", "list"), SealFault::Reserved);
    assert_eq!(
        admit(&later, Provenance::Reviewed),
        Err(Refusal::ReservedId("tisty-notes".to_owned()))
    );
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
fn only_a_build_taking_in_its_own_officials_reads_a_seal_over_a_reserved_id() {
    let keys = list("list");
    let trust = Trust {
        keys: Some(&keys),
        now: NOW,
    };

    assert_eq!(
        vouched_own(&brain(), &seal("posing"), trust),
        Ok(Vouched {
            provenance: Provenance::Reviewed,
            by: SAMPLES.community.print()
        })
    );
    assert_eq!(fault(&brain(), "posing", "list"), SealFault::Reserved);
}

#[cfg(feature = "officials")]
#[test]
fn a_plugin_of_the_community_is_never_taken_for_one_of_tistys_own() {
    let keys = list("list");
    let trust = Trust {
        keys: Some(&keys),
        now: NOW,
    };

    assert!(vouched(&kanban(), Some(&seal("reviewed")), trust).is_ok());
    assert_eq!(
        vouched_own(&kanban(), &seal("reviewed"), trust),
        Err(Refusal::Seal(SealFault::Another))
    );
}
