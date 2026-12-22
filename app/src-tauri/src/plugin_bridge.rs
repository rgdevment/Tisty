use std::collections::{HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError, RwLock};

use serde::Serialize;
use serde_json::Value;
use tisty_core::Paths;
use tisty_core::api::documents::docs::print_of_text;
use tisty_core::api::documents::policy::{self, Index, Plugins};
use tisty_core::api::links::{brainstorm, brainsty};
use tisty_core::api::tasks::seats::standing_here;
use tisty_core::api::tasks::task_docs;
use tisty_core::model::{DocId, FlaggedIdea, FolderId, Kept};
use tisty_core::{State, Status, Task, TaskId};
use tisty_plugin::api::SERVED;
use tisty_plugin::bridge::{
    Kind, Method, Seen, Target, holds, holds_linked, reaches, reaches_root,
};
use tisty_plugin::calls::Mark;
pub use tisty_plugin::calls::docs::{Body, DocCard, DocRead, LONGEST_BODY};
use tisty_plugin::calls::docs::{DocsRead, IdeaMark, MarkedIdea};
pub use tisty_plugin::calls::{MOST_RUNNING_EACH, Refused};
use tisty_plugin::manifest::Root;
use tisty_plugin::record::{Installed, Standing};
use ulid::Ulid;

use crate::{Session, held};

#[path = "plugin_bridge_asked.rs"]
mod asked;
#[path = "plugin_bridge_blocks.rs"]
mod blocks;
#[path = "plugin_bridge_cards.rs"]
pub mod cards;
#[path = "plugin_bridge_files.rs"]
mod files;
#[path = "plugin_bridge_lacks.rs"]
mod lacks;
#[path = "plugin_bridge_led.rs"]
mod led;
#[path = "plugin_bridge_linked.rs"]
mod linked;
// What a plugin sends off this computer, kept here so only the bridge can call it.
#[path = "plugin_bridge_net.rs"]
mod net;
#[path = "plugin_bridge_notices.rs"]
mod notices;
#[path = "plugin_bridge_process.rs"]
pub mod process;
#[path = "plugin_bridge_proposed.rs"]
pub mod proposed;
#[path = "plugin_bridge_search.rs"]
mod search;
#[path = "plugin_bridge_why.rs"]
pub mod why;
#[path = "plugin_bridge_words.rs"]
mod words;

use words::Words;
pub use words::{class_kept, own_kinds};

pub use asked::Approval;
pub use lacks::FolderKept;
use lacks::{Doors, Lacks, Said};
#[allow(unused_imports, reason = "Windows brings a press back by an address")]
pub use notices::pressed as notice_pressed;
pub use notices::{
    Pressed as NoticePressed, gone as notices_gone, link as notice_link, told as notices_told,
};

pub fn linked_approved(record: &Installed) -> Vec<Approval> {
    linked::with_bases_here(|bases| asked::approved(record, bases))
}

// In one answer; what is left out is said with `next`, never dropped in silence.
pub const MOST_ITEMS: usize = 500;
// Calls running at once, for one plugin and for all: past them a call is refused as busy, never queued.
// Provisional until measured on a VM with the five officials loaded.
pub const MOST_RUNNING: usize = 16;
const LONGEST_CALL: usize = 64;
const MOST_EARLY: usize = 64;

#[derive(Default)]
pub struct Approved {
    open: RwLock<HashMap<String, Installed>>,
}

impl Approved {
    // What the window opened is all the bridge answers for: a plugin no longer listed is closed.
    pub fn keep(&self, records: impl IntoIterator<Item = Installed>) {
        let fresh = records
            .into_iter()
            .filter(|record| record.standing(SERVED) == Standing::Ready)
            .map(|record| (record.id.clone(), record))
            .collect();
        *self.open.write().unwrap_or_else(PoisonError::into_inner) = fresh;
    }

    #[cfg(test)]
    pub fn open(&self, record: Installed) -> bool {
        if record.standing(SERVED) != Standing::Ready {
            return false;
        }
        self.open
            .write()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(record.id.clone(), record);
        true
    }

    pub fn renew(&self, record: Installed) {
        if record.standing(SERVED) != Standing::Ready {
            return self.close(&record.id);
        }
        let mut open = self.open.write().unwrap_or_else(PoisonError::into_inner);
        if let Some(kept) = open.get_mut(&record.id) {
            *kept = record;
        }
    }

    // Whether a call let in with `record` still may go on: its plugin open, and what `method` needs granted as it was.
    pub fn stands(&self, record: &Installed, method: Method) -> bool {
        let of = |one: &Installed| {
            let its = one.granted.iter().filter(|it| {
                it.id == method.permission() || method.beside() == Some(it.id.as_str())
            });
            its.cloned().collect::<Vec<_>>()
        };
        // A file approved meanwhile ends nothing; one taken back does.
        let files = |now: &Installed| {
            !method.permission().starts_with("linked.")
                || record.linked.iter().all(|one| now.linked.contains(one))
        };
        self.open
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .get(&record.id)
            .is_some_and(|now| now.print == record.print && of(now) == of(record) && files(now))
    }

    // What changed in Settings while the packages were being read stands over what was read before. Read with the lock
    // held, so whoever writes a record after this one is read renews it after this too.
    pub fn catch_up(&self, read: impl Fn(&Installed) -> Option<Installed>) {
        self.open
            .write()
            .unwrap_or_else(PoisonError::into_inner)
            .retain(|_, kept| match read(kept) {
                Some(now) if now.print == kept.print && now.standing(SERVED) == Standing::Ready => {
                    *kept = now;
                    true
                }
                _ => false,
            });
    }

    // Every plugin but Tisty's own leaves at once; their ids tell the frames and the window what to let go of.
    pub fn close_community(&self) -> Vec<String> {
        let mut open = self.open.write().unwrap_or_else(PoisonError::into_inner);
        let mut closed: Vec<String> = open
            .extract_if(|_, record| !record.is_official())
            .map(|(id, _)| id)
            .collect();
        closed.sort();
        closed
    }

    pub fn close(&self, id: &str) {
        self.open
            .write()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(id);
    }

    pub fn records(&self) -> Vec<Installed> {
        self.open
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .values()
            .cloned()
            .collect()
    }

    pub fn record(&self, id: &str) -> Option<Installed> {
        self.open
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .get(id)
            .cloned()
    }
}

type Running = Arc<Mutex<HashMap<(String, String), Arc<AtomicBool>>>>;

// Each call running, by plugin and by the call's own token, so the window can stop one it stopped waiting for.
#[derive(Default)]
pub struct Calls {
    running: Running,
    // Stopped before they got here: the window's two words may arrive in either order.
    early: Mutex<VecDeque<(String, String)>>,
}

impl Calls {
    pub fn begin(&self, plugin: &str, call: &str) -> Result<Ticket, Refused> {
        if call.is_empty() || call.len() > LONGEST_CALL {
            return Err(Refused::Invalid);
        }
        let mut running = self.running.lock().unwrap_or_else(PoisonError::into_inner);
        let key = (plugin.to_owned(), call.to_owned());
        if running.contains_key(&key) {
            return Err(Refused::Invalid);
        }
        if self.early().contains(&key) {
            return Err(Refused::Cancelled);
        }
        let its = running.keys().filter(|(one, _)| one == plugin).count();
        if its >= MOST_RUNNING_EACH || running.len() >= MOST_RUNNING {
            return Err(Refused::Busy);
        }
        let stop = Arc::new(AtomicBool::new(false));
        running.insert(key.clone(), Arc::clone(&stop));
        Ok(Ticket {
            running: Arc::clone(&self.running),
            key,
            stop,
        })
    }

    pub fn cancel(&self, plugin: &str, call: &str) {
        let running = self.running.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(stop) = running.get(&(plugin.to_owned(), call.to_owned())) {
            stop.store(true, Ordering::Relaxed);
            return;
        }
        if call.len() > LONGEST_CALL {
            return;
        }
        let mut early = self.early();
        if early.len() >= MOST_EARLY {
            early.pop_front();
        }
        early.push_back((plugin.to_owned(), call.to_owned()));
    }

    fn early(&self) -> std::sync::MutexGuard<'_, VecDeque<(String, String)>> {
        self.early.lock().unwrap_or_else(PoisonError::into_inner)
    }

    #[cfg(test)]
    pub fn running(&self) -> usize {
        self.running
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .len()
    }
}

// Holds a call's place until the work really ends, whichever way it ends.
pub struct Ticket {
    running: Running,
    key: (String, String),
    stop: Arc<AtomicBool>,
}

impl Ticket {
    pub fn stopped(&self) -> bool {
        self.stop.load(Ordering::Relaxed)
    }
}

impl Drop for Ticket {
    fn drop(&mut self) {
        self.running
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(&self.key);
    }
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TaskCard {
    id: String,
    title: String,
    done: bool,
    list: Option<String>,
    #[serde(flatten)]
    more: cards::TaskMore,
}

// A list as it is told: `next` is the last id given when more wait, and sent back as `after` it goes on from there,
// whatever was written, or deleted, in between.
#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct Listed<T> {
    pub items: Vec<T>,
    pub next: Option<String>,
}

impl<T> Listed<T> {
    pub fn whole(items: Vec<T>) -> Self {
        Self { items, next: None }
    }
}

fn listed<T, C>(
    mut found: impl Iterator<Item = T>,
    id: impl Fn(&T) -> String,
    card: impl Fn(T) -> C,
) -> Listed<C> {
    let mut last = None;
    let items: Vec<C> = found
        .by_ref()
        .take(MOST_ITEMS)
        .map(|one| {
            last = Some(id(&one));
            card(one)
        })
        .collect();
    let next = last.filter(|_| found.next().is_some());
    Listed { items, next }
}

fn after(args: &Value) -> Result<Option<Ulid>, Refused> {
    text_arg(args, "after")?
        .map(|said| said.parse().map_err(|_| Refused::Invalid))
        .transpose()
}

#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct StepCard {
    id: String,
    text: String,
    done: bool,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TaskRead {
    #[serde(flatten)]
    card: TaskCard,
    description: Option<String>,
    steps: Vec<StepCard>,
    page: Option<Body>,
}

fn task_card(state: &State, record: &Installed, task: &Task) -> TaskCard {
    TaskCard {
        id: task.id.to_string(),
        title: task.title.clone(),
        done: task.status == Status::Done,
        list: task.list.map(|list| list.to_string()),
        more: cards::task_more(state, record, task),
    }
}

pub(crate) fn list_of(task: &Task) -> Option<String> {
    task.list.map(|list| list.to_string())
}

pub(crate) fn task_reached(record: &Installed, task: &Task) -> bool {
    let list = list_of(task);
    !task.folded()
        && reaches(
            record,
            "tasks.read",
            Target::Task {
                list: list.as_deref(),
            },
        )
}

pub(crate) fn folders_up(state: &State, from: Option<FolderId>) -> Vec<String> {
    let mut out = Vec::new();
    let mut at = from;
    while let Some(id) = at {
        if out.len() > state.folders.len() {
            break;
        }
        out.push(id.to_string());
        at = state.folders.get(&id).and_then(|folder| folder.parent);
    }
    out
}

#[derive(Debug, PartialEq, Eq)]
struct Ruled {
    seen: Seen,
    types: Vec<String>,
}

impl Ruled {
    fn kind(&self) -> Kind<'_> {
        Kind {
            seen: self.seen,
            types: &self.types,
        }
    }
}

fn ruled_for(state: &State, plugin: &str, kept: &Kept) -> Ruled {
    let class = policy::class_unread(state, kept);
    let types = || policy::marked::types_of(state, kept, class);
    let (seen, types) = match policy::marked::held_unread(state, kept, class).plugins {
        Plugins::Visible => (Seen::Visible, types()),
        Plugins::Hidden => (Seen::Hidden, Vec::new()),
        Plugins::Own => {
            let mut by = policy::marked::kept_by(state, kept, class);
            let any = !by.is_empty();
            by.retain(|kind| kind.split_once('/').is_none_or(|(id, _)| id != plugin));
            match any && by.is_empty() {
                true => (Seen::Visible, types()),
                false => (Seen::Own, by),
            }
        }
    };
    Ruled { seen, types }
}

pub(crate) fn linked_to(paths: &Paths, doc: DocId) -> bool {
    let here = tisty_core::machine::here().unwrap_or_default();
    led::names(&paths.private(), &here, &doc.to_string())
}

pub(crate) fn kept_from_plugins(
    root: &std::path::Path,
    state: &State,
    plugin: &str,
    kept: &Kept,
) -> bool {
    policy::floor(policy::class_unread(state, kept)).plugins != Plugins::Visible
        || ruled_for(state, plugin, kept).seen != Seen::Visible
        || tisty_core::api::syncing::agents::owns(root, state, kept)
}

pub(crate) fn doc_reached(state: &State, record: &Installed, kept: &Kept) -> bool {
    doc_within(state, record, kept, "docs.read")
}

pub(crate) fn doc_writable(state: &State, record: &Installed, kept: &Kept) -> bool {
    doc_within(state, record, kept, "docs.write")
}

fn doc_within(state: &State, record: &Installed, kept: &Kept, permission: &str) -> bool {
    let held_back = state.shut(kept.id) || state.held_away(kept);
    doc_judged(state, record, kept, permission, held_back)
}

pub(crate) fn doc_judged(
    state: &State,
    record: &Installed,
    kept: &Kept,
    permission: &str,
    held_back: bool,
) -> bool {
    let folders = folders_up(state, kept.folder);
    let ruled = ruled_for(state, &record.id, kept);
    reaches(
        record,
        permission,
        Target::Doc {
            folders: &folders,
            root: reaches_root(record, permission)
                .then(|| own_root(state, kept))
                .flatten(),
            held_back,
            kind: ruled.kind(),
        },
    )
}

// Asked each time of the folders as they stand: a folder someone names AGENTS is not one, and the ids are this computer's.
fn own_root(state: &State, kept: &Kept) -> Option<Root> {
    tisty_core::api::syncing::agents::holds(state, kept).then_some(Root::Agents)
}

fn idea_marked(one: &FlaggedIdea) -> MarkedIdea {
    MarkedIdea {
        heading: one.idea.heading.clone(),
        text: one.idea.text.clone(),
        mark: IdeaMark {
            at: one.mark.at.to_string(),
            said: one.mark.body.clone(),
            via: one.mark.via.clone(),
            reason: one.mark.reason.clone(),
            instead: one.mark.instead.clone(),
        },
    }
}

fn doc_card(state: &State, record: &Installed, kept: &Kept) -> DocCard {
    let above = kept.page_of.and_then(|up| state.docs.get(&up));
    let reached = above.filter(|up| doc_reached(state, record, up));
    DocCard {
        id: kept.id.to_string(),
        title: kept.title.clone(),
        folder: kept.folder.map(|folder| folder.to_string()),
        page_of: reached.map(|up| up.id.to_string()),
        file: kept.file.clone(),
        kind: cards::kind(state, record, kept),
        tags: kept.tags.iter().map(ToString::to_string).collect(),
        lang: kept.lang.clone(),
        made: kept.made.map(|at| at.to_string()),
        wrote: kept.wrote.map(|at| at.to_string()),
        locked: state.shut(kept.id),
        archived: state.held_away(kept),
        flagged: kept.flagged.is_some(),
    }
}

fn cut(text: String) -> Body {
    cut_at(text, LONGEST_BODY)
}

pub(crate) fn cut_at(text: String, longest: usize) -> Body {
    match text.char_indices().nth(longest) {
        Some((at, _)) => Body {
            text: text[..at].to_owned(),
            cut: true,
        },
        None => Body { text, cut: false },
    }
}

fn cut_from(whole: &str, from: usize) -> (Body, Option<String>) {
    let start = whole
        .char_indices()
        .nth(from)
        .map_or(whole.len(), |(at, _)| at);
    let body = cut(whole[start..].to_owned());
    let next = body.cut.then(|| Mark(from + LONGEST_BODY).to_string());
    (body, next)
}

fn read_whole(docs: &Path, file: &str, words: Option<&Words<'_>>) -> Result<String, Refused> {
    let coming = || words.is_some_and(|words| words.coming(file));
    tisty_session::reading::doc(docs, file, coming).map_err(why::told)
}

pub(crate) fn text_arg<'a>(args: &'a Value, key: &str) -> Result<Option<&'a str>, Refused> {
    match &args[key] {
        Value::Null => Ok(None),
        Value::String(said) => Ok(Some(said)),
        _ => Err(Refused::Invalid),
    }
}

pub(crate) fn json<T: Serialize>(value: &T) -> Result<Value, Refused> {
    serde_json::to_value(value).map_err(|_| Refused::Invalid)
}

// A node is shown when the plugin reaches its task or document; a tag or a file only beside one.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Sight {
    shown: HashSet<String>,
    known: HashSet<String>,
}

// An index a step behind may still hold a task or document gone from the state: only a tag or a file passes unknown.
impl Sight {
    fn shows(&self, id: &str) -> bool {
        self.shown.contains(id)
            || (!self.known.contains(id) && (id.starts_with('#') || id.contains('/')))
    }

    pub fn in_the_brain(mut self, docs: &Path, state: &State) -> Self {
        let kept_out = |class: &str| !policy::of(state, class).counts(Index::Brain);
        let mut classes = [policy::DOC, policy::IDEAS]
            .into_iter()
            .chain(policy::marked::chosen(state));
        if !classes.any(kept_out) {
            return self;
        }
        let judged = policy::Classes::read(docs, state);
        for kept in state.docs.values() {
            if self.shown.contains(&kept.file)
                && judged.of(kept) != policy::DIARY
                && !judged.policy(state, kept).counts(Index::Brain)
            {
                self.shown.remove(&kept.file);
            }
        }
        self
    }
}

pub fn sight(state: &State, record: &Installed) -> Sight {
    let tasks = state
        .tasks
        .values()
        .map(|task| (task.id.to_string(), task_reached(record, task)));
    let docs = state.docs.values().map(|kept| {
        let shown = state.doc_in_sight(kept)
            && match state.of_a_task(kept) {
                Some(task) => cards::page_reached(state, record, kept, task),
                None => doc_reached(state, record, kept),
            };
        (kept.file.clone(), shown)
    });
    let mut seen = Sight::default();
    for (id, shown) in tasks.chain(docs) {
        if shown {
            seen.shown.insert(id.clone());
        }
        seen.known.insert(id);
    }
    seen
}

#[derive(Debug)]
pub struct Drawn {
    sight: Sight,
    near: Vec<String>,
    dates: HashMap<String, String>,
}

#[derive(Debug)]
pub enum Planned {
    Ready(Value),
    Task(TaskRead, Option<String>),
    Search(Box<search::Asked>),
    Blocks(Box<blocks::Asked>),
    Doc(DocCard, String, Vec<MarkedIdea>, usize),
    Network(Drawn),
    Card(Sight, String),
    Own(String, crate::plugin_own::Asked),
    Settings(Box<Installed>, Vec<String>),
    Distros,
    Sessions(crate::plugin_sessions::Asked),
    Fetch(net::Asked),
    LinkedList(Vec<String>),
    LinkedRead(Vec<String>, String),
    LinkedStatus(String, Vec<String>, Option<String>),
    LinkedAsk(Box<Installed>, Option<Vec<String>>),
    LinkedPropose(proposed::Asked),
    Process(process::Asked),
}

#[cfg(test)]
pub fn plan(
    state: &State,
    record: &Installed,
    method: Method,
    args: &Value,
) -> Result<Planned, Refused> {
    admitted(record, method)?;
    plan_until(state, Path::new(""), record, method, args, &|| false)
}

// The one place a call's permission is asked, before any of it is done, so no method answers for its own.
fn admitted(record: &Installed, method: Method) -> Result<(), Refused> {
    let let_in = match method {
        Method::LinkedAsk => holds_linked(record),
        _ => std::iter::once(method.permission())
            .chain(method.beside())
            .any(|one| holds(record, one)),
    };
    match let_in {
        true => Ok(()),
        false => Err(Refused::Denied),
    }
}

// Decided on a snapshot of the state, never under the session lock; a stopped call gives up between items.
pub fn plan_until(
    state: &State,
    docs: &Path,
    record: &Installed,
    method: Method,
    args: &Value,
    stopped: &dyn Fn() -> bool,
) -> Result<Planned, Refused> {
    let planned = planned(state, docs, record, method, args, stopped)?;
    if stopped() {
        return Err(Refused::Cancelled);
    }
    Ok(planned)
}

fn planned(
    state: &State,
    docs: &Path,
    record: &Installed,
    method: Method,
    args: &Value,
    stopped: &dyn Fn() -> bool,
) -> Result<Planned, Refused> {
    match method {
        Method::TasksList => {
            let list = text_arg(args, "list")?;
            let after = after(args)?;
            let standing = cards::standing(args)?;
            let zone = jiff::tz::TimeZone::system();
            let found = state
                .tasks
                .values()
                .take_while(|_| !stopped())
                .filter(|task| after.is_none_or(|at| task.id > at))
                .filter(|task| task_reached(record, task) && standing.holds(task, &zone))
                .filter(|task| list.is_none_or(|asked| list_of(task).as_deref() == Some(asked)));
            let cards = listed(
                found,
                |task| task.id.to_string(),
                |task| task_card(state, record, task),
            );
            json(&cards).map(Planned::Ready)
        }
        Method::TasksGet => {
            let id: TaskId = text_arg(args, "id")?
                .ok_or(Refused::Invalid)?
                .parse()
                .map_err(|_| Refused::Invalid)?;
            let task = state
                .tasks
                .get(&id)
                .filter(|task| task_reached(record, task))
                .ok_or(Refused::Denied)?;
            let page = task_docs::of(state, id)
                .filter(|kept| cards::page_reached(state, record, kept, id))
                .map(|kept| kept.file.clone());
            let read = TaskRead {
                card: task_card(state, record, task),
                description: task.description.clone(),
                steps: task
                    .steps
                    .iter()
                    .map(|step| StepCard {
                        id: step.id.to_string(),
                        text: step.text.clone(),
                        done: step.done,
                    })
                    .collect(),
                page: None,
            };
            Ok(Planned::Task(read, page))
        }
        Method::TasksListRecords | Method::TasksListNotes => {
            crate::plugin_journal::answered(state, record, method, args).map(Planned::Ready)
        }
        Method::AgentsListSessions => {
            crate::plugin_sessions::asked(state, record, args).map(Planned::Sessions)
        }
        Method::DocsList => {
            let folder = text_arg(args, "folder")?;
            let after = after(args)?;
            let found = state
                .papers()
                .take_while(|_| !stopped())
                .filter(|kept| after.is_none_or(|at| kept.id > at))
                .filter(|kept| doc_reached(state, record, kept))
                .filter(|kept| {
                    folder.is_none_or(|asked| {
                        folders_up(state, kept.folder)
                            .iter()
                            .any(|one| one == asked)
                    })
                });
            let cards = listed(
                found,
                |kept| kept.id.to_string(),
                |kept| doc_card(state, record, kept),
            );
            json(&cards).map(Planned::Ready)
        }
        Method::DocsRead => {
            let DocsRead { id: asked, after } = tisty_plugin::calls::read(args)?;
            let asked = asked.as_str();
            let id = asked.parse::<DocId>().ok();
            let kept = state
                .papers()
                .find(|kept| Some(kept.id) == id || kept.file == asked)
                .filter(|kept| doc_reached(state, record, kept))
                .ok_or(Refused::Denied)?;
            Ok(Planned::Doc(
                doc_card(state, record, kept),
                kept.file.clone(),
                kept.ideas_flagged.iter().map(idea_marked).collect(),
                after.map_or(0, |after| after.0),
            ))
        }
        Method::TasksSearch | Method::DocsSearch => {
            let asked = search::asked(state, record, method, args, stopped)?;
            Ok(Planned::Search(Box::new(asked)))
        }
        Method::DocsBlocks => {
            let asked = blocks::asked(state, record, args, stopped)?;
            Ok(Planned::Blocks(Box::new(asked)))
        }
        Method::LinksNetwork => {
            let near = text_arg(args, "near")?.map(str::to_owned);
            let sight = sight(state, record).in_the_brain(docs, state);
            // As the person's own view does, it starts beside what was touched last, among what the plugin sees.
            let unseen: HashSet<String> = sight.known.difference(&sight.shown).cloned().collect();
            let touched = brainsty::touched_last(state, &unseen);
            Ok(Planned::Network(Drawn {
                sight,
                near: near.into_iter().chain(touched).collect(),
                dates: brainsty::dates(state),
            }))
        }
        Method::TasksListLists => json(&cards::lists(state, record)).map(Planned::Ready),
        Method::DocsListFolders => json(&cards::folders(state, record)).map(Planned::Ready),
        Method::LinksCard => {
            let id = text_arg(args, "id")?.ok_or(Refused::Invalid)?.to_owned();
            if let Some(tag) = id.strip_prefix('#')
                && !cards::tag_reached(state, record, tag)
            {
                return Err(Refused::Denied);
            }
            let sight = sight(state, record).in_the_brain(docs, state);
            if !sight.shows(&id) {
                return Err(Refused::Denied);
            }
            Ok(Planned::Card(sight, id))
        }
        Method::LinkedList => Ok(Planned::LinkedList(record.linked.clone())),
        Method::LinkedRead => {
            let path = text_arg(args, "path")?.ok_or(Refused::Invalid)?;
            Ok(Planned::LinkedRead(record.linked.clone(), path.to_owned()))
        }
        Method::LinkedStatus => {
            let path = text_arg(args, "path")?.map(str::to_owned);
            Ok(Planned::LinkedStatus(
                record.id.clone(),
                record.linked.clone(),
                path,
            ))
        }
        Method::LinkedPropose => proposed::asked(args).map(Planned::LinkedPropose),
        Method::LinkedResolve => proposed::resolving(args).map(Planned::LinkedPropose),
        Method::ProcessesRun => process::asked(args).map(Planned::Process),
        Method::LinkedAsk => Ok(Planned::LinkedAsk(
            Box::new(record.clone()),
            asked::patterns(args)?,
        )),
        Method::StoreGet | Method::StoreSet | Method::StoreDelete | Method::StoreKeys => {
            let asked = crate::plugin_own::asked(method, args)?;
            Ok(Planned::Own(record.id.clone(), asked))
        }
        Method::SettingsGet => {
            crate::plugin_settings::asked(record)?;
            Ok(Planned::Settings(
                Box::new(record.clone()),
                crate::plugin_settings::folders_of(state),
            ))
        }
        Method::WslList => Ok(Planned::Distros),
        Method::NetworkFetch => net::asked(record, args).map(Planned::Fetch),
        // Told from the session's settings and places, which a plan on the state does not hold.
        Method::SyncStatus | Method::FilesFacts | Method::FilesThumb | Method::NoticesShow => {
            Err(Refused::Unknown)
        }
        Method::AgentsState
        | Method::AgentsRows
        | Method::AgentsWaiting
        | Method::AgentsReaders
        | Method::AgentsPlan
        | Method::AgentsMeters => Err(Refused::Unknown),
        Method::TasksCreate | Method::TasksUpdate | Method::TasksSteps | Method::TasksNote => {
            Err(Refused::Unknown)
        }
        Method::DocsUpdate
        | Method::DocsAddEntry
        | Method::DocsAppend
        | Method::DocsCreate
        | Method::DocsUnflag => Err(Refused::Unknown),
    }
}

#[cfg(test)]
pub fn finish(planned: Planned, paths: &Paths) -> Result<Value, Refused> {
    finished(planned, &paths.docs(), Some(paths), None, &|| false)
}

pub fn finish_until(
    planned: Planned,
    paths: &Paths,
    words: Option<&Words<'_>>,
    stopped: &dyn Fn() -> bool,
) -> Result<Value, Refused> {
    if stopped() {
        return Err(Refused::Cancelled);
    }
    let value = finished(planned, &paths.docs(), Some(paths), words, stopped)?;
    if stopped() {
        return Err(Refused::Cancelled);
    }
    Ok(value)
}

// The index is read in one query that cannot be broken off; a stop only cuts the walk over what it found.
fn drawn(
    asked: Drawn,
    brain: Option<&Paths>,
    stopped: &dyn Fn() -> bool,
) -> Result<Value, Refused> {
    let Drawn { sight, near, dates } = asked;
    let network =
        brain.and_then(|paths| brainsty::network(paths, |id| !stopped() && sight.shows(id), &near));
    json(&network.map(|mut network| {
        network.dated(&dates);
        network
    }))
}

fn finished(
    planned: Planned,
    docs: &Path,
    brain: Option<&Paths>,
    words: Option<&Words<'_>>,
    stopped: &dyn Fn() -> bool,
) -> Result<Value, Refused> {
    match planned {
        Planned::Ready(value) => Ok(value),
        Planned::Task(mut read, page) => {
            read.page = page.and_then(|file| read_whole(docs, &file, words).ok().map(cut));
            json(&read)
        }
        Planned::Doc(card, file, marks, from) => {
            let whole = read_whole(docs, &file, words)?;
            let (body, next) = cut_from(&whole, from);
            let print = (from == 0 && !body.cut).then(|| print_of_text(&whole));
            let on = match marks.is_empty() {
                true => Vec::new(),
                false => brainstorm::ideas_on(&body.text),
            };
            let still = |one: &MarkedIdea| {
                on.iter()
                    .any(|idea| idea.heading == one.heading && idea.text == one.text)
            };
            let ideas_flagged = marks.into_iter().filter(still).collect();
            json(&DocRead {
                card,
                body,
                next,
                print,
                ideas_flagged,
            })
        }
        Planned::Search(asked) => search::found(&asked, docs, stopped),
        Planned::Blocks(asked) => {
            let drawer = words.and_then(Words::drawer);
            let paths = brain.ok_or(Refused::Failed)?;
            blocks::found(*asked, paths, drawer.as_deref(), stopped)
        }
        Planned::Network(asked) => drawn(asked, brain, stopped),
        Planned::Card(sight, id) => {
            let today = jiff::ZonedDateTime::now().date();
            let card = brain.and_then(|paths| {
                brainsty::card_of(paths, &id, today, |one| !stopped() && sight.shows(one))
            });
            json(&card)
        }
        // Its file is read and written only here, after the state's snapshot was let go.
        Planned::Own(id, asked) => {
            let paths = brain.ok_or(Refused::Failed)?;
            crate::plugin_own::answered(&paths.private(), &id, asked)
        }
        Planned::Settings(record, folders) => {
            let paths = brain.ok_or(Refused::Failed)?;
            let manifest = crate::plugin_open::approved_manifest(&paths.plugins(), &record)
                .ok_or(Refused::Failed)?;
            json(&crate::plugin_settings::held_for(
                &paths.private(),
                &record.id,
                &manifest.contributes.settings,
                &folders,
            ))
        }
        Planned::Sessions(asked) => {
            let paths = brain.ok_or(Refused::Failed)?;
            let now = jiff::Timestamp::now();
            let standing = standing_here(paths, &asked.task(), now);
            json(&crate::plugin_sessions::told(asked, standing))
        }
        Planned::Distros => json(&crate::plugin_bridge_platform::distros()),
        Planned::Fetch(asked) => net::fetched(asked, stopped).and_then(|said| json(&said)),
        Planned::LinkedList(approved) => {
            let doors = Doors::here(&brain.ok_or(Refused::Failed)?.private());
            json(&linked::with_bases_here(|bases| {
                linked::listed(&approved, bases, &doors, stopped)
            })?)
        }
        Planned::LinkedRead(approved, path) => {
            let doors = Doors::here(&brain.ok_or(Refused::Failed)?.private());
            json(&linked::with_bases_here(|bases| {
                linked::read(&approved, &path, bases, &doors)
            })?)
        }
        // The window alone gets this answer: it shows the places to the person and tells the plugin only the names.
        Planned::LinkedAsk(record, patterns) => {
            let paths = brain.ok_or(Refused::Failed)?;
            let manifest = crate::plugin_open::approved_manifest(&paths.plugins(), &record)
                .ok_or(Refused::Failed)?;
            json(&linked::with_bases_here(|bases| {
                asked::targets(
                    &manifest.linked,
                    &record.linked,
                    patterns.as_deref(),
                    bases,
                    &Doors::here(&paths.private()),
                )
            })?)
        }
        // The window alone gets this too: the plugin learns how it ended, never what the file held.
        Planned::LinkedPropose(asked) => {
            json(&proposed::look(words.ok_or(Refused::Failed)?, asked)?)
        }
        Planned::Process(asked) => json(&process::look(
            words.ok_or(Refused::Failed)?.record(),
            asked,
        )?),
        Planned::LinkedStatus(id, approved, path) => {
            let paths = brain.ok_or(Refused::Failed)?;
            let folder = led::folder(&paths.private(), &id);
            let here = tisty_core::machine::here().unwrap_or_default();
            let book = led::Book::open(&folder, &here);
            let want = |doc: &str, at: &Path| words?.wanted(doc, at).ok();
            let asked = led::Asked {
                approved: &approved,
                said: path.as_deref(),
                want: &want,
                doors: &Doors::here(&paths.private()),
            };
            json(&linked::with_bases_here(|bases| {
                led::status(&folder, &book, &asked, bases, stopped)
            })?)
        }
    }
}

#[cfg(test)]
pub fn answer(
    state: &State,
    docs: &Path,
    record: &Installed,
    method: Method,
    args: &Value,
) -> Result<Value, Refused> {
    finished(
        plan(state, record, method, args)?,
        docs,
        None,
        None,
        &|| false,
    )
}

#[cfg(test)]
pub fn answer_in(
    state: &State,
    paths: &Paths,
    record: &Installed,
    method: Method,
    args: &Value,
) -> Result<Value, Refused> {
    finish(plan(state, record, method, args)?, paths)
}

// How this computer syncs and when it last did: never where, with whom or under which account.
#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SyncStatus {
    mode: &'static str,
    last: Option<String>,
}

pub fn sync_status(session: &Session, record: &Installed) -> Result<SyncStatus, Refused> {
    if !holds(record, Method::SyncStatus.permission()) {
        return Err(Refused::Denied);
    }
    // Asked without a way to reach the cloud, so no carrier is built and no key is read with the session held.
    let chosen = tisty_carrier::chosen_with(session.config.sync.as_ref(), None).chosen;
    let mode = match chosen {
        tisty_carrier::Chosen::Folder => "folder",
        tisty_carrier::Chosen::Cloud => "cloud",
        tisty_carrier::Chosen::Alone | tisty_carrier::Chosen::Later => "off",
    };
    let last = session.config.synced_at.filter(|_| mode != "off");
    Ok(SyncStatus {
        mode,
        last: last.map(|at| at.to_string()),
    })
}

// Read again with the lock let go, so a plugin that writes never holds the window's commands behind it.
pub(crate) fn caught_up(session: &Mutex<Session>) -> Result<(), Refused> {
    let (stale, paths, writes) = {
        let session = held(session);
        (session.stale(), session.paths.clone(), session.writes())
    };
    if stale {
        let fresh = crate::session::projected(&paths, writes).map_err(why::failed)?;
        held(session).adopt(fresh);
    }
    Ok(())
}

// The session lock is held only to take the state's snapshot; the snapshot is dropped before any file or index is read.
pub fn call_until(
    session: &Mutex<Session>,
    record: &Installed,
    method: Method,
    args: &Value,
    stopped: &dyn Fn() -> bool,
) -> Result<Value, Refused> {
    admitted(record, method)?;
    if method == Method::SyncStatus {
        let said = sync_status(&held(session), record)?;
        return json(&said);
    }
    if files::answers(method) {
        return files::call(session, record, method, args, stopped);
    }
    if crate::plugin_agents::answers(method) {
        return crate::plugin_agents::call(session, record, method, args, stopped);
    }
    // Held until the answer is made, whichever way this ends.
    let _turn = match search::paced(method) {
        true => Some(search::turn(&record.id, method, std::time::Instant::now())?),
        false => None,
    };
    let writes = method.permission() == crate::plugin_tasks::PERMISSION;
    if writes {
        caught_up(session)?;
    }
    let (state, paths, agent) = {
        let session = held(session);
        let agent = session.seated_agent().cloned();
        (Arc::clone(&session.state), session.paths.clone(), agent)
    };
    if writes {
        let planned = crate::plugin_tasks::planned(&state, record, agent.as_ref(), method, args);
        drop(state);
        let (planned, agent) = (planned?, agent.ok_or(Refused::Closed)?);
        if stopped() {
            return Err(Refused::Cancelled);
        }
        let said = crate::plugin_tasks::written(&paths, &agent, record, planned)?;
        // It is written already: a look back that failed is the window's next one to make, never a refusal.
        let _ = caught_up(session);
        return Ok(said);
    }
    let planned = plan_until(&state, &paths.docs(), record, method, args, stopped);
    drop(state);
    finish_until(planned?, &paths, Some(&Words::of(session, record)), stopped)
}

#[tauri::command]
pub async fn plugin_call(
    app: tauri::AppHandle,
    approved: tauri::State<'_, Approved>,
    calls: tauri::State<'_, Calls>,
    id: String,
    call: String,
    method: String,
    args: Value,
) -> Result<Value, Said> {
    use tauri::Manager;
    let record = approved.record(&id).ok_or(Refused::Denied)?;
    let method = Method::named(&method).ok_or(Refused::Unknown)?;
    if let Some(lacks) = lacks::nowhere(method).or_else(|| lacks::person(&record, method)) {
        return Err(Refused::Lacks(lacks).into());
    }
    let ticket = calls.begin(&id, &call)?;
    // Off the async runtime: a plugin keeping its calls busy never holds a thread the window needs.
    tauri::async_runtime::spawn_blocking(move || {
        let session = app.state::<Mutex<Session>>();
        let approved = app.state::<Approved>();
        // Taken back while it runs, a permission ends the call it let in.
        let stopped = || ticket.stopped() || !approved.stands(&record, method);
        let said = match method {
            one if notices::answers(one) => notices::call(&app, &record, &args, &stopped),
            one if crate::plugin_docs::answers(one) => {
                crate::plugin_docs::call(&session, &record, one, &args, &stopped)
                    .map(|written| crate::plugin_docs::said(&app, &record, written))
            }
            _ => call_until(&session, &record, method, &args, &stopped),
        };
        said.map_err(|why| match why {
            Refused::Cancelled if !ticket.stopped() => {
                lacks::taken_back(approved.record(&record.id).as_ref(), method)
            }
            other => other,
        })
        .map_err(|why| Said::to(&record, why))
    })
    .await
    // A call that broke is a failure, never a stop: only a cancel the window asked for says cancelled.
    .map_err(|_| Refused::Failed)?
}

#[tauri::command]
pub async fn plugin_standing(
    app: tauri::AppHandle,
    approved: tauri::State<'_, Approved>,
    calls: tauri::State<'_, Calls>,
    id: String,
    method: String,
    path: Option<String>,
) -> Result<Option<Lacks>, Said> {
    use tauri::Manager;
    let record = approved.record(&id).ok_or(Refused::Denied)?;
    let method = Method::named(&method).ok_or(Refused::Unknown)?;
    let ticket = calls.begin(&id, &ulid::Ulid::generate().to_string())?;
    let said = tauri::async_runtime::spawn_blocking(move || {
        let _place = ticket;
        let (private, shared) = folders_of(&held(&app.state::<Mutex<Session>>()));
        let doors = Doors::here(&private);
        let said = linked::with_bases_here(|bases| {
            lacks::standing(&record, method, path.as_deref(), &doors, bases)
        })?;
        Ok::<_, Refused>(said.or_else(|| match method {
            Method::FilesThumb => files::shared_shut(&private, shared.as_deref()),
            _ if notices::answers(method) => notices::lacking_now(&app),
            _ => None,
        }))
    });
    Ok(said.await.map_err(|_| Refused::Failed)??)
}

pub fn folders_of(session: &Session) -> (PathBuf, Option<PathBuf>) {
    (session.paths.private(), session.shared_now())
}

pub fn knocked(private: &Path, patterns: &[String]) {
    linked::with_bases_here(|bases| {
        let places = tisty_plugin::targets::starts(patterns, bases);
        Doors::here(private).knock(bases.home, places.into_iter().map(|(_, at)| at));
    });
}

pub fn folders_kept(
    (private, shared): (&Path, Option<&Path>),
    record: &Installed,
    method: Option<&str>,
    path: Option<&str>,
) -> Result<Vec<FolderKept>, Refused> {
    if method.and_then(Method::named) == Some(Method::FilesThumb) {
        let shut = files::shared_shut(private, shared).zip(shared);
        return Ok(shut
            .map(|(lacks, at)| FolderKept {
                folder: at.to_string_lossy().into_owned(),
                ask: Some(lacks.ask),
            })
            .into_iter()
            .collect());
    }
    linked::with_bases_here(|bases| {
        let names = lacks::named(record, path, bases)?;
        Ok(lacks::kept(&names, &Doors::here(private), bases))
    })
}

#[tauri::command]
pub async fn plugin_knock(
    app: tauri::AppHandle,
    approved: tauri::State<'_, Approved>,
    id: String,
    path: Option<String>,
) -> Result<(), Said> {
    use tauri::Manager;
    let record = approved.record(&id).ok_or(Refused::Denied)?;
    let names = linked::with_bases_here(|bases| lacks::named(&record, path.as_deref(), bases))?;
    tauri::async_runtime::spawn_blocking(move || {
        let private = held(&app.state::<Mutex<Session>>()).paths.private();
        knocked(&private, &names);
    })
    .await
    .map_err(|_| Refused::Failed.into())
}

#[tauri::command]
pub fn plugin_cancel(calls: tauri::State<'_, Calls>, id: String, call: String) {
    calls.cancel(&id, &call);
}

/// The person said yes to the proposal that ticket showed them.
#[tauri::command]
pub async fn plugin_linked_yes(
    app: tauri::AppHandle,
    approved: tauri::State<'_, Approved>,
    id: String,
    ticket: String,
) -> crate::Answer<()> {
    use tauri::Manager;
    let record = approved
        .record(&id)
        .ok_or_else(|| crate::Refusal::of("gone"))?;
    let window = app.clone();
    let moved = crate::elsewhere(move || {
        let session = app.state::<Mutex<Session>>();
        proposed::write(&Words::of(&session, &record), &ticket)
    })
    .await?
    .map_err(|why| {
        crate::Refusal::of(match why {
            Refused::Changed | Refused::Missing => "changed",
            _ => "notWritten",
        })
    })?;
    if moved {
        let _ = crate::to_window::ToWindow::Stirred(None).everywhere(&window);
    }
    Ok(())
}

#[cfg(test)]
#[path = "plugin_bridge_test.rs"]
mod tests;
