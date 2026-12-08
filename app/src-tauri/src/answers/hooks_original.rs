use std::path::{Path, PathBuf};
use std::sync::Mutex;

use tisty_core::agents::{self, BroughtFrom, Event, HookYes, Ledger, Seen, Tools};
use tisty_core::witness::{self, Fact, channel};

use super::hooks_found::{beside, speaks};
use crate::wiring::found_hooks::{self, Entry};
use crate::wiring::hooks::Kind;
use crate::wiring::places::Place;
use crate::wiring::user_hooks::{self, AgentHook};
use crate::{Answer, Refusal, Session, held, wiring};

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Original {
    pub agent: String,
    pub at: String,
    pub raw: String,
    pub print: String,
    pub script: String,
    pub state: &'static str,
    pub codex: bool,
}

struct Here {
    ledger: Ledger,
    place: Place,
    registered: bool,
    rows: Vec<AgentHook>,
    script: Option<Vec<u8>>,
}

fn entry_of(from: &BroughtFrom) -> Entry {
    Entry {
        event: from.event.clone(),
        matcher: from.matcher.clone(),
        command: from.command.clone(),
        timeout: from.timeout,
    }
}

fn here(session: &Session, place: &Place, file: &str) -> Answer<Here> {
    let data = session.paths.data();
    let ledger = Ledger::open(data, &super::agents_sync::here());
    let place = place.clone();
    let yes = ledger.hook_yes(file);
    let seen = super::agents_sync::gated(session, &ledger).seen(file);
    let registered = yes.is_some() && seen == Some(Seen::HookRegistered);
    let rows = super::user_hooks::running(yes, None)
        .map(|(hook, asked)| user_hooks::verify(&place, &hook, asked))
        .unwrap_or_default();
    let script = yes.and_then(|yes| agents::script_kept(&ledger.scripts(data), yes));
    Ok(Here {
        ledger,
        place,
        registered,
        rows,
        script,
    })
}

fn moment_of(yes: Option<&HookYes>) -> Option<(Event, Tools)> {
    let yes = yes?;
    Some((Event::read(&yes.event)?, Tools::read(&yes.tools)?))
}

fn on_disk(script: &str, print: &str) -> bool {
    std::fs::read(script).is_ok_and(|bytes| tisty_core::attach::printed(&bytes) == print)
}

fn state_of(
    here: &Here,
    file: &str,
    from: &BroughtFrom,
    script: &str,
    print: &str,
) -> (&'static str, String) {
    if let Some(raw) = &from.taken {
        // Changed words only wait for a new yes while the last one runs, so the entry stays out.
        let reached = here
            .ledger
            .hook_yes(file)
            .is_some_and(|yes| yes.agents.contains(&from.agent));
        let state = if reached { "taken" } else { "putBack" };
        return (state, raw.clone());
    }
    let Some(kind) = Kind::named(&from.agent) else {
        return ("changed", String::new());
    };
    let entry = entry_of(from);
    let text = std::fs::read_to_string(&from.at).unwrap_or_default();
    let found = found_hooks::located(kind, &text, &entry);
    let raw = found.first().map(|one| one.raw.clone()).unwrap_or_default();
    let present = here
        .rows
        .iter()
        .any(|row| row.agent == from.agent && row.present && row.here);
    let state = if !here.registered || !present || here.script.is_none() {
        "waiting"
    } else if found.is_empty() || tisty_core::attach::printed(raw.as_bytes()) != from.print {
        "changed"
    } else if found.len() > 1 {
        "twice"
    } else if found_hooks::trigger_of(kind, &entry) != moment_of(here.ledger.hook_yes(file)) {
        "otherMoment"
    } else if !on_disk(script, print) {
        "scriptChanged"
    } else if here.script.as_deref().is_some_and(|bytes| {
        let text = String::from_utf8_lossy(bytes);
        speaks(
            &text,
            Event::read(&from.event)
                .or(moment_of(here.ledger.hook_yes(file)).map(|(event, _)| event)),
        )
    }) {
        "speaks"
    } else if here
        .script
        .as_deref()
        .is_some_and(|bytes| beside(&String::from_utf8_lossy(bytes)))
    {
        "beside"
    } else if found_hooks::is_linked(Path::new(&from.at)) {
        "link"
    } else {
        "offer"
    };
    (state, raw)
}

fn originals_of(session: &Session, place: &Place, file: &str) -> Answer<Vec<Original>> {
    let here = here(session, place, file)?;
    let Some(brought) = here.ledger.brought(file) else {
        return Ok(Vec::new());
    };
    Ok(brought
        .from
        .iter()
        .map(|from| {
            let (state, raw) = state_of(&here, file, from, &brought.script, &brought.script_print);
            Original {
                agent: from.agent.clone(),
                at: from.at.clone(),
                print: tisty_core::attach::printed(raw.as_bytes()),
                raw,
                script: brought.script.clone(),
                state,
                codex: from.agent == Kind::Codex.client(),
            }
        })
        .collect())
}

fn taken_out(
    session: &Session,
    place: &Place,
    file: &str,
    agent: &str,
    print: &str,
) -> Answer<Vec<Original>> {
    let shown = originals_of(session, place, file)?;
    let one = shown
        .iter()
        .find(|one| one.agent == agent && one.state == "offer" && one.print == print)
        .ok_or_else(|| Refusal::of("agentHookOriginalChanged"))?;
    let data = session.paths.data();
    let mut here = here(session, place, file)?;
    let kind = Kind::named(agent).ok_or_else(|| Refusal::of("agentHookOriginalChanged"))?;
    let at = PathBuf::from(&one.at);
    let at_key = one.at.clone();
    // The intention is kept before the agent's file is written, so a write that lands is never forgotten.
    let from = marked(
        &mut here.ledger,
        file,
        agent,
        &at_key,
        Some(one.raw.clone()),
    )?;
    here.ledger
        .keep(data)
        .map_err(super::agents_sync::refused)?;
    let out = found_hooks::take_out(kind, &here.place, &at, &entry_of(&from), print);
    if out.is_err() {
        marked(&mut here.ledger, file, agent, &at_key, None)?;
        let _ = here.ledger.keep(data);
    }
    out.map_err(super::wired::stuck)?;
    originals_of(session, place, file)
}

fn marked(
    ledger: &mut Ledger,
    file: &str,
    agent: &str,
    at: &str,
    taken: Option<String>,
) -> Answer<BroughtFrom> {
    let from = ledger
        .brought_mut(file)
        .and_then(|brought| {
            brought
                .from
                .iter_mut()
                .find(|one| one.agent == agent && one.at == at)
        })
        .ok_or_else(|| Refusal::of("agentHookOriginalChanged"))?;
    from.taken = taken;
    Ok(from.clone())
}

// Put back, the entry may sit at another indent: its print is read again so it can be offered once more.
fn back(place: &Place, from: &mut BroughtFrom) -> Result<(), wiring::Stuck> {
    let Some(raw) = from.taken.clone() else {
        return Ok(());
    };
    let kind = Kind::named(&from.agent).ok_or(wiring::Stuck::NoSuch)?;
    let entry = entry_of(from);
    found_hooks::put_back(kind, place, Path::new(&from.at), &entry, &raw)?;
    let text = std::fs::read_to_string(&from.at).unwrap_or_default();
    if let [one] = found_hooks::located(kind, &text, &entry).as_slice() {
        from.print = tisty_core::attach::printed(one.raw.as_bytes());
    }
    from.taken = None;
    Ok(())
}

fn put_back(
    session: &Session,
    place: &Place,
    file: &str,
    agent: &str,
    at: &str,
    again: bool,
) -> Answer<Vec<Original>> {
    let data = session.paths.data();
    let mut here = here(session, place, file)?;
    let from = here
        .ledger
        .brought(file)
        .and_then(|brought| {
            brought
                .from
                .iter()
                .find(|one| one.agent == agent && one.at == at)
        })
        .cloned()
        .ok_or_else(|| Refusal::of("agentHookOriginalChanged"))?;
    let mut from = from;
    if again {
        back(&here.place, &mut from).map_err(super::wired::stuck)?;
    }
    let print = from.print.clone();
    marked(&mut here.ledger, file, agent, &from.at, None)?;
    if let Some(one) = here.ledger.brought_mut(file).and_then(|brought| {
        brought
            .from
            .iter_mut()
            .find(|one| one.agent == agent && one.at == from.at)
    }) {
        one.print = print;
    }
    here.ledger
        .keep(data)
        .map_err(super::agents_sync::refused)?;
    originals_of(session, place, file)
}

/// Puts back every entry Tisty took out for agents the hook no longer reaches, before forgetting them.
pub(super) fn put_back_left(
    place: Option<&Place>,
    ledger: &mut Ledger,
    file: &str,
    kept: &[String],
) {
    let Some(brought) = ledger.brought_mut(file) else {
        return;
    };
    for from in &mut brought.from {
        if kept.contains(&from.agent) || from.taken.is_none() {
            continue;
        }
        let out = place
            .ok_or(wiring::Stuck::NoSuch)
            .and_then(|place| back(place, from));
        match out {
            Ok(()) => {}
            Err(why) => witness::warn(
                channel::HOOK,
                "an agent's own hook entry Tisty took out could not be put back",
                &[
                    ("agent", Fact::Id(from.agent.clone())),
                    ("error", Fact::Why(format!("{why:?}"))),
                ],
            ),
        }
    }
}

#[tauri::command(async)]
pub fn agent_hook_originals(
    session: tauri::State<'_, Mutex<Session>>,
    file: String,
) -> Answer<Vec<Original>> {
    originals_of(
        &held(&session),
        &wiring::hooks_place(None).map_err(super::wired::stuck)?,
        &file,
    )
}

#[tauri::command(async)]
pub fn agent_hook_take_original(
    session: tauri::State<'_, Mutex<Session>>,
    file: String,
    agent: String,
    print: String,
) -> Answer<Vec<Original>> {
    taken_out(
        &held(&session),
        &wiring::hooks_place(None).map_err(super::wired::stuck)?,
        &file,
        &agent,
        &print,
    )
}

#[tauri::command(async)]
pub fn agent_hook_put_back(
    session: tauri::State<'_, Mutex<Session>>,
    file: String,
    agent: String,
    at: String,
    again: bool,
) -> Answer<Vec<Original>> {
    put_back(
        &held(&session),
        &wiring::hooks_place(None).map_err(super::wired::stuck)?,
        &file,
        &agent,
        &at,
        again,
    )
}

#[cfg(test)]
#[path = "hooks_original_test.rs"]
mod tests;
