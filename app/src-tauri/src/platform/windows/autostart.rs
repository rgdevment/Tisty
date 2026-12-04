use std::path::Path;

use windows::ApplicationModel::{StartupTask, StartupTaskState};
use windows::core::HSTRING;
use winreg::enums::{HKEY_CURRENT_USER, KEY_WRITE};

use crate::platform::{Autostart, Current};
use crate::waking::{HUSHED, Waking};

impl Autostart for Current {
    fn waking(&self) -> Waking {
        if packaged() { tasked() } else { shelved() }
    }

    fn wake(&self, wanted: bool) -> std::io::Result<()> {
        if packaged() {
            return task(wanted);
        }
        shelve(wanted)
    }
}

const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const APPROVED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";
const NAME: &str = "Tisty";
const TASK: &str = "Tisty";

fn packaged() -> bool {
    crate::update::route().route == crate::update::Route::Store
}

fn tasked() -> Waking {
    let Some(state) = asked().and_then(|task| task.State().ok()) else {
        return Waking::none();
    };
    Waking {
        offered: true,
        wakes: state == StartupTaskState::Enabled || state == StartupTaskState::EnabledByPolicy,
        theirs: state != StartupTaskState::Disabled,
    }
}

fn task(wanted: bool) -> std::io::Result<()> {
    let Some(task) = asked() else {
        return Ok(());
    };
    if wanted {
        task.RequestEnableAsync()
            .and_then(|asking| asking.join())
            .map(|_| ())
            .map_err(sour)
    } else {
        task.Disable().map_err(sour)
    }
}

fn asked() -> Option<StartupTask> {
    StartupTask::GetAsync(&HSTRING::from(TASK))
        .ok()?
        .join()
        .ok()
}

fn sour(why: windows::core::Error) -> std::io::Error {
    std::io::Error::other(why.message())
}

fn shelved() -> Waking {
    let Ok(exe) = std::env::current_exe() else {
        return Waking::none();
    };
    shelved_as(value().is_some_and(|one| ours(&one, &exe)), approved())
}

// An entry the Task Manager turned off stays in Run, so it only wakes while Windows approves it.
fn shelved_as(written: bool, approved: bool) -> Waking {
    Waking {
        offered: true,
        wakes: written && approved,
        theirs: written && !approved,
    }
}

fn shelve(wanted: bool) -> std::io::Result<()> {
    let exe = std::env::current_exe()?;
    let key = winreg::RegKey::predef(HKEY_CURRENT_USER).open_subkey_with_flags(RUN, KEY_WRITE)?;
    if wanted {
        return key.set_value(NAME, &format!("\"{}\" {HUSHED}", exe.display()));
    }
    match key.delete_value(NAME) {
        Err(why) if why.kind() == std::io::ErrorKind::NotFound => Ok(()),
        other => other,
    }
}

fn value() -> Option<String> {
    winreg::RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey(RUN)
        .ok()?
        .get_value::<String, _>(NAME)
        .ok()
}

fn approved() -> bool {
    let read = winreg::RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey(APPROVED)
        .ok()
        .and_then(|key| key.get_raw_value(NAME).ok());
    read.is_none_or(|held| approves(&held.bytes))
}

fn approves(bytes: &[u8]) -> bool {
    !matches!(bytes.first(), Some(2 | 3))
}

fn ours(value: &str, exe: &Path) -> bool {
    let said = value.trim();
    let named = exe.display().to_string();
    if let Some(rest) = said.strip_prefix('"') {
        let quoted = rest.split('"').next().unwrap_or_default();
        return !quoted.is_empty() && quoted.eq_ignore_ascii_case(&named);
    }
    if said.eq_ignore_ascii_case(&named) {
        return true;
    }
    let first = said.split_whitespace().next().unwrap_or_default();
    !first.is_empty() && first.eq_ignore_ascii_case(&named)
}

#[cfg(test)]
#[path = "autostart_test.rs"]
mod tests;
