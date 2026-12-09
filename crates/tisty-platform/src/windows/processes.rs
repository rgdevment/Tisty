use std::os::windows::process::CommandExt;
use std::process::{Child, Command, Stdio};

use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate};

use super::{NO_WINDOW, System, system32};
use crate::Processes;

const CONSOLE_HOST: &str = "conhost.exe";

impl Processes for System {
    fn alone(&self, command: &mut Command) {
        self.windowless(command);
    }

    fn windowless(&self, command: &mut Command) {
        command.creation_flags(NO_WINDOW);
    }

    // Each process alive holds the caller's pipe: the child ends in place, and `taskkill` starts only for what it left.
    fn felled(&self, child: &mut Child) {
        let root = child.id();
        let before = snapshot();
        let _ = child.kill();
        let mut after = snapshot();
        after.extend(before.into_iter().filter(|one| one.pid == root));
        let left = left_among(root, &after);
        if left.is_empty() {
            return;
        }
        if let Ok(system) = system32() {
            let mut taskkill = Command::new(system.join("taskkill.exe"));
            taskkill.args(["/T", "/F"]);
            for pid in &left {
                taskkill.args(["/PID", &pid.to_string()]);
            }
            let _ = taskkill
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .creation_flags(NO_WINDOW)
                .status();
        }
    }

    fn parent_id(&self) -> Option<u32> {
        let mut system = sysinfo::System::new().ok()?;
        let me = Pid::from_u32(std::process::id());
        let only = ProcessRefreshKind::nothing();
        system.refresh_processes_specifics(ProcessesToUpdate::Some(&[me]), false, only);
        Some(system.process(me)?.parent()?.as_u32())
    }

    fn parent_name(&self) -> Option<String> {
        let mut system = sysinfo::System::new().ok()?;
        let me = Pid::from_u32(std::process::id());
        let only = ProcessRefreshKind::nothing();
        system.refresh_processes_specifics(ProcessesToUpdate::Some(&[me]), false, only);
        let parent = system.process(me)?.parent()?;
        system.refresh_processes_specifics(ProcessesToUpdate::Some(&[parent]), false, only);
        Some(
            system
                .process(parent)?
                .name()
                .to_string_lossy()
                .into_owned(),
        )
    }
}

struct Seen {
    pid: u32,
    parent: Option<u32>,
    started: u64,
    console_host: bool,
}

fn snapshot() -> Vec<Seen> {
    let Ok(mut system) = sysinfo::System::new() else {
        return Vec::new();
    };
    system.refresh_processes_specifics(
        ProcessesToUpdate::All,
        false,
        ProcessRefreshKind::nothing(),
    );
    system
        .processes()
        .iter()
        .map(|(pid, one)| Seen {
            pid: pid.as_u32(),
            parent: one.parent().map(Pid::as_u32),
            started: one.start_time(),
            console_host: one.name().eq_ignore_ascii_case(CONSOLE_HOST),
        })
        .collect()
}

fn left_among(root: u32, all: &[Seen]) -> Vec<u32> {
    let Some(first) = all.iter().find(|one| one.pid == root) else {
        return Vec::new();
    };
    let mut found = vec![first];
    let mut at = 0;
    while let Some(parent) = found.get(at).copied() {
        for one in all {
            let reused_pid = one.started > 0 && one.started < parent.started;
            if one.parent == Some(parent.pid)
                && !reused_pid
                && !found.iter().any(|seen| seen.pid == one.pid)
            {
                found.push(one);
            }
        }
        at += 1;
    }
    found
        .into_iter()
        .skip(1)
        .filter(|one| !one.console_host)
        .map(|one| one.pid)
        .collect()
}

#[cfg(test)]
#[path = "processes_test.rs"]
mod tests;
