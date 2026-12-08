use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::Serialize;
use tisty_core::local_git::{self, Chosen, Line, Reading};
use tisty_platform::Facts;

use crate::{Answer, Refusal, Session, held};

#[derive(Debug, Serialize)]
#[serde(tag = "found", rename_all = "camelCase")]
pub enum PrCommits {
    NoFolder,
    Read { folder: String, line: Line },
    Missing { folder: String },
    Unread { folder: String },
    NoGit { folder: String },
    Denied { folder: String },
    OtherOwner { folder: String, allow: String },
}

#[derive(Debug, Serialize)]
#[serde(tag = "chosen", rename_all = "camelCase")]
pub enum RepoChosen {
    Kept { folder: String },
    Other { origin: Option<String> },
    NoRepo,
    Denied,
}

const FILES_PAGE: &str =
    "x-apple.systempreferences:com.apple.preference.security?Privacy_FilesAndFolders";

fn cache_of(session: &Mutex<Session>) -> PathBuf {
    held(session).paths.cache().to_path_buf()
}

pub fn commits_in(
    cache: &Path,
    repo: &str,
    branch: Option<&str>,
    commit: Option<&str>,
) -> PrCommits {
    let Some(root) = local_git::found(cache, repo) else {
        return match local_git::denied_in(cache, repo) {
            Some(shut) => PrCommits::Denied {
                folder: shut.display().to_string(),
            },
            None => PrCommits::NoFolder,
        };
    };
    let folder = root.display().to_string();
    match read_twice(|| local_git::commits(&root, branch, commit)) {
        Reading::Read(line) => PrCommits::Read { folder, line },
        Reading::Missing => PrCommits::Missing { folder },
        Reading::Unread => PrCommits::Unread { folder },
        Reading::NoGit => PrCommits::NoGit { folder },
        Reading::Denied => PrCommits::Denied { folder },
        Reading::OtherOwner(allow) => PrCommits::OtherOwner { folder, allow },
    }
}

// A cold first git (its program and the repo not yet in memory) can outlast the wait; asked again,
// it answers warm. Only the app's reading waits twice: the hook keeps its single wait.
pub(crate) fn read_twice(read: impl Fn() -> Reading) -> Reading {
    match read() {
        Reading::Unread => read(),
        other => other,
    }
}

pub fn chosen_in(cache: &Path, repo: &str, folder: &Path) -> Answer<RepoChosen> {
    Ok(match local_git::choose(cache, repo, folder)? {
        Chosen::Kept(root) => RepoChosen::Kept {
            folder: root.display().to_string(),
        },
        Chosen::Other(origin) => RepoChosen::Other { origin },
        Chosen::NoRepo => RepoChosen::NoRepo,
        Chosen::Denied => RepoChosen::Denied,
    })
}

// Tisty never changes the system's own switches; it only opens the page where the person does.
#[tauri::command]
pub fn open_files_settings() -> Answer<()> {
    if tisty_platform::Current::NAME != "macOS" {
        return Err(Refusal::of("cannotOpen"));
    }
    tauri_plugin_opener::open_url(FILES_PAGE, None::<&str>)
        .map_err(|_| Refusal::about("cannotOpen", FILES_PAGE.to_string()))
}

#[tauri::command]
pub async fn pr_commits(
    session: tauri::State<'_, Mutex<Session>>,
    repo: String,
    branch: Option<String>,
    commit: Option<String>,
) -> Answer<PrCommits> {
    let cache = cache_of(&session);
    tauri::async_runtime::spawn_blocking(move || {
        commits_in(&cache, &repo, branch.as_deref(), commit.as_deref())
    })
    .await
    .map_err(|_| Refusal::of("internal"))
}

#[tauri::command]
pub async fn repo_choose(
    session: tauri::State<'_, Mutex<Session>>,
    repo: String,
    folder: String,
) -> Answer<RepoChosen> {
    let cache = cache_of(&session);
    tauri::async_runtime::spawn_blocking(move || chosen_in(&cache, &repo, Path::new(&folder)))
        .await
        .map_err(|_| Refusal::of("internal"))?
}

#[cfg(test)]
#[path = "git_reading_test.rs"]
mod tests;
