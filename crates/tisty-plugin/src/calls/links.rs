use serde::Deserialize;

use super::{Call, Maybe, Text};

pub mod cards;

pub use cards::{FileFacts, LinkCard, Network, Preview};

pub const LONGEST_NODE_ID: usize = 1_000;

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct LinksGetNetwork {
    #[serde(default)]
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The id of the node to start beside. Left out, it is what was touched last."
        )
    )]
    pub near: Maybe<Text<LONGEST_NODE_ID>>,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct LinksGetCard {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The id of a task or a document, as the network gives it.")
    )]
    pub id: Text<LONGEST_NODE_ID>,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct LinksGetFile {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The id of the file, as the network gives it.")
    )]
    pub id: Text<LONGEST_NODE_ID>,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct LinksGetPreview {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The id of the file, as the network gives it.")
    )]
    pub id: Text<LONGEST_NODE_ID>,
}

impl Call for LinksGetNetwork {
    const NAME: &'static str = "links.getNetwork";
    type Value = Option<Network>;
}

impl Call for LinksGetCard {
    const NAME: &'static str = "links.getCard";
    type Value = Option<LinkCard>;
}

impl Call for LinksGetFile {
    const NAME: &'static str = "links.getFile";
    type Value = FileFacts;
}

impl Call for LinksGetPreview {
    const NAME: &'static str = "links.getPreview";
    type Value = Option<Preview>;
}

#[cfg(feature = "contract")]
mod told;
