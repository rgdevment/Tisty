use std::path::PathBuf;

use crate::{Current, Facts};

/// What program a hook runs with. `None` becomes "no interpreter", with the message the person already sees.
pub trait Interpreters {
    const POWERSHELL_ARGS: &'static [&'static str] = &[];

    fn powershell(&self) -> Option<PathBuf> {
        on_path("pwsh")
    }

    fn bash(&self) -> Option<PathBuf> {
        on_path("bash")
    }

    fn python(&self) -> Option<(PathBuf, Vec<String>)> {
        on_path("python3").map(|at| (at, Vec::new()))
    }

    fn wsl(&self) -> Option<PathBuf> {
        None
    }
}

pub fn on_path(program: &str) -> Option<PathBuf> {
    let file = format!("{program}{}", Current::EXE_SUFFIX);
    std::env::split_paths(&std::env::var_os("PATH")?)
        .filter(|dir| dir.is_absolute())
        .map(|dir| dir.join(&file))
        .find(|at| at.is_file())
}
