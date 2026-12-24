use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::Refusal;
use crate::ahead::{self, Ahead, Fits, SaidAhead, fits};
use crate::calls::{Call, agents, docs, links};
use crate::contributes::{bad, entry, keyed, root_read, title};
use crate::manifest::{Permission, Root};
use crate::record::Installed;

pub const PERMISSION: &str = "ui.cards";
/// The tallest a card may ask to be, in pixels.
pub const TALLEST: u64 = 2_400;

const KIND: &str = "cards";
pub(crate) const MOST: usize = 5;

/// What a card may have asked for before its page is there: only reads of the document it is of, whose id Tisty gives.
pub(crate) const AHEAD: &[(&str, Fits)] = &[
    (docs::DocsGet::NAME, fits::<docs::DocsGet>),
    (links::LinksGetCard::NAME, fits::<links::LinksGetCard>),
    (agents::AgentsGet::NAME, fits::<agents::AgentsGet>),
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Card {
    pub id: String,
    pub title: String,
    pub root: Root,
    pub entry: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ahead: Vec<Ahead>,
}

#[derive(Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub(crate) struct SaidCard {
    id: String,
    title: String,
    root: String,
    entry: String,
    #[serde(default)]
    ahead: Vec<SaidAhead>,
}

fn asked_ahead(
    said: Vec<SaidAhead>,
    permissions: &[Permission],
) -> Result<Vec<Ahead>, &'static str> {
    if said.iter().any(|one| !one.args.is_empty()) {
        return Err("it gives arguments to a call it asks ahead, and Tisty gives its document");
    }
    let its_document = Map::from_iter([("id".to_string(), Value::from("a-document.md"))]);
    ahead::read(said, AHEAD, &its_document, permissions)
}

pub(crate) fn read(said: Vec<SaidCard>, permissions: &[Permission]) -> Result<Vec<Card>, Refusal> {
    let cards = keyed(said, KIND, MOST, |one| {
        let root = root_read(&one.root, permissions, KIND, &one.id)?;
        let title = title(one.title, KIND, &one.id)?;
        let entry = entry(one.entry, KIND, &one.id)?;
        let ahead = asked_ahead(one.ahead, permissions).map_err(|why| bad(KIND, &one.id, why))?;
        let card = Card {
            id: one.id.clone(),
            title,
            root,
            entry,
            ahead,
        };
        Ok((one.id, card))
    })?;
    for (at, one) in cards.iter().enumerate() {
        if cards[..at].iter().any(|other| other.root == one.root) {
            return Err(bad(KIND, &one.id, "its folder already has a card"));
        }
    }
    Ok(cards)
}

pub fn may_show(record: &Installed) -> bool {
    crate::bridge::holds(record, PERMISSION)
}

#[cfg(test)]
#[path = "cards_test.rs"]
mod tests;
