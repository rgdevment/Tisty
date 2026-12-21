use serde::{Deserialize, Serialize};

use super::{DeviceId, Op};
use crate::model::LogId;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Resolve {
    pub entry: LogId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<jiff::Timestamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by: Option<DeviceId>,
    /// Kept with `by`: an undo rewrites the mark under the person's hand and must not lose
    /// which client spoke.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub via: Option<String>,
    /// Said not to be done at all: confirming it drops the task rather than closing it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub drop: bool,
    /// Said of a task the person kept: only a word, so older logs that lack it replay as before.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub word: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub branch: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pr: Option<String>,
}

impl Resolve {
    pub fn new(entry: LogId) -> Self {
        Self {
            entry,
            at: None,
            by: None,
            via: None,
            drop: false,
            word: false,
            branch: None,
            pr: None,
        }
    }

    pub fn landing(mut self, branch: Option<String>, pr: Option<String>) -> Self {
        self.branch = branch;
        self.pr = pr;
        self
    }

    pub fn as_word(mut self, word: bool) -> Self {
        self.word = word;
        self
    }

    pub fn dropping(mut self, drop: bool) -> Self {
        self.drop = drop;
        self
    }

    pub fn said_by(mut self, at: jiff::Timestamp, by: DeviceId) -> Self {
        self.at = Some(at);
        self.by = Some(by);
        self
    }

    pub fn through(mut self, via: Option<String>) -> Self {
        self.via = via;
        self
    }
}

/// `at`, `by` and `via` are said only by an undo, which puts back whose hand it was.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Handing {
    pub for_person: bool,
    /// Said only by an undo.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub kept_mine: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entry: Option<LogId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<jiff::Timestamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by: Option<DeviceId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub via: Option<String>,
}

impl Handing {
    pub fn to(for_person: bool) -> Self {
        Self {
            for_person,
            kept_mine: false,
            entry: None,
            at: None,
            by: None,
            via: None,
        }
    }

    pub fn because(mut self, entry: Option<LogId>) -> Self {
        self.entry = entry;
        self
    }
}

impl Op {
    /// As a hand that is not the person's writes it: without their alias on it, and approving nothing for them.
    pub fn unsigned(mut self) -> Self {
        let said = match &mut self {
            Self::DocAdd { d, .. } => {
                d.by = None;
                d.said.as_mut()
            }
            Self::DocSaid { d, .. } => Some(d),
            _ => None,
        };
        if let Some(said) = said {
            said.by = None;
            said.agreed = false;
            said.with_task_agreed = false;
        }
        self
    }
}
