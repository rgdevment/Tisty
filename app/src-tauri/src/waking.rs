use tisty_core::witness::{self, Fact, channel};

use crate::platform::{Autostart, Current, Updates};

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
    if let Err(why) = Current.returns(seen) {
        witness::warn(
            channel::WINDOW,
            "the machine was not told how to reopen Tisty after an update",
            &[("why", Fact::Why(why.to_string()))],
        );
    }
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

#[cfg(test)]
#[path = "waking_test.rs"]
mod flags;
