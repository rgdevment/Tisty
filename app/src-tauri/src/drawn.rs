use std::path::{Path, PathBuf};

use crate::platform::{Current, Pictures};

const DRAWN: &str = "drawn";
// Enough for a screen and a page, and a phone's photo shrinks to a fraction of what it weighed.
pub(crate) const LONGEST: u32 = 2048;
const FULL_QUALITY: f32 = 0.95;
const LIGHT_QUALITY: f32 = 0.8;
static TURNS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

pub fn folder(cache: &Path) -> PathBuf {
    cache.join(DRAWN)
}

/// The photo as the page can show it; none when it cannot.
pub fn as_seen(found: PathBuf, cache: &Path) -> Option<PathBuf> {
    Current.as_seen(found, cache)
}

// Asked by every window as it opens, and what is installed does not change while Tisty runs.
pub fn draws_heic() -> bool {
    static KNOWN: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *KNOWN.get_or_init(|| Current.reads_heic())
}

/// A drawn copy whose attachment is gone goes with it, as a private photo should not outlive its file.
pub fn swept(cache: &Path, attachments: &Path) {
    let Ok(drawn) = std::fs::read_dir(folder(cache)) else {
        return;
    };
    for one in drawn.flatten() {
        let at = one.path();
        let Some(stem) = at.file_stem().and_then(|it| it.to_str()) else {
            continue;
        };
        let held = ["heic", "HEIC"]
            .iter()
            .any(|ending| attachments.join(format!("{stem}.{ending}")).is_file());
        if !held {
            let _ = std::fs::remove_file(&at);
        }
    }
}

// Its own folder, so the caller can take it away whole once the photo is kept.
pub fn reshaped(from: &Path, named: &str, light: bool) -> Option<PathBuf> {
    let room = std::env::temp_dir().join(format!(
        "tisty-reshaped-{}-{}",
        std::process::id(),
        TURNS.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&room).ok()?;
    let into = room.join(named);
    let quality = if light { LIGHT_QUALITY } else { FULL_QUALITY };
    let longest = light.then_some(LONGEST);
    let made = Current.written(from, &into, quality, longest);
    if made && into.is_file() {
        return Some(into);
    }
    let _ = std::fs::remove_dir_all(&room);
    None
}
