//! What the person chose for a type a plugin declares: held by the document's mark and the log alone,
//! so it rules with that plugin off, stopped, removed, changed or never here.

use std::borrow::Cow;
use std::path::Path;

use super::{Agents, DIARY, DOC, Effective, IDEAS, Index, Indices, Plugins, Policy, Share, Sight};
use super::{class_held, floor, of};
use crate::State;
use crate::event::{DeviceId, Said};
use crate::model::Kept;

/// Only a plugin's type has a slash in its name; Tisty's own classes never do.
pub fn of_a_plugin(kind: &str) -> bool {
    kind.contains('/')
}

/// Every type of a plugin the person has chosen for, whether or not that plugin is here.
pub fn chosen(state: &State) -> impl Iterator<Item = &str> {
    state
        .policies
        .kinds
        .keys()
        .map(String::as_str)
        .filter(|kind| of_a_plugin(kind))
}

impl Indices {
    fn both(self, other: Self) -> Self {
        Self {
            brain: self.brain && other.brain,
            alike: self.alike && other.alike,
            review: self.review && other.review,
            forgotten: self.forgotten && other.forgotten,
        }
    }
}

impl Effective {
    pub(super) fn said_over(self, said: Policy) -> Self {
        Self {
            agents: said.agents.unwrap_or(self.agents),
            share: said.share.unwrap_or(self.share),
            plugins: said.plugins.unwrap_or(self.plugins),
            indices: said.indices.unwrap_or(self.indices),
            notes: said.notes.unwrap_or(self.notes),
        }
    }

    fn tightest(self, other: Self) -> Self {
        Self {
            agents: self.agents.min(other.agents),
            share: self.share.min(other.share),
            plugins: self.plugins.min(other.plugins),
            indices: self.indices.both(other.indices),
            notes: self.notes && other.notes,
        }
    }

    /// Whether anything is let through here that `other` holds back.
    pub fn looser_than(self, other: Self) -> bool {
        self.tightest(other) != self
    }

    pub fn sight(self) -> Sight {
        match self.agents {
            Agents::Open => Sight::Shown,
            Agents::Ask => Sight::Asks,
            Agents::Closed => Sight::Hidden,
        }
    }

    pub fn counts(self, index: Index) -> bool {
        match index {
            Index::Brain => self.indices.brain,
            Index::Alike => self.indices.alike,
            Index::Review => self.indices.review,
            Index::Forgotten => self.indices.forgotten,
        }
    }

    pub fn shared(self) -> bool {
        self.share == Share::Yes
    }
}

/// Whether a note settles marks nobody read: once a type is chosen for, a document is held as if it carried them all until then.
pub fn settles(state: &State, kept: &Kept, said: &Said) -> bool {
    kept.kinds.is_none() && said.kinds.is_some() && chosen(state).next().is_some()
}

/// What rules a document that carries these marks: the tightest of what was chosen for each, and a mark nobody chose for counts for nothing.
pub fn of_marks(state: &State, marks: &[String]) -> Effective {
    ruled(state, marks).unwrap_or_else(|| of(state, DOC))
}

fn ruled(state: &State, marks: &[String]) -> Option<Effective> {
    marks
        .iter()
        .filter(|mark| state.policies.kinds.contains_key(*mark))
        .map(|mark| of(state, mark))
        .reduce(Effective::tightest)
}

// Read from disk only when the log never said, and by whoever already knows that a choice stands.
fn marks_on<'a>(root: &Path, kept: &'a Kept) -> Cow<'a, [String]> {
    match &kept.kinds {
        Some(said) => Cow::Borrowed(said),
        None => Cow::Owned(
            crate::docs::read(root, &kept.file)
                .map(|body| tisty_markdown::front::kinds(&body))
                .unwrap_or_default(),
        ),
    }
}

// A page holds to its document's marks too, but only to close: hanging it under one opens nothing.
fn with_its_document<'a>(
    state: &'a State,
    kept: &'a Kept,
    marks: impl Fn(&'a Kept) -> Cow<'a, [String]>,
) -> Effective {
    let own = of_marks(state, &marks(kept));
    kept.page_of
        .and_then(|up| state.docs.get(&up))
        .and_then(|up| ruled(state, &marks(up)))
        .map_or(own, |up| own.tightest(up))
}

/// What rules a document of a class already judged.
pub fn held_as(root: &Path, state: &State, kept: &Kept, class: &str) -> Effective {
    if class != DOC || chosen(state).next().is_none() {
        return of(state, class);
    }
    with_its_document(state, kept, |one| marks_on(root, one))
}

pub fn held(root: &Path, state: &State, kept: &Kept) -> Effective {
    held_as(root, state, kept, class_held(root, state, kept))
}

/// As [`held_as`], on the log alone: a document whose marks nobody read yet is held as if it carried every type chosen for.
pub fn held_unread(state: &State, kept: &Kept, class: &str) -> Effective {
    if class != DOC || chosen(state).next().is_none() {
        return of(state, class);
    }
    with_its_document(state, kept, |one| said_or_all(state, one))
}

fn said_or_all<'a>(state: &State, kept: &'a Kept) -> Cow<'a, [String]> {
    match &kept.kinds {
        Some(said) => Cow::Borrowed(said),
        None => Cow::Owned(chosen(state).map(str::to_owned).collect()),
    }
}

fn with_what_it_hangs_from<'a>(state: &'a State, kept: &'a Kept) -> impl Iterator<Item = &'a Kept> {
    std::iter::once(kept).chain(kept.page_of.and_then(|up| state.docs.get(&up)))
}

pub fn kept_by(state: &State, kept: &Kept, class: &str) -> Vec<String> {
    let own = |kind: &str| of(state, kind).plugins == Plugins::Own;
    if class != DOC {
        return own(class).then(|| class.to_owned()).into_iter().collect();
    }
    let mut by: Vec<String> = with_what_it_hangs_from(state, kept)
        .flat_map(|one| said_or_all(state, one).into_owned())
        .filter(|mark| state.policies.kinds.contains_key(mark) && own(mark))
        .collect();
    by.sort();
    by.dedup();
    by
}

pub fn types_of(state: &State, kept: &Kept, class: &str) -> Vec<String> {
    if class != DOC {
        return vec![class.to_owned()];
    }
    with_what_it_hangs_from(state, kept)
        .filter_map(|one| one.kinds.as_ref())
        .flatten()
        .cloned()
        .collect()
}

fn every_class(state: &State) -> impl Iterator<Item = &str> {
    [DOC, IDEAS, DIARY].into_iter().chain(chosen(state))
}

pub(super) fn all_shown(state: &State) -> bool {
    every_class(state).all(|class| of(state, class).sight() == Sight::Shown)
}

/// Whether any document at all may be one an agent has to ask about.
pub fn asks_about_any(state: &State) -> bool {
    every_class(state).any(|class| of(state, class).sight() == Sight::Asks)
}

pub(super) fn under(state: &State, kind: &str) -> Effective {
    match of_a_plugin(kind) {
        true => of(state, DOC),
        false => floor(kind),
    }
}

/// The marks a document is left with by what a body said of it.
pub(crate) fn marks_left(
    state: &State,
    device: &DeviceId,
    kept: &Kept,
    said: &Said,
) -> Option<Vec<String>> {
    let Some(now) = &said.kinds else {
        // A build that never read marks wrote another body: the ones known stay, and none known is no longer known.
        let another = said.print.is_some() && said.print != kept.print;
        return kept
            .kinds
            .clone()
            .filter(|marks| !another || !marks.is_empty());
    };
    let mut marks = now.clone();
    let again = said.print.is_some() && said.print == kept.print;
    if state.assistants.contains(device) || again {
        // What the person chose for holds even if an assistant took the line away, also when that body is read back.
        marks.extend(
            kept.kinds
                .iter()
                .flatten()
                .filter(|mark| state.policies.kinds.contains_key(*mark))
                .cloned(),
        );
        marks.sort();
        marks.dedup();
    }
    Some(marks)
}

#[cfg(test)]
#[path = "marked_test.rs"]
mod tests;
