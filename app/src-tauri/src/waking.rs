use tisty_core::witness::{self, Fact, channel};

use crate::platform::{Autostart, Current};

pub const HUSHED: &str = "--hushed";

pub const UNREACH: &str = "--unreach";

pub fn hushed() -> bool {
    told(&said(), HUSHED)
}

pub fn said() -> Vec<String> {
    std::env::args_os()
        .map(|one| one.to_string_lossy().into_owned())
        .collect()
}

// A link or a file handed over by the shell comes after `--`, so nothing it carries reads as a flag.
pub fn told(args: &[String], flag: &str) -> bool {
    args.iter()
        .skip(1)
        .take_while(|one| *one != "--")
        .any(|one| one == flag)
}

pub fn unreaching(args: &[String]) -> bool {
    matches!(args, [_, one] if one == UNREACH)
}

/// The plugin relaunches with the arguments it started with, which would hide the window from whoever pressed the button.
pub fn came_back(route: crate::update::Route, found: Option<&str>, here: &str) -> bool {
    crate::update::self_installs(route) && found == Some(here)
}

/// Kept current as the window comes and goes, since Windows only reads it when it closes this copy to replace a file.
pub fn returns(seen: bool) {
    #[cfg(windows)]
    if let Err(why) = there::returns(seen) {
        witness::warn(
            channel::WINDOW,
            "the machine was not told how to reopen Tisty after an update",
            &[("why", Fact::Why(why.to_string()))],
        );
    }
    #[cfg(not(windows))]
    let _ = seen;
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Waking {
    pub offered: bool,
    pub wakes: bool,
    pub theirs: bool,
}

impl Waking {
    pub(crate) fn none() -> Self {
        Self {
            offered: false,
            wakes: false,
            theirs: false,
        }
    }
}

// A dev copy only opens beside its dev server and a sandbox leaves only itself, so neither takes the machine's startup.
fn stays_off_the_machine(dev: bool, sandbox: Option<&str>) -> bool {
    dev || sandbox.is_some()
}

pub(crate) fn off_the_machine() -> bool {
    stays_off_the_machine(tauri::is_dev(), tisty_core::paths::profile().as_deref())
}

#[cfg(target_os = "macos")]
pub(crate) fn bundle_of(exe: &std::path::Path) -> Option<std::path::PathBuf> {
    exe.ancestors()
        .find(|at| at.extension().is_some_and(|kind| kind == "app"))
        .map(std::path::Path::to_path_buf)
}

pub fn waking() -> Waking {
    if off_the_machine() {
        return Waking::none();
    }
    Current.waking()
}

pub fn wake(wanted: bool) -> std::io::Result<Waking> {
    if off_the_machine() {
        return Ok(Waking::none());
    }
    Current.wake(wanted).inspect_err(|why| {
        witness::error(
            channel::WINDOW,
            "the machine was not told whether to open Tisty",
            &[("why", Fact::Why(why.to_string()))],
        );
    })?;
    Ok(Current.waking())
}

#[cfg(windows)]
mod there {
    use super::HUSHED;

    fn back_with(seen: bool) -> &'static str {
        if seen { "" } else { HUSHED }
    }

    pub fn returns(seen: bool) -> std::io::Result<()> {
        crate::desktop::reopened_with(back_with(seen))
            .map_err(|why| std::io::Error::other(why.message()))
    }
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::bundle_of;
    use std::path::{Path, PathBuf};

    #[test]
    fn the_bundle_is_the_folder_the_binary_sits_inside() {
        assert_eq!(
            bundle_of(Path::new("/Applications/Tisty.app/Contents/MacOS/Tisty")),
            Some(PathBuf::from("/Applications/Tisty.app"))
        );
    }

    #[test]
    fn a_binary_that_lives_in_no_bundle_offers_nothing() {
        assert!(bundle_of(Path::new("/Users/someone/code/target/debug/tisty-gui")).is_none());
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::HUSHED;
    use crate::desktop::reopens_with;

    #[test]
    fn windows_is_told_how_to_reopen_a_copy_and_for_nothing_but_being_replaced() {
        const ONLY_TO_BE_REPLACED: u32 = 1 | 2 | 8;

        super::returns(false);
        assert_eq!(reopens_with(), (HUSHED.to_string(), ONLY_TO_BE_REPLACED));

        super::returns(true);
        assert_eq!(reopens_with(), (String::new(), ONLY_TO_BE_REPLACED));
    }
}

#[cfg(test)]
#[path = "waking_test.rs"]
mod flags;
