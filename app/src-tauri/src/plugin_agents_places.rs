//! Where a file is, as a plugin is told: from a folder both know by name, and never by its whole path.

use std::path::{Path, PathBuf};

use tisty_core::api::syncing::linked as files;

use crate::wiring::agents::Homes;
use crate::wiring::places::Place;

const MARK: usize = 8;

struct Bases<'a> {
    home: (&'static str, &'a Path),
    moved: Vec<(&'a str, &'a Path)>,
}

impl Bases<'_> {
    fn named(&self, at: &Path) -> String {
        if at.as_os_str().is_empty() {
            return String::new();
        }
        let (home, root) = self.home;
        if let Ok(rest) = at.strip_prefix(root) {
            return joined(home, rest);
        }
        let inmost = self
            .moved
            .iter()
            .filter_map(|(name, root)| Some((name, root, at.strip_prefix(root).ok()?)))
            .max_by_key(|(_, root, _)| root.components().count());
        match inmost {
            Some((name, _, rest)) => joined(&format!("{{env:{name}}}"), rest),
            None => apart(at),
        }
    }
}

fn joined(base: &str, rest: &Path) -> String {
    rest.components().fold(base.to_owned(), |said, one| {
        format!("{said}/{}", one.as_os_str().to_string_lossy())
    })
}

// One left where a variable used to point: its name, and a mark that tells its folder from another.
fn apart(at: &Path) -> String {
    let folder = at.parent().unwrap_or(at).to_string_lossy();
    let mark: String = files::printed(folder.as_bytes())
        .chars()
        .take(MARK)
        .collect();
    let name = at.file_name().map(Path::new).unwrap_or(Path::new(""));
    joined(&format!("{{other}}/{mark}"), name)
}

/// `at` as the disk has it, or with the person's folder as `~`, as the window shows it.
pub fn place_named(homes: &Homes, at: &str) -> String {
    let at = match at.strip_prefix('~') {
        Some(rest) => homes.home().join(rest.trim_start_matches(['/', '\\'])),
        None => PathBuf::from(at),
    };
    Bases {
        home: ("{home}", homes.home()),
        moved: homes.moved().collect(),
    }
    .named(&at)
}

pub fn hook_named(place: &Place, at: &Path) -> String {
    let home = match place.distro {
        Some(_) => "{wsl}",
        None => "{home}",
    };
    let moved = [
        ("APPDATA", place.appdata.as_deref()),
        ("XDG_CONFIG_HOME", Some(place.config.as_path())),
    ];
    Bases {
        home: (home, &place.home),
        moved: moved
            .into_iter()
            .filter_map(|(name, at)| Some((name, at?)))
            .collect(),
    }
    .named(at)
}

#[cfg(test)]
#[path = "plugin_agents_places_test.rs"]
mod tests;
