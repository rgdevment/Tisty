use std::path::Path;
use std::sync::Mutex;

use serde::Serialize;
use serde_json::Value;
use tisty_core::api::syncing::linked as files;
use tisty_plugin::bridge::Method;
use tisty_plugin::record::Installed;

use super::hooks::{called, only, reached, refused, seen};
use super::named;
use super::tickets::Tickets;
use super::write::Written;
use crate::answers::hooks_original::{self, Original};
use crate::plugin_bridge::{Refused, admitted, json as said};
use crate::wiring;
use crate::wiring::places::Place;
use crate::{Session, held};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
enum Does {
    /// Out of the agent's file, since Tisty runs the same script now.
    Takes,
    /// Back into it.
    Returns,
    /// Left out for good, once Tisty no longer runs it either.
    Forgets,
}

/// One entry of an agent's own file a hook was brought from.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Wish {
    file: String,
    agent: String,
    /// As the plugin was told it, with the person's folder as `~`.
    at: String,
    does: Does,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
struct Shown {
    does: Does,
    name: String,
    at: String,
    raw: String,
    script: String,
    codex: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Change {
    wish: Wish,
    found: Original,
    shown: Shown,
}

#[derive(Debug, Serialize)]
#[serde(tag = "kind", rename = "entry")]
struct Question {
    ticket: String,
    print: String,
    #[serde(flatten)]
    shown: Shown,
}

static WAITING: Tickets<Change> = Tickets::new();

pub fn call(session: &Mutex<Session>, record: &Installed, args: &Value) -> Result<Value, Refused> {
    let place = wiring::hooks_place(None).map_err(|_| Refused::Failed)?;
    answered(session, record, &place, args)
}

fn answered(
    session: &Mutex<Session>,
    record: &Installed,
    place: &Place,
    args: &Value,
) -> Result<Value, Refused> {
    only(args, &["id", "agent", "at", "do"])?;
    let text = |key| Ok(named(args, key)?.ok_or(Refused::Invalid)?.to_owned());
    let wish = Wish {
        file: text("id")?,
        agent: text("agent")?,
        at: text("at")?,
        does: match args["do"].as_str() {
            Some("take") => Does::Takes,
            Some("return") => Does::Returns,
            Some("forget") => Does::Forgets,
            _ => return Err(Refused::Invalid),
        },
    };
    let mut session = held(session);
    session.reload().map_err(|_| Refused::Failed)?;
    let Some(change) = worked_out(&session, record, place, wish)? else {
        return said(&serde_json::json!({ "kind": "settled" }));
    };
    said(&Question {
        print: printed(&change),
        shown: change.shown.clone(),
        ticket: WAITING.put(&record.id, change),
    })
}

fn worked_out(
    session: &Session,
    record: &Installed,
    place: &Place,
    wish: Wish,
) -> Result<Option<Change>, Refused> {
    if !reached(session, record, &wish.file) {
        return Err(Refused::Denied);
    }
    let all = hooks_original::originals_of(session, place, &wish.file).map_err(refused)?;
    let its: Vec<&Original> = all
        .iter()
        .filter(|one| one.agent == wish.agent && place.shown(Path::new(&one.at)) == wish.at)
        .collect();
    // A file may run the script from several entries: the one that can still be changed so is the one meant.
    let fits = |one: &&&Original| match wish.does {
        Does::Takes => one.state == "offer",
        Does::Returns | Does::Forgets => is_out(one),
    };
    let left = |one: &&&Original| wish.does == Does::Takes && !is_out(one);
    let found = its.iter().find(fits).or_else(|| its.iter().find(left));
    let found = (*found.or(its.first()).ok_or(Refused::Missing)?).clone();
    let out = is_out(&found);
    match (wish.does, found.state) {
        (Does::Takes, _) if out => return Ok(None),
        (Does::Returns | Does::Forgets, _) if !out => return Ok(None),
        (Does::Takes, "offer") | (Does::Returns, _) | (Does::Forgets, "putBack") => {}
        _ => return Err(Refused::Unfit),
    }
    Ok(Some(Change {
        shown: Shown {
            does: wish.does,
            name: called(&found.agent),
            at: found.at.clone(),
            raw: seen(&found.raw),
            script: found.script.clone(),
            codex: found.codex,
        },
        found,
        wish,
    }))
}

fn is_out(one: &Original) -> bool {
    matches!(one.state, "taken" | "putBack")
}

fn printed(change: &Change) -> String {
    let shown = serde_json::to_string(&change.shown).unwrap_or_default();
    files::printed([&*change.wish.file, &shown].join("\0").as_bytes())
}

pub fn said_yes(
    session: &Mutex<Session>,
    record: &Installed,
    ticket: &str,
) -> Result<Written, Refused> {
    let place = wiring::hooks_place(None).map_err(|_| Refused::Failed)?;
    write(session, record, &place, ticket)
}

fn write(
    session: &Mutex<Session>,
    record: &Installed,
    place: &Place,
    ticket: &str,
) -> Result<Written, Refused> {
    let mut session = held(session);
    let shown = WAITING.of(&record.id, ticket)?;
    if let Err(why) = admitted(record, Method::AgentsSetHookEntry) {
        disown(&record.id);
        return Err(why);
    }
    session.reload().map_err(|_| Refused::Failed)?;
    let done = done(&session, record, place, &shown);
    if done != Err(Refused::Failed) {
        disown(&record.id);
    }
    done
}

fn done(
    session: &Session,
    record: &Installed,
    place: &Place,
    shown: &Change,
) -> Result<Written, Refused> {
    let now = worked_out(session, record, place, shown.wish.clone())?;
    if now.as_ref() != Some(shown) {
        return Err(Refused::Changed);
    }
    let (file, one) = (&shown.wish.file, &shown.found);
    match shown.wish.does {
        Does::Takes => {
            let at = Some(one.at.as_str());
            hooks_original::taken_out(session, place, file, &one.agent, at, &one.print)
        }
        Does::Returns => hooks_original::put_back(session, place, file, &one.agent, &one.at, true),
        Does::Forgets => hooks_original::put_back(session, place, file, &one.agent, &one.at, false),
    }
    .map_err(|why| match why.code {
        "agentHookOriginalChanged" => Refused::Changed,
        _ => Refused::Failed,
    })?;
    Ok(Written::default())
}

pub fn disown(plugin: &str) {
    WAITING.drop(plugin);
}

#[cfg(test)]
#[path = "plugin_agents_entry_test.rs"]
mod tests;
