use std::path::{Path, PathBuf};

use super::System;
use crate::contracts::folders::{local_roots, project, window_homes_of_the_user};
use crate::{Folders, Roots, STORE_PACKAGE, STORE_PACKAGE_PREFIX, under_windows_apps};

impl Folders for System {
    fn defaults(&self) -> Option<Roots> {
        let dirs = project()?;
        match self.home_root() {
            Some(root) => Some(Roots {
                data: root.join("data"),
                config: root.join("config"),
                cache: root.join("cache"),
            }),
            None => Some(local_roots(&dirs)),
        }
    }

    // Every Windows install shares it, so leaving one must not take another's settings with it.
    fn shared_home(&self) -> Option<PathBuf> {
        Some(self.home()?.join(".tisty"))
    }

    fn store_home(&self, local: &Path) -> Option<PathBuf> {
        let inside = |package: PathBuf| package.join("LocalCache").join("Local").join("tisty");
        let packages = local.join("Packages");
        let exact = inside(packages.join(STORE_PACKAGE));
        if exact.is_dir() {
            return Some(exact);
        }
        std::fs::read_dir(&packages)
            .ok()?
            .filter_map(|one| one.ok())
            .filter(|one| {
                one.file_name()
                    .to_string_lossy()
                    .starts_with(STORE_PACKAGE_PREFIX)
            })
            .map(|one| inside(one.path()))
            .find(|at| at.is_dir())
    }

    fn window_homes(&self, id: &str) -> Vec<PathBuf> {
        let mut all = window_homes_of_the_user(id);
        // The Store gives the window its own copy of `AppData`, inside the package.
        if let Some(home) = self.home() {
            let package = home.join(r"AppData\Local\Packages").join(STORE_PACKAGE);
            all.extend(
                ["Local", "Roaming"].map(|one| package.join("LocalCache").join(one).join(id)),
            );
        }
        all
    }

    fn from_the_store(&self, running: &Path) -> bool {
        under_windows_apps(running)
    }
}

impl System {
    // The Store keeps `AppData` in a copy it deletes on uninstall; the profile root it leaves alone.
    fn home_root(&self) -> Option<PathBuf> {
        let new = self.shared_home()?;
        if new.exists() {
            return Some(new);
        }
        let legacy = self.legacy_home()?;
        let left = legacy.exists()
            || legacy
                .parent()
                .and_then(|one| self.store_home(one))
                .is_some();
        (!left).then_some(new)
    }
}

#[cfg(test)]
#[path = "folders_test.rs"]
mod tests;
