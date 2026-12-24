use serde::{Deserialize, Serialize};

use crate::Refusal;
use crate::contributes::{bad, entry, keyed, root_read, title};
use crate::manifest::{Permission, Root};
use crate::record::Installed;

pub const PERMISSION: &str = "ui.cards";
/// The tallest a card may ask to be, in pixels.
pub const TALLEST: u64 = 2_400;

const KIND: &str = "cards";
pub(crate) const MOST: usize = 5;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Card {
    pub id: String,
    pub title: String,
    pub root: Root,
    pub entry: String,
}

#[derive(Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub(crate) struct SaidCard {
    id: String,
    title: String,
    root: String,
    entry: String,
}

pub(crate) fn read(said: Vec<SaidCard>, permissions: &[Permission]) -> Result<Vec<Card>, Refusal> {
    let cards = keyed(said, KIND, MOST, |one| {
        let root = root_read(&one.root, permissions, KIND, &one.id)?;
        let title = title(one.title, KIND, &one.id)?;
        let entry = entry(one.entry, KIND, &one.id)?;
        let card = Card {
            id: one.id.clone(),
            title,
            root,
            entry,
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
