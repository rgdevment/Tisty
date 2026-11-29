use std::path::{Path, PathBuf};

const FOLDER: &str = "hooks-ran";

pub fn record(cache: &Path, client: &str, at: i128) {
    let Some(file) = file_of(cache, client) else {
        return;
    };
    if std::fs::create_dir_all(cache.join(FOLDER)).is_err() {
        return;
    }
    let aside = file.with_extension(format!("{}.tmp", std::process::id()));
    if std::fs::write(&aside, at.to_string()).is_err() || std::fs::rename(&aside, &file).is_err() {
        let _ = std::fs::remove_file(&aside);
    }
}

pub fn last(cache: &Path, client: &str) -> Option<jiff::Timestamp> {
    let said = std::fs::read_to_string(file_of(cache, client)?).ok()?;
    let at: i128 = said.trim().parse().ok()?;
    jiff::Timestamp::from_nanosecond(at).ok()
}

fn file_of(cache: &Path, client: &str) -> Option<PathBuf> {
    let named = !client.is_empty()
        && client
            .chars()
            .all(|one| one.is_ascii_lowercase() || one.is_ascii_digit() || one == '-');
    named.then(|| cache.join(FOLDER).join(client))
}

#[cfg(test)]
#[path = "hook_ran_test.rs"]
mod tests;
