use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use serde::Serialize;
use serde_json::Value;
use tisty_core::api::documents::attach::reserved;
use tisty_core::api::mcp::agent::secret_in;
use tisty_core::api::syncing::agents::{hook_name, hook_run};
use tisty_core::api::syncing::linked::printed;
use tisty_core::processes::{self, Held, Started};
use tisty_plugin::bridge::Method;
use tisty_plugin::calls::asks::{
    LONGEST_RUN_MS, ProcessesRun, RUN_MS, SCRIPT_AT_MOST, SHORTEST_RUN_MS,
};
use tisty_plugin::calls::docs::Body;
use tisty_plugin::calls::{Cause, read};
use tisty_plugin::record::Installed;

use super::proposed::plain_to_see;
use super::{Approved, Calls, Fault, Refused, admitted};
use crate::platform::{Current, Tether};
use crate::plugin_agents::trying::Ended;
use crate::plugin_capture::only;
use crate::to_window::ToWindow;
use crate::{Answer, Session, held};

#[path = "plugin_bridge_going.rs"]
pub mod going;

use going::{Going, Runs, Tell};

const NAME_VAR: &str = "TISTY_PLUGIN";
const TOLD_IN: &str = "main";

/// A script a plugin asks to run once on this computer, whole, as the person reads it before saying yes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asked {
    name: String,
    script: String,
    seconds: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Looked {
    ticket: String,
    /// The same for the same script, so the window knows one the person already said no to.
    print: String,
    name: String,
    /// The program that would run it here.
    with: String,
    script: String,
    lines: usize,
    seconds: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Ran {
    code: Option<i32>,
    error: Body,
    timed_out: bool,
    took_ms: u64,
}

// The folders of the runs going on now; any other there is one a run left when Tisty ended under it.
static LIVE: Mutex<BTreeSet<PathBuf>> = Mutex::new(BTreeSet::new());

// One script of each plugin waits at most, and a newer one of its own takes its place.
static WAITING: Mutex<BTreeMap<String, (String, Asked)>> = Mutex::new(BTreeMap::new());

pub fn asked(args: &Value) -> Result<Asked, Fault> {
    let ProcessesRun {
        name,
        script,
        timeout_ms,
    } = read(args)?;
    let within = timeout_ms.0.unwrap_or(RUN_MS);
    // The name is a file's and nothing else: no separator, no drive, no device, and an ending this knows how to run.
    if !hook_name(&name) || reserved(&name) {
        return Err(Fault::invalid("name"));
    }
    if script.trim().is_empty() {
        return Err(Fault::invalid("script"));
    }
    if !(SHORTEST_RUN_MS..=LONGEST_RUN_MS).contains(&within) {
        return Err(Fault::invalid("timeoutMs"));
    }
    if script.len() > SCRIPT_AT_MOST {
        return Err(Refused::TooBig.into());
    }
    if secret_in(script.as_bytes()).is_some() {
        return Err(Refused::For(Cause::Secret).into());
    }
    if breaks_unseen(&name, &script) {
        return Err(Refused::Unfit.into());
    }
    Ok(Asked {
        name,
        script,
        seconds: within.div_ceil(1_000),
    })
}

// Some programs end a line at these and the dialog does not: what follows would run while it reads as a comment.
fn breaks_unseen(name: &str, script: &str) -> bool {
    let shell = tisty_core::api::syncing::agents::extension(name) == Some("sh");
    (shell && script.contains('\r')) || ends_a_line_unseen(script)
}

/// Whether some line of it ends where no dialog would show it end.
pub(crate) fn ends_a_line_unseen(script: &str) -> bool {
    let bare = |(at, _): (usize, &str)| !script[at + 1..].starts_with('\n');
    script.match_indices('\r').any(bare)
        || script.contains(['\u{b}', '\u{c}', '\u{85}', '\u{2028}', '\u{2029}'])
}

/// Whether Python would read it in another encoding than the one it is shown in, where a comment can hold code.
pub(crate) fn read_as_other_words(name: &str, script: &str) -> bool {
    let python = tisty_core::api::syncing::agents::extension(name) == Some("py");
    // As Python looks for it: only spaces and tabs may stand before the name, and one with no name is passed over.
    let named = |rest: &str| {
        let name = rest
            .strip_prefix([':', '='])?
            .trim_start_matches([' ', '\t']);
        let end = name.find(|c: char| !c.is_ascii_alphanumeric() && !"-_.".contains(c));
        let name = &name[..end.unwrap_or(name.len())];
        (!name.is_empty()).then(|| name.to_ascii_lowercase().replace('_', "-"))
    };
    let other = |line: &str| {
        let said = line.split_once('#').map_or("", |(_, said)| said);
        let mut after = said.match_indices("coding").map(|(at, _)| &said[at + 6..]);
        let name = after.find_map(named);
        name.is_some_and(|name| !matches!(&*name, "utf-8" | "utf8"))
    };
    python && script.lines().take(2).any(other)
}

/// What the window shows the person before it runs. Nothing is remembered: each run is asked for.
pub fn look(record: &Installed, asked: Asked) -> Result<Looked, Refused> {
    let (with, _) = interpreter(&asked.name)?;
    let looked = Looked {
        ticket: ulid::Ulid::generate().to_string(),
        print: printed([&*asked.name, &*asked.script].join("\0").as_bytes()),
        name: asked.name.clone(),
        with: with
            .components()
            .collect::<PathBuf>()
            .to_string_lossy()
            .into_owned(),
        script: String::from_utf8_lossy(&plain_to_see(asked.script.as_bytes())).into_owned(),
        lines: asked.script.lines().count(),
        seconds: asked.seconds,
    };
    waiting().insert(record.id.clone(), (looked.ticket.clone(), asked));
    Ok(looked)
}

#[derive(Clone, Copy)]
pub struct Shown<'a> {
    pub runs: &'a Runs,
    pub tell: Tell<'a>,
}

/// The person said yes to that ticket: the very script they read runs, once.
pub fn run(
    record: &Installed,
    ticket: &str,
    scratch: &Path,
    shown: Shown<'_>,
    stopped: &dyn Fn() -> bool,
) -> Result<Ran, Refused> {
    // The yes comes later than the call, so it is asked again, in the same place.
    admitted(record, Method::ProcessesRun)?;
    let (_, asked) = waiting()
        .remove(&record.id)
        .filter(|(one, _)| one == ticket)
        .ok_or(Refused::Missing)?;
    let asked_at = Instant::now();
    let (program, args) = interpreter(&asked.name)?;
    // A folder of its own for this run, so no other file stands beside the script for it to pick up.
    swept(scratch);
    let room = scratch.join(ulid::Ulid::generate().to_string());
    live().insert(room.clone());
    let _away = Away(&room);
    let copy = room.join(&asked.name);
    std::fs::create_dir_all(&room).map_err(|_| Refused::Failed)?;
    let _ = tisty_core::paths::ours_alone(&room);
    std::fs::write(&copy, spelled(&asked)).map_err(|_| Refused::Failed)?;
    let mut command = std::process::Command::new(program);
    command
        .args(args)
        .arg(&copy)
        .current_dir(&room)
        .env(NAME_VAR, &record.id);
    // The call may have ended, or the plugin gone, while this waited for its turn.
    if stopped() {
        return Err(Refused::Cancelled);
    }
    let place = shown.runs.begin(record, &asked.name, shown.tell);
    let ran = processes::run_held(
        Started {
            command,
            heard: Vec::new(),
            timeout: Duration::from_secs(asked.seconds),
            asked_at,
        },
        Held {
            stopped: &|| stopped() || place.stopped(),
            tied: &|child| Current.tethered(child),
            lets_go: false,
        },
    )
    .map_err(|_| Refused::Failed)?;
    // One the person stopped did run, so the plugin is told so, as one cut with no code.
    if stopped() {
        return Err(Refused::Cancelled);
    }
    Ok(Ran {
        code: ran.code,
        error: told(ran.said, ran.said_more),
        timed_out: ran.timed_out,
        took_ms: u64::try_from(ran.took.as_millis()).unwrap_or(u64::MAX),
    })
}

/// What a script wrote, as a plugin hears it: never with a secret Tisty knows.
pub(crate) fn told(mut said: String, more: bool) -> Body {
    // The word a cut splits could be most of a secret, no longer in the shape it is known by.
    if more {
        let whole = said.rfind(char::is_whitespace).unwrap_or(0);
        said.truncate(whole);
    }
    match secret_in(said.as_bytes()) {
        Some(_) => Body {
            text: String::new(),
            cut: false,
        },
        None => Body {
            text: said,
            cut: more,
        },
    }
}

// Windows PowerShell reads a script with no mark in the system's own code page, where a dash or an accent can close a
// string, and Python in whichever one a comment of the script names, where a comment can hold code. With the mark both
// read the very text the person was shown, or refuse to.
fn spelled(asked: &Asked) -> Vec<u8> {
    let marked = asked.script.starts_with('\u{feff}');
    let misread = match tisty_core::api::syncing::agents::extension(&asked.name) {
        Some("ps1") => !asked.script.is_ascii(),
        Some("py") => true,
        _ => false,
    };
    match misread && !marked {
        true => ["\u{feff}", &*asked.script].concat().into_bytes(),
        false => asked.script.clone().into_bytes(),
    }
}

fn waiting() -> std::sync::MutexGuard<'static, BTreeMap<String, (String, Asked)>> {
    WAITING.lock().unwrap_or_else(PoisonError::into_inner)
}

fn interpreter(name: &str) -> Result<(std::path::PathBuf, Vec<String>), Refused> {
    let ending = tisty_core::api::syncing::agents::extension(name).ok_or(Refused::Invalid)?;
    hook_run::interpreter(ending).map_err(|_| Refused::Missing)
}

/// What a run could not take away with it, because Tisty ended while it ran: no run of this Tisty uses it.
pub fn swept(scratch: &Path) {
    let live = live();
    for one in std::fs::read_dir(scratch).into_iter().flatten().flatten() {
        if !live.contains(&one.path()) {
            let _ = std::fs::remove_dir_all(one.path());
        }
    }
}

fn live() -> std::sync::MutexGuard<'static, BTreeSet<PathBuf>> {
    LIVE.lock().unwrap_or_else(PoisonError::into_inner)
}

struct Away<'a>(&'a Path);

impl Drop for Away<'_> {
    fn drop(&mut self) {
        live().remove(self.0);
        // Windows holds the folder a moment more while the last of what was ended in it goes away.
        for _ in 0..20 {
            if std::fs::remove_dir_all(self.0).is_ok() || !self.0.exists() {
                return;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    }
}

/// The person said yes to the script that ticket showed them: it runs now, and the window may stop it.
#[tauri::command]
pub async fn plugin_process_yes(
    app: tauri::AppHandle,
    approved: tauri::State<'_, Approved>,
    calls: tauri::State<'_, Calls>,
    id: String,
    ticket: String,
    call: String,
) -> Result<Ran, Fault> {
    let record = approved.record(&id).ok_or(Refused::Stopped)?;
    let place = calls.begin(&id, &call)?;
    held_run(app, record, place, Method::ProcessesRun, move |run| {
        let scratch = held(run.session).paths.plugin_runs();
        self::run(run.record, &ticket, &scratch, run.shown, run.stopped)
    })
    .await
}

/// The person said yes to trying the hook that ticket showed them: it runs as a script of the plugin does.
#[tauri::command]
pub async fn plugin_agents_try(
    app: tauri::AppHandle,
    approved: tauri::State<'_, Approved>,
    calls: tauri::State<'_, Calls>,
    id: String,
    ticket: String,
    call: String,
) -> Result<Ended, Fault> {
    let record = approved.record(&id).ok_or(Refused::Stopped)?;
    let place = calls.begin(&id, &call)?;
    held_run(app, record, place, Method::AgentsRunHook, move |run| {
        crate::plugin_agents::trying::run(run.session, run.record, &ticket, run.shown, run.stopped)
    })
    .await
}

struct Run<'a> {
    session: &'a Mutex<Session>,
    record: &'a Installed,
    shown: Shown<'a>,
    stopped: &'a dyn Fn() -> bool,
}

async fn held_run<T: Send + 'static>(
    app: tauri::AppHandle,
    record: Installed,
    place: super::Ticket,
    method: Method,
    run: impl FnOnce(Run<'_>) -> Result<T, Refused> + Send + 'static,
) -> Result<T, Fault> {
    use tauri::Manager;
    tauri::async_runtime::spawn_blocking(move || {
        let open = app.state::<Approved>();
        // Whatever ends the call ends what it runs: the window stopping it, the plugin gone or its permission taken back.
        let stopped = || place.stopped() || !open.stands(&record, method);
        let shown = Shown {
            runs: &app.state::<Runs>(),
            tell: &|going| {
                let _ = ToWindow::PluginRuns(going).to(&app, TOLD_IN);
            },
        };
        Ok(run(Run {
            session: &app.state::<Mutex<Session>>(),
            record: &record,
            shown,
            stopped: &stopped,
        })?)
    })
    .await
    .map_err(|_| Refused::Failed)?
}

#[tauri::command]
pub fn plugin_runs(
    window: tauri::WebviewWindow,
    runs: tauri::State<'_, Runs>,
) -> Answer<Vec<Going>> {
    only(&window, TOLD_IN)?;
    Ok(runs.now())
}

#[tauri::command]
pub fn plugin_run_stop(
    window: tauri::WebviewWindow,
    runs: tauri::State<'_, Runs>,
    run: String,
) -> Answer<()> {
    only(&window, TOLD_IN)?;
    runs.stop(&run);
    Ok(())
}

#[cfg(test)]
#[path = "plugin_bridge_process_test.rs"]
mod tests;
