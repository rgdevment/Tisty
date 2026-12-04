use std::os::windows::process::CommandExt;
use std::process::{Child, Command, Stdio};

use super::{NO_WINDOW, System, system32};
use crate::Processes;

impl Processes for System {
    fn alone(&self, command: &mut Command) {
        self.windowless(command);
    }

    fn windowless(&self, command: &mut Command) {
        command.creation_flags(NO_WINDOW);
    }

    fn felled(&self, child: &mut Child) {
        if let Ok(system) = system32() {
            let _ = Command::new(system.join("taskkill.exe"))
                .args(["/T", "/F", "/PID", &child.id().to_string()])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
        }
        let _ = child.kill();
    }
}

#[cfg(test)]
#[path = "processes_test.rs"]
mod tests;
