use super::System;
use crate::Facts;

impl Facts for System {
    const NAME: &'static str = "Windows";
    const EXE_SUFFIX: &'static str = ".exe";
    const HOME_VAR: &'static str = "USERPROFILE";
    const PATHS_FOLD_CASE: bool = true;
    const NAMES_FOLD_CASE: bool = true;
    const LOCKS_OPEN_FILES: bool = true;
    const KEEPS_FILE_MODES: bool = false;
    const BACKSLASH_PATHS: bool = true;
    const HOME_SET_APART: &'static [&'static str] = &[];
}

#[cfg(test)]
#[path = "facts_test.rs"]
mod tests;
