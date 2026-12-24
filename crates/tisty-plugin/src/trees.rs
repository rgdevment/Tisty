use serde::{Deserialize, Serialize};

use crate::Refusal;
use crate::contributes::{Command, bad, keyed, title};
use crate::manifest::Root;

pub const PERMISSION: &str = "ui.trees";
/// Where the words of a note put the name a row brings.
pub const SLOT: &str = "{name}";

const KIND: &str = "trees";
pub(crate) const MOST: usize = 1;
pub(crate) const MOST_SECTIONS: usize = 12;
pub(crate) const MOST_STATES: usize = 20;
pub(crate) const MOST_NOTES: usize = 10;
pub(crate) const MOST_ACTIONS: usize = 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(rename_all = "lowercase")]
pub enum Tone {
    Ok,
    Warns,
    Waits,
    Failed,
    Off,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct Titled {
    pub id: String,
    pub title: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct Stated {
    pub id: String,
    pub title: String,
    pub tone: Tone,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct Action {
    pub id: String,
    pub title: String,
    pub command: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tree {
    pub id: String,
    pub root: Root,
    #[serde(default)]
    pub sections: Vec<Titled>,
    #[serde(default)]
    pub states: Vec<Stated>,
    #[serde(default)]
    pub notes: Vec<Titled>,
    #[serde(default)]
    pub actions: Vec<Action>,
}

#[derive(Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub(crate) struct SaidTree {
    id: String,
    root: String,
    #[serde(default)]
    sections: Vec<Titled>,
    #[serde(default)]
    states: Vec<Stated>,
    #[serde(default)]
    notes: Vec<Titled>,
    #[serde(default)]
    actions: Vec<Action>,
}

pub(crate) fn read(said: Vec<SaidTree>, commands: &[Command]) -> Result<Vec<Tree>, Refusal> {
    keyed(said, KIND, MOST, |one| {
        let root = Root::named(&one.root)
            .ok_or_else(|| bad(KIND, &one.id, "its root is not a folder of Tisty's own"))?;
        let sections = keyed(one.sections, "sections", MOST_SECTIONS, |it| {
            let title = title(it.title, "sections", &it.id)?;
            Ok((it.id.clone(), Titled { id: it.id, title }))
        })?;
        let states = keyed(one.states, "states", MOST_STATES, |it| {
            let title = title(it.title, "states", &it.id)?;
            Ok((it.id.clone(), Stated { title, ..it }))
        })?;
        let notes = keyed(one.notes, "notes", MOST_NOTES, |it| {
            let title = title(it.title, "notes", &it.id)?;
            if takes_a_name(&title).is_none() {
                return Err(bad(
                    "notes",
                    &it.id,
                    "its title has braces other than one {name}",
                ));
            }
            Ok((it.id.clone(), Titled { id: it.id, title }))
        })?;
        let actions = keyed(one.actions, "actions", MOST_ACTIONS, |it| {
            if !commands.iter().any(|command| command.id == it.command) {
                return Err(bad(
                    "actions",
                    &it.id,
                    "it runs a command the plugin does not declare",
                ));
            }
            let title = title(it.title, "actions", &it.id)?;
            Ok((it.id.clone(), Action { title, ..it }))
        })?;
        Ok((
            one.id.clone(),
            Tree {
                id: one.id,
                root,
                sections,
                states,
                notes,
                actions,
            },
        ))
    })
}

/// Whether the words of a note leave a place for a name; none when they carry any other brace.
pub(crate) fn takes_a_name(title: &str) -> Option<bool> {
    let around = title.replacen(SLOT, "", 1);
    (!around.contains(['{', '}'])).then_some(around.len() != title.len())
}

#[cfg(test)]
#[path = "trees_test.rs"]
mod tests;
