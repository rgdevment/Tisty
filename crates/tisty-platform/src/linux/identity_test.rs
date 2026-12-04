use super::System;
use crate::{Identity, conformance};

#[test]
fn linux_gives_no_list_of_languages() {
    assert!(System.languages().is_empty());
}

#[test]
fn linux_is_named_by_its_family() {
    assert_eq!(System.os_version(), "Linux");
}

#[test]
fn the_identity_keeps_the_contract() {
    conformance::identity(&System);
}

#[test]
fn linux_never_names_anything_with_nothing() {
    // A container may not say who it is: `None` is fine, an empty name is not.
    for said in [
        System.computer_name(),
        System.machine_id(),
        System.user_name(),
    ] {
        assert!(
            said.is_none_or(|it| !it.is_empty()),
            "a name is never empty"
        );
    }
}
