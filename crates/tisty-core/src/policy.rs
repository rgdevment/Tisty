use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::State;
use crate::event::{DeviceId, Event};
use crate::model::{DocId, Kept};

pub mod asks;
pub mod marked;

/// A `doc.policy` dated before this decides nothing, so a log replayed by any build lands the same way.
pub const POLICY_FROM: jiff::Timestamp = jiff::Timestamp::constant(1_801_440_000, 0);

pub const POLICY_SINCE: &str = "1.61.0";

pub const DOC: &str = "doc";
pub const DIARY: &str = "diary";
pub const IDEAS: &str = "ideas";
/// A task's page, its steps' pages and what AGENTS holds: Tisty's own, which no word on a class reaches.
pub const TISTY: &str = "tisty";

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Agents {
    Closed,
    Ask,
    Open,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Share {
    Never,
    Yes,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Plugins {
    Hidden,
    Own,
    Visible,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Indices {
    pub brain: bool,
    pub alike: bool,
    pub review: bool,
    pub forgotten: bool,
}

impl Indices {
    /// The names a word on a policy gives them by, in one order.
    pub fn named(self) -> Vec<&'static str> {
        [
            (self.brain, "brain"),
            (self.alike, "alike"),
            (self.review, "review"),
            (self.forgotten, "forgotten"),
        ]
        .into_iter()
        .filter_map(|(on, name)| on.then_some(name))
        .collect()
    }

    pub const ALL: Self = Self {
        brain: true,
        alike: true,
        review: true,
        forgotten: true,
    };
    pub const NONE: Self = Self {
        brain: false,
        alike: false,
        review: false,
        forgotten: false,
    };
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Policy {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agents: Option<Agents>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub share: Option<Share>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plugins: Option<Plugins>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub indices: Option<Indices>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<bool>,
}

impl Policy {
    fn laid_over(self, under: Self) -> Self {
        Self {
            agents: self.agents.or(under.agents),
            share: self.share.or(under.share),
            plugins: self.plugins.or(under.plugins),
            indices: self.indices.or(under.indices),
            notes: self.notes.or(under.notes),
        }
    }
}

// A known op that fails to parse refuses the whole store, so an axis said in an unknown way reads as its most closed value.
impl From<Value> for Policy {
    fn from(said: Value) -> Self {
        let axis = |key: &str| said.get(key).filter(|one| !one.is_null());
        let word = |key: &str| axis(key).map(|one| one.as_str().unwrap_or_default());
        Self {
            agents: word("agents").map(|one| match one {
                "open" => Agents::Open,
                "ask" => Agents::Ask,
                _ => Agents::Closed,
            }),
            share: word("share").map(|one| match one {
                "yes" => Share::Yes,
                _ => Share::Never,
            }),
            plugins: word("plugins").map(|one| match one {
                "visible" => Plugins::Visible,
                "own" => Plugins::Own,
                _ => Plugins::Hidden,
            }),
            indices: axis("indices").map(indices_said),
            notes: axis("notes").map(|one| one.as_bool() == Some(true)),
        }
    }
}

fn indices_said(said: &Value) -> Indices {
    let Some(names) = said.as_array() else {
        return Indices::NONE;
    };
    let mut counted = Indices::NONE;
    for name in names {
        match name.as_str() {
            Some("brain") => counted.brain = true,
            Some("alike") => counted.alike = true,
            Some("review") => counted.review = true,
            Some("forgotten") => counted.forgotten = true,
            _ => return Indices::NONE,
        }
    }
    counted
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(from = "Value")]
pub struct Word(pub Policy);

// Written as it is read back: indices by name, so a word replayed anywhere lands the same.
impl Serialize for Word {
    fn serialize<S: serde::Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        let said = self.0;
        let mut out = serde_json::Map::new();
        let mut put = |key: &str, value: Option<Value>| {
            if let Some(value) = value {
                out.insert(key.to_owned(), value);
            }
        };
        put("agents", said.agents.map(|one| json_of(&one)));
        put("share", said.share.map(|one| json_of(&one)));
        put("plugins", said.plugins.map(|one| json_of(&one)));
        put("indices", said.indices.map(|one| Value::from(one.named())));
        put("notes", said.notes.map(Value::Bool));
        Value::Object(out).serialize(to)
    }
}

fn json_of(one: &impl Serialize) -> Value {
    serde_json::to_value(one).unwrap_or(Value::Null)
}

impl From<Value> for Word {
    fn from(said: Value) -> Self {
        Self(Policy::from(said))
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Declared {
    pub kind: String,
    #[serde(default)]
    pub d: Word,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Policies {
    #[serde(default)]
    pub kinds: BTreeMap<String, Policy>,
    #[serde(default)]
    pub told_by_doc_policy: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Effective {
    pub agents: Agents,
    pub share: Share,
    pub plugins: Plugins,
    pub indices: Indices,
    pub notes: bool,
}

pub fn floor(kind: &str) -> Effective {
    match kind {
        DIARY => Effective {
            agents: Agents::Closed,
            share: Share::Never,
            plugins: Plugins::Own,
            indices: Indices::NONE,
            notes: false,
        },
        IDEAS => Effective {
            agents: Agents::Open,
            share: Share::Never,
            plugins: Plugins::Visible,
            indices: Indices {
                forgotten: false,
                ..Indices::ALL
            },
            notes: true,
        },
        _ => Effective {
            agents: Agents::Open,
            share: Share::Yes,
            plugins: Plugins::Visible,
            indices: Indices::ALL,
            notes: true,
        },
    }
}

/// What a word leaves unsaid falls to the floor of its class, and for a plugin's type to what rules any document.
pub fn of(state: &State, kind: &str) -> Effective {
    let under = marked::under(state, kind);
    if kind == TISTY {
        return under;
    }
    under.said_over(state.policies.kinds.get(kind).copied().unwrap_or_default())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sight {
    Shown,
    Asks,
    Hidden,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Index {
    Brain,
    Alike,
    Review,
    Forgotten,
}

/// Which class each document is, read once: the diary by its books on disk, as its readers always did.
pub struct Classes {
    root: PathBuf,
    books: BTreeSet<DocId>,
    tistys: BTreeSet<DocId>,
}

// A page goes where its document goes, so one hung under a task's page is the task's too.
fn tistys_own<'a>(root: &'a Path, state: &'a State) -> impl Fn(&Kept) -> bool + 'a {
    let in_agents = crate::agents::owning(root, state);
    move |kept| {
        let up = kept.page_of.and_then(|up| state.docs.get(&up));
        in_agents(kept)
            || state.of_a_task(kept).is_some()
            || up.is_some_and(|up| state.of_a_task(up).is_some())
    }
}

impl Classes {
    pub fn read(root: &Path, state: &State) -> Self {
        let own = tistys_own(root, state);
        Self {
            root: root.to_path_buf(),
            books: crate::diary::books(root, state),
            tistys: state
                .docs
                .values()
                .filter(|one| own(one))
                .map(|one| one.id)
                .collect(),
        }
    }

    pub fn of(&self, kept: &Kept) -> &'static str {
        if crate::diary::within(&self.books, kept) {
            DIARY
        } else if kept.brainstorm {
            IDEAS
        } else if self.tistys.contains(&kept.id) {
            TISTY
        } else {
            DOC
        }
    }

    /// What rules this document: its class, and for a plain one what was chosen for the types it is marked with.
    pub fn policy(&self, state: &State, kept: &Kept) -> Effective {
        marked::held_as(&self.root, state, kept, self.of(kept))
    }
}

pub fn class_unread(state: &State, kept: &Kept) -> &'static str {
    let book = match kept.page_of {
        Some(up) => state.docs.get(&up),
        None => Some(kept),
    };
    if book.is_some_and(|one| one.diary && one.page_of.is_none()) {
        DIARY
    } else if kept.brainstorm {
        IDEAS
    } else {
        DOC
    }
}

pub fn class_held(root: &Path, state: &State, kept: &Kept) -> &'static str {
    if crate::diary::holds(root, state, kept) {
        DIARY
    } else if kept.brainstorm {
        IDEAS
    } else if tistys_own(root, state)(kept) {
        TISTY
    } else {
        DOC
    }
}

pub fn agents_see(state: &State, class: &str) -> Sight {
    of(state, class).sight()
}

/// An agent's view of the store: every document its class keeps from agents, until they ask and are let in, leaves.
pub fn out_of_sight(root: &Path, state: &mut State) {
    out_of_sight_for(root, state, None, &BTreeSet::new());
}

/// As [`out_of_sight`], but a document its class only asks about stays for an agent told yes for always, or for the call that spent a yes for once.
pub fn out_of_sight_for(
    root: &Path,
    state: &mut State,
    agent: Option<&DeviceId>,
    spent_now: &BTreeSet<DocId>,
) {
    if marked::all_shown(state) {
        return;
    }
    let classes = Classes::read(root, state);
    let let_in = |one: &Kept| {
        let book = asks::asked_for(state, one.id);
        spent_now.contains(&book)
            || agent.is_some_and(|agent| {
                asks::let_in(state, agent, one.id)
                    .is_some_and(|(_, reach)| reach == asks::Reach::Always)
            })
    };
    let hidden: Vec<DocId> = state
        .docs
        .values()
        .filter(|one| match classes.policy(state, one).sight() {
            Sight::Shown => false,
            Sight::Asks => !let_in(one),
            Sight::Hidden => true,
        })
        .map(|one| one.id)
        .collect();
    for id in hidden {
        state.docs.remove(&id);
    }
}

fn by_a_person(state: &State, device: &DeviceId) -> bool {
    !state.assistants.contains(device)
}

pub(crate) fn applied(state: &mut State, event: &Event) {
    match &event.op {
        crate::Op::DiaryAgents { open } => diary_let(state, event, *open),
        crate::Op::DocPolicy(said) => declared(state, event, &said.kind, &said.d),
        crate::Op::DocAsk(asking) => asks::stepped(state, event, asking),
        _ => {}
    }
}

fn declared(state: &mut State, event: &Event, kind: &str, word: &Word) {
    let kind = kind.trim();
    if kind.is_empty() || event.timestamp < POLICY_FROM || !by_a_person(state, &event.device) {
        return;
    }
    let was = state.policies.kinds.get(kind).copied().unwrap_or_default();
    state
        .policies
        .kinds
        .insert(kind.to_owned(), word.0.laid_over(was));
    state.policies.told_by_doc_policy = true;
    diary_door_settled(state);
}

fn diary_let(state: &mut State, event: &Event, open: bool) {
    if !by_a_person(state, &event.device) {
        return;
    }
    let agents = match open {
        true => Agents::Open,
        false => Agents::Closed,
    };
    let said = state.policies.kinds.entry(DIARY.to_owned()).or_default();
    said.agents = Some(agents);
    diary_door_settled(state);
}

fn diary_door_settled(state: &mut State) {
    state.diary_open = of(state, DIARY).agents == Agents::Open;
}

pub fn held_by(state: &State, here: &DeviceId) -> Vec<DeviceId> {
    if state.policies.told_by_doc_policy {
        return Vec::new();
    }
    state
        .not_yet_on(POLICY_SINCE)
        .into_iter()
        .filter(|device| device != here)
        .collect()
}

#[cfg(test)]
#[path = "policy_test.rs"]
mod tests;
