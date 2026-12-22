use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use tisty_plugin::targets::inside;

/// Tisty's own folders, as they are named and as they are on disk, so a link to one is no way into it.
pub struct OwnFolders {
    folders: Vec<PathBuf>,
    seen: RefCell<BTreeMap<PathBuf, PathBuf>>,
}

impl OwnFolders {
    pub fn here() -> Self {
        Self::of(tisty_core::paths::own_folders())
    }

    fn of(named: Vec<PathBuf>) -> Self {
        let real: Vec<PathBuf> = named.iter().map(|one| settled(one)).collect();
        Self {
            folders: named.into_iter().chain(real).collect(),
            seen: RefCell::default(),
        }
    }

    pub fn hold(&self, at: &Path) -> bool {
        self.named(at) || self.named(&self.real(at))
    }

    fn named(&self, at: &Path) -> bool {
        self.folders.iter().any(|folder| inside(folder, at))
    }

    // A walk asks for each file of a folder, so where the folder is gets worked out once.
    fn real(&self, at: &Path) -> PathBuf {
        let link = std::fs::symlink_metadata(at).is_ok_and(|meta| meta.file_type().is_symlink());
        match (at.parent(), at.file_name()) {
            (Some(folder), Some(name)) if !link => self
                .seen
                .borrow_mut()
                .entry(folder.to_owned())
                .or_insert_with(|| settled(folder))
                .join(name),
            _ => settled(at),
        }
    }
}

// Links followed as far as the path is there: a file about to be written has none of its own yet.
fn settled(at: &Path) -> PathBuf {
    at.ancestors()
        .find_map(|there| {
            let real = there.canonicalize().ok()?;
            Some(real.join(at.strip_prefix(there).ok()?))
        })
        .unwrap_or_else(|| at.to_path_buf())
}

#[cfg(test)]
#[path = "plugin_bridge_own_folders_test.rs"]
mod tests;
