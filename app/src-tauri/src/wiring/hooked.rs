use std::path::PathBuf;

use super::hook_clients::Wired;
use super::hooks::{self, Hooks, Kind};
use super::opencode_plugin as plugin;
use super::places::Place;
use super::user_hooks;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hooked {
    Json(Kind),
    Plugin,
}

impl Hooked {
    pub fn of(client: &str) -> Option<Self> {
        match client == plugin::CLIENT {
            true => Some(Hooked::Plugin),
            false => hooks::kind(client).map(Hooked::Json),
        }
    }

    pub fn file(self, place: &Place) -> Option<PathBuf> {
        match self {
            Hooked::Json(kind) => kind.file(place),
            Hooked::Plugin => plugin::file(place),
        }
    }

    pub fn seen(self, place: &Place) -> Option<Hooks> {
        match self {
            Hooked::Json(kind) => hooks::seen(kind, place),
            Hooked::Plugin => plugin::seen(place),
        }
    }

    pub fn hooked(self, text: &str) -> bool {
        match self {
            Hooked::Json(kind) => hooks::hooked(kind, text),
            Hooked::Plugin => plugin::hooked(text),
        }
    }

    pub fn apart_here(self, text: &str, place: &Place) -> bool {
        match self {
            Hooked::Json(kind) => hooks::apart_here(kind, text, place),
            Hooked::Plugin => plugin::apart(text),
        }
    }

    pub fn with(self, text: &str, place: &Place, skill_use: bool) -> Option<String> {
        match self {
            Hooked::Json(kind) => hooks::with_skill_use(kind, text, place, skill_use),
            Hooked::Plugin => plugin::with_skill_use(text, place, skill_use),
        }
    }

    pub fn refreshed(self, text: &str, place: &Place, skill_use: bool) -> Option<String> {
        match self {
            Hooked::Json(kind) => hooks::refreshed_skill_use(kind, text, place, skill_use),
            Hooked::Plugin => plugin::refreshed_skill_use(text, place, skill_use),
        }
    }

    pub fn taken_away(self, text: &str, before: Option<&str>) -> Option<String> {
        match self {
            Hooked::Json(kind) => hooks::taken_away(kind, text, before),
            Hooked::Plugin => Some(String::new()),
        }
    }

    pub fn pruned(self, text: String, before: Option<&str>) -> Option<String> {
        match self {
            Hooked::Json(kind) => hooks::pruned(kind, text, before),
            Hooked::Plugin => Some(text),
        }
    }

    pub fn left_in(self, text: &str) -> bool {
        match self {
            Hooked::Json(kind) => hooks::left_in(kind, text),
            Hooked::Plugin => !text.trim().is_empty(),
        }
    }

    pub fn without_those(
        self,
        text: &str,
        place: &Place,
        said: &[String],
        before: Option<&str>,
    ) -> Option<String> {
        match self {
            Hooked::Json(kind) => hooks::without_those(kind, text, place, said, before),
            Hooked::Plugin => None,
        }
    }

    pub fn repointed(self, text: &str, place: &Place, said: &[String]) -> Option<String> {
        match self {
            Hooked::Json(kind) => hooks::repointed(kind, text, place, said),
            Hooked::Plugin => plugin::repointed(text, place, said),
        }
    }

    pub fn theirs_repointed(self, own: String, place: &Place, said: &[String]) -> String {
        match self {
            Hooked::Json(kind) => user_hooks::repointed(kind, &own, place, said).unwrap_or(own),
            Hooked::Plugin => own,
        }
    }

    pub fn gone_when(self, was: &str, now: &str) -> bool {
        match self {
            Hooked::Json(kind) => now != was && hooks::alone(kind) && hooks::emptied(now),
            Hooked::Plugin => now.is_empty() && !was.is_empty(),
        }
    }
}

#[cfg(test)]
#[path = "hooked_test.rs"]
mod tests;
