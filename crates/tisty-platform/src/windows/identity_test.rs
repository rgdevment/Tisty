use super::{System, said};
use crate::{Identity, conformance};

#[test]
fn a_build_from_twenty_two_thousand_is_windows_eleven() {
    let named = said("Windows 10 Pro".into(), "26300", "25H2", 7);
    assert_eq!(named, "Windows 11 Pro 25H2 (10.0.26300.7)");
}

#[test]
fn an_older_build_keeps_its_name() {
    let named = said("Windows 10 Home".into(), "19045", "22H2", 6216);
    assert_eq!(named, "Windows 10 Home 22H2 (10.0.19045.6216)");
}

#[test]
fn what_the_registry_leaves_out_stays_out() {
    assert_eq!(said("Windows".into(), "", "", 0), "Windows");
}

#[test]
fn this_windows_names_itself() {
    assert!(System.os_version().starts_with("Windows"));
}

#[test]
fn the_identity_keeps_the_contract() {
    conformance::identity(&System);
}
