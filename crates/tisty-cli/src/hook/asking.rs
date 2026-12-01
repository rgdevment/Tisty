use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};

use super::call::{Call, Leaving};
use super::command::written;
use super::marks::{Mark, Session};
use super::outside::{Here, depends_on_where_it_runs};

const FOLDERS_A_SESSION: usize = 3;
const CARDS: &str = "outside-cards";

pub fn asked(
    session: &Session,
    here: &Here,
    call: &Call,
    tool: Option<&str>,
    by: &str,
    at: i128,
) -> Option<&'static str> {
    // Claimed before it speaks, so a mark that cannot be kept never asks twice.
    let (files, said) = match call.leaving(tool) {
        Leaving::Nothing => return None,
        Leaving::Card if session.marks().wrote.is_some() => return None,
        Leaving::Card => {
            return session.claim(CARDS).then(|| {
                session.mark(Mark::Asked, at);
                crate::mcp::CARD_LEFT_OUTSIDE
            });
        }
        Leaving::File(path) => {
            let file = here.left_outside(&path, call.cwd())?;
            let said = told(
                by,
                crate::mcp::FILE_LEFT_OUTSIDE,
                crate::mcp::FILE_LEFT_OUTSIDE_FOR_AN_AGENT,
            );
            (vec![file], said)
        }
        Leaving::Command(command) => {
            let said = told(
                by,
                crate::mcp::COMMAND_LEAVES_OUTSIDE,
                crate::mcp::COMMAND_LEAVES_OUTSIDE_FOR_AN_AGENT,
            );
            (by_command(here, &command, call.cwd()), said)
        }
    };
    let folder = files.first()?.parent()?;
    if !first_there(session, by, folder) {
        files.iter().for_each(|file| session.left(file));
        return None;
    }
    session.mark(Mark::Asked, at);
    Some(said)
}

fn told(by: &str, to_the_agent: &'static str, to_a_helper: &'static str) -> &'static str {
    match by.is_empty() {
        true => to_the_agent,
        false => to_a_helper,
    }
}

fn by_command(here: &Here, command: &str, cwd: &str) -> Vec<PathBuf> {
    written(command)
        .into_iter()
        .filter(|one| !(one.moved && depends_on_where_it_runs(&one.path)))
        .filter_map(|one| here.left_outside_in_shell(&one.path, cwd))
        .collect()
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

fn budget(by: &str, one: usize) -> String {
    match by.is_empty() {
        true => format!("outside-{one}"),
        false => format!("outside-{}-{one}", hashed(by)),
    }
}

fn print(by: &str, folder: &Path) -> String {
    let said = folder.to_string_lossy();
    let said = match cfg!(windows) {
        true => said.to_lowercase(),
        false => said.into_owned(),
    };
    match by.is_empty() {
        true => format!("outside-{}", hashed(&said)),
        false => format!("outside-{}", hashed(&format!("{by}\n{said}"))),
    }
}

pub fn hashed(said: &str) -> String {
    let mut hasher = DefaultHasher::new();
    said.hash(&mut hasher);
    format!("{:016x}", hasher.finish())
}

#[cfg(test)]
#[path = "asking_test.rs"]
mod tests;
