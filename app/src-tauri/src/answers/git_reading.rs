use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::Serialize;
use tisty_core::local_git::{self, Chosen, Line, Reading};

use crate::{Answer, Refusal, Session, held};

#[derive(Debug, Serialize)]
#[serde(tag = "found", rename_all = "camelCase")]
pub enum PrCommits {
    NoFolder,
    Read { folder: String, line: Line },
    Missing { folder: String },
    Unread { folder: String },
    NoGit { folder: String },
}

#[derive(Debug, Serialize)]
#[serde(tag = "chosen", rename_all = "camelCase")]
pub enum RepoChosen {
    Kept { folder: String },
    Other { origin: Option<String> },
    NoRepo,
}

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
        return PrCommits::NoFolder;
    };
    let folder = root.display().to_string();
    match local_git::commits(&root, branch, commit) {
        Reading::Read(line) => PrCommits::Read { folder, line },
        Reading::Missing => PrCommits::Missing { folder },
        Reading::Unread => PrCommits::Unread { folder },
        Reading::NoGit => PrCommits::NoGit { folder },
    }
}

pub fn chosen_in(cache: &Path, repo: &str, folder: &Path) -> Answer<RepoChosen> {
    Ok(match local_git::choose(cache, repo, folder)? {
        Chosen::Kept(root) => RepoChosen::Kept {
            folder: root.display().to_string(),
        },
        Chosen::Other(origin) => RepoChosen::Other { origin },
        Chosen::NoRepo => RepoChosen::NoRepo,
    })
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
