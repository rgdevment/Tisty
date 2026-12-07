use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Child, Command, Stdio};

use crate::{Current, Interpreters, Processes};

impl Processes for Current {
    fn alone(&self, command: &mut Command) {
        command.process_group(0);
    }

    // The shell's own kill, as POSIX writes it, reads `-- -pgid` as the whole group on Linux and macOS alike.
    fn felled(&self, child: &mut Child) {
        let _ = Command::new("/bin/sh")
            .args([
                "-c",
                "kill -s KILL -- \"-$1\"",
                "sh",
                &child.id().to_string(),
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
        let _ = child.kill();
    }

    fn runnable(&self, at: &Path) -> bool {
        std::fs::metadata(at)
            .is_ok_and(|one| one.is_file() && one.permissions().mode() & 0o111 != 0)
    }
}

impl Interpreters for Current {}
