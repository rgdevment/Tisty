use serde::{Deserialize, Serialize};

use crate::calls::Answer;

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "What a document of Agents carries.")
)]
#[serde(rename_all = "kebab-case")]
pub enum AgentKind {
    Rule,
    Skill,
    Memory,
    Hook,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(
        description = "A document of the AGENTS folder that carries something of an agent, read from its first lines."
    )
)]
pub struct AgentRow {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The id of the document.")
    )]
    pub id: String,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "Whether it is for all the person's computers: outside the folder of any one of them."
        )
    )]
    pub everyone: bool,
    #[cfg_attr(feature = "contract", schemars(description = "What it carries."))]
    pub kind: AgentKind,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "Whom it is for: global for all of them, shared for a skill of the folder several read, or the id of an assistant."
        )
    )]
    pub level: String,
    #[cfg_attr(feature = "contract", schemars(description = "The name its file has."))]
    pub name: String,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The name to show for it.")
    )]
    pub label: String,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The skill it is a file of, or null when it is not one.")
    )]
    pub skill: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "An assistant found on this computer.")
)]
pub struct AgentFound {
    #[cfg_attr(feature = "contract", schemars(description = "Its id."))]
    pub id: String,
    #[cfg_attr(feature = "contract", schemars(description = "Its name."))]
    pub name: String,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Whether Tisty writes its files.")
    )]
    pub on: bool,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(
        description = "Whether Agents is on in this computer, and which assistants it found."
    )
)]
#[serde(rename_all = "camelCase")]
pub struct AgentsState {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The id of the AGENTS folder, or null when there is none.")
    )]
    pub folder: Option<String>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "How many documents that folder holds.")
    )]
    pub held: u64,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Whether the person said yes to Agents on this computer.")
    )]
    pub consented: bool,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Whether Agents is on for the assistants as a whole.")
    )]
    pub all_on: bool,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "Whether the person lets AI assistants in Tisty. While it is false no hook runs, even a registered one."
        )
    )]
    pub door_open: bool,
    #[cfg_attr(feature = "contract", schemars(description = "The assistants found."))]
    pub agents: Vec<AgentFound>,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The id of this computer's own folder in there, or null until something of its own is made."
        )
    )]
    pub home: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "What could still come into the AGENTS folder.")
)]
pub struct AgentsWaiting {
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The files of the assistants that could be brought, each named as path in AgentPlace. Null until they say yes to Agents on this computer."
        )
    )]
    pub files: Option<Vec<String>>,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The ids of the folders of AGENTS whose memories have not been brought."
        )
    )]
    pub memories: Vec<String>,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "What the person said about an assistant reading the skills of all.")
)]
#[serde(rename_all = "kebab-case")]
pub enum SkillReaderSaid {
    #[cfg_attr(feature = "contract", schemars(description = "Nobody asked them yet."))]
    Unasked,
    #[cfg_attr(feature = "contract", schemars(description = "It reads them."))]
    Yes,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "They left it for later.")
    )]
    NotNow,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(
        description = "An assistant with a folder of skills of its own, which takes the skills of all only if the person says so."
    )
)]
pub struct SkillReader {
    #[cfg_attr(feature = "contract", schemars(description = "Its id."))]
    pub id: String,
    #[cfg_attr(feature = "contract", schemars(description = "Its name."))]
    pub name: String,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Its folder of skills, named as path in AgentPlace.")
    )]
    pub folder: String,
    #[cfg_attr(feature = "contract", schemars(description = "What the person said."))]
    pub said: SkillReaderSaid,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The skills it has there by the name of one of Tisty's, which Tisty does not write over."
        )
    )]
    pub clashes: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "A skill for every assistant that only some of those found here read.")
)]
pub struct SkillShort {
    #[cfg_attr(feature = "contract", schemars(description = "Its name."))]
    pub name: String,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The id of its document.")
    )]
    pub id: String,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The names of the ones that read it.")
    )]
    pub readers: Vec<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "Who reads the skills that are for all.")
)]
pub struct AgentsReaders {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The assistants the person decides on.")
    )]
    pub readers: Vec<SkillReader>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The skills that fall short.")
    )]
    pub short: Vec<SkillShort>,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "Whom a skill is for.")
)]
#[serde(rename_all = "kebab-case")]
pub enum AgentWhom {
    #[cfg_attr(feature = "contract", schemars(description = "Every assistant."))]
    Global,
    #[cfg_attr(feature = "contract", schemars(description = "Claude Code alone."))]
    Claude,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The ones that read the folder skills are shared in.")
    )]
    Shared,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "What happens to a folder of a skill.")
)]
#[serde(rename_all = "kebab-case")]
pub enum SkillChange {
    #[cfg_attr(feature = "contract", schemars(description = "It gets a new copy."))]
    Add,
    #[cfg_attr(feature = "contract", schemars(description = "The copy there stays."))]
    Keep,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "It is no longer written, and its files stay.")
    )]
    Leave,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "A folder a skill is written to.")
)]
pub struct SkillFolder {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The folder, named as path in AgentPlace.")
    )]
    pub folder: String,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The names of the assistants that read it.")
    )]
    pub readers: Vec<String>,
    #[cfg_attr(feature = "contract", schemars(description = "What happens to it."))]
    pub change: SkillChange,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "How making something of Agents ended.")
)]
pub struct AgentMade {
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "Done when the person said yes and it was made, declined when they said no, and failed when they said yes and it could not be made."
        )
    )]
    pub answer: Answer,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The id of the document it went into. Null when nothing was made, or when docs.read does not reach it."
        )
    )]
    pub id: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "How bringing in what the assistants already had ended.")
)]
pub struct AgentsImported {
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "Done when something came in, however the dialog was closed, and failed when they chose something and none of it came in."
        )
    )]
    pub answer: Answer,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "How many documents came in.")
    )]
    pub brought: u32,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(
        description = "The last session that led a task, known on this computer alone and for a week."
    )
)]
pub struct AgentLead {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "When it last wrote the state of the task.")
    )]
    pub at: String,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Whether it is still open.")
    )]
    pub open: bool,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Whether it still counts as leading.")
    )]
    pub leading: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(
        description = "An assistant that worked on a task. Two sessions of one client on one computer are told as one."
    )
)]
#[serde(rename_all = "camelCase")]
pub struct AgentClient {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Its name, or null when it said none.")
    )]
    pub name: Option<String>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "When it first wrote there.")
    )]
    pub first_at: String,
    #[cfg_attr(feature = "contract", schemars(description = "When it last did."))]
    pub last_at: String,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "How many notes it left.")
    )]
    pub notes: u64,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "How many records it filed.")
    )]
    pub records: u64,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "The assistants that worked on a task. Nothing names a session.")
)]
pub struct AgentSessions {
    #[cfg_attr(feature = "contract", schemars(description = "The assistants."))]
    pub items: Vec<AgentClient>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Where to go on when there are more, or null.")
    )]
    pub next: Option<String>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The last session that led it, or null when none is known.")
    )]
    pub lead: Option<AgentLead>,
}
