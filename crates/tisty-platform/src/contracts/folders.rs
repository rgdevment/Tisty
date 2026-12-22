use std::path::{Path, PathBuf};

use directories::{BaseDirs, ProjectDirs};

/// The Store's own package for Tisty, and the start every package of ours shares.
pub const STORE_PACKAGE: &str = "rgdevment.Tisty_kdjgfdc2rb3gc";
pub const STORE_PACKAGE_PREFIX: &str = "rgdevment.Tisty_";

/// Where the store, its settings and its cache live when nothing says otherwise.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Roots {
    pub data: PathBuf,
    pub config: PathBuf,
    pub cache: PathBuf,
}

/// Where Tisty keeps its things by default. Absolute paths, and the same from one version to the next.
pub trait Folders {
    fn home(&self) -> Option<PathBuf> {
        Some(directories::UserDirs::new()?.home_dir().to_path_buf())
    }

    fn defaults(&self) -> Option<Roots> {
        Some(local_roots(&project()?))
    }

    fn shared_home(&self) -> Option<PathBuf> {
        None
    }

    /// The folder Tisty used before, which moving the store still has to find.
    fn legacy_home(&self) -> Option<PathBuf> {
        Some(project()?.data_local_dir().parent()?.to_path_buf())
    }

    fn store_home(&self, _local: &Path) -> Option<PathBuf> {
        None
    }

    /// Where the window's web engine may keep its storage, under the app's identifier.
    fn window_homes(&self, id: &str) -> Vec<PathBuf> {
        window_homes_of_the_user(id)
    }

    #[allow(clippy::wrong_self_convention)]
    fn from_the_store(&self, _running: &Path) -> bool {
        false
    }
}

/// Whether a program runs from the folder the Store installs into, whatever system reads the path.
pub fn under_windows_apps(running: &Path) -> bool {
    running
        .to_string_lossy()
        .split(['/', '\\'])
        .any(|part| part.eq_ignore_ascii_case("WindowsApps"))
}

pub(crate) fn window_homes_of_the_user(id: &str) -> Vec<PathBuf> {
    let Some(user) = BaseDirs::new() else {
        return Vec::new();
    };
    [
        user.data_local_dir(),
        user.data_dir(),
        user.cache_dir(),
        user.config_dir(),
    ]
    .map(|one| one.join(id))
    .to_vec()
}

pub(crate) fn project() -> Option<ProjectDirs> {
    ProjectDirs::from("", "", "tisty")
}

pub(crate) fn local_roots(dirs: &ProjectDirs) -> Roots {
    let config = dirs.config_local_dir();
    let config = match config == dirs.data_local_dir() {
        true => config.join("config"),
        false => config.to_path_buf(),
    };
    Roots {
        data: dirs.data_local_dir().to_path_buf(),
        config,
        cache: dirs.cache_dir().to_path_buf(),
    }
}
