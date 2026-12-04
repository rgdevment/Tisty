use super::System;
use crate::{Facts, conformance};

type Said = (
    &'static str,
    &'static str,
    &'static str,
    bool,
    bool,
    bool,
    bool,
    bool,
    &'static [&'static str],
);

#[test]
fn the_facts_are_what_this_system_has_always_said() {
    let said: Said = (
        System::NAME,
        System::EXE_SUFFIX,
        System::HOME_VAR,
        System::PATHS_FOLD_CASE,
        System::NAMES_FOLD_CASE,
        System::LOCKS_OPEN_FILES,
        System::KEEPS_FILE_MODES,
        System::BACKSLASH_PATHS,
        System::HOME_SET_APART,
    );
    let always: Said = (
        "Windows",
        ".exe",
        "USERPROFILE",
        true,
        true,
        true,
        false,
        true,
        &[],
    );
    assert_eq!(said, always);
}

#[test]
fn the_facts_keep_the_contract() {
    conformance::facts::<System>();
}
