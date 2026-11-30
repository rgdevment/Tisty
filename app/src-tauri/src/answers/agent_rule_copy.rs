use std::collections::BTreeSet;
use std::sync::Mutex;

use tisty_core::agents::{self, Card, GLOBAL, Kind, Ledger};

use super::agent_docs::{global_made, rule_made};
use super::agents_sync::{bodies, homes, joined_here, rewritten_by, round_now};
use crate::wiring::agents as places;
use crate::{Answer, Refusal, Session, held};

pub const COPIED_TO: [&str; 2] = ["codex", "dsh"];
const GLOBAL_RULE: &str = "rule";

fn fresh_global_rule(session: &Session) -> Option<String> {
    let taken: BTreeSet<String> = bodies(session)
        .iter()
        .filter_map(|(_, body)| Card::of(body))
        .filter(|card| card.level == GLOBAL && card.kind == Kind::Rule && card.computer.is_none())
        .map(|card| card.name.to_lowercase())
        .collect();
    (1..1000)
        .map(|n| match n {
            1 => format!("{GLOBAL_RULE}.md"),
            _ => format!("{GLOBAL_RULE}-{n}.md"),
        })
        .find(|name| !taken.contains(name))
}

pub(crate) fn global_rule_made(session: &mut Session, here: &str) -> Answer<tisty_core::docs::Doc> {
    let name = fresh_global_rule(session).ok_or_else(|| Refusal::of("agentNoPlace"))?;
    let seed = agents::doc_of(GLOBAL, Kind::Rule, &name, b"")
        .map_err(|e| Refusal::about("cannotWrite", e.to_string()))?;
    let global = global_made(session)?;
    let made = super::papers::made_with(session, Some(global), None, &seed)?;
    let mut ledger = Ledger::open(session.paths.data(), here);
    ledger.take_rule(&made.id, true);
    ledger
        .keep(session.paths.data())
        .map_err(super::agents_sync::refused)?;
    Ok(made)
}

fn own_rule(session: &Session, to: &str) -> Option<String> {
    let main = places::single_rule(to)?;
    let me = session.store.device().clone();
    let owned: Vec<(String, Card)> = bodies(session)
        .into_iter()
        .filter_map(|(file, body)| Some((file, Card::of(&body)?)))
        .filter(|(_, card)| card.kind == Kind::Rule && card.level == to && card.name == main)
        .collect();
    let mine = owned
        .iter()
        .find(|(_, card)| card.computer.as_ref() == Some(&me));
    let everyone = owned.iter().find(|(_, card)| card.computer.is_none());
    mine.or(everyone).map(|(file, _)| file.clone())
}

pub(crate) fn rule_copied(
    session: &mut Session,
    file: &str,
    to: &str,
) -> Answer<tisty_core::docs::Doc> {
    if !COPIED_TO.contains(&to) {
        return Err(Refusal::of("agentNoPlace"));
    }
    let docs = session.paths.docs();
    let cannot = |e: tisty_core::Error| Refusal::about("cannotWrite", e.to_string());
    let body = tisty_core::docs::read(&docs, file).map_err(cannot)?;
    let card = Card::of(&body)
        .filter(|card| card.level == GLOBAL && card.kind == Kind::Rule)
        .ok_or_else(|| Refusal::of("agentNoCard"))?;
    let bytes = agents::rendered(&body).map_err(super::agents_sync::refused)?;
    let text = String::from_utf8(bytes).map_err(|_| Refusal::of("agentNotText"))?;
    let text = text.trim();
    if text.is_empty() {
        return Err(Refusal::of("agentEmpty"));
    }
    let into = match own_rule(session, to) {
        Some(found) => found,
        None => rule_made(session, to)?.id,
    };
    let was = tisty_core::docs::read(&docs, &into).map_err(cannot)?;
    if was.contains(text) {
        return Err(Refusal::about("agentRuleCopied", card.name));
    }
    let now = match was.trim_end().is_empty() {
        true => format!("{text}\n"),
        false => format!("{}\n\n{text}\n", was.trim_end()),
    };
    rewritten_by(session, &into, &now, None)?;
    Ok(tisty_core::docs::Doc {
        title: tisty_core::docs::titled(&now),
        id: into,
    })
}

#[tauri::command(async)]
pub fn agent_rule_copy(
    session: tauri::State<'_, Mutex<Session>>,
    file: String,
    to: String,
) -> Answer<tisty_core::docs::Doc> {
    let homes = homes()?;
    let mut session = held(&session);
    joined_here(&mut session)?;
    let made = rule_copied(&mut session, &file, &to)?;
    let mut ledger = Ledger::open(session.paths.data(), &super::agents_sync::here());
    round_now(&session, &homes, &mut ledger);
    Ok(made)
}
