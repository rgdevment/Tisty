use super::System;
use crate::Facts;

impl Facts for System {
    const NAME: &'static str = "macOS";
    const EXE_SUFFIX: &'static str = "";
    const HOME_VAR: &'static str = "HOME";
    const PATHS_FOLD_CASE: bool = false;
    const NAMES_FOLD_CASE: bool = true;
    const LOCKS_OPEN_FILES: bool = false;
    const KEEPS_FILE_MODES: bool = true;
    const BACKSLASH_PATHS: bool = false;
    const HOME_SET_APART: &'static [&'static str] = &["Library"];
}

#[cfg(test)]
#[path = "facts_test.rs"]
mod tests;
