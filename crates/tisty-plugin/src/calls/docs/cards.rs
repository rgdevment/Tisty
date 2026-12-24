use serde::{Deserialize, Serialize};

#[cfg(feature = "contract")]
use super::LONGEST_BODY;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "A document, without its words.")
)]
pub struct DocCard {
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The id of the document, the same the links and the other calls name it by."
        )
    )]
    pub id: String,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Its title, or null when it has none.")
    )]
    pub title: Option<String>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The id of the folder it is in, or null when it is loose.")
    )]
    pub folder: Option<String>,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The id of the document it is a page of, or null: it is none's, or the plugin may not read that one."
        )
    )]
    pub page_of: Option<String>,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "One of doc, diary and ideas, or the plugin's own type as it declared it. Another plugin's reads doc."
        )
    )]
    pub kind: String,
    #[cfg_attr(feature = "contract", schemars(description = "Its tags."))]
    pub tags: Vec<String>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The language it is written in, or null when it says none.")
    )]
    pub language: Option<String>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "When it was made, or null when that is not known.")
    )]
    pub created_at: Option<String>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "When it was last written, or null when that is not known.")
    )]
    pub changed_at: Option<String>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Whether it is locked, by itself or by what holds it.")
    )]
    pub locked: bool,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Whether it is archived, by itself or by what holds it.")
    )]
    pub archived: bool,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "Whether an assistant left a mark on it that waits for the person."
        )
    )]
    pub flagged: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "Words that may be cut.")
)]
pub struct Body {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The words, up to 200,000 characters.", length(max = LONGEST_BODY))
    )]
    pub text: String,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Whether there was more than fits.")
    )]
    pub cut: bool,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "Why an assistant left a mark, waiting for the person.")
)]
pub struct IdeaMark {
    #[cfg_attr(feature = "contract", schemars(description = "When it was left."))]
    pub at: String,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "What the assistant said.")
    )]
    pub said: String,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The name of the assistant that left it, as the person reads it, or null."
        )
    )]
    pub via: Option<String>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Why it should go, or null when the assistant did not say.")
    )]
    pub reason: Option<IdeaReason>,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "What holds it now, for one that is duplicate, moved or superseded, or null."
        )
    )]
    pub instead: Option<IdeaInstead>,
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "Why an idea should go.")
)]
pub enum IdeaReason {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "It says the same as another.")
    )]
    Duplicate,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "It is somewhere else now.")
    )]
    Moved,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Another took its place.")
    )]
    Superseded,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "What it says is not so.")
    )]
    Wrong,
    #[cfg_attr(feature = "contract", schemars(description = "Its time has passed."))]
    Obsolete,
    #[cfg_attr(feature = "contract", schemars(description = "It was only a jotting."))]
    Scratch,
}

impl IdeaReason {
    /// None for a word a later Tisty wrote in the log.
    pub fn named(said: &str) -> Option<Self> {
        match said {
            "duplicate_of" => Some(Self::Duplicate),
            "moved" => Some(Self::Moved),
            "superseded" => Some(Self::Superseded),
            "wrong" => Some(Self::Wrong),
            "obsolete" => Some(Self::Obsolete),
            "scratch" => Some(Self::Scratch),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "What holds now what an idea said.")
)]
pub struct IdeaInstead {
    #[cfg_attr(feature = "contract", schemars(description = "What it is."))]
    pub kind: InsteadKind,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "Its id, as tasks.get or docs.get takes it. It may be gone, or out of reach."
        )
    )]
    pub id: String,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The heading of the idea in that document, or null for all of it.")
    )]
    pub heading: Option<String>,
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "What a mark points to.")
)]
pub enum InsteadKind {
    #[cfg_attr(feature = "contract", schemars(description = "A task."))]
    Task,
    #[cfg_attr(feature = "contract", schemars(description = "A document."))]
    Doc,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "An idea with a mark on it.")
)]
pub struct MarkedIdea {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The heading of the idea.")
    )]
    pub heading: String,
    #[cfg_attr(feature = "contract", schemars(description = "What the idea says."))]
    pub text: String,
    #[cfg_attr(feature = "contract", schemars(description = "The mark on it."))]
    pub mark: IdeaMark,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "A document with its words.")
)]
pub struct DocRead {
    #[serde(flatten)]
    pub card: DocCard,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "What the document says, in Markdown.")
    )]
    pub body: Body,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "What to send as after for the words that follow, or null when there are no more."
        )
    )]
    pub next: Option<String>,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "Names these exact words, for docs.update to change them only while they stand. Null when they are not the whole document."
        )
    )]
    pub print: Option<String>,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The ideas on it an assistant left a mark on, waiting for the person."
        )
    )]
    pub ideas_flagged: Vec<MarkedIdea>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "A folder of documents.")
)]
pub struct FolderCard {
    #[cfg_attr(feature = "contract", schemars(description = "The id of the folder."))]
    pub id: String,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Its name, as the person sees it.")
    )]
    pub name: String,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The id of the folder it is in, or null: it is in none, or in one out of reach."
        )
    )]
    pub parent: Option<String>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The name of its icon, or null.")
    )]
    pub icon: Option<String>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The name of its colour, or null.")
    )]
    pub color: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "A document that was written.")
)]
pub struct DocWritten {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The id of the document.")
    )]
    pub id: String,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Names what it says now, to send to docs.update.")
    )]
    pub print: String,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "What an entry becomes when it is moved.")
)]
#[serde(rename_all = "kebab-case")]
pub enum EntryGoes {
    #[cfg_attr(feature = "contract", schemars(description = "A task."))]
    Task,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "A note at the end of another document.")
    )]
    Doc,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "A note under today in the diary.")
    )]
    Diary,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "Where an entry went.")
)]
pub struct EntryMoved {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The id of the task or of the document that has it now.")
    )]
    pub id: String,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "Whether it was taken off where it was. When false, that document changed or was being written meanwhile, and the entry is in both: do not move it again."
        )
    )]
    pub removed: bool,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The title of the task it became, once Tisty read the days and tags in its words, or null when it went elsewhere."
        )
    )]
    pub title: Option<String>,
}
