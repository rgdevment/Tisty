use std::collections::HashMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime};

use super::attaching::{Keeping, kept_alone, noted, pasted_name, room_for};
use crate::{Answer, Refusal, Session, weighed};

const FORGOTTEN_AFTER: Duration = Duration::from_secs(10 * 60);
const SWEPT_AFTER: Duration = Duration::from_secs(60 * 60);
const ROOM: &str = "tisty-pasted-";

static ROOMS: AtomicU64 = AtomicU64::new(0);
static SWEPT: std::sync::Once = std::sync::Once::new();

#[derive(Default)]
pub struct Uploads(Mutex<HashMap<String, Upload>>);

pub(crate) struct Upload {
    room: PathBuf,
    name: String,
    written: u64,
    touched: SystemTime,
}

impl Upload {
    fn source(&self) -> PathBuf {
        self.room.join(&self.name)
    }
}

pub(crate) struct Part<'a> {
    pub(crate) upload: String,
    pub(crate) name: String,
    pub(crate) at: u64,
    pub(crate) last: bool,
    pub(crate) bytes: &'a [u8],
}

#[tauri::command]
pub async fn attach_pasted_part(
    session: tauri::State<'_, Mutex<Session>>,
    keeping: tauri::State<'_, Keeping>,
    uploads: tauri::State<'_, Uploads>,
    request: tauri::ipc::Request<'_>,
) -> Answer<String> {
    let said = |key: &str| {
        request
            .headers()
            .get(key)
            .and_then(|one| one.to_str().ok())
            .map(|one| {
                percent_encoding::percent_decode_str(one)
                    .decode_utf8_lossy()
                    .into_owned()
            })
            .unwrap_or_default()
    };
    let upload = said("x-upload");
    if !well_named(&upload) {
        return Err(Refusal::about("cannotRead", said("x-name")));
    }
    if said("x-abort") == "1" {
        dropped(&uploads, &upload);
        return Ok(String::new());
    }
    let name = pasted_name(&said("x-name"), &said("x-kind"));
    let at = said("x-at")
        .parse::<u64>()
        .map_err(|_| Refusal::about("cannotRead", name.clone()))?;
    let tauri::ipc::InvokeBody::Raw(bytes) = request.body() else {
        return Err(Refusal::about("cannotRead", name));
    };
    let part = Part {
        upload,
        name,
        at,
        last: said("x-last") == "1",
        bytes,
    };
    let (root, ceiling) = room_for(&session);
    let lock = keeping.turn();
    let kept = tokio::task::block_in_place(|| {
        crate::caught("attach_pasted_part", || {
            taken(&uploads, part, ceiling, |source, name| {
                kept_alone(&lock, source, &root, ceiling, name)
            })
        })
    })??;
    Ok(match kept {
        Some((kept, name)) => {
            noted(&session, &kept);
            kept.written(&name)
        }
        None => String::new(),
    })
}

pub(crate) fn well_named(upload: &str) -> bool {
    (1..=64).contains(&upload.len())
        && upload
            .chars()
            .all(|one| one.is_ascii_alphanumeric() || one == '-')
}

pub(crate) fn taken<K>(
    uploads: &Uploads,
    part: Part<'_>,
    ceiling: u64,
    keep: impl FnOnce(&Path, &str) -> Answer<K>,
) -> Answer<Option<(K, String)>> {
    let mut upload = started(uploads, &part)?;
    if upload.written != part.at {
        let _ = std::fs::remove_dir_all(&upload.room);
        return Err(Refusal::about("cannotRead", upload.name));
    }
    let size = part.bytes.len() as u64;
    if upload.written.saturating_add(size) > ceiling {
        let _ = std::fs::remove_dir_all(&upload.room);
        return Err(Refusal::about("attachmentTooBig", weighed(ceiling)));
    }
    if appended(&upload.source(), part.bytes).is_err() {
        let _ = std::fs::remove_dir_all(&upload.room);
        return Err(Refusal::about("cannotRead", upload.name));
    }
    upload.written += size;
    upload.touched = SystemTime::now();
    if !part.last {
        held(uploads).insert(part.upload, upload);
        return Ok(None);
    }
    let kept = keep(&upload.source(), &upload.name);
    let _ = std::fs::remove_dir_all(&upload.room);
    kept.map(|kept| Some((kept, upload.name)))
}

fn started(uploads: &Uploads, part: &Part<'_>) -> Answer<Upload> {
    let mut all = held(uploads);
    let mut gone = forgotten(&mut all);
    let going = all.remove(&part.upload);
    drop(all);
    if part.at > 0 {
        cleared(gone);
        return going.ok_or_else(|| Refusal::about("cannotRead", part.name.clone()));
    }
    gone.extend(going.map(|earlier| earlier.room));
    cleared(gone);
    SWEPT.call_once(|| swept(&std::env::temp_dir(), SystemTime::now()));
    let room = std::env::temp_dir().join(format!(
        "{ROOM}{}-{}",
        std::process::id(),
        ROOMS.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&room).map_err(|_| Refusal::about("cannotRead", part.name.clone()))?;
    Ok(Upload {
        room,
        name: part.name.clone(),
        written: 0,
        touched: SystemTime::now(),
    })
}

fn appended(source: &Path, bytes: &[u8]) -> std::io::Result<()> {
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(source)?
        .write_all(bytes)
}

pub(crate) fn dropped(uploads: &Uploads, upload: &str) {
    let gone = held(uploads).remove(upload);
    if let Some(gone) = gone {
        let _ = std::fs::remove_dir_all(&gone.room);
    }
}

pub(crate) fn forgotten(all: &mut HashMap<String, Upload>) -> Vec<PathBuf> {
    let old: Vec<String> = all
        .iter()
        .filter(|(_, upload)| {
            upload
                .touched
                .elapsed()
                .is_ok_and(|age| age >= FORGOTTEN_AFTER)
        })
        .map(|(id, _)| id.clone())
        .collect();
    old.iter()
        .filter_map(|id| all.remove(id))
        .map(|upload| upload.room)
        .collect()
}

fn cleared(rooms: Vec<PathBuf>) {
    for room in rooms {
        let _ = std::fs::remove_dir_all(room);
    }
}

pub(crate) fn swept(temp: &Path, now: SystemTime) {
    let Ok(rooms) = std::fs::read_dir(temp) else {
        return;
    };
    for room in rooms.flatten() {
        let named = room.file_name();
        if !named.to_string_lossy().starts_with(ROOM) {
            continue;
        }
        let old = newest(&room.path())
            .and_then(|at| now.duration_since(at).ok())
            .is_some_and(|age| age > SWEPT_AFTER);
        if old {
            let _ = std::fs::remove_dir_all(room.path());
        }
    }
}

fn newest(room: &Path) -> Option<SystemTime> {
    let own = std::fs::metadata(room).and_then(|one| one.modified()).ok();
    let inside = std::fs::read_dir(room)
        .ok()?
        .flatten()
        .filter_map(|one| one.metadata().and_then(|one| one.modified()).ok())
        .max();
    own.max(inside)
}

fn held(uploads: &Uploads) -> std::sync::MutexGuard<'_, HashMap<String, Upload>> {
    uploads
        .0
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

#[cfg(test)]
#[path = "pasting_test.rs"]
mod tests;
