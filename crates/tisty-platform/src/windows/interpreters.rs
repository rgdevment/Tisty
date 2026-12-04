use std::path::PathBuf;

use super::{System, system32};
use crate::Interpreters;
use crate::contracts::interpreters::on_path;

impl Interpreters for System {
    const POWERSHELL_ARGS: &'static [&'static str] = &["-ExecutionPolicy", "Bypass"];

    fn powershell(&self) -> Option<PathBuf> {
        let at = system32()
            .ok()?
            .join("WindowsPowerShell/v1.0/powershell.exe");
        at.is_file().then_some(at)
    }

    // WSL's bash.exe in System32 runs in another world, so on Windows only Git's own bash is taken.
    fn bash(&self) -> Option<PathBuf> {
        let beside_git = on_path("git").and_then(|git| {
            git.ancestors()
                .skip(1)
                .take(3)
                .map(|root| root.join("bin").join("bash.exe"))
                .find(|at| at.is_file())
        });
        let installed = std::env::var_os("ProgramFiles")
            .map(|at| PathBuf::from(at).join("Git").join("bin").join("bash.exe"));
        [beside_git, installed]
            .into_iter()
            .flatten()
            .find(|at| at.is_file())
    }

    fn python(&self) -> Option<(PathBuf, Vec<String>)> {
        if let Some(launcher) = on_path("py") {
            return Some((launcher, vec!["-3".to_string()]));
        }
        on_path("python")
            .filter(|at| !at.to_string_lossy().to_lowercase().contains("windowsapps"))
            .map(|at| (at, Vec::new()))
    }

    fn wsl(&self) -> Option<PathBuf> {
        let at = system32().ok()?.join("wsl.exe");
        at.is_file().then_some(at)
    }
}
