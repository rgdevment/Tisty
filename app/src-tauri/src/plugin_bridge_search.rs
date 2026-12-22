use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::path::Path;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use serde::Serialize;
use serde_json::Value;
use tisty_core::api::documents::docs::{Corpus, SAID_AT_MOST, cut_around};
use tisty_core::api::links::search::{Asked as Query, Listed, Order, search};
use tisty_core::api::tasks::view::{Scope, mentioned_where};
use tisty_core::model::{Kept, Step};
use tisty_core::{State, Task, TaskId};
use tisty_plugin::bridge::{Method, holds};
use tisty_plugin::record::Installed;

use super::cards::page_reached;
use super::{
    DocCard, Refused, TaskCard, doc_card, doc_reached, json, task_card, task_reached, text_arg,
};

const LONGEST_QUERY: usize = 200;
const FOUND: usize = 20;
const MOST_FOUND: usize = 50;
// Enough to search as someone types, far too few to learn anything by timing one call after another.
const MOST_AT_A_TIME: usize = 20;
const A_WHILE: Duration = Duration::from_secs(10);
// The words of the last plugin that searched, so one searching as someone types reads each file once.
const ROOM: usize = 16 * 1024 * 1024;

pub const fn paced(method: Method) -> bool {
    matches!(
        method,
        Method::TasksSearch | Method::DocsSearch | Method::DocsBlocks
    )
}

const fn kind(method: Method) -> &'static str {
    match method {
        Method::DocsBlocks => "docs.blocks",
        _ => method.permission(),
    }
}

#[derive(Debug)]
pub struct Asked {
    plugin: String,
    method: Method,
    query: String,
    most: usize,
    // Holds what the plugin may read and nothing else, so what it may not cannot change the answer nor its time.
    readable: State,
    cards: Cards,
}

#[derive(Debug)]
enum Cards {
    Tasks(BTreeMap<TaskId, TaskCard>),
    Docs(BTreeMap<String, DocCard>),
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct Hit<T> {
    #[serde(flatten)]
    card: T,
    line: Option<String>,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct Found<T> {
    found: Vec<Hit<T>>,
    more: bool,
}

pub fn asked(
    state: &State,
    record: &Installed,
    method: Method,
    args: &Value,
    stopped: &dyn Fn() -> bool,
) -> Result<Asked, Refused> {
    if !holds(record, method.permission()) {
        return Err(Refused::Denied);
    }
    let query = text_arg(args, "query")?
        .filter(|said| said.chars().count() <= LONGEST_QUERY)
        .ok_or(Refused::Invalid)?;
    let most = match &args["limit"] {
        Value::Null => FOUND,
        said => said
            .as_u64()
            .and_then(|said| usize::try_from(said).ok())
            .filter(|said| (1..=MOST_FOUND).contains(said))
            .ok_or(Refused::Invalid)?,
    };
    let (readable, cards) = match method {
        Method::DocsSearch => {
            let readable = readable_docs(state, record, stopped);
            let card = |kept: &Kept| (kept.file.clone(), doc_card(state, record, kept));
            let cards = readable.docs.values().map(card).collect();
            (readable, Cards::Docs(cards))
        }
        _ => {
            let readable = readable_tasks(state, record, stopped);
            let whole = readable.tasks.keys().filter_map(|id| state.tasks.get(id));
            let cards = whole
                .map(|task| (task.id, task_card(state, record, task)))
                .collect();
            (readable, Cards::Tasks(cards))
        }
    };
    Ok(Asked {
        plugin: record.id.clone(),
        method,
        query: query.to_owned(),
        most,
        readable,
        cards,
    })
}

fn readable_docs(state: &State, record: &Installed, stopped: &dyn Fn() -> bool) -> State {
    let mut readable = State::default();
    readable.docs = state
        .papers()
        .take_while(|_| !stopped())
        .filter(|kept| doc_reached(state, record, kept))
        .map(|kept| (kept.id, kept.clone()))
        .collect();
    readable
}

fn readable_tasks(state: &State, record: &Installed, stopped: &dyn Fn() -> bool) -> State {
    let mut readable = State::default();
    readable.tasks = state
        .tasks
        .values()
        .take_while(|_| !stopped())
        .filter(|task| !task.folded() && task_reached(record, task))
        .map(|task| (task.id, as_told(task)))
        .collect();
    // The same page `tasks.get` gives: the first the task has, and none at all when the plugin does not read that one.
    let mut paged = BTreeSet::new();
    for kept in state.docs.values() {
        let Some(task) = kept.task_of.filter(|id| readable.tasks.contains_key(id)) else {
            continue;
        };
        if paged.insert(task) && page_reached(state, record, kept, task) {
            readable.docs.insert(kept.id, kept.clone());
        }
    }
    readable
}

// What `tasks.get` tells of it and no more: found by its notes or records, it would give them away word by word.
fn as_told(task: &Task) -> Task {
    let mut told = Task::new(task.id, task.title.clone(), String::new());
    told.status = task.status;
    told.completed_at = task.completed_at;
    told.list = task.list;
    told.description = task.description.clone();
    told.tags = task.tags.clone();
    told.steps = task
        .steps
        .iter()
        .map(|step| Step {
            id: step.id,
            text: step.text.clone(),
            done: step.done,
            ..Step::default()
        })
        .collect();
    told
}

pub fn found(asked: &Asked, docs: &Path, stopped: &dyn Fn() -> bool) -> Result<Value, Refused> {
    let Asked {
        plugin,
        method,
        query,
        most,
        readable,
        cards,
    } = asked;
    let files: BTreeSet<String> = readable
        .docs
        .values()
        .map(|kept| kept.file.clone())
        .collect();
    let mut corpus = words_of(plugin, *method);
    let mut pages = Listed {
        root: docs,
        corpus: &mut corpus,
        files: &files,
        stopped,
    };
    let papers = *method == Method::DocsSearch;
    let sought = search(
        readable,
        &mut pages,
        &Query {
            query,
            scope: Scope::Either,
            // Tasks come as the window orders them; documents by how well they match, as few of them are told,
            // and never one that holds only some of the words, as nothing here would say so.
            order: match papers {
                true => Order::Whole,
                false => Order::Window,
            },
            papers_most: if papers { most + 1 } else { 0 },
            task_readable: &|_| true,
            doc_readable: &|_| papers,
        },
    );
    let terms = tisty_core::text::terms(query);
    let told = |line: String| (!line.is_empty()).then(|| cut_around(line, &terms, SAID_AT_MOST));
    let said = match cards {
        Cards::Docs(cards) => json(&first(*most, sought.papers.into_iter(), |one| Hit {
            card: cards[&one.id].clone(),
            line: told(one.line),
        })),
        Cards::Tasks(cards) => json(&first(*most, sought.tasks.iter(), |task| Hit {
            card: cards[&task.id].clone(),
            line: sought
                .lined
                .get(&task.id)
                .cloned()
                .or_else(|| mentioned_where(task, query).map(|(_, line)| line))
                .and_then(told),
        })),
    };
    keep_words(plugin, *method, corpus);
    said
}

fn first<A, T>(most: usize, all: impl Iterator<Item = A>, hit: impl Fn(A) -> Hit<T>) -> Found<T> {
    let mut all = all;
    let found = all.by_ref().take(most).map(hit).collect();
    Found {
        found,
        more: all.next().is_some(),
    }
}

type Words = BTreeMap<&'static str, (String, Corpus)>;

static WORDS: Mutex<Words> = Mutex::new(BTreeMap::new());

// Taken out while a search runs, so no plugin waits for another's.
fn words_of(plugin: &str, method: Method) -> Corpus {
    let mut kept = WORDS.lock().unwrap_or_else(PoisonError::into_inner);
    match kept.remove(method.permission()) {
        Some((whose, words)) if whose == plugin => words,
        _ => Corpus::holding(ROOM),
    }
}

fn keep_words(plugin: &str, method: Method, words: Corpus) {
    let mut kept = WORDS.lock().unwrap_or_else(PoisonError::into_inner);
    kept.insert(method.permission(), (plugin.to_owned(), words));
}

#[derive(Default)]
struct Pace {
    begun: VecDeque<Instant>,
    running: bool,
}

type Paces = BTreeMap<(String, &'static str), Pace>;

static PACES: Mutex<Paces> = Mutex::new(BTreeMap::new());

/// A plugin's place to search, one at a time for each kind of search, given back however it ends.
#[derive(Debug)]
pub struct Turn((String, &'static str));

pub fn turn(plugin: &str, method: Method, now: Instant) -> Result<Turn, Refused> {
    let key = (plugin.to_owned(), kind(method));
    let mut paces = PACES.lock().unwrap_or_else(PoisonError::into_inner);
    let pace = paces.entry(key.clone()).or_default();
    pace.begun
        .retain(|at| now.saturating_duration_since(*at) < A_WHILE);
    if pace.running || pace.begun.len() >= MOST_AT_A_TIME {
        return Err(Refused::Busy);
    }
    pace.begun.push_back(now);
    pace.running = true;
    Ok(Turn(key))
}

impl Drop for Turn {
    fn drop(&mut self) {
        let mut paces = PACES.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(pace) = paces.get_mut(&self.0) {
            pace.running = false;
        }
    }
}

#[cfg(test)]
#[path = "plugin_bridge_search_test.rs"]
mod tests;
