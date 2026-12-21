use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Child, Command, Stdio};

use crate::{Current, Interpreters, Processes};

impl Processes for Current {
    fn alone(&self, command: &mut Command) {
        command.process_group(0);
    }

    fn felled(&self, child: &mut Child) {
        self.left_behind(child.id());
        let _ = child.kill();
    }

    // The shell's own kill, as POSIX writes it, reads `-- -pgid` as the whole group on Linux and macOS alike.
    fn left_behind(&self, led_by: u32) {
        let _ = Command::new("/bin/sh")
            .args(["-c", "kill -s KILL -- \"-$1\"", "sh", &led_by.to_string()])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }

    fn runnable(&self, at: &Path) -> bool {
        std::fs::metadata(at)
            .is_ok_and(|one| one.is_file() && one.permissions().mode() & 0o111 != 0)
    }

    fn parent_id(&self) -> Option<u32> {
        Some(std::os::unix::process::parent_id())
    }

    fn parent_name(&self) -> Option<String> {
        let parent = std::os::unix::process::parent_id().to_string();
        let said = ["/bin/ps", "/usr/bin/ps"].iter().find_map(|ps| {
            Command::new(ps)
                .args(["-o", "comm=", "-p", &parent])
                .stdin(Stdio::null())
                .stderr(Stdio::null())
                .output()
                .ok()
        })?;
        let comm = String::from_utf8_lossy(&said.stdout).trim().to_string();
        Path::new(&comm)
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
    }
}

impl Interpreters for Current {}
