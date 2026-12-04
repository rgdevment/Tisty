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
fn linux_names_the_computer_the_machine_and_the_person() {
    let said = |one: Option<String>| one.is_some_and(|it| !it.is_empty());
    assert!(said(System.computer_name()), "the computer has a name");
    assert!(said(System.machine_id()), "the machine has an id");
    assert!(said(System.user_name()), "the person has a name");
}
