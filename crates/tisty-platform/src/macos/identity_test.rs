use super::{System, after};
use crate::{Identity, conformance};

const PLIST: &str = "<dict>\n\t<key>ProductName</key>\n\t<string>macOS</string>\n\t<key>ProductVersion</key>\n\t<string> 15.4.1 </string>\n</dict>";

#[test]
fn the_version_is_the_string_after_its_key() {
    assert_eq!(
        after(PLIST, "<key>ProductVersion</key>").as_deref(),
        Some("15.4.1")
    );
}

#[test]
fn a_key_that_is_not_there_says_nothing() {
    assert_eq!(after(PLIST, "<key>BuildVersion</key>"), None);
}

#[test]
fn this_mac_names_itself() {
    assert!(System.os_version().starts_with("macOS"));
}

#[test]
fn the_identity_keeps_the_contract() {
    conformance::identity(&System);
}
