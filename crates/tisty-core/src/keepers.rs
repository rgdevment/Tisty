use std::path::{Path, PathBuf};
use tisty_platform::{CloudFolders, Current, Facts, Folders};

pub use tisty_platform::cloud::{DRIVE, DROPBOX, ICLOUD, ONEDRIVE};

pub const OURS: &str = "Tisty";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Offer {
    pub key: &'static str,
    pub named: &'static str,
    pub at: Option<PathBuf>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Keeper {
    Cloud(&'static str),
    Away,
    Plain,
}

pub fn offers() -> Vec<Offer> {
    let home = Current.home();
    Current
        .ordered()
        .into_iter()
        .map(|(key, named)| Offer {
            key,
            named,
            at: home.as_deref().and_then(|home| Current.found(key, home)),
        })
        .collect()
}

pub fn keeper(at: &Path) -> Keeper {
    whose(at, &offers())
}

pub fn whose(at: &Path, offers: &[Offer]) -> Keeper {
    let held = offers
        .iter()
        .filter_map(|one| one.at.as_deref().map(|root| (one.key, root)))
        .filter(|(_, root)| under(at, root))
        .max_by_key(|(_, root)| root.as_os_str().len());

    match held {
        Some((key, _)) => Keeper::Cloud(key),
        None if Current.away(at) => Keeper::Away,
        None => Keeper::Plain,
    }
}

pub fn suggested(at: &Path) -> PathBuf {
    at.join(OURS)
}

fn under(at: &Path, root: &Path) -> bool {
    if Current::PATHS_FOLD_CASE {
        return folded(at).starts_with(folded(root));
    }
    at.starts_with(root)
}

fn folded(at: &Path) -> PathBuf {
    PathBuf::from(at.as_os_str().to_string_lossy().to_lowercase())
}

#[cfg(test)]
#[path = "keepers_test.rs"]
mod tests;
