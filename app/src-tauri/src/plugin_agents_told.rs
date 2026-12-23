use serde::Serialize;
use serde_json::{Value, json};

use super::hooks::kebab;
use crate::answers::{agent_docs, agent_rows, agent_skills, agents_readers, user_hooks};
use crate::plugin_bridge::{Refused, json as said};
use crate::plugin_journal::hand_named;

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

fn without(one: &mut Value, keys: &[&str]) {
    if let Some(all) = one.as_object_mut() {
        all.retain(|key, _| !keys.contains(&key.as_str()));
    }
}

fn items(all: Vec<Value>) -> Value {
    json!({ "items": all, "next": null })
}

fn each<T: Serialize>(all: &[T], told: impl Fn(&mut Value)) -> Result<Vec<Value>, Refused> {
    all.iter()
        .map(|one| {
            let mut one = said(one)?;
            told(&mut one);
            Ok(one)
        })
        .collect()
}

pub fn rows(all: &[agent_rows::Row]) -> Result<Value, Refused> {
    Ok(items(each(all, |one| renamed(one, &[("file", "id")]))?))
}

pub fn plan(all: &[agent_skills::PlanRow]) -> Result<Value, Refused> {
    let told = each(all, |one| {
        let change = match one["change"].as_str() {
            Some("+") => "add",
            Some("-") => "leave",
            _ => "keep",
        };
        one["change"] = change.into();
    })?;
    Ok(items(told))
}

pub fn readers(all: &[agents_readers::ReaderSaid]) -> Result<Vec<Value>, Refused> {
    each(all, |one| dashed(&mut one["said"]))
}

pub fn short(all: &[agent_skills::Short]) -> Result<Vec<Value>, Refused> {
    each(all, |one| renamed(one, &[("file", "id")]))
}

pub fn hook_meters(all: &[user_hooks::HookMeter]) -> Result<Vec<Value>, Refused> {
    each(all, metered)
}

fn metered(one: &mut Value) {
    let names = [("file", "doc"), ("first", "firstAt"), ("last", "lastAt")];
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
) -> Result<Vec<Value>, Refused> {
    each(all, |one| renamed(one, &[("last", "lastAt")]))
}

/// What a file outside Tisty says takes another permission, so no line of one is here; nor the words that wait for the
/// person, which only Tisty shows. `place` is told each place on the disk.
pub fn card(
    card: &agent_docs::AgentDoc,
    place: impl Fn(&Value) -> Value,
) -> Result<Value, Refused> {
    let mut card = said(card)?;
    dashed(&mut card["here"]);
    for one in inside(&mut card, "places") {
        without(one, &["lines", "cut", "filePrint"]);
        renamed(one, &[("changed", "changedAt")]);
        dashed(&mut one["said"]["state"]);
        one["at"] = place(&one["at"]);
        if !one["theirs"].is_null() {
            one["theirs"]["unit"] = place(&one["theirs"]["unit"]);
        }
    }
    for waiting in ["proposal", "agreeing"] {
        without(&mut card[waiting], &["lines", "signals"]);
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
    }
    Ok(card)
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
