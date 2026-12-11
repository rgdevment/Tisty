use std::cmp::Ordering;
use std::collections::HashMap;

use super::{Outcome, Run};

pub(super) const NONE: u32 = u32::MAX;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Id {
    Ulid(u128),
    Text(Box<str>),
}

impl Id {
    fn of(id: &str) -> Self {
        match ulid::Ulid::from_string(id) {
            Ok(one) if one.to_string() == id => Self::Ulid(one.0),
            _ => Self::Text(id.into()),
        }
    }

    // A ULID's text sorts as its number does, so only a mixed pair needs the text.
    fn ordered(&self, other: &Self) -> Ordering {
        match (self, other) {
            (Self::Ulid(one), Self::Ulid(two)) => one.cmp(two),
            (Self::Text(one), Self::Text(two)) => one.cmp(two),
            (Self::Ulid(one), Self::Text(two)) => ulid::Ulid(*one).to_string().as_str().cmp(two),
            (Self::Text(one), Self::Ulid(two)) => {
                (**one).cmp(ulid::Ulid(*two).to_string().as_str())
            }
        }
    }
}

/// Hook calls in columns, each name kept once, so the meter walks a month without a `Run` each.
#[derive(Debug, Default, Clone)]
pub struct Calls {
    pub(super) names: Vec<String>,
    named: HashMap<String, u32>,
    pub(super) id: Vec<Id>,
    pub(super) at: Vec<jiff::Timestamp>,
    pub(super) hook: Vec<u32>,
    pub(super) agent: Vec<u32>,
    pub(super) event: Vec<u32>,
    pub(super) tool: Vec<u32>,
    pub(super) distro: Vec<u32>,
    pub(super) version: Vec<u32>,
    pub(super) outcome: Vec<Outcome>,
    pub(super) code: Vec<Option<i32>>,
    pub(super) took_ms: Vec<Option<u64>>,
    pub(super) timeout_s: Vec<u32>,
    pub(super) published: Vec<Option<bool>>,
    pub(super) acted: Vec<Option<bool>>,
    pub(super) spoke: Vec<Option<bool>>,
}

impl Calls {
    pub fn of(runs: &[Run]) -> Self {
        let mut calls = Self::default();
        for run in runs {
            calls.push(run);
        }
        calls
    }

    pub fn len(&self) -> usize {
        self.at.len()
    }

    pub fn is_empty(&self) -> bool {
        self.at.is_empty()
    }

    pub fn call(&self, row: usize) -> Call<'_> {
        Call { calls: self, row }
    }

    pub fn iter(&self) -> impl Iterator<Item = Call<'_>> {
        (0..self.len()).map(|row| self.call(row))
    }

    pub(super) fn name(&mut self, name: &str) -> u32 {
        if let Some(index) = self.named.get(name) {
            return *index;
        }
        let index = u32::try_from(self.names.len()).unwrap_or(NONE - 1);
        self.names.push(name.to_string());
        self.named.insert(name.to_string(), index);
        index
    }

    fn maybe(&mut self, name: Option<&str>) -> u32 {
        name.map_or(NONE, |one| self.name(one))
    }

    pub fn push(&mut self, run: &Run) {
        let hook = self.name(&run.hook);
        let agent = self.name(&run.agent);
        let event = self.name(&run.event);
        let tool = self.maybe(run.tool.as_deref());
        let distro = self.maybe(run.distro.as_deref());
        let version = self.maybe(run.version.as_deref());
        self.id.push(Id::of(&run.id));
        self.at.push(run.at);
        self.hook.push(hook);
        self.agent.push(agent);
        self.event.push(event);
        self.tool.push(tool);
        self.distro.push(distro);
        self.version.push(version);
        self.outcome.push(run.outcome);
        self.code.push(run.code);
        self.took_ms.push(run.took_ms);
        self.timeout_s.push(run.timeout_s);
        self.published.push(run.published);
        self.acted.push(run.acted);
        self.spoke.push(run.spoke);
    }

    pub(super) fn append(&mut self, other: &Self, since: jiff::Timestamp) {
        let names: Vec<u32> = other.names.iter().map(|one| self.name(one)).collect();
        let renamed = |index: u32| match index {
            NONE => NONE,
            one => names[one as usize],
        };
        for row in (0..other.len()).filter(|row| other.at[*row] >= since) {
            self.id.push(other.id[row].clone());
            self.at.push(other.at[row]);
            self.hook.push(renamed(other.hook[row]));
            self.agent.push(renamed(other.agent[row]));
            self.event.push(renamed(other.event[row]));
            self.tool.push(renamed(other.tool[row]));
            self.distro.push(renamed(other.distro[row]));
            self.version.push(renamed(other.version[row]));
            self.outcome.push(other.outcome[row]);
            self.code.push(other.code[row]);
            self.took_ms.push(other.took_ms[row]);
            self.timeout_s.push(other.timeout_s[row]);
            self.published.push(other.published[row]);
            self.acted.push(other.acted[row]);
            self.spoke.push(other.spoke[row]);
        }
    }

    fn before(&self, one: usize, other: usize) -> Ordering {
        self.at[one]
            .cmp(&self.at[other])
            .then_with(|| self.id[one].ordered(&self.id[other]))
    }

    pub(super) fn sorted(&mut self) {
        let sorted = (1..self.len()).all(|row| self.before(row - 1, row) != Ordering::Greater);
        if !sorted {
            let mut order: Vec<usize> = (0..self.len()).collect();
            order.sort_by(|one, other| self.before(*one, *other));
            self.kept_rows(&order);
        }
    }

    pub(super) fn settled(&mut self) {
        self.sorted();
        let mut rows: Vec<usize> = Vec::with_capacity(self.len());
        for row in 0..self.len() {
            if rows
                .last()
                .is_none_or(|last| self.id[*last] != self.id[row])
            {
                rows.push(row);
            }
        }
        if rows.len() != self.len() {
            self.kept_rows(&rows);
        }
    }

    fn kept_rows(&mut self, rows: &[usize]) {
        fn pick<T: Clone>(column: &mut Vec<T>, rows: &[usize]) {
            *column = rows.iter().map(|row| column[*row].clone()).collect();
        }
        pick(&mut self.id, rows);
        pick(&mut self.at, rows);
        pick(&mut self.hook, rows);
        pick(&mut self.agent, rows);
        pick(&mut self.event, rows);
        pick(&mut self.tool, rows);
        pick(&mut self.distro, rows);
        pick(&mut self.version, rows);
        pick(&mut self.outcome, rows);
        pick(&mut self.code, rows);
        pick(&mut self.took_ms, rows);
        pick(&mut self.timeout_s, rows);
        pick(&mut self.published, rows);
        pick(&mut self.acted, rows);
        pick(&mut self.spoke, rows);
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Call<'a> {
    calls: &'a Calls,
    row: usize,
}

impl<'a> Call<'a> {
    fn named(self, index: u32) -> Option<&'a str> {
        match index {
            NONE => None,
            one => self.calls.names.get(one as usize).map(String::as_str),
        }
    }

    fn key(index: u32) -> Option<u32> {
        (index != NONE).then_some(index)
    }

    pub fn row(self) -> usize {
        self.row
    }

    pub(crate) fn hook_key(self) -> Option<u32> {
        Self::key(self.calls.hook[self.row])
    }

    pub(crate) fn tool_key(self) -> Option<u32> {
        Self::key(self.calls.tool[self.row])
    }

    pub(crate) fn distro_key(self) -> Option<u32> {
        Self::key(self.calls.distro[self.row])
    }

    pub(crate) fn version_key(self) -> Option<u32> {
        Self::key(self.calls.version[self.row])
    }

    pub fn at(self) -> jiff::Timestamp {
        self.calls.at[self.row]
    }

    pub fn hook(self) -> &'a str {
        self.named(self.calls.hook[self.row]).unwrap_or_default()
    }

    pub fn agent(self) -> &'a str {
        self.named(self.calls.agent[self.row]).unwrap_or_default()
    }

    pub fn event(self) -> &'a str {
        self.named(self.calls.event[self.row]).unwrap_or_default()
    }

    pub fn tool(self) -> Option<&'a str> {
        self.named(self.calls.tool[self.row])
    }

    pub fn distro(self) -> Option<&'a str> {
        self.named(self.calls.distro[self.row])
    }

    pub fn version(self) -> Option<&'a str> {
        self.named(self.calls.version[self.row])
    }

    pub fn outcome(self) -> Outcome {
        self.calls.outcome[self.row]
    }

    pub fn code(self) -> Option<i32> {
        self.calls.code[self.row]
    }

    pub fn took_ms(self) -> Option<u64> {
        self.calls.took_ms[self.row]
    }

    pub fn timeout_s(self) -> u32 {
        self.calls.timeout_s[self.row]
    }

    pub fn published(self) -> Option<bool> {
        self.calls.published[self.row]
    }

    pub fn acted(self) -> Option<bool> {
        self.calls.acted[self.row]
    }

    pub fn spoke(self) -> Option<bool> {
        self.calls.spoke[self.row]
    }
}
