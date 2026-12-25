use serde::{Deserialize, Serialize};
use serde_json::Map;

use crate::Refusal;
use crate::ahead::{self, Ahead, Fits, SaidAhead, fits};
use crate::calls::{Call, agents, computer, docs, links, own, tasks};
use crate::contributes::{ICONS, MOST_VIEWS, bad, entry, keyed, title};
use crate::manifest::Permission;

pub(crate) const PERMISSION: &str = "ui.views";
const KIND: &str = "views";

/// What a view may have asked for before its page is there: only reads, and none that needs an id its manifest cannot know.
pub(crate) const AHEAD: &[(&str, Fits)] = &[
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

pub(crate) const HEADERS: [(&str, Header); 2] = [("tisty", Header::Tisty), ("own", Header::Own)];
pub(crate) const OPENINGS: [(&str, Opening); 3] = [
    ("tisty", Opening::Tisty),
    ("own", Opening::Own),
    ("until-asked", Opening::UntilAsked),
];

fn named<T: Copy + Default>(all: &[(&str, T)], said: Option<&str>) -> Option<T> {
    let Some(said) = said else {
        return Some(T::default());
    };
    all.iter()
        .find(|(word, _)| *word == said)
        .map(|(_, one)| *one)
}

pub(crate) fn read(said: Vec<SaidView>, permissions: &[Permission]) -> Result<Vec<View>, Refusal> {
    keyed(said, KIND, MOST_VIEWS, |one| {
        let wrong = |why| bad(KIND, &one.id, why);
        if !ICONS.contains(&one.icon.as_str()) {
            return Err(wrong("its icon is not one Tisty draws"));
        }
        let title = title(one.title, KIND, &one.id)?;
        let entry = entry(one.entry, KIND, &one.id)?;
        let header = named(&HEADERS, one.header.as_deref())
            .ok_or_else(|| wrong("its header is not one Tisty knows"))?;
        let opening = named(&OPENINGS, one.opening.as_deref())
            .ok_or_else(|| wrong("its opening is not one Tisty knows"))?;
        let ahead = ahead::read(one.ahead, AHEAD, &Map::new(), permissions).map_err(wrong)?;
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
