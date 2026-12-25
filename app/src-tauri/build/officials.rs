use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};

/// The files of each official taken from a published version, by its id.
pub type Published = BTreeMap<String, BTreeMap<String, Vec<u8>>>;

/// A file already as it should be is not written again, or cargo would build anew every time.
pub fn staged(
    plugins: &Path,
    published: &Published,
    into: &Path,
    on: bool,
) -> io::Result<Vec<String>> {
    let mut ids = Vec::new();
    let mut wanted = BTreeMap::new();
    if on {
        for (id, contents) in published {
            for (within, bytes) in contents {
                wanted.insert(into.join(id).join(within), bytes.clone());
            }
            ids.push(id.clone());
        }
        for entry in std::fs::read_dir(plugins)? {
            let home = entry?.path();
            let package = home.join("package");
            let Some(id) = home.file_name().and_then(|one| one.to_str()) else {
                continue;
            };
            if published.contains_key(id) || !package.is_dir() {
                continue;
            }
            for file in files(&package)? {
                let within = file.strip_prefix(&package).map_err(io::Error::other)?;
                wanted.insert(into.join(id).join(within), std::fs::read(&file)?);
            }
            ids.push(id.to_owned());
        }
    }
    std::fs::create_dir_all(into)?;
    sweep(into, &wanted)?;
    for (to, bytes) in &wanted {
        if std::fs::read(to).ok().as_ref() == Some(bytes) {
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

// A link goes itself, never what it leads to; on Windows only `remove_dir` takes one to a folder.
fn sweep(folder: &Path, wanted: &BTreeMap<PathBuf, Vec<u8>>) -> io::Result<()> {
    for entry in std::fs::read_dir(folder)?.collect::<io::Result<Vec<_>>>()? {
        let (at, kind) = (entry.path(), entry.file_type()?);
        if kind.is_symlink() {
            std::fs::remove_file(&at).or_else(|_| std::fs::remove_dir(&at))?;
        } else if kind.is_dir() {
            sweep(&at, wanted)?;
            if std::fs::read_dir(&at)?.next().is_none() {
                std::fs::remove_dir(&at)?;
            }
        } else if !wanted.contains_key(&at) {
            std::fs::remove_file(&at)?;
        }
    }
    Ok(())
}

pub fn contents(laid: &Path) -> io::Result<BTreeMap<String, Vec<u8>>> {
    files(laid)?
        .into_iter()
        .map(|file| {
            let within = file.strip_prefix(laid).map_err(io::Error::other)?;
            let name = within.to_str().ok_or(io::ErrorKind::InvalidData)?;
            Ok((name.replace('\\', "/"), std::fs::read(&file)?))
        })
        .collect()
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
