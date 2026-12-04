#![cfg_attr(not(windows), allow(dead_code))]

use crate::update::{self, Ahead, Coming, Ready};

/// A shop that answers it has nothing is not a shop that never answered: the first means this copy
/// is current, the second that nothing is known and the old wording still stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Shelf {
    /// The offer carries no number: the package it names is the one installed here.
    Waiting,
    /// Already on this machine, staged beside the copy in use, and it takes over when this one
    /// closes. Nothing left to download, so nothing to offer but the closing.
    Landed(String),
    Queued,
    /// In its queue, stopped for a reason that quitting Tisty will not clear.
    Paused,
    Current,
    Silent,
    /// Installed by other means, so the Store will never have an update for it.
    NotSold,
}

/// What the last look wrote down, and whether the Store itself made the offer.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Memory {
    pub version: Option<String>,
    pub offered: Option<bool>,
}

/// What a look comes to: what the window is told and what stays written for the next one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verdict {
    pub ready: Option<Ready>,
    pub memory: Memory,
    pub unanswered: bool,
}

impl Verdict {
    /// A look nobody pressed for has nobody to tell that the Store did not answer.
    pub fn refused(&self, pressed: bool) -> bool {
        pressed && self.unanswered
    }
}

/// Only a press is waited for, and not when the catalog says there is nothing to wait for.
pub fn waits(pressed: bool, ahead: &Ahead) -> bool {
    pressed && *ahead != Ahead::Nothing
}

/// An offer with no number is not kept: nothing would say when it stopped being true.
pub fn last_said(now: &str, was: &Memory) -> Option<Ready> {
    let version = was
        .version
        .as_deref()
        .filter(|one| update::later(now, one))?;
    Some(match was.offered? {
        true => update::from_the_shop(Some(version)),
        false => update::on_its_way(Some(version), Coming::NotYet),
    })
}

pub fn verdict(shelf: Shelf, ahead: Ahead, now: &str, was: Memory) -> Verdict {
    let number = match &ahead {
        Ahead::Is(version) => Some(version.clone()),
        Ahead::Nothing => None,
        Ahead::Unheard => was.version.clone().filter(|one| update::later(now, one)),
    };
    let told = |ready: Ready, version: Option<String>, offered: bool| Verdict {
        ready: Some(ready),
        memory: Memory {
            version,
            offered: Some(offered),
        },
        unanswered: false,
    };
    let none = |unanswered: bool| Verdict {
        ready: None,
        memory: Memory::default(),
        unanswered,
    };
    match (shelf, ahead) {
        (Shelf::Waiting, _) => told(update::from_the_shop(number.as_deref()), number, true),
        (Shelf::Landed(version), _) => {
            let landed = Ready {
                installs: false,
                ..update::from_the_shop(Some(&version))
            };
            told(landed, Some(version), true)
        }
        (Shelf::Queued, _) => told(
            update::on_its_way(number.as_deref(), Coming::Queued),
            number,
            false,
        ),
        (Shelf::Paused, _) => told(
            update::on_its_way(number.as_deref(), Coming::Paused),
            number,
            false,
        ),
        (Shelf::NotSold, _) => none(false),
        (_, Ahead::Is(version)) => told(
            update::on_its_way(Some(&version), Coming::NotYet),
            Some(version),
            false,
        ),
        (Shelf::Current, Ahead::Nothing) => none(false),
        // Nothing newer is listed, so of what was remembered only the Store's own offer can stand.
        (Shelf::Silent, Ahead::Nothing) if was.offered != Some(true) => none(true),
        // The Store just said it has no offer, so only a coming version it never spoke for stands.
        (Shelf::Current, Ahead::Unheard) if was.offered != Some(false) => none(false),
        (shelf, _) => Verdict {
            ready: last_said(now, &was),
            memory: was,
            unanswered: shelf == Shelf::Silent,
        },
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Trouble {
    Gone,
    Stopped,
    Failed(String),
}

/// The Store counts the download as the first four fifths of the errand and the install as the
/// rest, so what it hands over is stretched back into a download of its own.
const DOWNLOADED: f64 = 0.8;

pub fn step(far: f64) -> (&'static str, u64) {
    if far >= DOWNLOADED {
        return ("installing", 100);
    }
    ("getting", (far.max(0.0) / DOWNLOADED * 100.0) as u64)
}

#[cfg(test)]
#[path = "shop_test.rs"]
mod tests;
