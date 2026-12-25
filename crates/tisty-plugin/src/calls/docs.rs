use serde::Deserialize;

use super::{Call, Id, Listed, Mark, Maybe, Text};

pub mod cards;

pub use cards::{
    Body, DocCard, DocRead, DocWritten, EntryGoes, EntryMoved, FolderCard, IdeaInstead, IdeaMark,
    IdeaReason, InsteadKind, MarkedIdea,
};

pub const LONGEST_BODY: usize = 200_000;
pub const MOST_BYTES: u64 = 500 * 1024;
pub const LONGEST_DOC_ID: usize = 200;
pub const LONGEST_NAME: usize = 200;

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct DocsList {
    #[serde(default)]
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The id of a folder, for the documents in it and in those below it."
        )
    )]
    pub folder: Maybe<Id>,
    #[serde(default)]
    #[cfg_attr(
        feature = "contract",
        schemars(description = "What next said, for the page that follows.")
    )]
    pub after: Maybe<Text<LONGEST_DOC_ID>>,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct DocsGet {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The id of the document, as docs.list gives it.")
    )]
    pub id: Text<LONGEST_DOC_ID>,
    #[serde(default)]
    #[cfg_attr(
        feature = "contract",
        schemars(description = "What next said, to go on from where the last answer was cut.")
    )]
    pub after: Maybe<Mark>,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct DocsListFolders {}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct DocsUpdate {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The id of the document, as docs.list gives it.")
    )]
    pub id: Text<LONGEST_DOC_ID>,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The print docs.get or the last write gave: the text goes in only while it still names what the document says."
        )
    )]
    pub print: String,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "What the whole document is to say, in Markdown.",
            length(min = 1)
        )
    )]
    pub text: String,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct DocsAppend {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The id of the document, as docs.list gives it.")
    )]
    pub id: Text<LONGEST_DOC_ID>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "What to add at its end, in Markdown.", length(min = 1))
    )]
    pub text: String,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct DocsAddEntry {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The type that takes the entry, such as diary or ideas.")
    )]
    pub kind: Text<LONGEST_NAME>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "What the entry says.", length(min = 1))
    )]
    pub text: String,
    #[serde(default)]
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "How to name the document of a type written by entries, if there is none yet. Such a type always asks for it."
        )
    )]
    pub title: Maybe<Text<LONGEST_NAME>>,
    #[serde(default)]
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "In a type written by days, whether it is a short note stuck beside the day and not words of the day."
        )
    )]
    pub note: bool,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct DocsCreate {
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "What the document says, in Markdown. Its first heading is its title.",
            length(min = 1)
        )
    )]
    pub text: String,
    #[serde(default)]
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The id of the folder it goes in. Left out, it is loose.")
    )]
    pub folder: Maybe<Id>,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct DocsUnflag {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The id of the document, as docs.list gives it.")
    )]
    pub doc: Text<LONGEST_DOC_ID>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The heading of the idea, as ideasFlagged gives it.")
    )]
    pub heading: String,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "What the idea says, as ideasFlagged gives it.")
    )]
    pub text: String,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct DocsMoveEntry {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The id of the document the entry is on, as docs.list gives it.")
    )]
    pub doc: Text<LONGEST_DOC_ID>,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The print docs.get or the last write gave: the entry goes only while it still names what the document says."
        )
    )]
    pub print: String,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The heading of the entry, as the document writes it.")
    )]
    pub heading: String,
    #[serde(default)]
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "What the entry says, to tell which one when several have that heading. Not needed when it is the only one."
        )
    )]
    pub text: Maybe<String>,
    #[cfg_attr(feature = "contract", schemars(description = "What it becomes."))]
    pub kind: EntryGoes,
    #[serde(default)]
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The id of the document it goes to, which kind doc always asks for, or of the list a task goes in. For the diary, the day it goes to, as 2026-12-21, or nothing for today."
        )
    )]
    pub to: Maybe<Text<LONGEST_DOC_ID>>,
}

impl Call for DocsList {
    const NAME: &'static str = "docs.list";
    type Value = Listed<DocCard>;
}

impl Call for DocsGet {
    const NAME: &'static str = "docs.get";
    type Value = DocRead;
}

impl Call for DocsListFolders {
    const NAME: &'static str = "docs.listFolders";
    type Value = Listed<FolderCard>;
}

impl Call for DocsUpdate {
    const NAME: &'static str = "docs.update";
    type Value = DocWritten;
}

impl Call for DocsAppend {
    const NAME: &'static str = "docs.append";
    type Value = DocWritten;
}

impl Call for DocsAddEntry {
    const NAME: &'static str = "docs.addEntry";
    type Value = DocWritten;
}

impl Call for DocsCreate {
    const NAME: &'static str = "docs.create";
    type Value = DocWritten;
}

impl Call for DocsUnflag {
    const NAME: &'static str = "docs.unflag";
    type Value = DocWritten;
}

impl Call for DocsMoveEntry {
    const NAME: &'static str = "docs.moveEntry";
    type Value = EntryMoved;
}

#[cfg(feature = "contract")]
mod told;
