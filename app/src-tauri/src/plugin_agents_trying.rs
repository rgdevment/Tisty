use std::sync::Mutex;

use serde::Serialize;
use serde_json::Value;
use tisty_core::api::syncing::agents::{self, hook_run};
use tisty_core::api::syncing::linked as files;
use tisty_core::processes::Held;
use tisty_plugin::bridge::Method;
use tisty_plugin::calls::agents::AgentsRunHook;
use tisty_plugin::calls::docs::Body;
use tisty_plugin::calls::{Fault, read};
use tisty_plugin::record::Installed;

use super::hooks::{WSL, distro, enters, misread, reached, refused, seen};
use super::tickets::Tickets;
use crate::answers::user_hooks::{self, Trial, Tried};
use crate::platform::{Current, Tether};
use crate::plugin_bridge::lacks;
use crate::plugin_bridge::process::Shown as Running;
use crate::plugin_bridge::{Refused, admitted, json as said};
use crate::{Session, held};

/// The run the person is asked about: a yes is for this script, in this place, once.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Asked {
    file: String,
    distro: Option<String>,
    print: String,
    shown: Shown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
struct Shown {
    name: String,
    with: String,
    script: String,
    lines: usize,
    seconds: u32,
    distro: Option<String>,
}

#[derive(Debug, Serialize)]
struct Question {
    ticket: String,
    print: String,
    #[serde(flatten)]
    shown: Shown,
}

/// How it ended, in the words of any other script a plugin runs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Ended {
    code: Option<i32>,
    error: Body,
    timed_out: bool,
    took_ms: u64,
    /// The kind of script nothing there runs.
    needs: Option<String>,
}

static WAITING: Tickets<Asked> = Tickets::new();

pub fn answered(
    session: &Mutex<Session>,
    record: &Installed,
    args: &Value,
) -> Result<Value, Fault> {
    let asked: AgentsRunHook = read(args)?;
    let distro = distro(record, asked.distro)?;
    let mut session = held(session);
    session.reload().map_err(|_| Refused::Failed)?;
    let asked = worked_out(&session, record, asked.id.as_str(), distro)?;
    Ok(said(&Question {
        print: printed(&asked),
        shown: asked.shown.clone(),
        ticket: WAITING.put(&record.id, asked),
    })?)
}

fn worked_out(
    session: &Session,
    record: &Installed,
    file: &str,
    distro: Option<String>,
) -> Result<Asked, Refused> {
    if !enters(record, distro.as_deref()) {
        return Err(lacks::of(record, WSL));
    }
    if !reached(session, record, file) {
        return Err(Refused::Missing);
    }
    let look = user_hooks::looked_at(session, file, None).map_err(refused)?;
    let runs = matches!(look.state, "waiting" | "changed" | "registered");
    if !runs || misread(&look.name, &look.script) {
        return Err(Refused::Unfit);
    }
    let with = program(&look.name, distro.as_deref()).ok_or(Refused::Missing)?;
    Ok(Asked {
        file: file.to_owned(),
        print: look.print,
        shown: Shown {
            name: look.name,
            with,
            lines: look.script.lines().count(),
            script: seen(&look.script),
            seconds: look.timeout,
            distro: distro.clone(),
        },
        distro,
    })
}

fn program(name: &str, distro: Option<&str>) -> Option<String> {
    let ending = agents::extension(name)?;
    match distro {
        Some(_) => hook_run::linux_interpreter(ending).map(|(program, _)| program.to_owned()),
        None => hook_run::interpreter(ending)
            .ok()
            .map(|(at, _)| at.display().to_string()),
    }
}

fn printed(asked: &Asked) -> String {
    let place = asked.distro.as_deref().unwrap_or_default();
    let all = ["try", &asked.file, place, &asked.print];
    files::printed(all.join("\0").as_bytes())
}

/// The yes to that ticket: the very script the person read runs, once, held until it ends.
pub fn run(
    session: &Mutex<Session>,
    record: &Installed,
    ticket: &str,
    shown: Running<'_>,
    stopped: &dyn Fn() -> bool,
) -> Result<Ended, Refused> {
    admitted(record, Method::AgentsRunHook)?;
    let asked = WAITING.of(&record.id, ticket)?;
    WAITING.drop(&record.id);
    let trial = allowed(session, record, &asked)?;
    if stopped() {
        return Err(Refused::Cancelled);
    }
    let place = shown.runs.begin(record, &asked.shown.name, shown.tell);
    let held = Held {
        stopped: &|| stopped() || place.stopped(),
        tied: &|child| Current.tethered(child),
        lets_go: false,
    };
    let tried = user_hooks::tried_held(trial, held).map_err(|_| Refused::Failed)?;
    if stopped() {
        return Err(Refused::Cancelled);
    }
    Ok(told(tried))
}

// The session is let go before the script runs: it may take as long as its hook allows.
fn allowed(session: &Mutex<Session>, record: &Installed, asked: &Asked) -> Result<Trial, Refused> {
    let mut session = held(session);
    session.reload().map_err(|_| Refused::Failed)?;
    let now = worked_out(&session, record, &asked.file, asked.distro.clone())?;
    if now != *asked {
        return Err(Refused::Changed);
    }
    user_hooks::trial(&session, &asked.file, &asked.print, asked.distro.as_deref()).map_err(|why| {
        match why.code {
            "agentHookChangedSince" => Refused::Changed,
            _ => refused(why),
        }
    })
}

// What the script wrote goes to the plugin, but never a secret Tisty knows.
fn told(mut tried: Tried) -> Ended {
    // The word a cut splits could be most of a secret, no longer in the shape it is known by.
    if tried.said_more {
        let whole = tried.said.rfind(char::is_whitespace).unwrap_or(0);
        tried.said.truncate(whole);
    }
    let hides = tisty_core::api::mcp::agent::secret_in(tried.said.as_bytes()).is_some();
    Ended {
        code: tried.code,
        error: match hides {
            true => Body {
                text: String::new(),
                cut: false,
            },
            false => Body {
                text: tried.said,
                cut: tried.said_more,
            },
        },
        timed_out: tried.timed_out,
        took_ms: tried.took_ms,
        needs: tried.missing,
    }
}

pub fn disown(plugin: &str) {
    WAITING.drop(plugin);
}

#[cfg(test)]
#[path = "plugin_agents_trying_test.rs"]
mod tests;
