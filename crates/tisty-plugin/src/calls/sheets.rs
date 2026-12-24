use serde::{Deserialize, Deserializer, Serialize};

use super::Call;

fn there<'de, D: Deserializer<'de>>(from: D) -> Result<Option<String>, D::Error> {
    Option::deserialize(from)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SheetChanged {
    #[serde(deserialize_with = "there")]
    #[cfg_attr(
        feature = "contract",
        schemars(
            with = "super::Change<String>",
            description = "The id of the document, or null for a day the person closed: Tisty shows it under the page, which only takes today's words."
        )
    )]
    pub doc: Option<String>,
    #[serde(deserialize_with = "there")]
    #[cfg_attr(
        feature = "contract",
        schemars(
            with = "super::Change<String>",
            description = "Its title, or null when it has none or doc is null."
        )
    )]
    pub title: Option<String>,
    #[serde(deserialize_with = "there")]
    #[cfg_attr(
        feature = "contract",
        schemars(
            with = "super::Change<String>",
            description = "The title of the document it is a page of, or null when it is of none the plugin reads."
        )
    )]
    pub page_of_title: Option<String>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Today, as the person's computer has it, such as 2026-10-04.")
    )]
    pub today: String,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "Whether the plugin may write in it now. For a sheet laid out by days, whether today takes an entry, whatever page is on the screen."
        )
    )]
    pub writable: bool,
}

impl Call for SheetChanged {
    const NAME: &'static str = "sheet.changed";
    type Value = ();
}

#[cfg(feature = "contract")]
mod told;
#[cfg(feature = "contract")]
pub use told::{SheetHold, SheetResize};
