use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::Refusal;
use crate::contributes::{Command, ICONS, bad, key_well_formed, keyed, title};
use crate::documents::DocumentType;

const KIND: &str = "bars";
pub const MOST: usize = 20;
pub(crate) const MOST_TYPES: usize = 10;
pub(crate) const MOST_BUTTONS: usize = 3;
/// Where a title of a block's window says the name of the document, which Tisty writes and the plugin never learns.
const DOCUMENT: &str = "{document}";
const OF_TISTY: [&str; 3] = ["doc", "diary", "ideas"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(rename_all = "lowercase")]
pub enum Bar {
    Doc,
    Task,
    Folder,
    List,
    View,
    Block,
}

/// What must hold for an option to show, judged by Tisty without asking the plugin.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "contract", schemars(deny_unknown_fields))]
pub struct When {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub kinds: Vec<String>,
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
    /// Without it, in a block's window, it is words that show while the plugin has them active.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub command: Option<String>,
    /// The button opens a menu the page of the window draws, right under it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub menu: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<When>,
    /// What the option says while the plugin has it disabled.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

#[derive(Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub(crate) struct SaidBar {
    id: String,
    title: String,
    #[serde(rename = "where")]
    at: Bar,
    #[serde(default)]
    command: Option<String>,
    #[serde(default)]
    menu: bool,
    #[serde(default)]
    icon: Option<String>,
    #[serde(default)]
    #[cfg_attr(feature = "contract", schemars(with = "Option<When>"))]
    when: Option<Map<String, Value>>,
    #[serde(default)]
    reason: Option<String>,
}

pub(crate) fn read(
    said: Vec<SaidBar>,
    commands: &[Command],
    plugin: &str,
) -> Result<Vec<BarItem>, Refusal> {
    let buttons = |one: &&SaidBar| one.at == Bar::Block && one.command.is_some();
    if let Some(past) = said.iter().filter(buttons).nth(MOST_BUTTONS) {
        return Err(bad(KIND, &past.id, "a block's window takes 3 buttons"));
    }
    keyed(said, KIND, MOST, |one| {
        let wrong = |why| bad(KIND, &one.id, why);
        runs(&one, commands).map_err(wrong)?;
        if !marked(&one.title, one.at) {
            return Err(wrong(
                "its title takes {document} once, in a block's window, and no other braces",
            ));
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
                menu: one.menu,
                icon: one.icon,
                when,
                reason,
            },
        ))
    })
}

fn runs(one: &SaidBar, commands: &[Command]) -> Result<(), &'static str> {
    let Some(command) = &one.command else {
        let plain = !one.menu && one.reason.is_none() && one.icon.is_none();
        return match one.at {
            Bar::Block if plain => Ok(()),
            Bar::Block => Err("words with no command take no menu, icon or reason"),
            _ => Err("it runs no command"),
        };
    };
    if one.at == Bar::Block {
        return match (key_well_formed(command), &one.icon) {
            (false, _) => Err("its command is not lowercase letters, digits and dashes"),
            (_, Some(_)) => Err("a button of a block's window takes no icon"),
            _ => Ok(()),
        };
    }
    if one.menu {
        return Err("only a button of a block's window opens a menu");
    }
    let declared = commands.iter().any(|known| known.id == *command);
    declared
        .then_some(())
        .ok_or("it runs a command the plugin does not declare")
}

/// Whether what a title says between braces is what Tisty fills in there.
pub(crate) fn marked(title: &str, at: Bar) -> bool {
    let most = usize::from(at == Bar::Block);
    title.matches(DOCUMENT).count() <= most
        && !title.replacen(DOCUMENT, "", most).contains(['{', '}'])
}

fn when(said: &Map<String, Value>, at: Bar, plugin: &str) -> Result<When, &'static str> {
    if said.is_empty() {
        return Err("its `when` names no condition");
    }
    let mut when = When::default();
    for (name, value) in said {
        let goes = match name.as_str() {
            "kinds" | "locked" => at == Bar::Doc,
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
            "kinds" => when.kinds = kinds(value, plugin)?,
            "locked" => when.locked = Some(yes_or_no()?),
            _ => when.archived = Some(yes_or_no()?),
        }
    }
    Ok(when)
}

fn kinds(said: &Value, plugin: &str) -> Result<Vec<String>, &'static str> {
    const WHY: &str = "its `when` takes 1 to 10 kinds: doc, diary, ideas or the plugin's own";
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
                .is_some_and(|when| !when.kinds.iter().all(declared))
        })
        .map(|one| one.id.as_str())
}

#[cfg(test)]
#[path = "bars_test.rs"]
mod tests;
