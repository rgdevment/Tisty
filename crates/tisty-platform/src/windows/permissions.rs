use std::fs::File;
use std::io;
use std::os::windows::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use super::System;
use crate::Permissions;

const HIDDEN: u32 = 0x2;
const NO_WINDOW: u32 = 0x0800_0000;
// A backup that runs as a service copies the store only while the system account keeps its way in.
const SYSTEM_ACCOUNT: &str = "*S-1-5-18:(OI)(CI)F";
// Written once every file under the home was walked, so a walk cut short is walked again.
const WALKED: &str = ".kept";

impl Permissions for System {
    fn ours_alone(&self, _at: &Path) -> io::Result<()> {
        Ok(())
    }

    // Through icacls rather than the security API, which would need the unsafe code the workspace forbids.
    fn key_alone(&self, at: &Path) -> io::Result<()> {
        kept_for(at, &[])
    }

    fn tucked(&self, home: &Path) -> io::Result<()> {
        let system = system32()?;
        let said = quiet(&system, "icacls.exe")
            .arg(home)
            .stdout(Stdio::piped())
            .output()?;
        let walked = home.join(WALKED);
        let inherits =
            !said.status.success() || String::from_utf8_lossy(&said.stdout).contains("(I)");
        if inherits || !walked.exists() {
            kept_for(home, &[SYSTEM_ACCOUNT])?;
            std::fs::write(&walked, b"")?;
        }
        if std::fs::metadata(home)?.file_attributes() & HIDDEN != 0 {
            return Ok(());
        }
        let done = quiet(&system, "attrib.exe").arg("+h").arg(home).status()?;
        match done.success() {
            true => Ok(()),
            false => Err(io::Error::other(format!("attrib.exe ended with {done}"))),
        }
    }

    fn made_private(&self, at: &Path) -> io::Result<File> {
        File::create_new(at)
    }
}

fn kept_for(at: &Path, also: &[&str]) -> io::Result<()> {
    let system = system32()?;
    let mine = format!("*{}:(OI)(CI)F", account_sid()?);
    let granted: Vec<&str> = ["/grant:r", mine.as_str()]
        .into_iter()
        .chain(also.iter().copied())
        .collect();
    ran(&system, "icacls.exe", at, &granted)?;
    ran(&system, "icacls.exe", at, &["/inheritance:r"])
}

// The account the process runs as, never the name the environment claims.
fn account_sid() -> io::Result<String> {
    use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, UpdateKind};
    let me = Pid::from_u32(std::process::id());
    let mut system = sysinfo::System::new().map_err(io::Error::other)?;
    system.refresh_processes_specifics(
        ProcessesToUpdate::Some(&[me]),
        false,
        ProcessRefreshKind::nothing().with_user(UpdateKind::Always),
    );
    system
        .process(me)
        .and_then(|one| one.user_id())
        .map(|uid| uid.to_string())
        .filter(|sid| sid.starts_with("S-1-") && sid.len() > 4)
        .ok_or_else(|| io::Error::other("this account's SID could not be read"))
}

fn ran(system: &Path, tool: &str, at: &Path, args: &[&str]) -> io::Result<()> {
    let done = quiet(system, tool).arg(at).args(args).status()?;
    match done.success() {
        true => Ok(()),
        false => Err(io::Error::other(format!("{tool} ended with {done}"))),
    }
}

fn quiet(system: &Path, tool: &str) -> Command {
    use std::os::windows::process::CommandExt;
    let mut command = Command::new(system.join(tool));
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(NO_WINDOW);
    command
}

fn system32() -> io::Result<PathBuf> {
    std::env::var_os("SystemRoot")
        .filter(|root| !root.is_empty())
        .map(PathBuf::from)
        .filter(|root| root.is_absolute())
        .map(|root| root.join("System32"))
        .ok_or_else(|| io::Error::other("the system folder could not be found"))
}

#[cfg(test)]
#[path = "permissions_test.rs"]
mod tests;
