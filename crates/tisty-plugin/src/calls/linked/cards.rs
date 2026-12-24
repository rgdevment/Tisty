use serde::Serialize;

use crate::calls::Answer;
use crate::calls::docs::Body;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "A file outside Tisty the person approved on this computer.")
)]
pub struct LinkedFile {
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The file, from the base its name starts at. Never where it is on the disk."
        )
    )]
    pub path: String,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "How many bytes it holds.")
    )]
    pub bytes: u64,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "The files outside Tisty the plugin may read.")
)]
pub struct LinkedList {
    #[cfg_attr(feature = "contract", schemars(description = "The files, by name."))]
    pub items: Vec<LinkedFile>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Whether there are more than the ones it goes through.")
    )]
    pub more: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The approved names the system keeps from Tisty, whole or in part: what they hold is missing from items. It comes only when there is one."
        )
    )]
    pub barred: Vec<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "What a file outside Tisty says.")
)]
pub struct LinkedText {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The file, as linked.list names it.")
    )]
    pub path: String,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Its text. It always comes whole.")
    )]
    pub body: Body,
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "Why a file the plugin wrote cannot be read.")
)]
#[serde(rename_all = "kebab-case")]
pub enum LinkedWhy {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The system does not let Tisty through.")
    )]
    Barred,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "It is larger than Tisty takes.")
    )]
    TooBig,
    #[cfg_attr(feature = "contract", schemars(description = "It could not be read."))]
    Unreadable,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(
        description = "Where a file stands against what Tisty last wrote there for the plugin."
    )
)]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum LinkedState {
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The plugin never wrote it, whether or not there is one on the disk."
        )
    )]
    Unwritten,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "It says what its document says.")
    )]
    Synced,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Its document changed, and the file has not been written since.")
    )]
    Pending,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The file and its document both changed.")
    )]
    Both,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The file changed outside Tisty.")
    )]
    Outside {
        #[cfg_attr(
            feature = "contract",
            schemars(
                description = "Whether there is a file whose words can be taken into the document."
            )
        )]
        mine: bool,
        #[cfg_attr(
            feature = "contract",
            schemars(description = "Whether the file is gone.")
        )]
        gone: bool,
    },
    #[cfg_attr(
        feature = "contract",
        schemars(description = "It is a link now, or lies behind one, and Tisty follows none.")
    )]
    Linked,
    #[cfg_attr(feature = "contract", schemars(description = "Tisty cannot read it."))]
    Unreadable {
        #[cfg_attr(feature = "contract", schemars(description = "Why not."))]
        why: LinkedWhy,
    },
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "A copy Tisty kept of a file before it wrote over it.")
)]
#[serde(rename_all = "camelCase")]
pub struct LinkedBackup {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Its number, to put it back with linked.resolve.")
    )]
    pub copy: u64,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "How many bytes it holds.")
    )]
    pub bytes: u64,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Whether it is kept for good.")
    )]
    pub pinned: bool,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "When it was kept, or null when that is not known.")
    )]
    pub saved_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "How a file the plugin wrote stands.")
)]
pub struct LinkedStatus {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The file, as linked.list names it.")
    )]
    pub path: String,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The id of the document it was written from, or null when the plugin never wrote it."
        )
    )]
    pub doc: Option<String>,
    #[cfg_attr(feature = "contract", schemars(description = "Where it stands."))]
    pub state: LinkedState,
    #[cfg_attr(feature = "contract", schemars(description = "The copies kept of it."))]
    pub copies: Vec<LinkedBackup>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "The names of files the plugin may use from now on.")
)]
pub struct LinkedApproved {
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "Declined when the person said no to the question, now or before, and also with nobody asked, when none is approved and none is left to ask for: this computer may have no such place."
        )
    )]
    pub answer: Answer,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The approved ones, each as the manifest gives it.")
    )]
    pub approved: Vec<String>,
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "How one file of a question ended.")
)]
#[serde(rename_all = "kebab-case")]
pub enum LinkedAnswer {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "It was done, or a file the plugin wrote already says so.")
    )]
    Done,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The person said no, or left this one out.")
    )]
    Declined,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The file or its document moved while the person looked. It is told only of one asked for among others."
        )
    )]
    Changed,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "It could not be written. It is told only of one asked for among others."
        )
    )]
    Failed,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "It was not asked for: the document may not go there or holds a password or a key Tisty knows, the plugin never wrote the file it would take away or settle, or something is wrong with the file there, without saying what. Among others, also a file past the limit eachFileTogetherBytes, 256 KB, which may still be asked for alone."
        )
    )]
    Unfit,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "It was not asked for: its document or copy is too large, or does not fit in the limit togetherBytes, 4 MB, with those before it. The ones that fit are still asked for, and one left out for that may be asked for alone."
        )
    )]
    TooBig,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "It was not asked for: the document or the copy is not there, or is out of the plugin's reach."
        )
    )]
    Missing,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "It was not asked for: the system does not let Tisty through.")
    )]
    Barred,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "It was not asked for: the plugin lacks the permission for what it would do there."
        )
    )]
    Denied,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "How one file ended.")
)]
pub struct LinkedEnded {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The file, as the call named it.")
    )]
    pub path: String,
    #[cfg_attr(feature = "contract", schemars(description = "How it ended."))]
    pub answer: LinkedAnswer,
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "How the files of a question ended, taken together.")
)]
#[serde(rename_all = "kebab-case")]
pub enum LinkedOutcome {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "At least one of them was done.")
    )]
    Done,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "None was done, and the person said no to at least one.")
    )]
    Declined,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "None was done, and the person said no to none: each item tells why."
        )
    )]
    Failed,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "How the files of a question ended.")
)]
pub struct LinkedChanged {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "How they ended, taken together.")
    )]
    pub answer: LinkedOutcome,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Each file, in the order the call gave them.")
    )]
    pub items: Vec<LinkedEnded>,
}
