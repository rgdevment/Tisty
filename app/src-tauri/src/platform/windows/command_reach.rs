use std::path::{Path, PathBuf};
use std::sync::Mutex;

use semver::Version;
use tisty_core::witness::{self, Fact, channel};

use crate::command::CLI;
use crate::platform::plain::pathing::{
    Due, HERE, SEPARATOR, alike, developer, due, expanded, first_older, within, without,
};
use crate::platform::{CommandReach, Current};

impl CommandReach for Current {
    const CLI: &'static str = "tisty.exe";

    fn keep(&self, paths: tisty_core::Paths) {
        keep(&paths);
    }

    fn out_of_reach(&self) -> std::io::Result<bool> {
        out_of_reach()
    }

    // The alias's own path does not move with the Store's updates and needs no PATH to be found.
    fn aliased(&self) -> Option<PathBuf> {
        let at = aliases()?.join(CLI);
        at.exists().then_some(at)
    }

    fn settled(&self, at: &Path) -> PathBuf {
        at.to_path_buf()
    }

    fn resource(&self, exe: &Path, name: &str) -> PathBuf {
        let folder = exe.parent().unwrap_or(exe);
        folder.join(name)
    }
}

fn aliases() -> Option<PathBuf> {
    let local = std::env::var_os("LOCALAPPDATA")?;
    Some(Path::new(&local).join("Microsoft").join("WindowsApps"))
}

const WHERE: &str = "Environment";

fn user_path() -> Option<String> {
    read_from(WHERE)
}

fn read_from(at: &str) -> Option<String> {
    use winreg::enums::HKEY_CURRENT_USER;
    let key = winreg::RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey(at)
        .ok()?;
    key.get_value::<String, _>("Path").ok()
}

fn set_user_path(value: &str) -> std::io::Result<()> {
    write_to(WHERE, value)
}

fn write_to(at: &str, value: &str) -> std::io::Result<()> {
    use winreg::enums::{HKEY_CURRENT_USER, KEY_WRITE, REG_EXPAND_SZ};
    let key = winreg::RegKey::predef(HKEY_CURRENT_USER).open_subkey_with_flags(at, KEY_WRITE)?;
    let held = winreg::RegValue {
        bytes: value
            .encode_utf16()
            .chain(std::iter::once(0))
            .flat_map(u16::to_le_bytes)
            .collect::<Vec<u8>>()
            .into(),
        vtype: REG_EXPAND_SZ,
    };
    key.set_raw_value("Path", &held)?;
    Ok(())
}

fn out_of_reach() -> std::io::Result<bool> {
    leaving();
    let Some(folder) = crate::command::beside() else {
        return Ok(false);
    };
    let path = user_path().unwrap_or_default();
    match crate::platform::plain::pathing::without(
        &path,
        &folder.display().to_string(),
        &crate::platform::plain::pathing::expanded,
    ) {
        Some(next) => {
            set_user_path(&next)?;
            announce();
            Ok(true)
        }
        None => Ok(false),
    }
}

// Leaving does not wait for a `keep` already under way, so that one checks this after it writes.
static LEAVING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn leaving() {
    LEAVING.store(true, std::sync::atomic::Ordering::SeqCst);
}

fn left() -> bool {
    LEAVING.load(std::sync::atomic::Ordering::SeqCst)
}

// A start and a quick turn of the voice would otherwise race, and the older choice could write last.
static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

fn keep(paths: &tisty_core::Paths) {
    let _turn = ONE_AT_A_TIME
        .lock()
        .unwrap_or_else(|held| held.into_inner());
    // A sandbox profile, or the Store copy whose registry writes Windows keeps in its own container.
    if left()
        || developer()
        || tisty_core::paths::profile().is_some()
        || windows::ApplicationModel::Package::Current().is_ok()
    {
        return;
    }
    let Some(folder) = crate::command::beside() else {
        return;
    };
    // Read now, not when the thread was asked for, so the last choice is the one written.
    let voice = tisty_core::Config::load(&paths.config_file())
        .ok()
        .flatten()
        .is_some_and(|config| config.agent_id.is_some());
    // An unreadable PATH is left alone rather than taken for an empty one.
    let Some(path) = user_path() else {
        return;
    };
    let dir = folder.display().to_string();
    let here = Version::parse(HERE).ok();
    let store = voice.then(store).flatten();
    let others = match voice {
        true => copies_on(&path, &dir, store.as_ref()),
        false => Vec::new(),
    };
    let newest_other = others.iter().map(|(_, it)| it).chain(&store).max();
    let changed = match due(voice, here.as_ref(), newest_other) {
        Due::Out => without(&path, &dir, &expanded)
            .map(|next| (next, "the PATH no longer reaches this copy")),
        Due::In => {
            let ahead = here.as_ref().and_then(|here| first_older(&others, here));
            within(&path, &dir, ahead, &expanded)
                .map(|next| (next, "the PATH now reaches the copy assistants should call"))
        }
    };
    let Some((next, said)) = changed else { return };
    match set_user_path(&next) {
        Ok(()) if left() => {
            let _ = crate::command::out_of_reach();
        }
        Ok(()) => {
            announce();
            witness::note(channel::TERMINAL, said, &[("at", Fact::Path(folder))]);
        }
        Err(why) => witness::warn(
            channel::TERMINAL,
            "the PATH could not be brought in line",
            &[("why", Fact::Why(why.to_string()))],
        ),
    }
}

fn store() -> Option<Version> {
    let shelf = windows::Management::Deployment::PackageManager::new().ok()?;
    let this_user = windows::core::HSTRING::new();
    let family = windows::core::HSTRING::from(tisty_core::paths::STORE_PACKAGE);
    shelf
        .FindPackagesByUserSecurityIdPackageFamilyName(&this_user, &family)
        .ok()?
        .into_iter()
        .filter_map(|one| {
            let v = one.Id().ok()?.Version().ok()?;
            Some(Version::new(v.Major.into(), v.Minor.into(), v.Build.into()))
        })
        .max()
}

/// The other copies on the PATH, in its order: the Store's alias folder and every installed copy.
fn copies_on(path: &str, dir: &str, store: Option<&Version>) -> Vec<(String, Version)> {
    let alias = aliases().map(|at| at.display().to_string());
    path.split(SEPARATOR)
        .filter(|one| !one.trim().is_empty() && !alike(one, dir, &expanded))
        .filter_map(|one| {
            let found = match alias.as_deref() {
                Some(alias) if alike(one, alias, &expanded) => store.cloned(),
                _ => installed_copy(std::path::Path::new(&expanded(one.trim()))),
            };
            found.map(|version| (one.to_string(), version))
        })
        .collect()
}

// The window beside the command is what marks a folder as a Tisty install and carries its version.
fn installed_copy(folder: &std::path::Path) -> Option<Version> {
    if !folder.join(crate::command::CLI).is_file() {
        return None;
    }
    version_of(&folder.join("tisty-gui.exe"))
}

#[allow(unsafe_code)]
fn version_of(exe: &std::path::Path) -> Option<Version> {
    use windows::Win32::Storage::FileSystem::{
        GetFileVersionInfoSizeW, GetFileVersionInfoW, VS_FIXEDFILEINFO, VerQueryValueW,
    };
    let name = windows::core::HSTRING::from(exe.as_os_str());
    let mut fixed: *mut core::ffi::c_void = std::ptr::null_mut();
    let mut length = 0u32;
    unsafe {
        let size = GetFileVersionInfoSizeW(&name, None);
        if size == 0 {
            return None;
        }
        let mut block = vec![0u8; size as usize];
        GetFileVersionInfoW(&name, None, size, block.as_mut_ptr().cast()).ok()?;
        let found = VerQueryValueW(
            block.as_ptr().cast(),
            windows::core::w!("\\"),
            &mut fixed,
            &mut length,
        );
        if !found.as_bool() || fixed.is_null() || (length as usize) < size_of::<VS_FIXEDFILEINFO>()
        {
            return None;
        }
        let fixed = std::ptr::read_unaligned(fixed as *const VS_FIXEDFILEINFO);
        Some(Version::new(
            (fixed.dwFileVersionMS >> 16).into(),
            (fixed.dwFileVersionMS & 0xffff).into(),
            (fixed.dwFileVersionLS >> 16).into(),
        ))
    }
}

/// Without this only programs started after the next sign-in would see the change.
#[allow(unsafe_code)]
fn announce() {
    use windows::Win32::Foundation::{LPARAM, WPARAM};
    use windows::Win32::UI::WindowsAndMessaging::{
        HWND_BROADCAST, SMTO_ABORTIFHUNG, SendMessageTimeoutW, WM_SETTINGCHANGE,
    };
    let what: Vec<u16> = "Environment\0".encode_utf16().collect();
    unsafe {
        let _ = SendMessageTimeoutW(
            HWND_BROADCAST,
            WM_SETTINGCHANGE,
            WPARAM(0),
            LPARAM(what.as_ptr() as isize),
            SMTO_ABORTIFHUNG,
            5000,
            None,
        );
    }
}

#[cfg(test)]
#[path = "command_reach_test.rs"]
mod tests;
