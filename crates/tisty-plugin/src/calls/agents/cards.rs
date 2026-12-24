use serde::{Deserialize, Serialize};

use super::rows::AgentKind;
use crate::calls::docs::Body;

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "How a file stands against the document it is written from.")
)]
#[serde(
    tag = "kind",
    rename_all = "kebab-case",
    rename_all_fields = "camelCase"
)]
pub enum AgentPlaceState {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The file says what its document says.")
    )]
    Synced,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Its document changed, and the file has not been written since.")
    )]
    Pending,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The line the assistant reads the shared rules through is missing."
        )
    )]
    Unled,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "A document in this file changed or left without the approval of the person, so the file stays as it was."
        )
    )]
    Held,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "An earlier Tisty wrote the file without noting which documents it came from, so it stays as it is until the person chooses."
        )
    )]
    Unproven,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The file changed outside Tisty.")
    )]
    Outside {
        #[cfg_attr(
            feature = "contract",
            schemars(description = "Whether its words can be taken into the document.")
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
        schemars(description = "The file and its document both changed.")
    )]
    Both,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The person turned the assistant off here.")
    )]
    Off,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The person has not said yes to Agents on this computer.")
    )]
    NoConsent,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The document says nothing yet, so there is no file.")
    )]
    Empty,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "It lies behind a link, and Tisty follows none.")
    )]
    Linked,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The document cannot be written as a file.")
    )]
    Broken {
        #[cfg_attr(
            feature = "contract",
            schemars(description = "The reason, in one word of Tisty.")
        )]
        why: String,
    },
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The document opens with properties the file of this assistant cannot carry."
        )
    )]
    Fronted,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Tisty cannot read the file.")
    )]
    Unreadable {
        #[cfg_attr(
            feature = "contract",
            schemars(description = "The reason, in one word of Tisty.")
        )]
        why: String,
    },
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "A copy Tisty kept of a file before it wrote over it.")
)]
pub struct AgentBackup {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Its number, as agents.getCopy and agents.keep take it.")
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
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "What the assistant already had where a skill would go.")
)]
pub struct AgentTheirs {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The file or the folder, from ~.")
    )]
    pub unit: String,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Whether the person chose to keep it.")
    )]
    pub kept: bool,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "A file a document is written to on this computer.")
)]
#[serde(rename_all = "camelCase")]
pub struct AgentPlace {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The id of the assistant.")
    )]
    pub agent: String,
    #[cfg_attr(feature = "contract", schemars(description = "Its name."))]
    pub name: String,
    #[cfg_attr(feature = "contract", schemars(description = "The file, from ~."))]
    pub path: String,
    #[cfg_attr(feature = "contract", schemars(description = "How it stands."))]
    pub state: AgentPlaceState,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "How many documents make up the file.")
    )]
    pub shared: u64,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "When the file last changed, or null when that is not known.")
    )]
    pub changed_at: Option<String>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "How many bytes it holds, or null when there is none.")
    )]
    pub bytes: Option<u64>,
    #[cfg_attr(feature = "contract", schemars(description = "The copies kept of it."))]
    pub copies: Vec<AgentBackup>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The titles of the documents that hold it back.")
    )]
    pub held_by: Vec<String>,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "Whether it waits for the person to choose which document writes it."
        )
    )]
    pub clash: bool,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "What the assistant had there of its own, or null.")
    )]
    pub theirs: Option<AgentTheirs>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The names of the assistants that read it.")
    )]
    pub readers: Vec<String>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The folder it is in, as it is shown.")
    )]
    pub folder: String,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "Whether this computer writes a document of Agents, and if not, why.")
)]
#[serde(rename_all = "kebab-case")]
pub enum AgentHere {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "This computer writes it.")
    )]
    Applied,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "It came from another computer and waits for the person.")
    )]
    Waiting,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "They approved its words, and it still waits to apply here.")
    )]
    ApprovedWaiting,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "They chose not to apply it here.")
    )]
    Declined,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "It has words they have not approved.")
    )]
    NotAgreed,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "An assistant put it there, so none reads it until the person moves it."
        )
    )]
    PlacedByAgent,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "It is a memory of another computer.")
    )]
    OtherMemory,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "It belongs to another computer.")
    )]
    OtherComputer,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "It sits in the folder of one computer, and its text names another."
        )
    )]
    Apart,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "What wrote its file here is gone or is another document, so they have to choose."
        )
    )]
    Contested,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Another document writes that file here.")
    )]
    Aside,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Agents does not carry it.")
    )]
    Away,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "A hook that is not registered as it reads now.")
    )]
    HookWaiting,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "It is a hook registered here.")
    )]
    HookRegistered,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "It is for an assistant this Tisty does not know.")
    )]
    Newer,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "Why a proposal can no longer be approved.")
)]
#[serde(rename_all = "kebab-case")]
pub enum AgentUnfit {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "It was made when the document was for another assistant.")
    )]
    Retargeted,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "It no longer fits what the document says.")
    )]
    Unfit,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "What a proposal over a hook is compared with.")
)]
#[serde(rename_all = "kebab-case")]
pub enum AgentAgainst {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The script registered here.")
    )]
    Registered,
    #[cfg_attr(feature = "contract", schemars(description = "The words approved."))]
    Approved,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(
        description = "A change of an assistant that waits for the person. What it says only Tisty shows."
    )
)]
pub struct AgentProposal {
    #[cfg_attr(feature = "contract", schemars(description = "What names its words."))]
    pub print: String,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The assistant by its name, or a plugin by its id. Null when it said none."
        )
    )]
    pub via: Option<String>,
    #[cfg_attr(feature = "contract", schemars(description = "When it was made."))]
    pub at: String,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Whether the document changed since.")
    )]
    pub stale: bool,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Why it can no longer be approved, or null.")
    )]
    pub unfit: Option<AgentUnfit>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "On a hook, what it would change. Null on any other document.")
    )]
    pub against: Option<AgentAgainst>,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "On a hook whose trigger it changes, when it ran and when it would run. Null otherwise."
        )
    )]
    pub retimed: Option<(String, String)>,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "Whose hand wrote something.")
)]
#[serde(rename_all = "kebab-case")]
pub enum AgentHand {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "It was written on this computer.")
    )]
    Here,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "It was written on another one.")
    )]
    Elsewhere,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "An assistant or a plugin wrote it.")
    )]
    Agent,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "An earlier version of it came back.")
    )]
    Earlier,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "It changed outside Tisty.")
    )]
    Outside,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "What the person approved before.")
)]
#[serde(rename_all = "kebab-case")]
pub enum AgentApproved {
    #[cfg_attr(feature = "contract", schemars(description = "Nothing of it."))]
    Never,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Other words, which Tisty keeps.")
    )]
    Kept,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Something, on another computer.")
    )]
    Elsewhere,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(
        description = "Words that wait for the person to approve them. What they say only Tisty shows."
    )
)]
pub struct AgentAgreeing {
    #[cfg_attr(feature = "contract", schemars(description = "Whose hand wrote them."))]
    pub hand: AgentHand,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "What was approved before.")
    )]
    pub approved: AgentApproved,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "Who wrote the side of the document when the file changed too.")
)]
pub struct AgentWrote {
    #[cfg_attr(feature = "contract", schemars(description = "Whose hand it was."))]
    pub hand: AgentHand,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The assistant by its name, or a plugin by its id. Null when it was neither."
        )
    )]
    pub via: Option<String>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "When, or null when that is not known.")
    )]
    pub at: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "The properties a file of an assistant opens with.")
)]
pub struct AgentFront {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "What it is for, or null.")
    )]
    pub about: Option<String>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The rest, each with its name and what it says.")
    )]
    pub fields: Vec<(String, String)>,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The lines as they are when Tisty cannot tell them apart, or null."
        )
    )]
    pub raw: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "Whose a document of Agents is.")
)]
#[serde(
    tag = "kind",
    rename_all = "kebab-case",
    rename_all_fields = "camelCase"
)]
pub enum AgentOf {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "All the person's computers.")
    )]
    Everyone,
    #[cfg_attr(feature = "contract", schemars(description = "This computer."))]
    Mine,
    #[cfg_attr(feature = "contract", schemars(description = "Another computer."))]
    Other {
        #[cfg_attr(feature = "contract", schemars(description = "Its name."))]
        name: String,
    },
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(
        description = "A document by its title and whose it is, so two of the same title still read apart."
    )
)]
pub struct AgentNamed {
    #[cfg_attr(feature = "contract", schemars(description = "Its title."))]
    pub title: String,
    #[cfg_attr(feature = "contract", schemars(description = "Whose it is."))]
    pub of: AgentOf,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(
        description = "How a document of Agents stands on this computer. It never says what a file outside Tisty says."
    )
)]
#[serde(rename_all = "camelCase")]
pub struct AgentDoc {
    #[cfg_attr(feature = "contract", schemars(description = "What it carries."))]
    pub kind: AgentKind,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "Whom it is for: global for all of them, or the id of an assistant."
        )
    )]
    pub level: String,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The name of whom it is for, or null when it is for all.")
    )]
    pub level_name: Option<String>,
    #[cfg_attr(feature = "contract", schemars(description = "The name its file has."))]
    pub name: String,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The name to show for it.")
    )]
    pub label: String,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Whether it reads as code.")
    )]
    pub code: bool,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "Whether the person turned Agents off as a whole here, so no assistant can be turned on alone."
        )
    )]
    pub folder_off: bool,
    #[cfg_attr(feature = "contract", schemars(description = "The document itself."))]
    pub called: AgentNamed,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The documents that would write the same file here.")
    )]
    pub rivals: Vec<AgentNamed>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Whether this computer writes it.")
    )]
    pub here: AgentHere,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "What names the words it was read from.")
    )]
    pub print: String,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The files it is written to.")
    )]
    pub places: Vec<AgentPlace>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "A change of an assistant that waits, or null.")
    )]
    pub proposal: Option<AgentProposal>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Words that wait for the person to approve them, or null.")
    )]
    pub agreeing: Option<AgentAgreeing>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Who wrote its side when the file changed too, or null.")
    )]
    pub wrote: Option<AgentWrote>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The properties its file opens with.")
    )]
    pub own: AgentFront,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The names of the assistants on this computer that do not get it.")
    )]
    pub missed: Vec<String>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The names of the ones the person has not decided on.")
    )]
    pub unasked: Vec<String>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The names of the ones it is for that are not on this computer.")
    )]
    pub absent: Vec<String>,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The ids of the assistants a rule can be copied to with agents.copyRule."
        )
    )]
    pub copy_to: Vec<String>,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "Whether an assistant takes the rule only copied by hand, as Tisty writes no file for it."
        )
    )]
    pub clipboard: bool,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "Which side a line is on.")
)]
#[serde(rename_all = "kebab-case")]
pub enum AgentSide {
    #[cfg_attr(feature = "contract", schemars(description = "Both say it."))]
    Same,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Only the document does.")
    )]
    Tisty,
    #[cfg_attr(feature = "contract", schemars(description = "Only the file does."))]
    File,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "A line of a file set beside its document.")
)]
pub struct AgentLine {
    #[cfg_attr(feature = "contract", schemars(description = "Which side it is on."))]
    pub side: AgentSide,
    #[cfg_attr(feature = "contract", schemars(description = "The line."))]
    pub text: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "What a file, or a copy kept of it, says.")
)]
pub struct AgentCopy {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Its text. It always comes whole.")
    )]
    pub body: Body,
}
