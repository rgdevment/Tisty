use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};

/// Lays under `into` the officials the bundle carries, each as its package and its review, and takes away whatever
/// else is there: with the plugins flag off that is everything, so an installer nobody can use them in brings none.
/// A file already as it should be is not written again, or cargo would build anew every time.
pub fn staged(plugins: &Path, into: &Path, on: bool) -> io::Result<Vec<String>> {
    let mut ids = Vec::new();
    let mut wanted = BTreeMap::new();
    if on {
        for entry in std::fs::read_dir(plugins)? {
            let home = entry?.path();
            let (package, review) = (home.join("package"), home.join("review.json"));
            let Some(id) = home.file_name().and_then(|one| one.to_str()) else {
                continue;
            };
            if !package.is_dir() || !review.is_file() {
                continue;
            }
            for file in files(&package)? {
                let within = file.strip_prefix(&package).map_err(io::Error::other)?;
                wanted.insert(into.join(id).join(within), file.clone());
            }
            wanted.insert(into.join(id).join("review.json"), review);
            ids.push(id.to_owned());
        }
    }
    std::fs::create_dir_all(into)?;
    for file in files(into)? {
        if !wanted.contains_key(&file) {
            std::fs::remove_file(file)?;
        }
    }
    for (to, from) in &wanted {
        let bytes = std::fs::read(from)?;
        if std::fs::read(to).ok().as_ref() == Some(&bytes) {
            continue;
        }
        if let Some(parent) = to.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(to, bytes)?;
    }
    ids.sort();
    Ok(ids)
}

fn files(folder: &Path) -> io::Result<Vec<PathBuf>> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(folder)? {
        let at = entry?.path();
        if at.is_dir() {
            found.extend(files(&at)?);
        } else {
            found.push(at);
        }
    }
    Ok(found)
}

#[cfg(test)]
#[path = "officials_test.rs"]
mod tests;
