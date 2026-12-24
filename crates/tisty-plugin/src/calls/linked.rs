use serde::Deserialize;

use super::{Call, Few, Listed, Maybe};
use crate::targets;

pub mod cards;

pub use cards::{
    LinkedAnswer, LinkedApproved, LinkedBackup, LinkedChanged, LinkedEnded, LinkedFile, LinkedList,
    LinkedOutcome, LinkedState, LinkedStatus, LinkedText, LinkedWhy,
};

pub const MOST_FILES: usize = 2_000;
pub const MOST_CHANGES: usize = 50;
pub const MOST_TOGETHER_BYTES: usize = 4 * 1024 * 1024;
pub const MOST_THERE_BYTES: usize = 256 * 1024;

#[derive(Debug, Deserialize)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(rename = "LinkedList")
)]
#[serde(deny_unknown_fields)]
pub struct LinkedListArgs {}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct LinkedGet {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The file, as linked.list names it.")
    )]
    pub path: String,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct LinkedCheck {
    #[serde(default)]
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The one file to look at. Left out, every file the plugin wrote.")
    )]
    pub path: Maybe<String>,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct LinkedAsk {
    #[serde(default)]
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The names to ask for, each as the manifest gives it. Left out, all of them."
        )
    )]
    pub patterns: Maybe<Few<String, { targets::MOST }>>,
}

#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "What to do with a file outside Tisty.")
)]
#[serde(rename_all = "kebab-case")]
pub enum LinkedDo {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Writes the words of a document there.")
    )]
    Write,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Takes away a file the plugin wrote.")
    )]
    Delete,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "One file to write or to take away.")
)]
#[serde(deny_unknown_fields)]
pub struct LinkedWrite {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The file, under a name the person approved.")
    )]
    pub path: String,
    #[cfg_attr(feature = "contract", schemars(description = "What to do with it."))]
    pub r#do: LinkedDo,
    #[serde(default)]
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The id of the document whose words go there. Only to write, and then it is needed."
        )
    )]
    pub doc: Maybe<String>,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct LinkedPropose {
    #[cfg_attr(feature = "contract", schemars(description = "The files, each named once.", length(min = 1, max = MOST_CHANGES)))]
    pub changes: Vec<LinkedWrite>,
}

#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "Which side of a file that moved outside is kept.")
)]
#[serde(rename_all = "kebab-case")]
pub enum LinkedKeep {
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "What the file says now goes into its document, which docs.write must reach."
        )
    )]
    File,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "One of the copies kept of it goes back over the file.")
    )]
    Copy,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The file is left as it is, and Tisty forgets the plugin wrote it. There is nothing to ask."
        )
    )]
    Neither,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "One file to settle.")
)]
#[serde(deny_unknown_fields)]
pub struct LinkedMove {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The file, under a name the person approved.")
    )]
    pub path: String,
    #[cfg_attr(feature = "contract", schemars(description = "Which side is kept."))]
    pub keep: LinkedKeep,
    #[serde(default)]
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The number of the copy, as linked.check tells it. Only to put one back, and then it is needed."
        )
    )]
    pub copy: Maybe<u64>,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct LinkedResolve {
    #[cfg_attr(feature = "contract", schemars(description = "The files, each named once.", length(min = 1, max = MOST_CHANGES)))]
    pub changes: Vec<LinkedMove>,
}

impl Call for LinkedListArgs {
    const NAME: &'static str = "linked.list";
    type Value = LinkedList;
}

impl Call for LinkedGet {
    const NAME: &'static str = "linked.get";
    type Value = LinkedText;
}

impl Call for LinkedCheck {
    const NAME: &'static str = "linked.check";
    type Value = Listed<LinkedStatus>;
}

impl Call for LinkedAsk {
    const NAME: &'static str = "linked.ask";
    type Value = LinkedApproved;
}

impl Call for LinkedPropose {
    const NAME: &'static str = "linked.propose";
    type Value = LinkedChanged;
}

impl Call for LinkedResolve {
    const NAME: &'static str = "linked.resolve";
    type Value = LinkedChanged;
}

#[cfg(feature = "contract")]
mod told;
