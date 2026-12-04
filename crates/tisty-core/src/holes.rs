use std::path::{Path, PathBuf};
use std::time::Duration;

use tisty_platform::{Current, Placeholders};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Left {
    Nothing,
    Sidecar(PathBuf),
    Marked,
}

pub fn left_in_place(at: &Path) -> Left {
    if let Some(beside) = sidecar(at) {
        return Left::Sidecar(beside);
    }
    match Current.held_away(at) {
        true => Left::Marked,
        false => Left::Nothing,
    }
}

pub fn a_hole(at: &Path) -> bool {
    left_in_place(at) != Left::Nothing
}

fn sidecar(at: &Path) -> Option<PathBuf> {
    let name = at.file_name()?.to_str()?;
    let beside = at.with_file_name(format!(".{name}.icloud"));
    beside.is_file().then_some(beside)
}

pub fn marker(name: &str) -> bool {
    name.starts_with('.') && name.ends_with(".icloud")
}

pub fn named_away(name: &str) -> Option<&str> {
    name.strip_prefix('.')?
        .strip_suffix(".icloud")
        .filter(|real| !real.is_empty())
}

pub fn still_away(dir: &Path) -> Vec<PathBuf> {
    let Ok(all) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    all.filter_map(|one| one.ok())
        .filter_map(|one| {
            let at = one.path();
            let name = at.file_name()?.to_str()?;
            if marker(name) {
                return named_away(name).map(|real| at.with_file_name(real));
            }
            (at.is_file() && Current.held_away(&at)).then_some(at)
        })
        .collect()
}

// Reading is what brings a file down, and the read waits for it: done apart, the round goes on.
pub fn ask_for(all: Vec<PathBuf>) {
    let fresh: Vec<PathBuf> = {
        let Ok(mut asked) = in_flight().lock() else {
            return;
        };
        all.into_iter()
            .filter(|at| asked.insert(at.clone()))
            .collect()
    };
    if fresh.is_empty() {
        return;
    }
    let Ok(mut waiting) = asking().lock() else {
        return;
    };
    waiting.queue.extend(fresh);
    // Each read waits for its whole file: a few at once across every round, so the folder's program brings them side by side.
    let more = ASKING_AT_ONCE
        .saturating_sub(waiting.workers)
        .min(waiting.queue.len());
    waiting.workers += more;
    drop(waiting);
    for _ in 0..more {
        std::thread::spawn(|| {
            loop {
                let next = match asking().lock() {
                    Ok(mut waiting) => match waiting.queue.pop_front() {
                        Some(at) => at,
                        None => {
                            waiting.workers -= 1;
                            return;
                        }
                    },
                    Err(_) => return,
                };
                asked_down(&next);
            }
        });
    }
}

const ASKING_AT_ONCE: usize = 4;

#[derive(Default)]
struct Asking {
    queue: std::collections::VecDeque<PathBuf>,
    workers: usize,
}

fn asking() -> &'static std::sync::Mutex<Asking> {
    static ASKING: std::sync::OnceLock<std::sync::Mutex<Asking>> = std::sync::OnceLock::new();
    ASKING.get_or_init(Default::default)
}

fn asked_down(at: &Path) {
    use crate::witness::{self, Fact, channel};
    witness::trace(
        channel::SYNC,
        "a file the folder keeps only in the cloud was asked for",
        &[("at", Fact::Path(at.to_path_buf()))],
    );
    let since = std::time::Instant::now();
    let read = match sidecar(at).is_some() {
        true => match Current.fetched(at) {
            true => Ok(()),
            false => Err(std::io::Error::other("iCloud would not start the download")),
        },
        false => std::fs::File::open(at).and_then(|mut file| {
            let mut one = [0u8; 1];
            std::io::Read::read(&mut file, &mut one).map(|_| ())
        }),
    };
    // A refusal is the one thing waiting never mends: the system's permission, or a file the folder's program holds.
    if let Err(why) = read {
        let said = match why.kind() {
            std::io::ErrorKind::PermissionDenied => {
                "this system would not let Tisty read a file in the folder"
            }
            _ => "the folder's program would not hand over a file Tisty asked for",
        };
        witness::warn(
            channel::SYNC,
            said,
            &[
                ("at", Fact::Path(at.to_path_buf())),
                ("why", Fact::Why(why.to_string())),
            ],
        );
    }
    let took = usize::try_from(since.elapsed().as_secs()).unwrap_or(usize::MAX);
    let facts = [
        ("at", Fact::Path(at.to_path_buf())),
        ("seconds", Fact::Count(took)),
    ];
    match a_hole(at) {
        true => witness::trace(
            channel::SYNC,
            "a file asked of the folder's program is still on its way",
            &facts,
        ),
        false => witness::note(
            channel::SYNC,
            "a file asked of the folder's program came down",
            &facts,
        ),
    }
    if let Ok(mut asked) = in_flight().lock() {
        asked.remove(at);
    }
}

// A file another machine rewrites all day is back in the cloud by the next round: read it now.
pub fn brought_down(pending: Vec<PathBuf>, most: Duration) -> Vec<PathBuf> {
    let (readable, asked): (Vec<PathBuf>, Vec<PathBuf>) =
        pending.into_iter().partition(|at| sidecar(at).is_none());
    if readable.is_empty() {
        return asked;
    }
    let fresh: Vec<PathBuf> = match in_flight().lock() {
        Ok(mut asked) => readable
            .iter()
            .filter(|at| asked.insert((*at).clone()))
            .cloned()
            .collect(),
        Err(_) => Vec::new(),
    };
    let (told, heard) = std::sync::mpsc::channel();
    let many = fresh.len();
    for at in fresh {
        let told = told.clone();
        std::thread::spawn(move || {
            if let Ok(mut file) = std::fs::File::open(&at) {
                let _ = std::io::copy(&mut file, &mut std::io::sink());
            }
            if let Ok(mut asked) = in_flight().lock() {
                asked.remove(&at);
            }
            let _ = told.send(());
        });
    }
    drop(told);
    let until = std::time::Instant::now() + most;
    for _ in 0..many {
        let left = until.saturating_duration_since(std::time::Instant::now());
        if heard.recv_timeout(left).is_err() {
            break;
        }
    }
    readable
        .into_iter()
        .filter(|at| Current.held_away(at))
        .chain(asked)
        .collect()
}

fn in_flight() -> &'static std::sync::Mutex<std::collections::BTreeSet<PathBuf>> {
    static ASKED: std::sync::OnceLock<std::sync::Mutex<std::collections::BTreeSet<PathBuf>>> =
        std::sync::OnceLock::new();
    ASKED.get_or_init(Default::default)
}

pub fn can_ask(left: &Left) -> bool {
    match left {
        Left::Sidecar(_) => Current::FETCHES,
        Left::Marked | Left::Nothing => false,
    }
}

pub fn comes_by_reading(left: &Left) -> bool {
    matches!(left, Left::Marked)
}

pub fn waited_for(at: &Path, most: Duration) -> bool {
    if !Current.fetched(at) {
        return false;
    }
    let since = std::time::Instant::now();
    while since.elapsed() < most {
        if at.is_file() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(120));
    }
    at.is_file()
}

#[cfg(test)]
#[path = "holes_test.rs"]
mod tests;
