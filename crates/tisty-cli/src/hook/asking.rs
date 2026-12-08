use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};
use tisty_platform::{Current, Facts};

use super::call::{Call, Leaving};
use super::command::{Written, handed_to_git, written};
use super::left;
use super::marks::{Mark, Session};
use super::outside::{Here, depends_on_where_it_runs};

const FOLDERS_A_SESSION: usize = 3;
const FILES_A_SESSION: usize = 8;
const CARDS: &str = "outside-cards";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Asked {
    Stopped(&'static str),
    Told(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Writer<'a> {
    Known(&'a str),
    Unseen,
}

pub fn asked(
    session: &Session,
    here: &Here,
    call: &Call,
    tool: Option<&str>,
    writer: Writer,
    at: i128,
) -> Option<Asked> {
    // Claimed before it speaks, so a mark that cannot be kept never asks twice.
    let helped = matches!(writer, Writer::Known(by) if !by.is_empty());
    let (files, said) = match call.leaving(tool) {
        Leaving::Nothing => return None,
        Leaving::Card if session.marks().wrote.is_some() => return None,
        Leaving::Card => {
            return session.claim(CARDS).then(|| {
                session.mark(Mark::Asked, at);
                Asked::Stopped(crate::mcp::CARD_LEFT_OUTSIDE)
            });
        }
        Leaving::File(path) => {
            let file = here.left_outside(&path, call.cwd())?;
            let said = match helped {
                true => crate::mcp::FILE_LEFT_OUTSIDE_FOR_AN_AGENT,
                false => crate::mcp::FILE_LEFT_OUTSIDE,
            };
            (vec![file], said)
        }
        Leaving::Command(command) => {
            let said = match helped {
                true => crate::mcp::COMMAND_LEAVES_OUTSIDE_FOR_AN_AGENT,
                false => crate::mcp::COMMAND_LEAVES_OUTSIDE,
            };
            (by_command(here, &command, call.cwd()), said)
        }
    };
    let first = match writer {
        Writer::Known(by) => first_there(session, by, files.first()?.parent()?),
        Writer::Unseen => first_of(session, &files),
    };
    if !first {
        files.iter().for_each(|file| session.left(file));
        return told(session, &files);
    }
    files.iter().for_each(|file| {
        session.claim(&told_key(file));
    });
    // The question is the folder's, so only the file it was asked about can give it back.
    session.claim(&spent_key(by_of(writer), files.first()?));
    session.mark(Mark::Asked, at);
    Some(Asked::Stopped(said))
}

// A file the agent was asked about and wrote anyway is its answer, so only one never asked about is told.
fn told(session: &Session, files: &[PathBuf]) -> Option<Asked> {
    let unasked: Vec<String> = files
        .iter()
        .filter(|file| session.claim(&told_key(file)))
        .map(|file| file.display().to_string())
        .collect();
    (!unasked.is_empty()).then(|| {
        Asked::Told(format!(
            "This leaves {} outside any repository. {}",
            unasked.join(", "),
            crate::mcp::LEFT_OUTSIDE_UNASKED
        ))
    })
}

fn told_key(file: &Path) -> String {
    format!("told-{}", keyed(file))
}

pub fn may_ask(here: &Here, call: &Call, tool: Option<&str>) -> bool {
    match call.leaving(tool) {
        Leaving::Nothing => false,
        Leaving::Card => true,
        Leaving::File(path) => here.may_leave(&path, call.cwd()),
        Leaving::Command(command) => placeable(&command)
            .any(|one| here.may_leave_in_shell(&landing(here, &one, call.cwd()), call.cwd())),
    }
}

// A file the same command hands to `git` or `gh` is a message or a body, never a note left behind.
fn by_command(here: &Here, command: &str, cwd: &str) -> Vec<PathBuf> {
    let read: Vec<String> = handed(here, command, cwd)
        .iter()
        .map(|one| keyed(one))
        .collect();
    placeable(command)
        .filter_map(|one| here.left_outside_in_shell(&landing(here, &one, cwd), cwd))
        .filter(|file| !read.contains(&keyed(file)))
        .collect()
}

fn handed(here: &Here, command: &str, cwd: &str) -> Vec<PathBuf> {
    handed_to_git(command)
        .into_iter()
        .filter(|one| !(one.moved && depends_on_where_it_runs(&one.path)))
        .filter_map(|one| here.at_in_shell(&one.path, cwd))
        .collect()
}

/// After a command ran: a loose file it handed to `git` or `gh` leaves the end of the turn's list,
/// and when its folder's question was spent on it, that question comes back.
pub fn handed_later(session: &Session, here: &Here, command: &str, cwd: &str, writer: Writer) {
    let left: Vec<String> = session.left_files().iter().map(|one| keyed(one)).collect();
    for file in handed(here, command, cwd) {
        if left.contains(&keyed(&file)) {
            left::brought_in(session, &file);
        }
        let by = by_of(writer);
        let spent = spent_key(by, &file);
        if !session.claimed(&spent) {
            continue;
        }
        session.release(&spent);
        match writer {
            Writer::Known(by) => {
                let Some(folder) = file.parent() else {
                    continue;
                };
                if session.claimed(&print(by, folder)) {
                    session.release(&print(by, folder));
                    give_back(session, FOLDERS_A_SESSION, |one| budget(by, one));
                }
            }
            Writer::Unseen => give_back(session, FILES_A_SESSION, |one| {
                format!("outside-file-{one}")
            }),
        }
    }
}

fn give_back(session: &Session, of: usize, key: impl Fn(usize) -> String) {
    if let Some(one) = (0..of).rev().find(|one| session.claimed(&key(*one))) {
        session.release(&key(one));
    }
}

fn by_of<'a>(writer: Writer<'a>) -> &'a str {
    match writer {
        Writer::Known(by) => by,
        Writer::Unseen => "",
    }
}

fn spent_key(by: &str, file: &Path) -> String {
    format!("spent-{}", hashed(&format!("{by}\n{}", lowered(file))))
}

fn landing(here: &Here, one: &Written, cwd: &str) -> String {
    match &one.copied {
        Some(name) if here.is_folder_in_shell(&one.path, cwd) => {
            format!("{}/{name}", one.path.trim_end_matches(['/', '\\']))
        }
        _ => one.path.clone(),
    }
}

fn placeable(command: &str) -> impl Iterator<Item = Written> {
    written(command)
        .into_iter()
        .filter(|one| !(one.moved && depends_on_where_it_runs(&one.path)))
}

fn first_there(session: &Session, by: &str, folder: &Path) -> bool {
    let asked_above = folder
        .ancestors()
        .skip(1)
        .any(|one| session.claimed(&print(by, one)));
    !asked_above
        && session.claim(&print(by, folder))
        && (0..FOLDERS_A_SESSION).any(|one| session.claim(&budget(by, one)))
}

fn first_of(session: &Session, files: &[PathBuf]) -> bool {
    let fresh = files
        .iter()
        .filter(|file| session.claim(&format!("outside-file-{}", keyed(file))))
        .count();
    fresh > 0 && (0..FILES_A_SESSION).any(|one| session.claim(&format!("outside-file-{one}")))
}

fn budget(by: &str, one: usize) -> String {
    match by.is_empty() {
        true => format!("outside-{one}"),
        false => format!("outside-{}-{one}", hashed(by)),
    }
}

fn print(by: &str, folder: &Path) -> String {
    let said = keyed(folder);
    match by.is_empty() {
        true => format!("outside-{said}"),
        false => format!("outside-{}", hashed(&format!("{by}\n{}", lowered(folder)))),
    }
}

pub fn keyed(at: &Path) -> String {
    hashed(&lowered(at))
}

fn lowered(at: &Path) -> String {
    let said = at.to_string_lossy();
    match Current::PATHS_FOLD_CASE {
        true => said.to_lowercase(),
        false => said.into_owned(),
    }
}

fn hashed(said: &str) -> String {
    let mut hasher = DefaultHasher::new();
    said.hash(&mut hasher);
    format!("{:016x}", hasher.finish())
}

#[cfg(test)]
#[path = "asking_test.rs"]
mod tests;
