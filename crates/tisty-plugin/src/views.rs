use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::Refusal;
use crate::bridge::{Method, PRIVATE};
use crate::calls::{self, Call, Fault, agents, computer, docs, links, own, tasks};
use crate::contributes::{ICONS, MOST_VIEWS, bad, entry, keyed, title};
use crate::manifest::Permission;

pub(crate) const PERMISSION: &str = "ui.views";
const KIND: &str = "views";
pub const MOST_AHEAD: usize = 3;

type Fits = fn(&Value) -> Result<(), Fault>;

fn fits<C: Call>(args: &Value) -> Result<(), Fault> {
    calls::read::<C>(args).map(|_| ())
}

/// What a view may have asked for before its page is there: only reads, and none that needs an id its manifest cannot know.
pub const AHEAD: &[(&str, Fits)] = &[
    (tasks::TasksList::NAME, fits::<tasks::TasksList>),
    (tasks::TasksListLists::NAME, fits::<tasks::TasksListLists>),
    (docs::DocsList::NAME, fits::<docs::DocsList>),
    (docs::DocsListFolders::NAME, fits::<docs::DocsListFolders>),
    (links::LinksGetNetwork::NAME, fits::<links::LinksGetNetwork>),
    (own::StoreGet::NAME, fits::<own::StoreGet>),
    (own::StoreList::NAME, fits::<own::StoreList>),
    (own::SettingsGet::NAME, fits::<own::SettingsGet>),
    (computer::SyncCheck::NAME, fits::<computer::SyncCheck>),
    (agents::AgentsCheck::NAME, fits::<agents::AgentsCheck>),
    (agents::AgentsList::NAME, fits::<agents::AgentsList>),
    (
        agents::AgentsGetWaiting::NAME,
        fits::<agents::AgentsGetWaiting>,
    ),
    (
        agents::AgentsGetMeters::NAME,
        fits::<agents::AgentsGetMeters>,
    ),
];

/// Who draws the header of a view.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Header {
    #[default]
    Tisty,
    Own,
}

/// What stands over a view while it opens.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Opening {
    #[default]
    Tisty,
    Own,
    UntilAsked,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ahead {
    pub method: String,
    #[serde(default, skip_serializing_if = "Map::is_empty")]
    pub args: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct View {
    pub id: String,
    pub title: String,
    pub icon: String,
    pub entry: String,
    #[serde(default, skip_serializing_if = "is_usual")]
    pub header: Header,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ahead: Vec<Ahead>,
    #[serde(default, skip_serializing_if = "is_usual")]
    pub opening: Opening,
}

fn is_usual<T: Default + PartialEq>(said: &T) -> bool {
    *said == T::default()
}

#[derive(Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub(crate) struct SaidView {
    id: String,
    title: String,
    icon: String,
    entry: String,
    #[serde(default)]
    header: Option<String>,
    #[serde(default)]
    ahead: Vec<SaidAhead>,
    #[serde(default)]
    opening: Option<String>,
}

#[derive(Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
struct SaidAhead {
    method: String,
    #[serde(default)]
    args: Map<String, Value>,
}

fn header(said: Option<&str>) -> Option<Header> {
    match said {
        None | Some("tisty") => Some(Header::Tisty),
        Some("own") => Some(Header::Own),
        Some(_) => None,
    }
}

fn opening(said: Option<&str>) -> Option<Opening> {
    match said {
        None | Some("tisty") => Some(Opening::Tisty),
        Some("own") => Some(Opening::Own),
        Some("until-asked") => Some(Opening::UntilAsked),
        Some(_) => None,
    }
}

fn opened_by(method: &str, permissions: &[Permission]) -> bool {
    let Some(opens) = Method::named(method).map(Method::permission) else {
        return false;
    };
    permissions
        .iter()
        .any(|one| one.rule.id == opens || (opens == "docs.read" && one.rule.id == PRIVATE))
}

fn ahead(said: Vec<SaidAhead>, permissions: &[Permission]) -> Result<Vec<Ahead>, &'static str> {
    if said.len() > MOST_AHEAD {
        return Err("it asks ahead for too many calls");
    }
    let mut seen = BTreeSet::new();
    said.into_iter()
        .map(|SaidAhead { method, args }| {
            let (_, fits) = AHEAD
                .iter()
                .find(|(name, _)| *name == method)
                .ok_or("it asks ahead for a call that cannot be made ahead")?;
            if !opened_by(&method, permissions) {
                return Err("it asks ahead for a call whose permission it does not ask for");
            }
            let args = Value::Object(args);
            fits(&args).map_err(|_| "the arguments of a call it asks ahead are not valid")?;
            if !seen.insert(method.clone()) {
                return Err("it asks ahead for the same call twice");
            }
            let Value::Object(args) = args else {
                return Err("the arguments of a call it asks ahead are not valid");
            };
            Ok(Ahead { method, args })
        })
        .collect()
}

pub(crate) fn read(said: Vec<SaidView>, permissions: &[Permission]) -> Result<Vec<View>, Refusal> {
    keyed(said, KIND, MOST_VIEWS, |one| {
        let wrong = |why| bad(KIND, &one.id, why);
        if !ICONS.contains(&one.icon.as_str()) {
            return Err(wrong("its icon is not one Tisty draws"));
        }
        let title = title(one.title, KIND, &one.id)?;
        let entry = entry(one.entry, KIND, &one.id)?;
        let header = header(one.header.as_deref())
            .ok_or_else(|| wrong("its header is not one Tisty knows"))?;
        let opening = opening(one.opening.as_deref())
            .ok_or_else(|| wrong("its opening is not one Tisty knows"))?;
        let ahead = ahead(one.ahead, permissions).map_err(wrong)?;
        if opening == Opening::UntilAsked && ahead.is_empty() {
            return Err(wrong("it waits for calls it does not ask ahead"));
        }
        Ok((
            one.id.clone(),
            View {
                id: one.id,
                title,
                icon: one.icon,
                entry,
                header,
                ahead,
                opening,
            },
        ))
    })
}

#[cfg(test)]
#[path = "views_test.rs"]
mod tests;
