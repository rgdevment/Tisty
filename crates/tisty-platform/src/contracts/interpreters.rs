use std::path::PathBuf;

/// What program a hook runs with. `None` becomes "no interpreter", with the message the person already sees.
pub trait Interpreters {
    const POWERSHELL_ARGS: &'static [&'static str];
    fn powershell(&self) -> Option<PathBuf>;
    fn bash(&self) -> Option<PathBuf>;
    fn python(&self) -> Option<(PathBuf, Vec<String>)>;
    fn wsl(&self) -> Option<PathBuf>;
}
