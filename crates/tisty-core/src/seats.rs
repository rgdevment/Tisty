use std::fs::{File, TryLockError};
use std::path::{Path, PathBuf};

const SEATS: &str = "seats";
const LEADS: &str = "leads";
const KEPT_FOR_SECONDS: u64 = 7 * 24 * 60 * 60;

#[derive(Debug)]
pub struct Seat {
    id: String,
    at: PathBuf,
    // std opens it uninherited, so no child process outlives us holding the lock.
    held: File,
}

impl Seat {
    pub fn take(cache: &Path) -> Option<Self> {
        let folder = cache.join(SEATS);
        std::fs::create_dir_all(&folder).ok()?;
        let mut bytes = [0u8; 8];
        getrandom::fill(&mut bytes).ok()?;
        let id = format!("{:016x}", u64::from_le_bytes(bytes));
        let at = folder.join(&id);
        // Locked under another name first, so no sweep can take it between making and locking.
        let making = folder.join(format!("{id}.new"));
        let held = File::options()
            .read(true)
            .write(true)
            .create_new(true)
            .open(&making)
            .ok()?;
        held.try_lock().ok()?;
        if std::fs::rename(&making, &at).is_err() {
            let _ = std::fs::remove_file(&making);
            return None;
        }
        Some(Self { id, at, held })
    }

    pub fn id(&self) -> &str {
        &self.id
    }
}

impl Drop for Seat {
    fn drop(&mut self) {
        let _ = self.held.unlock();
        let _ = std::fs::remove_file(&self.at);
    }
}

pub fn open(cache: &Path, seat: &str) -> bool {
    let Some(at) = seat_file(cache, seat) else {
        return false;
    };
    let Ok(file) = File::options().read(true).write(true).open(at) else {
        return false;
    };
    match file.try_lock_shared() {
        Ok(()) => {
            let _ = file.unlock();
            false
        }
        Err(TryLockError::WouldBlock) => true,
        Err(TryLockError::Error(_)) => false,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lead {
    pub seat: String,
    pub parent: Option<u32>,
    pub at: jiff::Timestamp,
}

pub const LEAD_IDLE_MINUTES: i64 = 60;

impl Lead {
    pub fn idle(&self, now: jiff::Timestamp) -> bool {
        now.as_second() - self.at.as_second() >= LEAD_IDLE_MINUTES * 60
    }
}

pub fn lead_of(cache: &Path, task: &str) -> Option<Lead> {
    let said = std::fs::read_to_string(lead_file(cache, task)?).ok()?;
    let mut words = said.split_whitespace();
    let seat = words.next()?;
    seat_file(cache, seat)?;
    let at = words.next()?.parse().ok()?;
    Some(Lead {
        seat: seat.to_string(),
        parent: words.next().and_then(|parent| parent.parse().ok()),
        at: jiff::Timestamp::from_nanosecond(at).ok()?,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Standing {
    pub at: jiff::Timestamp,
    pub open: bool,
    pub leading: bool,
}

pub fn standing(cache: &Path, task: &str, now: jiff::Timestamp) -> Option<Standing> {
    let lead = lead_of(cache, task)?;
    let open = open(cache, &lead.seat);
    Some(Standing {
        at: lead.at,
        open,
        leading: open && !lead.idle(now),
    })
}

pub fn standing_here(paths: &crate::Paths, task: &str, now: jiff::Timestamp) -> Option<Standing> {
    standing(paths.cache(), task, now)
}

pub fn led(cache: &Path, task: &str, lead: &Lead) {
    let (Some(file), Some(_)) = (lead_file(cache, task), seat_file(cache, &lead.seat)) else {
        return;
    };
    if std::fs::create_dir_all(cache.join(LEADS)).is_err() {
        return;
    }
    let aside = file.with_extension(format!("{}.tmp", std::process::id()));
    let mut said = format!("{} {}", lead.seat, lead.at.as_nanosecond());
    if let Some(parent) = lead.parent {
        said.push_str(&format!(" {parent}"));
    }
    if std::fs::write(&aside, said).is_err() || std::fs::rename(&aside, &file).is_err() {
        let _ = std::fs::remove_file(&aside);
    }
}

pub fn let_go(cache: &Path, task: &str, seat: &str) -> bool {
    let held = lead_of(cache, task).is_some_and(|lead| lead.seat == seat);
    held && lead_file(cache, task).is_some_and(|file| std::fs::remove_file(file).is_ok())
}

pub fn sweep(cache: &Path, now: std::time::SystemTime) {
    if let Ok(all) = std::fs::read_dir(cache.join(LEADS)) {
        for one in all.flatten() {
            let old = one
                .metadata()
                .and_then(|kept| kept.modified())
                .ok()
                .and_then(|at| now.duration_since(at).ok())
                .is_some_and(|age| age.as_secs() > KEPT_FOR_SECONDS);
            if old {
                let _ = std::fs::remove_file(one.path());
            }
        }
    }
    let Ok(all) = std::fs::read_dir(cache.join(SEATS)) else {
        return;
    };
    for one in all.flatten() {
        let name = one.file_name().to_string_lossy().into_owned();
        if seat_file(cache, name.strip_suffix(".new").unwrap_or(&name)).is_none() {
            continue;
        }
        let Ok(file) = File::options().read(true).write(true).open(one.path()) else {
            continue;
        };
        // Removed while we hold its lock, so a running connection never loses its file.
        if file.try_lock().is_ok() {
            let _ = std::fs::remove_file(one.path());
            let _ = file.unlock();
        }
    }
}

fn seat_file(cache: &Path, seat: &str) -> Option<PathBuf> {
    let named = seat.len() == 16 && seat.chars().all(|one| one.is_ascii_hexdigit());
    named.then(|| cache.join(SEATS).join(seat))
}

fn lead_file(cache: &Path, task: &str) -> Option<PathBuf> {
    let named =
        !task.is_empty() && task.len() <= 32 && task.chars().all(|one| one.is_ascii_alphanumeric());
    named.then(|| cache.join(LEADS).join(task))
}

#[cfg(test)]
#[path = "seats_test.rs"]
mod tests;
