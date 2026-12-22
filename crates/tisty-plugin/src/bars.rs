use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::Refusal;
use crate::contributes::{Command, ICONS, bad, key_well_formed, keyed, title};
use crate::documents::DocumentType;

const KIND: &str = "bars";
pub const MOST: usize = 20;
const MOST_TYPES: usize = 10;
const OF_TISTY: [&str; 3] = ["doc", "diary", "ideas"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Bar {
    Doc,
    Tasks,
    Folder,
    List,
    View,
}

/// What must hold for an option to show, judged by Tisty without asking the plugin.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct When {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub types: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub locked: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub archived: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BarItem {
    pub id: String,
    pub title: String,
    #[serde(rename = "where")]
    pub at: Bar,
    pub command: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<When>,
    /// What the option says while the plugin has it disabled.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SaidBar {
    id: String,
    title: String,
    #[serde(rename = "where")]
    at: Bar,
    command: String,
    #[serde(default)]
    icon: Option<String>,
    #[serde(default)]
    when: Option<Map<String, Value>>,
    #[serde(default)]
    reason: Option<String>,
}

pub(crate) fn read(
    said: Vec<SaidBar>,
    commands: &[Command],
    plugin: &str,
) -> Result<Vec<BarItem>, Refusal> {
    keyed(said, KIND, MOST, |one| {
        let wrong = |why| bad(KIND, &one.id, why);
        if !commands.iter().any(|command| command.id == one.command) {
            return Err(wrong("it runs a command the plugin does not declare"));
        }
        if one
            .icon
            .as_deref()
            .is_some_and(|icon| !ICONS.contains(&icon))
        {
            return Err(wrong("its icon is not one Tisty draws"));
        }
        let when = one
            .when
            .as_ref()
            .map(|said| when(said, one.at, plugin))
            .transpose()
            .map_err(wrong)?;
        let reason = one
            .reason
            .map(|said| title(said, KIND, &one.id))
            .transpose()?;
        Ok((
            one.id.clone(),
            BarItem {
                title: title(one.title, KIND, &one.id)?,
                id: one.id,
                at: one.at,
                command: one.command,
                icon: one.icon,
                when,
                reason,
            },
        ))
    })
}

fn when(said: &Map<String, Value>, at: Bar, plugin: &str) -> Result<When, &'static str> {
    if said.is_empty() {
        return Err("its `when` names no condition");
    }
    let mut when = When::default();
    for (name, value) in said {
        let goes = match name.as_str() {
            "types" | "locked" => at == Bar::Doc,
            "archived" => matches!(at, Bar::Doc | Bar::Folder | Bar::List),
            _ => return Err("its `when` names a condition Tisty does not know"),
        };
        if !goes {
            return Err("its `when` names a condition that place does not have");
        }
        let yes_or_no = || {
            value
                .as_bool()
                .ok_or("its `when` takes true or false for locked and archived")
        };
        match name.as_str() {
            "types" => when.types = types(value, plugin)?,
            "locked" => when.locked = Some(yes_or_no()?),
            _ => when.archived = Some(yes_or_no()?),
        }
    }
    Ok(when)
}

fn types(said: &Value, plugin: &str) -> Result<Vec<String>, &'static str> {
    const WHY: &str = "its `when` takes 1 to 10 types: doc, diary, ideas or the plugin's own";
    let own = |kind: &str| {
        kind.split_once('/')
            .is_some_and(|(owner, name)| owner == plugin && key_well_formed(name))
    };
    let all: Vec<String> = said
        .as_array()
        .into_iter()
        .flatten()
        .map(|one| one.as_str().map(str::to_owned))
        .collect::<Option<_>>()
        .ok_or(WHY)?;
    let fits = (1..=MOST_TYPES).contains(&all.len())
        && all
            .iter()
            .all(|kind| OF_TISTY.contains(&kind.as_str()) || own(kind));
    if fits { Ok(all) } else { Err(WHY) }
}

/// The first option that waits for a type of the plugin its manifest never declares.
pub(crate) fn typeless<'a>(bars: &'a [BarItem], documents: &[DocumentType]) -> Option<&'a str> {
    let declared = |kind: &String| {
        OF_TISTY.contains(&kind.as_str()) || documents.iter().any(|one| one.kind == *kind)
    };
    bars.iter()
        .find(|one| {
            one.when
                .as_ref()
                .is_some_and(|when| !when.types.iter().all(declared))
        })
        .map(|one| one.id.as_str())
}

#[cfg(test)]
#[path = "bars_test.rs"]
mod tests;
