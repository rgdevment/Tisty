use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use tisty_plugin::calls::agents::cards::AgentDoc;
use tisty_plugin::calls::agents::meters::{HookMeter, SkillMeter};
use tisty_plugin::calls::agents::rows::{
    AgentRow, AgentsState, SkillFolder, SkillReader, SkillShort,
};

use super::hooks::kebab;
use crate::answers::{agent_docs, agent_rows, agent_skills, agents_readers, user_hooks};
use crate::plugin_bridge::{Refused, json as said};
use crate::plugin_journal::hand_named;
use crate::wiring::shared_skills;

// The window's own answers keep their names: here each takes the ones the API gives the same thing everywhere.
fn renamed(one: &mut Value, names: &[(&str, &str)]) {
    let Some(all) = one.as_object_mut() else {
        return;
    };
    for (from, to) in names {
        if let Some(value) = all.remove(*from) {
            all.insert((*to).to_owned(), value);
        }
    }
}

fn dashed(word: &mut Value) {
    if let Some(told) = word.as_str().map(kebab) {
        *word = Value::String(told);
    }
}

// Only what the contract declares goes out, whatever else the window's own answer carries.
pub fn as_declared<T: DeserializeOwned>(one: &impl Serialize) -> Result<T, Refused> {
    serde_json::from_value(said(one)?).map_err(|_| Refused::Failed)
}

fn each<T: DeserializeOwned>(
    all: &[impl Serialize],
    told: impl Fn(&mut Value),
) -> Result<Vec<T>, Refused> {
    all.iter()
        .map(|one| {
            let mut one = said(one)?;
            told(&mut one);
            as_declared(&one)
        })
        .collect()
}

pub fn rows(all: &[agent_rows::Row]) -> Result<Vec<AgentRow>, Refused> {
    each(all, |one| {
        renamed(one, &[("file", "id")]);
        shared(one);
    })
}

// Every level kept in the folder several assistants read is one to a plugin, whichever the document names.
fn shared(one: &mut Value) -> bool {
    let named = one["level"].as_str().unwrap_or_default();
    let shared = one["kind"] == "skill" && shared_skills::LEVELS.contains(&named);
    if shared {
        one["level"] = "shared".into();
    }
    shared
}

fn placed(at: &mut Value, place: &impl Fn(&str) -> String) {
    if let Some(named) = at.as_str().map(place) {
        *at = Value::String(named);
    }
}

pub fn plan(
    all: &[agent_skills::PlanRow],
    place: impl Fn(&str) -> String,
) -> Result<Vec<SkillFolder>, Refused> {
    each(all, |one| {
        placed(&mut one["folder"], &place);
        let change = match one["change"].as_str() {
            Some("+") => "add",
            Some("-") => "leave",
            _ => "keep",
        };
        one["change"] = change.into();
    })
}

pub fn state(all: &impl Serialize) -> Result<AgentsState, Refused> {
    let mut all = said(all)?;
    renamed(&mut all, &[("assistants", "agents")]);
    as_declared(&all)
}

pub fn readers(all: &[agents_readers::ReaderSaid]) -> Result<Vec<SkillReader>, Refused> {
    each(all, |one| {
        renamed(one, &[("named", "name")]);
        dashed(&mut one["said"]);
    })
}

pub fn short(all: &[agent_skills::Short]) -> Result<Vec<SkillShort>, Refused> {
    each(all, |one| renamed(one, &[("file", "id")]))
}

pub fn hook_meters(all: &[user_hooks::HookMeter]) -> Result<Vec<HookMeter>, Refused> {
    each(all, metered)
}

fn metered(one: &mut Value) {
    let names = [
        ("hook", "name"),
        ("file", "doc"),
        ("first", "firstAt"),
        ("last", "lastAt"),
    ];
    renamed(one, &names);
    let seconds = [("timeoutS", "timeoutSeconds")];
    renamed(one, &seconds);
    for parts in ["tools", "seats", "versions"] {
        for part in inside(one, parts) {
            renamed(part, &seconds);
        }
    }
    if let Some(warning) = one.get_mut("warning") {
        renamed(warning, &[("last", "lastAt")]);
    }
    if let Some(score) = one.get_mut("score") {
        renamed(score, &[("since", "sinceAt")]);
        for signal in inside(score, "signals") {
            dashed(&mut signal["kind"]);
        }
    }
}

fn inside<'a>(one: &'a mut Value, list: &str) -> impl Iterator<Item = &'a mut Value> {
    let all = one.get_mut(list).and_then(Value::as_array_mut);
    all.into_iter().flatten()
}

pub fn skill_meters(
    all: &[crate::answers::skill_meter::SkillMeter],
) -> Result<Vec<SkillMeter>, Refused> {
    each(all, |one| {
        renamed(one, &[("skill", "name"), ("last", "lastAt")])
    })
}

/// What a file outside Tisty says takes another permission, so no line of one is here; nor the words that wait for the
/// person, which only Tisty shows. `place` is told each place on the disk.
pub fn card(
    card: &agent_docs::AgentDoc,
    place: impl Fn(&str) -> String,
) -> Result<AgentDoc, Refused> {
    let mut card = said(card)?;
    dashed(&mut card["here"]);
    renamed(&mut card, &[("named", "levelName")]);
    if shared(&mut card) {
        card["levelName"] = Value::Null;
    }
    owned(&mut card["called"]);
    for field in inside(&mut card["own"], "fields") {
        paired(field, ["name", "value"]);
    }
    for rival in inside(&mut card, "rivals") {
        owned(rival);
    }
    for one in inside(&mut card, "places") {
        let names = [
            ("assistant", "agent"),
            ("at", "path"),
            ("named", "name"),
            ("said", "state"),
            ("changed", "changedAt"),
            ("kept", "copies"),
        ];
        renamed(one, &names);
        renamed(&mut one["state"], &[("state", "kind"), ("word", "why")]);
        dashed(&mut one["state"]["kind"]);
        for copy in inside(one, "copies") {
            renamed(copy, &[("n", "copy")]);
        }
        placed(&mut one["path"], &place);
        placed(&mut one["folder"], &place);
        if one["theirs"].is_object() {
            placed(&mut one["theirs"]["unit"], &place);
        }
    }
    for signed in ["proposal", "wrote"] {
        signed_by_name(&mut card[signed]);
    }
    if card["proposal"].is_object() {
        let unfit = match card["proposal"]["unfit"].as_str() {
            None => Value::Null,
            Some("agentProposalRetargeted") => "retargeted".into(),
            Some(_) => "unfit".into(),
        };
        card["proposal"]["unfit"] = unfit;
        paired(&mut card["proposal"]["retimed"], ["from", "to"]);
    }
    as_declared(&card)
}

fn paired(one: &mut Value, names: [&str; 2]) {
    if let Some(pair) = one.as_array() {
        *one = names
            .iter()
            .zip(pair)
            .map(|(name, said)| ((*name).to_owned(), said.clone()))
            .collect();
    }
}

fn owned(one: &mut Value) {
    renamed(&mut one["of"], &[("is", "kind")]);
}

// As every other call names who wrote something: an assistant by its name, a plugin by its id.
fn signed_by_name(one: &mut Value) {
    if let Some(via) = one.get_mut("via")
        && let Some(named) = via.as_str().map(hand_named)
    {
        *via = Value::String(named);
    }
}

#[cfg(test)]
#[path = "plugin_agents_told_test.rs"]
mod tests;
