use serde::Serialize;

use crate::calls::docs::Body;

pub const NOTES_AT_ONCE: usize = 50;
pub const LONGEST_NOTE_SHOWN: usize = 10_000;

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "Who wrote something. Never the computer it came from.")
)]
#[serde(rename_all = "kebab-case")]
pub enum Author {
    #[cfg_attr(feature = "contract", schemars(description = "The person."))]
    Person,
    #[cfg_attr(feature = "contract", schemars(description = "An assistant."))]
    Agent,
    #[cfg_attr(feature = "contract", schemars(description = "A plugin."))]
    Plugin,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "When something was written, by whom and on what.")
)]
#[serde(rename_all = "camelCase")]
pub struct Hand {
    #[cfg_attr(feature = "contract", schemars(description = "When it was written."))]
    pub at: String,
    #[cfg_attr(feature = "contract", schemars(description = "Who wrote it."))]
    pub by: Author,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The assistant's name or the plugin's id, or null when it is not known or the person wrote it."
        )
    )]
    pub client: Option<String>,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The id of the step it is about, or null when it is about the whole task."
        )
    )]
    pub step: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "A note in a task's journal.")
)]
#[serde(rename_all = "camelCase")]
pub struct TaskNote {
    #[cfg_attr(feature = "contract", schemars(description = "The id of the note."))]
    pub id: String,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "What the note says. A secret Tisty knows by its shape comes cut out."
        )
    )]
    pub body: Body,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The id of the note that took its place, or null.")
    )]
    pub replaced_by: Option<String>,
    #[serde(flatten)]
    pub hand: Hand,
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "What a record keeps.")
)]
#[serde(rename_all = "kebab-case")]
pub enum RecordKind {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "A pull request. With no url, a branch that has none yet.")
    )]
    Pr,
    #[cfg_attr(feature = "contract", schemars(description = "An issue."))]
    Issue,
    #[cfg_attr(feature = "contract", schemars(description = "Something left to do."))]
    Pending,
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "Where a record stands.")
)]
#[serde(rename_all = "kebab-case")]
pub enum RecordStage {
    #[cfg_attr(feature = "contract", schemars(description = "It is under way."))]
    Open,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "A check or a review failed.")
    )]
    Failed,
    #[cfg_attr(feature = "contract", schemars(description = "What failed was fixed."))]
    Fixed,
    #[cfg_attr(feature = "contract", schemars(description = "It was merged."))]
    Merged,
    #[cfg_attr(feature = "contract", schemars(description = "It was solved."))]
    Solved,
    #[cfg_attr(feature = "contract", schemars(description = "It was given up."))]
    Discarded,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "A pull request, an issue or something pending, filed on a task.")
)]
#[serde(rename_all = "camelCase")]
pub struct TaskRecord {
    #[cfg_attr(feature = "contract", schemars(description = "The id of the record."))]
    pub id: String,
    #[cfg_attr(feature = "contract", schemars(description = "What it is."))]
    pub kind: RecordKind,
    #[cfg_attr(feature = "contract", schemars(description = "Where it stands."))]
    pub stage: RecordStage,
    #[cfg_attr(feature = "contract", schemars(description = "Its title."))]
    pub title: String,
    #[cfg_attr(feature = "contract", schemars(description = "Its address, or null."))]
    pub url: Option<String>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Its repository, or null.")
    )]
    pub repo: Option<String>,
    #[cfg_attr(feature = "contract", schemars(description = "Its branch, or null."))]
    pub branch: Option<String>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Its last commit, or null.")
    )]
    pub commit: Option<String>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Why it stands where it does, or null.")
    )]
    pub why: Option<String>,
    #[serde(flatten)]
    pub hand: Hand,
}
