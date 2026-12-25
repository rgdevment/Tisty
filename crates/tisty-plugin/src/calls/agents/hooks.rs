use serde::{Deserialize, Serialize};

use crate::calls::Answer;
use crate::calls::docs::Body;

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "When a hook runs.")
)]
#[serde(rename_all = "kebab-case")]
pub enum HookEvent {
    #[cfg_attr(feature = "contract", schemars(description = "When a session starts."))]
    Start,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "When the person sends something.")
    )]
    Prompt,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Before the assistant uses a tool.")
    )]
    BeforeTool,
    #[cfg_attr(feature = "contract", schemars(description = "After it did."))]
    AfterTool,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "When it finishes its turn.")
    )]
    Stop,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(
        description = "Which tools a hook runs around. Other than any, only with the two moments around a tool."
    )
)]
#[serde(rename_all = "kebab-case")]
pub enum HookTools {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Every tool, or a moment that is around none.")
    )]
    Any,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The ones that run commands.")
    )]
    Shell,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The ones that write files.")
    )]
    Write,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The ones of an MCP server.")
    )]
    Mcp,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "Whether a hook is registered on this computer.")
)]
#[serde(rename_all = "kebab-case")]
pub enum HookState {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "What its document says runs here.")
    )]
    Registered,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "It is not registered yet.")
    )]
    Waiting,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "What was registered still runs, and its document says something newer."
        )
    )]
    Changed,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "It has words the person has not approved, so it cannot be registered."
        )
    )]
    NotAgreed,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "An assistant put it there, so it cannot be registered.")
    )]
    PlacedByAgent,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "It is of another computer.")
    )]
    Elsewhere,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Agents does not carry it.")
    )]
    Away,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "Why a hook found in a file of an assistant cannot be brought.")
)]
#[serde(rename_all = "kebab-case")]
pub enum HookUnfit {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Tisty does not write that moment for this assistant.")
    )]
    Moment,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Tisty does not write that matcher at that moment.")
    )]
    Matcher,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Its matcher covers fewer tools than the one Tisty writes.")
    )]
    Narrower,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "It runs a command, not a script file.")
    )]
    Inline,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The path of its script depends on a variable or is relative.")
    )]
    Variable,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "It passes the script arguments Tisty would not.")
    )]
    Arguments,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "Its kind of script is not one Tisty runs, or its program does not run that kind."
        )
    )]
    Extension,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Its script is not there.")
    )]
    Missing,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Its script is outside the person's own folder.")
    )]
    Outside,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Its script is too large.")
    )]
    TooBig,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Its script is not text.")
    )]
    NotText,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Its script holds a password or a key Tisty knows.")
    )]
    Secret,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The name of its file cannot be the name of a hook.")
    )]
    NameBad,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "There is a hook with that name.")
    )]
    NameTaken,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "What the person should know before bringing a hook.")
)]
#[serde(rename_all = "kebab-case")]
pub enum HookWarning {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Somebody else wrote it.")
    )]
    ThirdParty,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "It answers its assistant by what it prints.")
    )]
    Speaks,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "It looks for files beside it.")
    )]
    Beside,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "A hook, of Tisty or found in a file of an assistant.")
)]
#[serde(
    tag = "kind",
    rename_all = "kebab-case",
    rename_all_fields = "camelCase"
)]
pub enum HookListed {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "One Tisty holds, as a document of Agents.")
    )]
    Tisty {
        #[cfg_attr(
            feature = "contract",
            schemars(description = "The id of its document.")
        )]
        id: String,
        #[cfg_attr(feature = "contract", schemars(description = "Its name, as a file."))]
        name: String,
        #[cfg_attr(feature = "contract", schemars(description = "When it runs."))]
        event: HookEvent,
        #[cfg_attr(
            feature = "contract",
            schemars(description = "Which tools it runs around.")
        )]
        tools: HookTools,
        #[cfg_attr(
            feature = "contract",
            schemars(description = "How many seconds it may take.")
        )]
        timeout_seconds: u32,
        #[cfg_attr(
            feature = "contract",
            schemars(description = "The ids of the assistants it is for.")
        )]
        agents: Vec<String>,
        #[cfg_attr(
            feature = "contract",
            schemars(description = "Whether it is registered.")
        )]
        state: HookState,
        #[cfg_attr(
            feature = "contract",
            schemars(description = "Whether it is for all the person's computers.")
        )]
        everyone: bool,
    },
    #[cfg_attr(
        feature = "contract",
        schemars(description = "One already in the files of the assistants.")
    )]
    Found {
        #[cfg_attr(
            feature = "contract",
            schemars(description = "What names it, to bring it with agents.createHook.")
        )]
        key: String,
        #[cfg_attr(
            feature = "contract",
            schemars(description = "Its name, or null when it cannot be brought.")
        )]
        name: Option<String>,
        #[cfg_attr(
            feature = "contract",
            schemars(
                description = "The command it runs, as the person wrote it but with their folder as {home}. Null when Tisty knows a secret in it."
            )
        )]
        command: Option<String>,
        #[cfg_attr(
            feature = "contract",
            schemars(description = "The ids of the assistants that run it.")
        )]
        agents: Vec<String>,
        #[cfg_attr(
            feature = "contract",
            schemars(description = "When it runs, or null when Tisty has no such moment.")
        )]
        event: Option<HookEvent>,
        #[cfg_attr(
            feature = "contract",
            schemars(description = "Which tools it runs around, or null when Tisty cannot tell.")
        )]
        tools: Option<HookTools>,
        #[cfg_attr(
            feature = "contract",
            schemars(description = "How many seconds it may take.")
        )]
        timeout_seconds: u32,
        #[cfg_attr(
            feature = "contract",
            schemars(description = "Why it cannot be brought, or null when it can.")
        )]
        unfit: Option<HookUnfit>,
        #[cfg_attr(
            feature = "contract",
            schemars(
                description = "The words that pick its tools, or null when there are none or Tisty knows a secret in them."
            )
        )]
        matcher: Option<String>,
        #[cfg_attr(
            feature = "contract",
            schemars(description = "What the matcher could be changed to.")
        )]
        fits: Vec<String>,
        #[cfg_attr(
            feature = "contract",
            schemars(description = "What the person should know first.")
        )]
        warns: Vec<HookWarning>,
    },
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "How a hook stands in the file of one assistant.")
)]
#[serde(rename_all = "kebab-case")]
pub enum HookPlaceState {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "It is registered in it.")
    )]
    There,
    #[cfg_attr(feature = "contract", schemars(description = "It is not in it."))]
    Missing,
    #[cfg_attr(feature = "contract", schemars(description = "It runs another Tisty."))]
    Astray,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The person wrote it their own way, and Tisty leaves it as it is.")
    )]
    Apart,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "Tisty leaves it out, because it would override what the person has there. HookPlace.wouldOverride says what."
        )
    )]
    WouldOverride,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Tisty could not read the file.")
    )]
    Unread,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The file is written in a way Tisty would spoil.")
    )]
    Puzzling,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The file lies behind a link, and Tisty follows none.")
    )]
    Linked,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The assistant has no such moment.")
    )]
    NoMoment,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The assistant is not on this computer.")
    )]
    NotInstalled,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "What a hook of Tisty would override in an assistant.")
)]
#[serde(rename_all = "kebab-case")]
pub enum HookOverrideWhy {
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The person has hooks for the same moment in the assistant's settings, which it stops reading once its file of hooks has that moment."
        )
    )]
    Settings,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The assistant still reads the person's hooks from its old file, and would stop once the new one exists."
        )
    )]
    Legacy,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The person left that moment as an empty list.")
    )]
    Emptied,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "What a hook of Tisty would override in an assistant.")
)]
pub struct HookOverride {
    #[cfg_attr(feature = "contract", schemars(description = "What it is."))]
    pub why: HookOverrideWhy,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The moment as the assistant names it, as PreToolUse, or null when it is the whole file."
        )
    )]
    pub event: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "How a hook stands in the file of one assistant.")
)]
#[serde(rename_all = "camelCase")]
pub struct HookPlace {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The id of the assistant.")
    )]
    pub agent: String,
    #[cfg_attr(feature = "contract", schemars(description = "Its name."))]
    pub name: String,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The file, named as path in AgentPlace, or null when it has none here."
        )
    )]
    pub path: Option<String>,
    #[cfg_attr(feature = "contract", schemars(description = "How it stands."))]
    pub state: HookPlaceState,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "What it would override when state is would-override, or null.")
    )]
    pub would_override: Option<HookOverride>,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The command Tisty looked for when the assistant is not installed, or null otherwise."
        )
    )]
    pub sought: Option<String>,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "Whether the assistant runs it only once the person approves it there too."
        )
    )]
    pub trusted_by_hand: bool,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "Whether a hook is registered in a WSL distribution.")
)]
#[serde(rename_all = "kebab-case")]
pub enum HookDistroState {
    Registered,
    Changed,
    Waiting,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "A WSL distribution a hook can run in.")
)]
pub struct HookDistro {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Its id, as platform.listWsl gives it.")
    )]
    pub id: String,
    #[cfg_attr(feature = "contract", schemars(description = "Its name."))]
    pub name: String,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Whether it is registered there.")
    )]
    pub state: HookDistroState,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Whether the copy that runs is still there.")
    )]
    pub kept: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "The proposal the words of a hook came from.")
)]
pub struct HookCame {
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The assistant by its name, or a plugin by its id. Null when it said none."
        )
    )]
    pub via: Option<String>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "When the person approved it.")
    )]
    pub at: String,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(
        description = "How an entry a hook was brought from stands. Only one on offer can be taken out."
    )
)]
#[serde(rename_all = "kebab-case")]
pub enum HookEntryState {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The hook is not registered yet.")
    )]
    Waiting,
    #[cfg_attr(feature = "contract", schemars(description = "It can be taken out."))]
    Offer,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "It is out, and Tisty's runs in its place.")
    )]
    Taken,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "It is out, with nothing of Tisty's running in its place.")
    )]
    LeftOut,
    #[cfg_attr(feature = "contract", schemars(description = "It changed since."))]
    Changed,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The file has it more than once.")
    )]
    Twice,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "It runs at another moment, or for other tools, than the hook.")
    )]
    OtherMoment,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Its script changed since.")
    )]
    ScriptChanged,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "It answers its assistant by what it prints.")
    )]
    Speaks,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "It looks for files beside it.")
    )]
    Beside,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The file lies behind a link.")
    )]
    Link,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "An entry of an assistant's own file that a hook was brought from.")
)]
pub struct HookEntry {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The id of the assistant.")
    )]
    pub agent: String,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The file, named as path in AgentPlace.")
    )]
    pub path: String,
    #[cfg_attr(feature = "contract", schemars(description = "How it stands."))]
    pub state: HookEntryState,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "A hook of Tisty, whole.")
)]
#[serde(rename_all = "camelCase")]
pub struct HookLook {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The id of its document.")
    )]
    pub id: String,
    #[cfg_attr(feature = "contract", schemars(description = "Its name, as a file."))]
    pub name: String,
    #[cfg_attr(feature = "contract", schemars(description = "When it runs."))]
    pub event: HookEvent,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Which tools it runs around.")
    )]
    pub tools: HookTools,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "How many seconds it may take.")
    )]
    pub timeout_seconds: u32,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The ids of the assistants it is for.")
    )]
    pub agents: Vec<String>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "What it runs, or null when Tisty knows a secret in it.")
    )]
    pub script: Option<String>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Whether it is registered.")
    )]
    pub state: HookState,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "Whether the person lets AI assistants in Tisty. While it is false no hook runs, even a registered one: each lets its call through."
        )
    )]
    pub door_open: bool,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Whether the copy that runs is still in Tisty's folder.")
    )]
    pub kept: bool,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "What names what its document says now, as the version of a meter names what ran. Null when there is none."
        )
    )]
    pub version: Option<String>,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The kind of script nothing on this computer runs, as py, or null."
        )
    )]
    pub needs: Option<String>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The proposal its words came from, or null.")
    )]
    pub came: Option<HookCame>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "How it stands in each assistant.")
    )]
    pub places: Vec<HookPlace>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The WSL distributions. Empty without platform.wsl.")
    )]
    pub distros: Vec<HookDistro>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The entries it was brought from.")
    )]
    pub originals: Vec<HookEntry>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "How a try of a hook ended.")
)]
#[serde(rename_all = "camelCase")]
pub struct HookTried {
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "Declined when the person said no, and then the rest is null or false."
        )
    )]
    pub answer: Answer,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "What it ended with, or null when it did not end by itself.")
    )]
    pub code: Option<i32>,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "What it wrote as an error. Empty when Tisty knows a secret in it, and null when it did not run."
        )
    )]
    pub error: Option<Body>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Whether it was stopped for taking too long.")
    )]
    pub timed_out: bool,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "How long it took, or null when it did not run.")
    )]
    pub took_ms: Option<u64>,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The kind of script nothing there runs, as py, and then it did not run. Null otherwise."
        )
    )]
    pub needs: Option<String>,
}
