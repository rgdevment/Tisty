use super::*;
use crate::plugin_samples::{Samples, samples};

impl Samples {
    fn serial(&self, home: &Path) -> Option<u64> {
        Keyring::with(home, Some(&self.roots), Some(&self.list("list")), 1)
            .keys
            .map(|one| one.serial)
    }
}

#[test]
fn a_newer_list_kept_here_takes_the_place_of_the_one_compiled_in() {
    let (samples, home) = (samples(), tempfile::tempdir().unwrap());
    let mut keyring = Keyring::with(home.path(), Some(&samples.roots), None, 1);

    keyring
        .take(
            home.path(),
            samples.list("rotated"),
            &samples.signed["rotated"],
        )
        .unwrap();

    assert_eq!(samples.serial(home.path()), Some(2));
}

#[test]
fn a_kept_list_nobody_signed_or_that_is_no_newer_is_passed_over() {
    let (samples, home) = (samples(), tempfile::tempdir().unwrap());
    for name in [
        "not-a-root",
        "naming-ed25519",
        "list-ed25519",
        "another-first",
        "listed",
    ] {
        write(home.path(), LIST, &samples.signed[name]).unwrap();

        assert_eq!(samples.serial(home.path()), Some(1), "{name}");
    }
    std::fs::write(home.path().join(LIST), b"{").unwrap();
    assert_eq!(samples.serial(home.path()), Some(1));
}

#[test]
fn with_no_root_nothing_kept_is_believed() {
    let (samples, home) = (samples(), tempfile::tempdir().unwrap());
    write(home.path(), LIST, &samples.signed["list"]).unwrap();

    let keyring = Keyring::with(home.path(), None, None, 1);

    assert!(!keyring.has_roots());
    assert!(keyring.trust().keys.is_none());
}

#[test]
fn a_list_kept_meanwhile_is_never_replaced_by_an_older_one() {
    let (samples, home) = (samples(), tempfile::tempdir().unwrap());
    let loaded = || Keyring::with(home.path(), Some(&samples.roots), None, 1);
    let (mut slow, mut quick) = (loaded(), loaded());
    let list = |name: &str| (samples.list(name), &samples.signed[name]);

    let (keys, sealed) = list("rotated");
    quick.take(home.path(), keys, sealed).unwrap();
    let (keys, sealed) = list("list");
    slow.take(home.path(), keys, sealed).unwrap();

    assert_eq!(samples.serial(home.path()), Some(2));
    assert_eq!(slow.keys.unwrap().serial, 2);
}
