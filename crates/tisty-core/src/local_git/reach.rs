use std::ffi::OsStr;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use tisty_platform::{Current, Facts};

use super::run::WAITED_AT_MOST;

const PROGRAM: &str = "git";
const SHIM: &str = "/usr/bin/git";
const SELECTOR: &str = "/usr/bin/xcode-select";
const EXECVP_PATH: &str = "/usr/bin:/bin";

static STARTABLE: AtomicBool = AtomicBool::new(false);

/// Never the macOS shim without developer tools: it opens Apple's installer instead of running git.
pub fn startable() -> bool {
    if STARTABLE.load(Ordering::Relaxed) {
        return true;
    }
    let here = Current::NAME != "macOS"
        || judged(std::env::var_os("PATH").as_deref(), Path::new(SHIM), || {
            has_tools(selected().as_deref())
        });
    if here {
        STARTABLE.store(true, Ordering::Relaxed);
    }
    here
}

pub(crate) fn judged(path: Option<&OsStr>, shim: &Path, tools: impl FnOnce() -> bool) -> bool {
    let path = path.unwrap_or(OsStr::new(EXECVP_PATH));
    match first_on(path, PROGRAM) {
        None => false,
        Some(at) => !is_shim(&at, shim) || tools(),
    }
}

pub fn missing() -> bool {
    !startable() || absent(PROGRAM)
}

fn absent(program: &str) -> bool {
    let mut command = Command::new(program);
    command
        .arg("--version")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    tisty_platform::Processes::windowless(&tisty_platform::Current, &mut command);
    match command.spawn() {
        Ok(mut child) => {
            let _ = child.kill();
            let _ = child.wait();
            false
        }
        Err(failed) => failed.kind() == ErrorKind::NotFound,
    }
}

pub(crate) fn first_on(path: &OsStr, name: &str) -> Option<PathBuf> {
    std::env::split_paths(path)
        .filter(|dir| dir.is_absolute())
        .map(|dir| dir.join(name))
        .find(|at| at.is_file())
}

pub(crate) fn is_shim(at: &Path, shim: &Path) -> bool {
    let real = |one: &Path| std::fs::canonicalize(one).unwrap_or_else(|_| one.to_path_buf());
    real(at) == real(shim)
}

fn selected() -> Option<String> {
    let mut child = Command::new(SELECTOR)
        .arg("-p")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let started = Instant::now();
    while child.try_wait().ok()?.is_none() {
        if started.elapsed() >= WAITED_AT_MOST {
            let _ = child.kill();
            let _ = child.wait();
            return None;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let said = child.wait_with_output().ok()?;
    said.status
        .success()
        .then(|| String::from_utf8_lossy(&said.stdout).trim().to_string())
}

pub(crate) fn has_tools(selected: Option<&str>) -> bool {
    selected.filter(|dir| !dir.is_empty()).is_some_and(|dir| {
        Path::new(dir)
            .join("usr")
            .join("bin")
            .join(PROGRAM)
            .is_file()
    })
}

#[cfg(test)]
#[path = "reach_test.rs"]
mod tests;
