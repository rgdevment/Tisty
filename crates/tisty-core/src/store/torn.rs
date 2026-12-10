use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::Path;

use super::{ACTIVE, LOCK, Stamped, TORN, write_atomic};
use crate::witness::{self, Fact, channel};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Tended {
    Whole,
    SetAside,
    Busy,
    Stuck,
}

/// Another machine's history arrives whole through sync or not at all, so only this install's own logs are mended.
pub fn tend_own(paths: &crate::Paths) -> Tended {
    let Ok(config) = crate::Config::load_or_init(paths) else {
        return Tended::Whole;
    };
    let store = paths.store();
    std::iter::once(config.device_id)
        .chain(config.agent_id)
        .map(|who| tend(&store.join(who.0)))
        .max()
        .unwrap_or(Tended::Whole)
}

pub fn tend(device_dir: &Path) -> Tended {
    let active = device_dir.join(ACTIVE);
    if ends_whole(&active) {
        return Tended::Whole;
    }
    let _guard = match held(device_dir) {
        Ok(guard) => guard,
        Err(std::fs::TryLockError::WouldBlock) => return Tended::Busy,
        Err(std::fs::TryLockError::Error(_)) => return Tended::Stuck,
    };
    match mended(&active) {
        Mended::SetAside => Tended::SetAside,
        _ if ends_whole(&active) => Tended::Whole,
        _ => Tended::Stuck,
    }
}

fn held(device_dir: &Path) -> Result<File, std::fs::TryLockError> {
    let guard = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(false)
        .open(device_dir.join(LOCK))
        .map_err(std::fs::TryLockError::Error)?;
    guard.try_lock()?;
    Ok(guard)
}

pub(super) fn mend(dir: &Path) {
    if let Ok(_guard) = held(dir) {
        let _ = mended(&dir.join(ACTIVE));
    }
}

pub(super) fn ends_whole(path: &Path) -> bool {
    use std::io::{Read, Seek};

    let Ok(mut file) = File::open(path) else {
        return true;
    };
    let Ok(weighs) = file.metadata().map(|m| m.len()) else {
        return true;
    };
    if weighs == 0 {
        return true;
    }
    let mut last = [0u8; 1];
    file.seek(std::io::SeekFrom::Start(weighs - 1))
        .and_then(|_| file.read_exact(&mut last))
        .map_or(true, |()| last[0] == b'\n')
}

pub(super) enum Mended {
    Nothing,
    Newline,
    SetAside,
    Failed,
}

pub(super) fn mended(path: &Path) -> Mended {
    let whole = match std::fs::read(path) {
        Ok(whole) => whole,
        Err(why) if why.kind() == std::io::ErrorKind::NotFound => return Mended::Nothing,
        Err(why) => {
            witness::warn(
                channel::STORE,
                "the log could not be read to see whether a power cut left it torn",
                &[
                    ("at", Fact::Path(path.to_path_buf())),
                    ("why", Fact::Why(why.to_string())),
                ],
            );
            return Mended::Failed;
        }
    };
    let shut = whole.iter().rposition(|one| *one == b'\n');
    let tail = match shut {
        Some(at) => &whole[at + 1..],
        None => &whole[..],
    };
    if tail.is_empty() {
        return Mended::Nothing;
    }

    // A tail that parses is a whole event whose newline the cut took: an append would glue onto it.
    let said = std::str::from_utf8(tail).ok();
    if said.is_some_and(|one| one.trim().is_empty() || serde_json::from_str::<Stamped>(one).is_ok())
    {
        let mut kept = whole.clone();
        kept.push(b'\n');
        let _ = std::fs::remove_file(path.with_extension(crate::signing::SIG));
        if let Err(why) = write_atomic(path, &kept) {
            witness::warn(
                channel::STORE,
                "the last line of the log could not be given its newline back",
                &[
                    ("at", Fact::Path(path.to_path_buf())),
                    ("why", Fact::Why(why.to_string())),
                ],
            );
            return Mended::Failed;
        }
        return Mended::Newline;
    }

    let aside = path.with_extension(TORN);
    let set_aside = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&aside)
        .and_then(|mut kept| {
            kept.write_all(tail)?;
            kept.write_all(b"\n")?;
            kept.sync_all()
        });
    if let Err(why) = set_aside {
        witness::error(
            channel::STORE,
            "a torn tail was found and could not be set aside, so the log is left as it is",
            &[
                ("at", Fact::Path(aside.clone())),
                ("bytes", Fact::Bytes(tail.len() as u64)),
                ("why", Fact::Why(why.to_string())),
            ],
        );
        return Mended::Failed;
    }
    let kept: &[u8] = match shut {
        Some(at) => &whole[..=at],
        None => &[],
    };
    let _ = std::fs::remove_file(path.with_extension(crate::signing::SIG));
    if let Err(why) = write_atomic(path, kept) {
        witness::warn(
            channel::STORE,
            "the half line a power cut left could not be set aside",
            &[
                ("at", Fact::Path(path.to_path_buf())),
                ("why", Fact::Why(why.to_string())),
            ],
        );
        return Mended::Failed;
    }
    witness::warn(
        channel::STORE,
        "a half written event was set aside so the rest of the history could be read",
        &[
            ("at", Fact::Path(path.to_path_buf())),
            ("kept", Fact::Path(aside)),
            ("bytes", Fact::Count(tail.len())),
        ],
    );
    Mended::SetAside
}

/// Tisty never leaves a segment with nothing in it, so one that holds no bytes lost what it had.
pub fn emptied(device_dir: &Path) -> bool {
    super::segments_in(device_dir).is_ok_and(|found| {
        !found.is_empty()
            && found
                .iter()
                .all(|at| std::fs::metadata(at).is_ok_and(|m| m.len() == 0))
    })
}
