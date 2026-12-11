use std::collections::HashSet;
use std::fs::Permissions;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::Duration;

use super::Stuck;
use crate::platform::{Current, Facts};

const BEFORE: &str = "before-tisty";
const LAST: &str = "before-tisty-last";
const FOLDERS: &str = "before-tisty-folders";
const WRITING: Duration = Duration::from_millis(60);

#[derive(Debug, PartialEq, Eq)]
pub enum Read {
    Missing,
    Unread,
    Text(String),
}

pub fn read(at: &Path) -> Read {
    match std::fs::read(at) {
        Ok(bytes) => String::from_utf8(bytes).map_or(Read::Unread, Read::Text),
        Err(why) if why.kind() == ErrorKind::NotFound && !there(at) => Read::Missing,
        Err(_) => Read::Unread,
    }
}

fn there(at: &Path) -> bool {
    std::fs::symlink_metadata(at).is_ok()
}

// An agent empties its file before it writes it again, so one seen empty is looked at once more.
pub fn text(at: &Path) -> Result<String, Stuck> {
    match settled(|| read(at)) {
        Read::Text(text) => Ok(text),
        Read::Missing => Ok(String::new()),
        Read::Unread => Err(Stuck::Unread(at.display().to_string())),
    }
}

fn settled(mut look: impl FnMut() -> Read) -> Read {
    match look() {
        Read::Text(text) if text.is_empty() => {
            std::thread::sleep(WRITING);
            look()
        }
        seen => seen,
    }
}

#[derive(Default)]
pub struct Writes {
    kept: HashSet<PathBuf>,
    emptied: Vec<Vec<PathBuf>>,
}

impl Writes {
    pub fn change(&mut self, at: &Path, was: &str, now: &str, aside: bool) -> Result<(), Stuck> {
        if now == was {
            return Ok(());
        }
        unmoved(at, was)?;
        self.keep(at, was)?;
        laid(at, was, now, aside)
    }

    pub fn remove(&mut self, at: &Path, was: &str) -> Result<(), Stuck> {
        unmoved(at, was)?;
        if !was.is_empty() {
            self.keep(at, was)?;
        }
        unmoved(at, was)?;
        match std::fs::remove_file(at) {
            Err(why) if why.kind() != ErrorKind::NotFound => Err(sour(why)),
            _ => Ok(()),
        }
    }

    // The first copy is written once, empty for a file that was not there, so taking Tisty out can tell what it added.
    fn keep(&mut self, at: &Path, was: &str) -> Result<(), Stuck> {
        if !self.kept.insert(at.to_path_buf()) {
            return Ok(());
        }
        let Some(first) = copy(at, BEFORE) else {
            return Ok(());
        };
        let dress = permissions(at);
        if !there(&first) {
            if let Some(folder) = at.parent() {
                let made = made(folder).map_err(sour)?;
                marked(at, made)?;
            }
            copied(&first, was, dress.clone())?;
        }
        match (was.is_empty(), copy(at, LAST)) {
            (false, Some(last)) => copied(&last, was, dress),
            _ => Ok(()),
        }
    }
}

fn copy(at: &Path, end: &str) -> Option<PathBuf> {
    let named = at.file_name()?.to_string_lossy().into_owned();
    Some(at.with_file_name(format!("{named}.{end}")))
}

pub fn before(at: &Path) -> Option<String> {
    match read(&copy(at, BEFORE)?) {
        Read::Text(text) => Some(text),
        Read::Missing | Read::Unread => None,
    }
}

impl Writes {
    // The folders Tisty made for the file go once the file is gone, when the last write is done.
    pub fn forget(&mut self, at: &Path) {
        for end in [BEFORE, LAST] {
            if let Some(it) = copy(at, end) {
                let _ = std::fs::remove_file(it);
            }
        }
        let made = copy(at, FOLDERS).map_or(0, |mark| {
            let made = read_made(&mark);
            let _ = std::fs::remove_file(mark);
            made
        });
        if made > 0 && !there(at) {
            let chain = at.ancestors().skip(1).take(made).map(Path::to_path_buf);
            self.emptied.push(chain.collect());
        }
    }
}

// The connection file can go before the hooks beside it, so the deepest folder is tried first.
impl Drop for Writes {
    fn drop(&mut self) {
        let mut all: Vec<PathBuf> = std::mem::take(&mut self.emptied)
            .into_iter()
            .filter(|chain| !chain.iter().any(|folder| linked(folder)))
            .flatten()
            .collect();
        all.sort_by(|one, other| {
            let deep = |at: &PathBuf| at.components().count();
            deep(other).cmp(&deep(one)).then_with(|| one.cmp(other))
        });
        all.dedup();
        for folder in all {
            let _ = std::fs::remove_dir(folder);
        }
    }
}

// Only the levels this call made count, from the file's folder up, so one another program made stays.
fn made(folder: &Path) -> std::io::Result<usize> {
    let missing: Vec<&Path> = folder
        .ancestors()
        .take_while(|up| !up.as_os_str().is_empty() && !there(up))
        .collect();
    let mut made = 0;
    for up in missing.iter().rev() {
        match std::fs::create_dir(up) {
            Ok(()) => made += 1,
            Err(why) if why.kind() == ErrorKind::AlreadyExists && up.is_dir() => made = 0,
            Err(why) => return Err(why),
        }
    }
    Ok(made)
}

// A count already written stays: a second try finds the folder there and would say none.
fn marked(at: &Path, made: usize) -> Result<(), Stuck> {
    match copy(at, FOLDERS) {
        Some(mark) if made > 0 && !there(&mark) => {
            tisty_core::store::write_atomic(&mark, made.to_string().as_bytes()).map_err(cannot)
        }
        _ => Ok(()),
    }
}

fn read_made(mark: &Path) -> usize {
    match read(mark) {
        Read::Text(text) => text.trim().parse().unwrap_or(0),
        Read::Missing | Read::Unread => 0,
    }
}

// On Windows a junction is taken away by `remove_dir` whatever the folder it leads to holds.
fn linked(at: &Path) -> bool {
    std::fs::symlink_metadata(at).is_ok_and(|meta| meta.file_type().is_symlink())
}

fn permissions(at: &Path) -> Option<Permissions> {
    std::fs::metadata(at).ok().map(|meta| meta.permissions())
}

fn copied(to: &Path, text: &str, dress: Option<Permissions>) -> Result<(), Stuck> {
    tisty_core::store::write_atomic(to, text.as_bytes()).map_err(cannot)?;
    dressed(to, dress);
    Ok(())
}

fn dressed(at: &Path, dress: Option<Permissions>) {
    if let Some(dress) = dress.filter(|_| <Current as Facts>::KEEPS_FILE_MODES) {
        let _ = std::fs::set_permissions(at, dress);
    }
}

pub fn laid(at: &Path, was: &str, text: &str, aside: bool) -> Result<(), Stuck> {
    if let Some(folder) = at.parent() {
        std::fs::create_dir_all(folder).map_err(sour)?;
    }
    let target = led_to(at)?;
    if aside && target.is_file() {
        unmoved(at, was)?;
        return tisty_core::store::write_in_place(&target, text.as_bytes()).map_err(cannot);
    }
    let beside = beside(&target);
    let done = copied(&beside, text, permissions(&target))
        .and_then(|()| renamed(&beside, &target, || unmoved(at, was)));
    if done.is_err() {
        let _ = std::fs::remove_file(&beside);
    }
    done
}

fn unmoved(at: &Path, was: &str) -> Result<(), Stuck> {
    match read(at) {
        Read::Text(text) if text == was => Ok(()),
        Read::Missing if was.is_empty() => Ok(()),
        Read::Unread => Err(Stuck::Unread(at.display().to_string())),
        _ => Err(Stuck::Moved(at.display().to_string())),
    }
}

fn beside(target: &Path) -> PathBuf {
    let named = target.file_name().unwrap_or_default().to_string_lossy();
    target.with_file_name(format!("{named}.{}.tmp", ulid::Ulid::generate()))
}

// Windows refuses for a moment a file somebody has open, and every try may find it changed.
fn renamed(from: &Path, to: &Path, unmoved: impl Fn() -> Result<(), Stuck>) -> Result<(), Stuck> {
    let mut wait = Duration::from_millis(10);
    loop {
        unmoved()?;
        match std::fs::rename(from, to) {
            Err(why) if held(&why) && wait < Duration::from_millis(700) => {
                std::thread::sleep(wait);
                wait *= 2;
            }
            done => return done.map_err(sour),
        }
    }
}

fn held(why: &std::io::Error) -> bool {
    <Current as Facts>::LOCKS_OPEN_FILES && matches!(why.raw_os_error(), Some(5 | 32))
}

// Renaming over a link would leave the file it leads to, in a repository of the person's, without the change.
fn led_to(at: &Path) -> Result<PathBuf, Stuck> {
    match std::fs::symlink_metadata(at).is_ok_and(|meta| meta.is_symlink()) {
        true => at.canonicalize().map_err(sour),
        false => Ok(at.to_path_buf()),
    }
}

fn cannot(why: tisty_core::Error) -> Stuck {
    Stuck::Cannot(why.to_string())
}

fn sour(why: std::io::Error) -> Stuck {
    Stuck::Cannot(why.to_string())
}

#[cfg(test)]
#[path = "files_test.rs"]
mod tests;
