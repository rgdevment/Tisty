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
use tisty_plugin::record::Installed;

use super::proposed::plain_to_see;
use super::{Approved, Calls, Fault, Refused, admitted, text_arg};
use crate::platform::{Current, Tether};
use crate::plugin_capture::only;
use crate::to_window::ToWindow;
use crate::{Answer, Session, held};

#[path = "plugin_bridge_going.rs"]
pub mod going;

use going::{Going, Runs, Tell};

// What a person can be asked to read before a yes. Raising it later breaks no plugin; lowering it would.
const SCRIPT_AT_MOST: usize = 64 * 1024;
const SECONDS_AT_MOST: u64 = 600;
const SECONDS: u64 = 60;
const NAME_VAR: &str = "TISTY_PLUGIN";
// The window the person is told in of what runs, and the only one that may stop it.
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
    /// What it wrote to its error output, cut.
    said: String,
    timed_out: bool,
    took_ms: u64,
}

// The folders of the runs going on now; any other there is one a run left when Tisty ended under it.
static LIVE: Mutex<BTreeSet<PathBuf>> = Mutex::new(BTreeSet::new());

// One script of each plugin waits at most, and a newer one of its own takes its place.
static WAITING: Mutex<BTreeMap<String, (String, Asked)>> = Mutex::new(BTreeMap::new());

pub fn asked(args: &Value) -> Result<Asked, Refused> {
    let name = text_arg(args, "name")?.ok_or(Refused::Invalid)?;
    let script = text_arg(args, "script")?.ok_or(Refused::Invalid)?;
    let seconds = match &args["seconds"] {
        Value::Null => SECONDS,
        said => said.as_u64().ok_or(Refused::Invalid)?,
    };
    // The name is a file's and nothing else: no separator, no drive, no device, and an ending this knows how to run.
    if !hook_name(name)
        || reserved(name)
        || script.trim().is_empty()
        || !(1..=SECONDS_AT_MOST).contains(&seconds)
    {
        return Err(Refused::Invalid);
    }
    if script.len() > SCRIPT_AT_MOST {
        return Err(Refused::TooBig);
    }
    if breaks_unseen(name, script) || secret_in(script.as_bytes()).is_some() {
        return Err(Refused::Unfit);
    }
    Ok(Asked {
        name: name.to_owned(),
        script: script.to_owned(),
        seconds,
    })
}

// Some programs end a line at these and the dialog does not: what follows would run while it reads as a comment.
fn breaks_unseen(name: &str, script: &str) -> bool {
    let shell = tisty_core::api::syncing::agents::extension(name) == Some("sh");
    let bare = |(at, _): (usize, &str)| shell || !script[at + 1..].starts_with('\n');
    script.match_indices('\r').any(bare)
        || script.contains(['\u{b}', '\u{c}', '\u{85}', '\u{2028}', '\u{2029}'])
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

/// Where a run is listed while it goes on, and who is told of it.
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
        },
    )
    .map_err(|_| Refused::Failed)?;
    // One the person stopped did run, so the plugin is told so, as one cut with no code.
    if stopped() {
        return Err(Refused::Cancelled);
    }
    Ok(Ran {
        code: ran.code,
        said: ran.said,
        timed_out: ran.timed_out,
        took_ms: u64::try_from(ran.took.as_millis()).unwrap_or(u64::MAX),
    })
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
    use tauri::Manager;
    let record = approved.record(&id).ok_or(Refused::Denied)?;
    let place = calls.begin(&id, &call)?;
    tauri::async_runtime::spawn_blocking(move || {
        let scratch = held(&app.state::<Mutex<Session>>()).paths.plugin_runs();
        let open = app.state::<Approved>();
        // Whatever ends the call ends what it runs: the window stopping it, the plugin gone or its permission taken back.
        let stopped = || place.stopped() || !open.stands(&record, Method::ProcessesRun);
        let shown = Shown {
            runs: &app.state::<Runs>(),
            tell: &|going| {
                let _ = ToWindow::PluginRuns(going).to(&app, TOLD_IN);
            },
        };
        Ok(run(&record, &ticket, &scratch, shown, &stopped)?)
    })
    .await
    .map_err(|_| Refused::Failed)?
}

/// The scripts running now, for a window that opens or loads again while one does.
#[tauri::command]
pub fn plugin_runs(
    window: tauri::WebviewWindow,
    runs: tauri::State<'_, Runs>,
) -> Answer<Vec<Going>> {
    only(&window, TOLD_IN)?;
    Ok(runs.now())
}

/// The person stops that run. One that already ended is no longer there to stop.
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
