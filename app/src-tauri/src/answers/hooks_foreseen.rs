use tisty_core::api::syncing::agents::{HookYes, Seen};

use super::hooks_original::sitting;
use super::user_hooks::{HookLook, Opened, agents_left, hook_of, ledger_at, looked_at, none_here};
use super::user_hooks::{
    distro_state, opened, place_of, running, state_of, unregistered, yes_kept,
};
use crate::wiring::places::Place;
use crate::wiring::user_hooks::{self, AgentHook};
use crate::{Answer, Refusal, Session};

/// An agent's own entry that Tisty took out, as it would go back into its file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Returned {
    pub agent: String,
    pub at: String,
    pub raw: String,
}

/// What registering a hook, or taking it out, would do to the files of the agents.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Coming {
    pub look: HookLook,
    pub state: &'static str,
    pub rows: Vec<AgentHook>,
    pub leaves: Vec<AgentHook>,
    pub returns: Vec<Returned>,
    pub settled: bool,
}

/// How a hook stands on this computer, or in one of its distros.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Standing {
    pub look: HookLook,
    pub state: &'static str,
    pub kept: bool,
    pub rows: Vec<AgentHook>,
}

pub fn standing(
    session: &Session,
    file: &str,
    distro: Option<&str>,
    at: Option<&Place>,
) -> Answer<Standing> {
    let look = looked_at(session, file, at)?;
    let open = opened(session, file)?;
    let (ledger, wsl) = ledger_at(session, distro)?;
    let place = place_of(at, distro).map_err(super::wired::stuck)?;
    let yes = ledger.hook_yes(file);
    let (hook, asked) = running(yes, wsl.as_deref()).unwrap_or_else(|| {
        let hook = hook_of(&open.card, &open.trigger, wsl.as_deref());
        (hook, open.trigger.agents.as_slice())
    });
    let (state, kept) = match distro {
        None => (look.state, look.kept),
        Some(name) => (
            match offered(open.seen) {
                true => distro_state(yes, &look.print),
                false => state_of(open.seen, None),
            },
            look.distros.iter().any(|one| one.name == name && one.kept),
        ),
    };
    Ok(Standing {
        state,
        kept,
        rows: user_hooks::foreseen(&place, &hook, asked),
        look,
    })
}

const fn offered(seen: Seen) -> bool {
    matches!(seen, Seen::HookWaiting | Seen::HookRegistered)
}

/// Registering writes its file: any other row says in `stuck` why it does not.
pub const fn writes(row: &AgentHook) -> bool {
    row.stuck.is_none()
}

// Where registering again would mend nothing: its entry sits as it was written, or that file is not Tisty's to touch.
fn sound(row: &AgentHook) -> bool {
    !writes(row) || (row.present && row.here)
}

pub fn registering(
    session: &Session,
    file: &str,
    distro: Option<&str>,
    at: Option<&Place>,
) -> Answer<Coming> {
    let now = standing(session, file, distro, at)?;
    let open = opened(session, file)?;
    if !offered(open.seen) {
        return Err(Refusal::of("agentHookChangedSince"));
    }
    let (ledger, wsl) = ledger_at(session, distro)?;
    if !ledger.named() {
        return Err(Refusal::of("agentHookNoMachine"));
    }
    let holder = ledger.hook_named(&open.card.name);
    if holder.is_some_and(|(other, _)| other != file) {
        return Err(Refusal::of("agentHookNameTaken"));
    }
    let place = place_of(at, distro).map_err(super::wired::stuck)?;
    let hook = hook_of(&open.card, &open.trigger, wsl.as_deref());
    let rows = user_hooks::foreseen(&place, &hook, &open.trigger.agents);
    if !user_hooks::taken(&rows) {
        return Err(none_here(&rows));
    }
    let was = ledger.hook_yes(file);
    let leaves = was
        .map(|was| {
            let left = agents_left(was, &open.card.name, &open.trigger.agents);
            present_of(&place, was, wsl.as_deref(), &left)
        })
        .unwrap_or_default();
    let mut stays = sitting(&rows);
    stays.extend(
        rows.iter()
            .filter(|row| writes(row))
            .map(|row| row.agent.clone()),
    );
    let returns = match distro {
        None => returned(&open, file, &stays),
        Some(_) => Vec::new(),
    };
    Ok(Coming {
        settled: now.state == "registered" && now.kept && now.rows.iter().all(sound),
        state: now.state,
        look: now.look,
        rows,
        leaves,
        returns,
    })
}

pub fn unregistering(
    session: &Session,
    file: &str,
    distro: Option<&str>,
    at: Option<&Place>,
) -> Answer<Coming> {
    let now = standing(session, file, distro, at)?;
    let open = opened(session, file)?;
    let (ledger, wsl) = ledger_at(session, distro)?;
    let place = place_of(at, distro).map_err(super::wired::stuck)?;
    let was = ledger.hook_yes(file);
    Ok(Coming {
        settled: was.is_none(),
        state: now.state,
        look: now.look,
        rows: Vec::new(),
        leaves: was
            .map(|was| present_of(&place, was, wsl.as_deref(), &was.agents))
            .unwrap_or_default(),
        returns: match (was, distro) {
            (Some(_), None) => returned(&open, file, &[]),
            _ => Vec::new(),
        },
    })
}

/// Registers it as the person saw it, and tells the files that should have changed and did not.
pub fn register(
    session: &Session,
    file: &str,
    print: &str,
    distro: Option<&str>,
    at: Option<&Place>,
) -> Answer<Vec<String>> {
    let was = ledger_at(session, distro)?.0.hook_yes(file).cloned();
    let rows = yes_kept(session, file, print, distro, true, at)?;
    let mut left: Vec<String> = rows
        .into_iter()
        .filter(|row| row.stuck.as_deref() == Some("unwritten"))
        .map(|row| row.at)
        .collect();
    if let Some(was) = was {
        let (ledger, wsl) = ledger_at(session, distro)?;
        let place = place_of(at, distro).map_err(super::wired::stuck)?;
        let gone = ledger
            .hook_yes(file)
            .map(|now| agents_left(&was, &now.name, &now.agents))
            .unwrap_or_default();
        let still = present_of(&place, &was, wsl.as_deref(), &gone);
        left.extend(still.into_iter().map(|row| row.at));
    }
    Ok(left)
}

/// Takes it out of the agents, putting their own entries back if the person wants, and tells the files that still hold it.
pub fn unregister(
    session: &Session,
    file: &str,
    distro: Option<&str>,
    back: bool,
    at: Option<&Place>,
) -> Answer<Vec<String>> {
    let (ledger, wsl) = ledger_at(session, distro)?;
    let was = ledger.hook_yes(file).cloned();
    unregistered(session, file, distro, back, at)?;
    let Some(was) = was else {
        return Ok(Vec::new());
    };
    let place = place_of(at, distro).map_err(super::wired::stuck)?;
    let still = present_of(&place, &was, wsl.as_deref(), &was.agents);
    Ok(still.into_iter().map(|row| row.at).collect())
}

fn present_of(place: &Place, was: &HookYes, wsl: Option<&str>, left: &[String]) -> Vec<AgentHook> {
    let Some((hook, _)) = running(Some(was), wsl) else {
        return Vec::new();
    };
    let mut rows = user_hooks::verify_left(place, &hook, left);
    rows.retain(|row| row.present || row.unread);
    rows
}

fn returned(open: &Opened, file: &str, stays: &[String]) -> Vec<Returned> {
    let brought = open.ledger.brought(file);
    let all = brought.into_iter().flat_map(|one| &one.from);
    all.filter(|from| !stays.contains(&from.agent))
        .filter_map(|from| {
            Some(Returned {
                agent: from.agent.clone(),
                at: from.at.clone(),
                raw: from.taken.clone()?,
            })
        })
        .collect()
}
