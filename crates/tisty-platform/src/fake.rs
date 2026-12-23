//! The double: it keeps what it was asked and answers what the test told it, and passes the same checks as every system.

use std::collections::HashMap;
use std::fs::{File, Metadata, OpenOptions};
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::sync::Mutex;

use crate::{
    CloudFolders, Facts, FileIdentity, Folders, Identity, Interpreters, Permissions, Placeholders,
    Processes, Roots,
};

/// What the double answers; every field is the test's to set.
#[derive(Debug, Clone, Default)]
pub struct Said {
    pub computer_name: Option<String>,
    pub user_name: Option<String>,
    pub machine_id: Option<String>,
    pub language: Option<String>,
    pub languages: Vec<String>,
    pub os_version: String,
    pub home: Option<PathBuf>,
    pub defaults: Option<Roots>,
    pub shared_home: Option<PathBuf>,
    pub legacy_home: Option<PathBuf>,
    pub store_home: Option<PathBuf>,
    pub from_the_store: bool,
    pub twins: HashMap<PathBuf, u64>,
    pub clouds: Vec<(&'static str, &'static str)>,
    pub found: HashMap<String, PathBuf>,
    pub away: Vec<PathBuf>,
    pub held_away: Vec<PathBuf>,
    pub fetched: bool,
    pub powershell: Option<PathBuf>,
    pub bash: Option<PathBuf>,
    pub python: Option<(PathBuf, Vec<String>)>,
    pub wsl: Option<PathBuf>,
}

#[derive(Debug, Default)]
pub struct System {
    pub said: Said,
    asked: Mutex<Vec<String>>,
}

impl System {
    pub fn saying(said: Said) -> Self {
        Self {
            said,
            asked: Mutex::default(),
        }
    }

    /// What it was asked, in order, as `contract.method` and what it was given.
    pub fn asked(&self) -> Vec<String> {
        self.asked
            .lock()
            .map(|asked| asked.clone())
            .unwrap_or_default()
    }

    fn ask(&self, what: impl Into<String>) {
        if let Ok(mut asked) = self.asked.lock() {
            asked.push(what.into());
        }
    }
}

impl Facts for System {
    const NAME: &'static str = "Fake";
    const EXE_SUFFIX: &'static str = "";
    const HOME_VAR: &'static str = "HOME";
    const PATHS_FOLD_CASE: bool = false;
    const NAMES_FOLD_CASE: bool = false;
    const LOCKS_OPEN_FILES: bool = false;
    const KEEPS_FILE_MODES: bool = false;
    const BACKSLASH_PATHS: bool = false;
    const HOME_SET_APART: &'static [&'static str] = &[];
}

impl Identity for System {
    fn computer_name(&self) -> Option<String> {
        self.ask("identity.computer_name");
        self.said.computer_name.clone()
    }

    fn user_name(&self) -> Option<String> {
        self.ask("identity.user_name");
        self.said.user_name.clone()
    }

    fn machine_id(&self) -> Option<String> {
        self.ask("identity.machine_id");
        self.said.machine_id.clone()
    }

    fn language(&self) -> Option<String> {
        self.ask("identity.language");
        self.said.language.clone()
    }

    fn languages(&self) -> Vec<String> {
        self.ask("identity.languages");
        self.said.languages.clone()
    }

    fn os_version(&self) -> String {
        self.ask("identity.os_version");
        match self.said.os_version.is_empty() {
            true => Self::NAME.to_string(),
            false => self.said.os_version.clone(),
        }
    }
}

impl Folders for System {
    fn home(&self) -> Option<PathBuf> {
        self.ask("folders.home");
        self.said.home.clone()
    }

    fn defaults(&self) -> Option<Roots> {
        self.ask("folders.defaults");
        self.said.defaults.clone()
    }

    fn shared_home(&self) -> Option<PathBuf> {
        self.ask("folders.shared_home");
        self.said.shared_home.clone()
    }

    fn legacy_home(&self) -> Option<PathBuf> {
        self.ask("folders.legacy_home");
        self.said.legacy_home.clone()
    }

    fn store_home(&self, local: &Path) -> Option<PathBuf> {
        self.ask(format!("folders.store_home {}", local.display()));
        self.said.store_home.clone()
    }

    fn window_homes(&self, id: &str) -> Vec<PathBuf> {
        self.ask(format!("folders.window_homes {id}"));
        self.said.home.iter().map(|home| home.join(id)).collect()
    }

    fn from_the_store(&self, running: &Path) -> bool {
        self.ask(format!("folders.from_the_store {}", running.display()));
        self.said.from_the_store
    }
}

impl Permissions for System {
    fn ours_alone(&self, at: &Path) -> io::Result<()> {
        self.ask(format!("permissions.ours_alone {}", at.display()));
        Ok(())
    }

    fn key_alone(&self, at: &Path) -> io::Result<()> {
        self.ask(format!("permissions.key_alone {}", at.display()));
        Ok(())
    }

    fn tucked(&self, home: &Path) -> io::Result<()> {
        self.ask(format!("permissions.tucked {}", home.display()));
        Ok(())
    }

    fn made_private(&self, at: &Path) -> io::Result<File> {
        self.ask(format!("permissions.made_private {}", at.display()));
        OpenOptions::new().write(true).create_new(true).open(at)
    }
}

impl FileIdentity for System {
    type Twin = u64;

    fn told_apart(&self, at: &Path) -> Option<String> {
        self.ask(format!("file_identity.told_apart {}", at.display()));
        self.said.twins.get(at).map(|twin| format!("0:{twin:x}"))
    }

    fn twin(&self, _told: &Metadata, at: &Path) -> io::Result<u64> {
        self.ask(format!("file_identity.twin {}", at.display()));
        self.said
            .twins
            .get(at)
            .copied()
            .ok_or_else(|| io::Error::from(io::ErrorKind::NotFound))
    }
}

impl CloudFolders for System {
    fn ordered(&self) -> Vec<(&'static str, &'static str)> {
        self.ask("clouds.ordered");
        self.said.clouds.clone()
    }

    fn found(&self, key: &str, home: &Path) -> Option<PathBuf> {
        self.ask(format!("clouds.found {key} {}", home.display()));
        self.said.found.get(key).cloned()
    }

    fn away(&self, at: &Path) -> bool {
        self.ask(format!("clouds.away {}", at.display()));
        self.said.away.iter().any(|one| at.starts_with(one))
    }
}

impl Placeholders for System {
    const FETCHES: bool = false;

    fn held_away(&self, at: &Path) -> bool {
        self.ask(format!("placeholders.held_away {}", at.display()));
        self.said.held_away.iter().any(|one| one == at)
    }

    fn fetched(&self, at: &Path) -> bool {
        self.ask(format!("placeholders.fetched {}", at.display()));
        self.said.fetched
    }
}

impl Processes for System {
    fn alone(&self, _command: &mut Command) {
        self.ask("processes.alone");
    }

    fn windowless(&self, _command: &mut Command) {
        self.ask("processes.windowless");
    }

    fn felled(&self, child: &mut Child) {
        self.ask("processes.felled");
        let _ = child.kill();
    }
}

impl Interpreters for System {
    const POWERSHELL_ARGS: &'static [&'static str] = &[];

    fn powershell(&self) -> Option<PathBuf> {
        self.ask("interpreters.powershell");
        self.said.powershell.clone()
    }

    fn bash(&self) -> Option<PathBuf> {
        self.ask("interpreters.bash");
        self.said.bash.clone()
    }

    fn python(&self) -> Option<(PathBuf, Vec<String>)> {
        self.ask("interpreters.python");
        self.said.python.clone()
    }

    fn wsl(&self) -> Option<PathBuf> {
        self.ask("interpreters.wsl");
        self.said.wsl.clone()
    }
}

#[cfg(test)]
#[path = "fake_test.rs"]
mod tests;
