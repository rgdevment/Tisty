use jiff::civil::Date;

use crate::model::{ListId, Priority, Reading, Tag, Task, TaskId};
use crate::standing::{Standing, standing};

#[derive(Debug, Clone, PartialEq)]
pub enum Window {
    Today,
    On(Date),
    Until(Date),
    After(Date),
    Stands(Standing),
    Undated,
}

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub enum Scope {
    #[default]
    Open,
    Archived,
    Either,
}

impl Scope {
    pub fn keeps(self, task: &crate::model::Task) -> bool {
        match self {
            Scope::Open => task.is_open(),
            Scope::Archived => task.is_archived(),
            Scope::Either => true,
        }
    }
}

#[derive(Debug, Default, Clone, PartialEq)]
pub struct Filter {
    pub scope: Scope,
    pub inbox: bool,
    pub lists: Vec<ListId>,
    /// A whole keeps itself and its parts, so a project reads as one.
    pub wholes: Vec<TaskId>,
    pub tags: Vec<Tag>,
    pub tagged: bool,
    pub hidden: bool,
    pub priority: Option<Priority>,
    pub window: Option<Window>,
    pub repeating: bool,
    pub reading: Option<Reading>,
    pub said: bool,
}

impl Filter {
    pub fn matches(&self, task: &Task, today: Date) -> bool {
        let fits = match self.scope {
            Scope::Open => !task.is_archived(),
            Scope::Archived => task.is_archived(),
            Scope::Either => true,
        };
        if !fits {
            return false;
        }
        if task.folded() != self.hidden {
            return false;
        }
        if self.inbox && task.list.is_some() {
            return false;
        }
        if !self.lists.is_empty() && !task.list.is_some_and(|l| self.lists.contains(&l)) {
            return false;
        }
        if !self.wholes.is_empty() && !projects(task).any(|w| self.wholes.contains(&w)) {
            return false;
        }
        if self.tagged && task.tags.is_empty() {
            return false;
        }
        if !self.tags.iter().all(|t| task.tags.contains(t)) {
            return false;
        }
        if self.priority.is_some_and(|p| task.priority != p) {
            return false;
        }

        if self.repeating && task.repeat.is_none() {
            return false;
        }

        if self.said && !(task.is_open() && task.resolved.is_some()) {
            return false;
        }

        if self.reading.is_some_and(|how| task.reading() != how) {
            return false;
        }

        let on = task.date.as_ref().map(|d| d.date());
        match &self.window {
            None => true,
            Some(Window::Today) => on.is_none_or(|d| d <= today) || pressed(task, today),
            Some(Window::On(day)) => on == Some(*day),
            Some(Window::Until(day)) => on.is_some_and(|d| d <= *day),
            Some(Window::After(day)) => on.is_some_and(|d| d > *day) && !pressed(task, today),
            Some(Window::Stands(how)) => standing(task, today) == *how,
            Some(Window::Undated) => on.is_none(),
        }
    }
}

/// The projects a task reads under: its whole's, and its own, since a whole shows beside its parts.
/// Every task yields its own id, whether it holds parts or not: a caller listing real projects keeps
/// only the ids that hold parts. The filter by project and the counts beside it both ask here.
pub fn projects(task: &Task) -> impl Iterator<Item = TaskId> {
    task.part_of.into_iter().chain(std::iter::once(task.id))
}

// A deadline that is close or passed claims today whatever day the work starts, so it is never ahead too.
fn pressed(task: &Task, today: Date) -> bool {
    matches!(standing(task, today), Standing::DueSoon | Standing::Overdue)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Hit {
    Named,
    Mentioned,
}

struct Names {
    named: Vec<String>,
    linked: Vec<String>,
}

impl Names {
    fn of(task: &Task) -> Self {
        let folded = crate::text::folded;
        // A link matches whole or not at all: half a URL is in every other link on the list.
        let linked = if task.volume.refs > 0 {
            task.references()
                .iter()
                .flat_map(|one| [Some(folded(&one.target)), one.label.as_deref().map(folded)])
                .flatten()
                .collect()
        } else {
            Vec::new()
        };
        Self {
            named: std::iter::once(folded(&task.title))
                .chain(task.tags.iter().map(|t| folded(t.as_str())))
                .collect(),
            linked,
        }
    }

    fn hold(&self, term: &str) -> bool {
        self.named.iter().any(|one| one.contains(term)) || self.linked.iter().any(|one| one == term)
    }
}

fn bodies(task: &Task) -> Vec<String> {
    let folded = crate::text::folded;
    task.description
        .iter()
        .map(|one| folded(one))
        .chain(task.log.iter().map(|e| folded(&e.body)))
        .chain(task.steps.iter().map(|s| folded(&s.text)))
        .chain(kept_aside(task).map(folded))
        .collect()
}

// What a record or a drop says lives in no file, so a search reads it from the log.
fn kept_aside(task: &Task) -> impl Iterator<Item = &str> {
    recorded(task).chain(set_aside(task))
}

fn recorded(task: &Task) -> impl Iterator<Item = &str> {
    task.records.iter().flat_map(|one| {
        [
            Some(one.title.as_str()),
            one.why.as_deref(),
            one.url.as_deref(),
        ]
        .into_iter()
        .flatten()
    })
}

fn set_aside(task: &Task) -> impl Iterator<Item = &str> {
    task.steps
        .iter()
        .filter_map(|one| one.dropped.as_ref().map(|said| said.why.as_str()))
}

pub fn matches_query(task: &Task, terms: &[String]) -> Option<Hit> {
    if terms.is_empty() {
        return None;
    }
    let names = Names::of(task);
    if terms.iter().all(|term| names.hold(term)) {
        return Some(Hit::Named);
    }
    let body = bodies(task);
    terms
        .iter()
        .all(|term| names.hold(term) || body.iter().any(|one| one.contains(term.as_str())))
        .then_some(Hit::Mentioned)
}

/// Which of the words a task holds anywhere `matches_query` looks, its text folded once.
pub fn terms_held<'a>(task: &Task, terms: &'a [String]) -> Vec<&'a String> {
    let names = Names::of(task);
    let body = bodies(task);
    terms
        .iter()
        .filter(|term| names.hold(term) || body.iter().any(|one| one.contains(term.as_str())))
        .collect()
}

pub fn unnamed(task: &Task, terms: &[String]) -> Vec<String> {
    let named: Vec<String> = std::iter::once(crate::text::folded(&task.title))
        .chain(
            task.tags
                .iter()
                .map(|tag| crate::text::folded(tag.as_str())),
        )
        .collect();
    terms
        .iter()
        .filter(|term| !named.iter().any(|one| one.contains(term.as_str())))
        .cloned()
        .collect()
}

/// The line a body match lands on, whole, the journal newest first; none when the name matched.
pub fn mentioned_where(task: &Task, query: &str) -> Option<(&'static str, String)> {
    let terms = crate::text::terms(query);
    if matches_query(task, &terms)? != Hit::Mentioned {
        return None;
    }
    let unnamed = unnamed(task, &terms);
    let saying = |text: &str| {
        text.lines()
            .map(str::trim)
            .find(|line| {
                let folded = crate::text::folded(line);
                unnamed.iter().any(|term| folded.contains(term.as_str()))
            })
            .map(str::to_string)
    };
    let mut newest: Vec<&crate::model::LogEntry> = task.log.iter().rev().collect();
    newest.sort_by_key(|entry| std::cmp::Reverse(entry.at));
    newest
        .into_iter()
        .find_map(|entry| saying(&entry.body).map(|line| ("journal", line)))
        .or_else(|| {
            task.description
                .as_deref()
                .and_then(saying)
                .map(|line| ("description", line))
        })
        .or_else(|| {
            task.steps
                .iter()
                .find_map(|step| saying(&step.text).map(|line| ("step", line)))
        })
        .or_else(|| recorded(task).find_map(|one| saying(one).map(|line| ("record", line))))
        .or_else(|| set_aside(task).find_map(|one| saying(one).map(|line| ("step", line))))
}

pub fn clipped(line: &str) -> String {
    const MOST: usize = 200;
    match line.char_indices().nth(MOST) {
        Some((at, _)) => format!("{}…", &line[..at]),
        None => line.to_string(),
    }
}

#[cfg(test)]
#[path = "view_test.rs"]
mod tests;
