use std::ffi::OsStr;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::OnceLock;
use std::time::Instant;

use tisty_platform::{Current, Facts};

use super::run::WAITED_AT_MOST;

const NAME: &str = "git";
const SHIM: &str = "/usr/bin/git";
const SELECTOR: &str = "/usr/bin/xcode-select";
// Windows splits on `;` and finds no absolute folder in it, so there it gives no git.
const EXECVP_PATH: &str = "/usr/bin:/bin";

static FOUND: OnceLock<PathBuf> = OnceLock::new();

/// Git by its absolute path, so a relative PATH entry never lets a repo's own `git` run in its place.
/// Never the macOS shim without developer tools: it opens Apple's installer instead of running git.
pub fn git() -> Option<PathBuf> {
    if let Some(at) = FOUND.get() {
        return Some(at.clone());
    }
    let at = located(
        std::env::var_os("PATH").as_deref(),
        Path::new(SHIM),
        Current::NAME == "macOS",
        || has_tools(selected().as_deref()),
    )?;
    Some(FOUND.get_or_init(|| at).clone())
}

pub fn startable() -> bool {
    git().is_some()
}

pub(crate) fn located(
    path: Option<&OsStr>,
    shim: &Path,
    mac: bool,
    tools: impl FnOnce() -> bool,
) -> Option<PathBuf> {
    let at = first_on(path.unwrap_or(OsStr::new(EXECVP_PATH)), &program())?;
    (!mac || !is_shim(&at, shim) || tools()).then_some(at)
}

fn program() -> String {
    format!("{NAME}{}", Current::EXE_SUFFIX)
}

pub fn missing() -> bool {
    git().is_none_or(|at| absent(&at))
}

fn absent(program: &Path) -> bool {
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
        .find(|at| tisty_platform::Processes::runnable(&Current, at))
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
    selected
        .filter(|dir| !dir.is_empty())
        .is_some_and(|dir| Path::new(dir).join("usr").join("bin").join(NAME).is_file())
}

#[cfg(test)]
#[path = "reach_test.rs"]
mod tests;
