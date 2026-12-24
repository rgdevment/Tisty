// Every write goes through `tisty_core::Pen`; tests keep the store's own calls.
#![cfg_attr(not(test), deny(clippy::disallowed_methods))]

use std::sync::Mutex;

mod admitting;
mod afar;
mod answers;
mod asked;
mod awaiting;
mod booking;
mod bringing;
mod clocking;
mod command;
mod desktop;
mod diagramming;
mod drawn;
#[cfg(test)]
mod ending;
mod engine;
mod entering;
mod finding;
mod finishing;
mod glimpse;
mod handed;
mod handlers;
mod hearing;
mod herald;
#[cfg(all(test, tisty_flag = "plugins"))]
mod housed;
mod identity;
mod leaving;
mod light_view;
mod linking;
mod material;
mod moving;
mod native;
mod news;
#[cfg(test)]
#[path = "../build/officials.rs"]
mod officials;
mod pdf;
mod pieces;
mod platform;
mod plugged;
#[cfg(tisty_flag = "plugins")]
mod plugin_agents;
#[cfg(tisty_flag = "plugins")]
mod plugin_bridge;
#[cfg(tisty_flag = "plugins")]
mod plugin_bridge_platform;
#[cfg(tisty_flag = "plugins")]
mod plugin_bundled;
#[cfg(tisty_flag = "plugins")]
mod plugin_capture;
#[cfg(tisty_flag = "plugins")]
mod plugin_cards;
#[cfg(tisty_flag = "plugins")]
mod plugin_copy;
#[cfg(tisty_flag = "plugins")]
mod plugin_create;
#[cfg(tisty_flag = "plugins")]
mod plugin_docs;
#[cfg(tisty_flag = "plugins")]
mod plugin_events;
mod plugin_frame;
#[cfg(tisty_flag = "plugins")]
mod plugin_health;
#[cfg(tisty_flag = "plugins")]
mod plugin_items;
#[cfg(tisty_flag = "plugins")]
mod plugin_journal;
#[cfg(tisty_flag = "plugins")]
mod plugin_keys;
#[cfg(tisty_flag = "plugins")]
mod plugin_launch;
#[cfg(tisty_flag = "plugins")]
mod plugin_lending;
mod plugin_native;
#[cfg(tisty_flag = "plugins")]
mod plugin_open;
#[cfg(tisty_flag = "plugins")]
mod plugin_own;
#[cfg(tisty_flag = "plugins")]
mod plugin_rounds;
#[cfg(all(test, tisty_flag = "plugins"))]
#[path = "plugin_samples_test.rs"]
mod plugin_samples;
#[cfg(tisty_flag = "plugins")]
mod plugin_save;
#[cfg(tisty_flag = "plugins")]
mod plugin_secrets;
#[cfg(tisty_flag = "plugins")]
mod plugin_sessions;
#[cfg(tisty_flag = "plugins")]
mod plugin_settings;
#[cfg(tisty_flag = "plugins")]
mod plugin_sheets;
#[cfg(tisty_flag = "plugins")]
mod plugin_swap;
#[cfg(tisty_flag = "plugins")]
mod plugin_tasks;
#[cfg(tisty_flag = "plugins")]
mod plugin_trees;
#[cfg(tisty_flag = "plugins")]
mod plugin_watch;
mod queued;
mod quick_keys;
mod reaching;
mod refusing;
mod report;
mod runs;
mod sealing;
mod session;
mod shop;
mod spelling;
mod starting;
mod summing;
mod surviving;
mod sync_trouble;
mod to_window;
mod tray;
mod unsealing;
mod update;
mod viewing;
mod vouching;
mod waking;
mod weighing;
mod wiring;

use tauri::Manager;
use tisty_core::api::mcp::skill_runs;
use tisty_core::api::syncing::backup;
use tisty_core::api::tasks::task_docs;

#[cfg(test)]
use asked::Resolving;

// A process keeps one log, so a test that points it at its own file holds this for as long as it reads it:
// a lock of each test file's own let the others write into it.
#[cfg(test)]
pub(crate) static LOG_ALONE: std::sync::Mutex<()> = std::sync::Mutex::new(());
pub(crate) use asked::{Change, View, ahead, dated_field, recalled, repeated, tagged};
use platform::{CommandReach, Current, Lifecycle, Sight, Spelling, Tether, Tray};
pub(crate) use refusing::{Refusal, blamed, or_behind, refusal_code};
pub(crate) use refusing::{behind_here, where_it_comes_from};
pub(crate) use session::Session;
pub(crate) use summing::{Counted, tags_in_use};
#[cfg(test)]
pub(crate) use summing::{coming, recurring};
use surviving::caught;
pub(crate) use sync_trouble::{said, said_carrying};
use tisty_session::photo::Snapshot;
use to_window::ToWindow;
pub(crate) use weighing::weighed;

use tisty_core::{
    Op, Reading, State, Task,
    api::tasks::view::{Filter, Scope},
    event::TaskPatch,
    witness::{self, Fact, channel},
};

type Answer<T> = std::result::Result<T, Refusal>;

fn held(session: &Mutex<Session>) -> std::sync::MutexGuard<'_, Session> {
    session
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Disk work that grows with the store belongs on a thread of its own: a command that is an
/// `async fn` runs on the executor, and the window stops drawing until it returns.
async fn elsewhere<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> Answer<T> {
    tauri::async_runtime::spawn_blocking(move || caught("elsewhere", work))
        .await
        .unwrap_or_else(|e| {
            witness::error(
                channel::WINDOW,
                "a piece of work never came back",
                &[("why", Fact::Why(e.to_string()))],
            );
            Err(Refusal::of("internal"))
        })
}

fn today() -> jiff::civil::Date {
    jiff::ZonedDateTime::now().date()
}

fn zone() -> String {
    jiff::ZonedDateTime::now()
        .time_zone()
        .iana_name()
        .unwrap_or("UTC")
        .to_string()
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct Carrying {
    chosen: Option<String>,
    keeper: Option<String>,
    kept_by: Option<String>,
    asked: bool,
    greets: bool,
    meets_plugins: bool,
    last: Option<String>,
    heard: Option<String>,
    open: usize,
    archived: usize,
    lists: usize,
    attachments: usize,
    weight: u64,
    carries: u64,
    shared_was: Option<String>,
    shared_was_later: bool,
    later: bool,
    mode: &'static str,
    cloud: Option<String>,
    cloud_provider: Option<String>,
    cloud_offered: bool,
    clouds: Vec<&'static str>,
    backed_up_at: Option<String>,
    frees_space: bool,
}

fn language<R: tauri::Runtime>(app: &tauri::AppHandle<R>, locale: &Option<String>) {
    let locale = native::lang(locale.as_deref());
    tray::reword(
        app,
        &tray::Words {
            show: worded(locale, "show"),
            capture: worded(locale, "capture"),
            quit: worded(locale, "quit"),
        },
    );
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct Settling {
    ran: bool,
    brought: bool,
    agrees: bool,
    was: Option<String>,
    stuck: Option<Refusal>,
}

const HERE: &str = env!("CARGO_PKG_VERSION");

fn stop(found: Option<Option<usize>>) -> Option<usize> {
    found.flatten()
}

fn signing(state: &tisty_core::State) -> Option<String> {
    state.signed.alias.clone()
}

// The MSIX package ships the executable alone, so the guide travels inside the binary.
fn stale(mine: Option<&str>, now: Option<&str>) -> bool {
    matches!((mine, now), (Some(mine), Some(now)) if mine != now)
}

/// Changing a folder the archive holds, or filing anything into it, is refused everywhere.
pub(crate) fn folder_open(
    state: &State,
    at: tisty_core::model::FolderId,
    holds: bool,
) -> Answer<()> {
    match state.folder_away(at) {
        true => Err(Refusal::of(match holds {
            true => "folderAwayHolds",
            false => "folderAway",
        })),
        false => Ok(()),
    }
}

fn doc_out(state: &State, id: tisty_core::model::DocId) -> Answer<()> {
    let Some(kept) = state.docs.get(&id) else {
        return Ok(());
    };
    if answers::mothers::gone_with_task(state, kept) {
        return Err(Refusal::of("goneWithTask"));
    }
    match (state.held_by_another(kept), kept.page_of.is_some()) {
        (true, true) => Err(Refusal::of("pageIsAway")),
        (true, false) => Err(Refusal::of("folderIsAway")),
        (false, _) => Ok(()),
    }
}

const SETTLED_IN: jiff::SignedDuration = jiff::SignedDuration::from_hours(24 * 14);
const CLOSED_ENOUGH: usize = 10;
const PAPERS_ENOUGH: usize = 10;

#[derive(Debug, PartialEq, Eq)]
enum Asking {
    Start,
    Wait,
    Now,
}

fn asking(
    asked: Option<bool>,
    since: Option<jiff::Timestamp>,
    now: jiff::Timestamp,
    papers: usize,
    closed: impl FnOnce() -> usize,
) -> Asking {
    if asked.unwrap_or(false) {
        return Asking::Wait;
    }
    let Some(since) = since.filter(|at| *at <= now) else {
        return Asking::Start;
    };
    if now.duration_since(since) < SETTLED_IN {
        return Asking::Wait;
    }
    if papers >= PAPERS_ENOUGH {
        return Asking::Now;
    }
    if closed() < CLOSED_ENOUGH {
        return Asking::Wait;
    }
    Asking::Now
}

#[derive(serde::Serialize, Debug, PartialEq, Eq)]
pub struct DoorDue {
    why: &'static str,
    by: Option<String>,
}

fn knocking(
    open: bool,
    knock: Option<tisty_core::api::mcp::agent::Knock>,
    heard: Option<jiff::Timestamp>,
) -> Option<DoorDue> {
    let knock = knock.filter(|one| !open && heard.is_none_or(|heard| one.at > heard))?;
    Some(DoorDue {
        why: "knocked",
        by: knock.by,
    })
}

fn offering(seen: usize, wired: usize, open: bool) -> Option<DoorDue> {
    let why = if seen > 0 && wired == 0 {
        "installed"
    } else if wired > 0 && !open {
        "mute"
    } else {
        return None;
    };
    Some(DoorDue { why, by: None })
}

/// A folder that already holds a store is the meeting place itself; anywhere else we hang ours
/// inside, so pointing at Documents does not scatter the store through it.
fn room(at: &std::path::Path) -> std::path::PathBuf {
    if tisty_carrier::considering(at).theirs().is_some() || at.join(tisty_carrier::STORE).is_dir() {
        return at.to_path_buf();
    }
    tisty_core::api::documents::keepers::suggested(at)
}

type Placing = (Option<ulid::Ulid>, Option<ulid::Ulid>, String);

fn placed(beside: Option<Placing>, fresh: &str) -> Placing {
    match beside {
        Some((folder, page_of, order)) => (folder, page_of, tisty_core::order::after(&order)),
        None => (None, None, fresh.to_string()),
    }
}

fn within(at: &std::path::Path, ours: &[std::path::PathBuf]) -> bool {
    let Ok(real) = at.canonicalize() else {
        return false;
    };
    ours.iter()
        .filter_map(|one| one.canonicalize().ok())
        .any(|one| real.starts_with(&one))
}

fn show(at: &std::path::Path, said: &str) -> Answer<()> {
    tauri_plugin_opener::reveal_item_in_dir(at)
        .map_err(|_| Refusal::about("cannotOpen", said.to_string()))
}

// Erasing has no undo, so it is judged against the store as it is now — an agent or the
// terminal may have written since the window last looked.
fn erasing(session: &mut Session, id: tisty_core::TaskId) -> Answer<()> {
    session.reload()?;
    if !session.state.tasks.contains_key(&id) {
        return Err(Refusal::of("notATaskId"));
    }
    match session.state.erasable(id) {
        Ok(()) => {}
        Err(tisty_core::model::Stays::Open) => return Err(Refusal::of("onlyArchivedGoes")),
        Err(tisty_core::model::Stays::Story) => return Err(Refusal::of("storyStays")),
        Err(tisty_core::model::Stays::Routine) => return Err(Refusal::of("routineStays")),
        Err(tisty_core::model::Stays::Parts) => return Err(Refusal::of("partsStay")),
    }
    let docs: Vec<(tisty_core::model::DocId, String)> = task_docs::of(&session.state, id)
        .into_iter()
        .chain(task_docs::step_pages_of(&session.state, id))
        .map(|one| (one.id, one.file.clone()))
        .collect();
    session.commit_all(task_docs::erased_with(&session.state, id))?;
    let gone: Vec<String> = docs
        .into_iter()
        .filter(|(doc, _)| !session.state.docs.contains_key(doc))
        .map(|(_, file)| file)
        .collect();
    if !gone.is_empty() {
        session.forget_files(&gone);
    }
    Ok(())
}

fn reading_as(session: &mut Session, id: tisty_core::TaskId, how: Reading) -> Answer<Task> {
    session.reload()?;
    let task = session
        .state
        .tasks
        .get(&id)
        .ok_or_else(|| Refusal::of("notATaskId"))?;
    if task.is_open() {
        return Err(Refusal::of("onlyClosedConverts"));
    }
    if task.reading() == Reading::Routine {
        return Err(Refusal::of("routineReadsAsRoutine"));
    }
    session.commit(Op::TaskUpdate {
        id,
        d: TaskPatch {
            read_as: Some(Some(how)),
            ..Default::default()
        },
    })?;
    session
        .state
        .tasks
        .get(&id)
        .cloned()
        .ok_or_else(|| Refusal::of("notATaskId"))
}

struct Perched(bool);

fn worded(lang: &str, key: &str) -> String {
    native::text(lang, key).to_string()
}

#[derive(Default)]
struct Updating(OneAtATime);

#[derive(Default)]
pub(crate) struct Landed(pub(crate) std::sync::atomic::AtomicBool);

#[derive(Default)]
struct Fetching(OneAtATime);

#[derive(Default)]
struct Packing(OneAtATime);

/// The account whose cloud left behind is being emptied, which goes on without the round's hold.
#[derive(Default)]
struct Erasing(Mutex<Option<String>>);

struct Emptying<'a>(&'a Erasing);

impl Drop for Emptying<'_> {
    fn drop(&mut self) {
        *self.0.held() = None;
    }
}

impl Erasing {
    fn held(&self) -> std::sync::MutexGuard<'_, Option<String>> {
        self.0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    fn claim(&self, account: &str) -> Option<Emptying<'_>> {
        let mut held = self.held();
        if held.is_some() {
            return None;
        }
        *held = Some(account.to_string());
        Some(Emptying(self))
    }

    fn of(&self, account: &str) -> bool {
        self.held().as_deref() == Some(account)
    }

    fn going(&self) -> bool {
        self.held().is_some()
    }
}

impl Packing {
    fn taken(&self) -> Answer<Releasing<'_>> {
        self.0.claim().ok_or_else(|| Refusal::of("stillPacking"))
    }
}

struct Releasing<'a>(&'a OneAtATime);

impl Drop for Releasing<'_> {
    fn drop(&mut self) {
        use std::sync::atomic::Ordering;
        self.0.round_began.store(0, Ordering::Release);
        self.0.held.store(false, Ordering::Release);
    }
}

/// When a round with the cloud took the hold, so one turned away can say how long it has run.
struct OneAtATime {
    held: std::sync::atomic::AtomicBool,
    round_began: std::sync::atomic::AtomicU64,
    changing: Mutex<()>,
}

impl Default for OneAtATime {
    fn default() -> Self {
        Self::idle()
    }
}

impl OneAtATime {
    const fn idle() -> Self {
        Self {
            held: std::sync::atomic::AtomicBool::new(false),
            round_began: std::sync::atomic::AtomicU64::new(0),
            changing: Mutex::new(()),
        }
    }

    fn claim(&self) -> Option<Releasing<'_>> {
        use std::sync::atomic::Ordering;
        self.held
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .is_ok()
            .then(|| Releasing(self))
    }

    // Held until a change of place is told, so one told late never lands over the change after it.
    fn changing(&self) -> std::sync::MutexGuard<'_, ()> {
        self.changing
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    fn claim_round(&self) -> Option<Releasing<'_>> {
        let claimed = self.claim()?;
        self.round_began
            .store(now_secs(), std::sync::atomic::Ordering::Release);
        Some(claimed)
    }

    // Zero while a merge, a move or a rebuild holds it, or in the instant before a round says when it began.
    fn round_held_for(&self) -> u64 {
        use std::sync::atomic::Ordering;
        match self.round_began.load(Ordering::Acquire) {
            0 => 0,
            began => now_secs().saturating_sub(began),
        }
    }

    fn in_round(&self) -> bool {
        self.round_began.load(std::sync::atomic::Ordering::Acquire) != 0
    }

    fn taken(&self) -> Answer<Releasing<'_>> {
        self.claim().ok_or_else(|| Refusal::of("stillCarrying"))
    }

    async fn waited(&self, within: std::time::Duration) -> Answer<Releasing<'_>> {
        let began = std::time::Instant::now();
        loop {
            if let Some(done) = self.claim() {
                return Ok(done);
            }
            if began.elapsed() >= within {
                return Err(Refusal::of("stillCarrying"));
            }
            let _ =
                tauri::async_runtime::spawn_blocking(|| std::thread::sleep(TURN_ASKED_AGAIN)).await;
        }
    }
}

fn now_secs() -> u64 {
    jiff::Timestamp::now().as_second().unsigned_abs()
}

const TURN_ASKED_AGAIN: std::time::Duration = std::time::Duration::from_millis(100);
const ROUND_WAITED_OUT: std::time::Duration = std::time::Duration::from_secs(120);

pub use leaving::{asked_to_unreach, unreach};

/// Leaving from the window as the uninstaller does; what could not be undone is named, unless asked to go anyway.
#[tauri::command]
async fn leave_here(
    session: tauri::State<'_, Mutex<Session>>,
    alone: tauri::State<'_, OneAtATime>,
    booking: tauri::State<'_, booking::Booking>,
    anyway: Option<bool>,
) -> Answer<Vec<String>> {
    let _done = alone.inner().waited(ROUND_WAITED_OUT).await?;
    let reached = tauri::async_runtime::spawn_blocking(leaving::unreach_system)
        .await
        .map_err(|_| Refusal::of("internal"))?;
    booking.forgotten();
    let mut session = held(&session);
    // Windows keeps an open database from being deleted, so the cache lets go before the sweep.
    session.cache = None;
    let mut left: Vec<String> = leaving::sweep(&session.paths)
        .iter()
        .map(|at| at.display().to_string())
        .collect();
    if reached.is_err() {
        left.extend(command::beside().map(|home| format!("PATH: {}", home.display())));
    }
    if left.is_empty() || anyway == Some(true) {
        runs::ended();
        // This way out raises no exit event, so what a plugin runs is let go here.
        Current.let_go_of_all();
        #[cfg(tisty_flag = "plugins")]
        plugin_bridge::notices_gone();
        std::process::exit(0);
    }
    Ok(left)
}

pub(crate) fn as_asked_for(at: &std::path::Path) -> std::path::PathBuf {
    std::fs::canonicalize(at).unwrap_or_else(|_| at.to_path_buf())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
fn settled(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let done = settling(app);
    // What the pages asked meanwhile is answered once setup has returned, never inside it.
    let handle = app.handle().clone();
    if app
        .handle()
        .run_on_main_thread(move || handle.state::<starting::Starting>().finish())
        .is_err()
    {
        app.state::<starting::Starting>().finish();
    }
    done
}

fn settling(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    std::thread::spawn(|| answers::printing::swept(&std::env::temp_dir()));
    let argv = waking::said();
    let here = std::env::current_dir().ok();
    let mut wanted = viewing::wanted(&argv, here.as_deref());
    app.state::<viewing::Views>().started(&mut wanted);
    app.manage(booking::here(app.handle()));
    let docs = viewing::docs_asked(app.handle(), &argv);
    if tisty_core::paths::home_moves() {
        moving::begin(app.handle().clone(), docs);
        viewing::show(app.handle(), wanted);
        return Ok(());
    }
    opened(app.handle(), !(wanted.is_empty() && docs.is_empty()))?;
    viewing::told_of_edits(app.handle(), &argv);
    viewing::told_of_tasks(app.handle(), &argv);
    viewing::to_docs(app.handle(), docs);
    viewing::show(app.handle(), wanted);
    Ok(())
}

// Spent on the first look: kept, it would show a copy later reopened hidden until the next check.
fn back_from_an_update(session: &mut Session) -> bool {
    let found = session.config.found_version.as_deref();
    let back = waking::came_back(update::route().route, found, HERE);
    if back {
        let _ = session.keep(|config| config.found_version = None);
    }
    back
}

pub(crate) fn opened(
    app: &tauri::AppHandle,
    viewing: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut session = match Session::open() {
        Ok(session) => session,
        Err(why) => {
            use tauri_plugin_dialog::{DialogExt, MessageDialogButtons, MessageDialogKind};
            witness::error(channel::WINDOW, "the session would not open", &why.told());
            for window in app.webview_windows().values() {
                let _ = window.close();
            }
            let behind = match &why {
                tisty_core::Error::UnsupportedVersion { device, .. } => Some(behind_here(device)),
                _ => None,
            };
            let said = app
                .dialog()
                .message(match (&behind, &why) {
                    (Some((told, ..)), _) => told.clone(),
                    (None, tisty_core::Error::StoreNotMoved(said)) => {
                        refusing::not_moved_words(native::own_lang(), said)
                    }
                    (None, tisty_core::Error::MalformedEvent { .. }) => {
                        refusing::damaged_words(native::own_lang())
                    }
                    (None, tisty_core::Error::TornTail { .. }) => {
                        refusing::still_writing_words(native::own_lang())
                    }
                    (None, _) => why.to_string(),
                })
                .kind(MessageDialogKind::Error)
                .title("Tisty");
            if let Some((_, yes, no)) = behind {
                if said
                    .buttons(MessageDialogButtons::OkCancelCustom(yes.into(), no.into()))
                    .blocking_show()
                {
                    let _ = tauri_plugin_opener::open_url(
                        where_it_comes_from(native::own_lang()),
                        None::<&str>,
                    );
                }
            } else {
                said.blocking_show();
            }
            std::process::exit(1);
        }
    };

    runs::began(&session.paths);

    for at in backup::leftovers(session.paths.data()) {
        if let Err(why) = std::fs::remove_dir_all(&at) {
            witness::warn(
                channel::BACKUP,
                "what a restore left behind could not be swept up",
                &[("at", Fact::Path(at)), ("why", Fact::Why(why.to_string()))],
            );
        }
    }

    if !viewing {
        awaiting::installs(app, &mut session, awaiting::When::Opening);
    }

    answers::agents::opened_by_default(&mut session);
    #[cfg(tisty_flag = "relay")]
    answers::relaying_record::tend(
        &mut session,
        tisty_core::api::tasks::relay::record::Pace::Hooks,
    );
    let paths = session.paths.clone();
    std::thread::spawn(move || Current.keep(paths));
    news::raise(
        app,
        session.paths.config(),
        !tisty_core::store::inhabited(session.paths.store()),
    );

    let attachments = session.paths.attachments();
    if let Err(why) = std::fs::create_dir_all(&attachments) {
        witness::error(
            channel::ATTACH,
            "the attachments folder could not be made",
            &[
                ("at", Fact::Path(attachments.clone())),
                ("why", Fact::Why(why.to_string())),
            ],
        );
    }
    app.asset_protocol_scope()
        .allow_directory(as_asked_for(&attachments), true)?;
    let drawn_at = drawn::folder(session.paths.cache());
    let _ = std::fs::create_dir_all(&drawn_at);
    drawn::swept(session.paths.cache(), &attachments);
    skill_runs::swept(session.paths.cache(), jiff::Timestamp::now());
    app.asset_protocol_scope()
        .allow_directory(as_asked_for(&drawn_at), true)?;
    let pictured_at = answers::helping::folder(session.paths.cache());
    let _ = std::fs::create_dir_all(&pictured_at);
    app.asset_protocol_scope()
        .allow_directory(as_asked_for(&pictured_at), true)?;
    let reviewed_at = answers::folio_reviewing::folder(session.paths.cache());
    let _ = std::fs::create_dir_all(&reviewed_at);
    app.asset_protocol_scope()
        .allow_directory(as_asked_for(&reviewed_at), true)?;
    let lang = native::lang(session.locale.as_deref());
    let words = tray::Words {
        show: worded(lang, "show"),
        capture: worded(lang, "capture"),
        quit: worded(lang, "quit"),
    };
    let telling = herald::Words {
        due: worded(lang, "due"),
        missed: worded(lang, "missed"),
    };
    let watched = session.paths.clone();
    let nudge = session.nudge.clone();
    let own = session.own.clone();
    let moved = session.brain_moved.clone();
    let quiet = session.config.muted().to_vec();
    let urgent = session.config.urgent == Some(true);
    let session_keys = session.config.quick_keys.clone();
    let idea_keys = session.config.idea_keys.clone();
    let came_back = back_from_an_update(&mut session);
    app.state::<Landed>()
        .0
        .store(came_back, std::sync::atomic::Ordering::SeqCst);
    answers::settings::appearance(app, session.config.theme);
    app.manage(answers::drafting::Drafts::of(&session.paths));
    #[cfg(tisty_flag = "plugins")]
    {
        let home = session.paths.plugins();
        plugin_bundled::moved_home(session.paths.cache(), &home);
        plugin_swap::mended(&home);
        let (private, plugins) = (session.paths.private(), home.clone());
        std::thread::spawn(move || plugin_secrets::forget_removed(&private, &plugins));
        let community = answers::plugins::community_waits(&session);
        app.state::<plugin_launch::Launch>().begin(&home, community);
    }
    app.manage(Mutex::new(session));
    app.manage(herald::Speaking::new(
        app,
        telling,
        &quiet,
        urgent,
        nudge.clone(),
    ));
    herald::watch(app.clone(), watched, nudge, moved, own);
    hearing::listen(app.clone());
    leaving::keep_telling(app.clone());
    answers::papers::tags_once(app.clone());
    answers::papers::marks_once(app.clone());
    answers::settings::owed(app);

    app.manage(answers::freeing::Stopping::default());
    Current.follow_bar(app.clone());
    Current.started(app);
    let perched = tray::raise(app, &words).is_some();
    app.manage(Perched(perched));
    app.manage(quick_keys::Bound::new(
        quick_keys::listen_for(app, quick_keys::Door::Task, session_keys.as_deref()),
        quick_keys::listen_for(app, quick_keys::Door::Idea, idea_keys.as_deref()),
    ));

    {
        let held = app.state::<Mutex<Session>>();
        let held = crate::held(&held);
        let seen = app.asset_protocol_scope();
        // Its attachments and no more of it: the rest of that folder is not ours to read.
        let shared: Vec<_> = held
            .carrier()
            .and_then(|carrier| carrier.lends_from())
            .into_iter()
            .collect();
        let _ = std::fs::create_dir_all(held.paths.docs());
        for at in [held.paths.attachments(), held.paths.docs()]
            .into_iter()
            .chain(shared)
        {
            if let Err(e) = seen.allow_directory(as_asked_for(&at), true) {
                witness::warn(
                    channel::WINDOW,
                    "attachments will not show",
                    &[("at", Fact::Path(at)), ("why", Fact::Why(e.to_string()))],
                );
            }
        }
    }

    if let Some(window) = app.get_webview_window("main") {
        Current.proofread(&window);
        let seen = came_back || !(waking::hushed() || viewing);
        waking::returns(seen);
        Current.page_seen(app, seen);
        desktop::fitted(&window, seen);
        if seen {
            Current.docked(app, true);
            let _ = window.show();
        } else if !viewing {
            Current.undock_unless_seen(app, "main");
        }
        Current.window_made(&window);
        material::begun(&window);
    }
    Ok(())
}

fn window_event(window: &tauri::Window, event: &tauri::WindowEvent) {
    if let tauri::WindowEvent::Destroyed = event {
        window
            .state::<answers::paging::Placing>()
            .forget(window.label());
    }
    if window.label() == "quick" {
        if let tauri::WindowEvent::Focused(false) = event {
            tray::tuck(window.app_handle());
        }
        return;
    }
    if window.label() != "main" {
        return;
    }
    if let tauri::WindowEvent::ThemeChanged(_) = event {
        tray::repaint(window.app_handle());
        return;
    }
    if let tauri::WindowEvent::Resized(_) = event {
        Current.page_follows(window);
        return;
    }

    let tauri::WindowEvent::CloseRequested { api, .. } = event else {
        return;
    };

    let app = window.app_handle();
    let Some(perched) = app.try_state::<Perched>() else {
        api.prevent_close();
        let _ = window.hide();
        return;
    };
    if !perched.0 {
        api.prevent_close();
        desktop::parting(app);
        return;
    }

    let asked = held(&app.state::<Mutex<Session>>()).config.on_close;
    match asked {
        Some(tisty_core::config::Closing::Quit) => {
            api.prevent_close();
            desktop::parting(app);
        }
        Some(tisty_core::config::Closing::Hide) => {
            api.prevent_close();
            tray::withdraw(window);
        }
        None => {
            api.prevent_close();
            let _ = ToWindow::Closing.everywhere(window);
        }
    }
}

fn context() -> tauri::Context<tauri::Wry> {
    let mut context = tauri::generate_context!();
    engine::cut_off(context.config_mut());
    context
}

pub fn run() {
    let context = context();
    let window = engine::origin(context.config());
    plugin_frame::hearing(plugin_frame::served(plugged::plugged(), &window))
        .setup(settled)
        .on_window_event(window_event)
        .manage(OneAtATime::default())
        .manage(answers::attaching::Keeping::default())
        .manage(answers::pasting::Uploads::default())
        .manage(answers::paging::Placing::default())
        .manage(answers::cards::Glimpses::default())
        .manage(answers::clouding::Consenting::default())
        .manage(viewing::Views::default())
        .manage(material::Backing::default())
        .manage(finishing::Finishers::default())
        .manage(Packing::default())
        .manage(Erasing::default())
        .manage(Updating::default())
        .manage(Landed::default())
        .manage(Fetching::default())
        .manage(desktop::Leaving::default())
        .manage(desktop::Parting::default())
        .manage(desktop::Departed::default())
        .manage(desktop::Ending::default())
        .manage(sealing::Turns::default())
        .manage(handed::Knocking::default())
        .manage(starting::Starting::default())
        .invoke_handler(starting::waiting(queued::in_line(handlers::commands())))
        .build(context)
        .expect("error while running tauri application")
        .run(|app, event| {
            if matches!(event, tauri::RunEvent::Exit) {
                runs::ended();
                Current.let_go_of_all();
                #[cfg(tisty_flag = "plugins")]
                {
                    app.state::<plugin_launch::Launch>().left();
                    plugin_bridge::notices_gone();
                }
            }
            Current.ran(app, &event)
        });
}

#[cfg(test)]
#[path = "lib_copying.rs"]
mod copying;

#[cfg(test)]
#[path = "lib_hanging_again.rs"]
mod hanging_again;

#[cfg(test)]
#[path = "lib_going_back.rs"]
mod going_back;

#[cfg(test)]
#[path = "lib_deleting.rs"]
mod deleting;

#[cfg(test)]
#[path = "lib_making_links_test.rs"]
mod making_links;

#[cfg(test)]
#[path = "lib_test.rs"]
mod tests;

#[cfg(test)]
#[path = "lib_behind_tests.rs"]
mod behind_tests;

#[cfg(test)]
#[path = "lib_hands_of.rs"]
mod hands_of;

#[cfg(test)]
#[path = "lib_starring.rs"]
mod starring;

#[cfg(test)]
#[path = "lib_doors.rs"]
mod doors;

#[cfg(test)]
#[path = "lib_hosting.rs"]
mod hosting;

#[cfg(test)]
#[path = "lib_naming.rs"]
mod naming;

#[cfg(test)]
#[path = "lib_letting_go.rs"]
mod letting_go;

#[cfg(test)]
#[path = "lib_ordering.rs"]
mod ordering;

#[cfg(test)]
#[path = "lib_restored.rs"]
mod restored;

#[cfg(test)]
#[path = "lib_isolation.rs"]
mod isolation;

#[cfg(feature = "isolation-probe")]
pub use platform::frame_probe;
