use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "How a call of a hook ended.")
)]
#[serde(rename_all = "kebab-case")]
pub enum MeterOutcome {
    #[cfg_attr(feature = "contract", schemars(description = "It ran to its end."))]
    Ran,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "It ended with an error.")
    )]
    Failed,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "It passed its time, and Tisty ended it.")
    )]
    TimedOut,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The assistant stopped it.")
    )]
    CutByAgent,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Its script changed since it was registered.")
    )]
    Changed,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "It is no longer registered.")
    )]
    Unregistered,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "It came from an assistant without the yes of the person.")
    )]
    NotAllowed,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Nothing there runs its kind of script.")
    )]
    NoInterpreter,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "It could not be started.")
    )]
    NotStarted,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Tisty could not read the distribution.")
    )]
    DistroUnread,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The person had assistants off.")
    )]
    TurnedOff,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "How many calls of a hook ended in each way other than running.")
)]
#[serde(rename_all = "camelCase")]
pub struct MeterCounts {
    #[cfg_attr(feature = "contract", schemars(description = "Took too long."))]
    pub timed_out: u32,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Were stopped by the assistant.")
    )]
    pub cut_by_agent: u32,
    #[cfg_attr(feature = "contract", schemars(description = "Failed."))]
    pub failed: u32,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Found the script changed since it was registered.")
    )]
    pub changed: u32,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Found nothing that runs its kind of script.")
    )]
    pub no_interpreter: u32,
    #[cfg_attr(feature = "contract", schemars(description = "Did not start."))]
    pub not_started: u32,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Found the hook unregistered.")
    )]
    pub unregistered: u32,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Could not read the distribution.")
    )]
    pub distro_unread: u32,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Came from an assistant without the yes of the person.")
    )]
    pub not_allowed: u32,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Came with assistants off.")
    )]
    pub turned_off: u32,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Went through unchecked and published something.")
    )]
    pub published: u32,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "The calls of a hook in one distribution or under one version.")
)]
#[serde(rename_all = "camelCase")]
pub struct MeterPart {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Its name, or null when that is not known.")
    )]
    pub name: Option<String>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "How many times it was called.")
    )]
    pub calls: u32,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "How many of them have a time.")
    )]
    pub timed: u32,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "How long half of them take at most, or null with none timed.")
    )]
    pub typical_ms: Option<u64>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "How long the slow ones take, or null with none timed.")
    )]
    pub slow_ms: Option<u64>,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "What part of its time limit the slow ones take, or null when that is not known."
        )
    )]
    pub slow_share: Option<f64>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "How many seconds it may take, or null when that is not known.")
    )]
    pub timeout_seconds: Option<u32>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "How many went through unchecked.")
    )]
    pub unchecked: u32,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "The calls of a hook around one tool.")
)]
#[serde(rename_all = "camelCase")]
pub struct MeterTool {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Its name, or null when that is not known.")
    )]
    pub name: Option<String>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "How many times it was called.")
    )]
    pub calls: u32,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "How many of them have a time.")
    )]
    pub timed: u32,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "How long half of them take at most, or null with none timed.")
    )]
    pub typical_ms: Option<u64>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "How long the slow ones take, or null with none timed.")
    )]
    pub slow_ms: Option<u64>,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "What part of its time limit the slow ones take, or null when that is not known."
        )
    )]
    pub slow_share: Option<f64>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "How many seconds it may take, or null when that is not known.")
    )]
    pub timeout_seconds: Option<u32>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "How many went through unchecked.")
    )]
    pub unchecked: u32,
    #[cfg_attr(feature = "contract", schemars(description = "How many ran."))]
    pub ran: u32,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "How long all of them took together.")
    )]
    pub total_ms: u64,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "How many times it stopped a call or sent a turn back.")
    )]
    pub acted: u32,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "The calls around the tools left out of the list.")
)]
#[serde(rename_all = "camelCase")]
pub struct MeterRest {
    #[cfg_attr(feature = "contract", schemars(description = "How many tools."))]
    pub tools: u32,
    #[cfg_attr(feature = "contract", schemars(description = "How many calls."))]
    pub calls: u32,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "How long all of them took together.")
    )]
    pub total_ms: u64,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "The calls of a hook in one day.")
)]
pub struct MeterDay {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The day, as 2026-12-21.")
    )]
    pub day: String,
    #[cfg_attr(feature = "contract", schemars(description = "How many."))]
    pub calls: u32,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "How many went through unchecked.")
    )]
    pub unchecked: u32,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "How many times it stopped a call or sent a turn back.")
    )]
    pub acted: u32,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "One of the slowest calls of a hook.")
)]
#[serde(rename_all = "camelCase")]
pub struct MeterSlow {
    #[cfg_attr(feature = "contract", schemars(description = "When it was."))]
    pub at: String,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The tool it ran around, or null.")
    )]
    pub tool: Option<String>,
    #[cfg_attr(feature = "contract", schemars(description = "How long it took."))]
    pub took_ms: u64,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Whether it stopped the call or sent the turn back.")
    )]
    pub acted: bool,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "What a part of the grade looks at.")
)]
#[serde(rename_all = "kebab-case")]
pub enum MeterPartKind {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Whether it runs to its end.")
    )]
    Reliable,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Whether it does something.")
    )]
    Effect,
    #[cfg_attr(feature = "contract", schemars(description = "Whether it is quick."))]
    Fast,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Whether it runs only where it is needed.")
    )]
    Fits,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "Why a part of the grade is what it is.")
)]
#[serde(rename_all = "kebab-case")]
pub enum MeterWhy {
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "Nothing is wrong: every call was checked, or it runs as it declares."
        )
    )]
    All,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Some calls went through unchecked. count and of say how many.")
    )]
    Some,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Some unchecked calls published to a remote. count says how many.")
    )]
    Published,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "It stopped calls or sent turns back. count says how many, name on what tool when all were on one, and share what part of its calls are on tools where it never acted."
        )
    )]
    On,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "It acted, but part of its calls are on tools where it never did. share says what part."
        )
    )]
    Spread,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "It ran and never changed anything. count says how many times.")
    )]
    Never,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "It has not stopped anything yet, and it is too soon to tell.")
    )]
    Early,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "At that moment Tisty sees that it runs, and not what it does.")
    )]
    Unseen,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "It is about its times, which the meter tells.")
    )]
    Said,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "There are too few calls to tell.")
    )]
    Few,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "It declares any tool and has only acted on one kind. name says which."
        )
    )]
    Narrow,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "An assistant on its list never called it. name says which.")
    )]
    Silent,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "An assistant calls it without the person's yes. name says which.")
    )]
    Unasked,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "It ended with 2 where that changes nothing. count says how many times."
        )
    )]
    Deaf,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "It stopped calls and gave no reason. count says how many.")
    )]
    Mute,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "It seems to answer with what it prints, which Tisty does not read."
        )
    )]
    Speaks,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "It looks for files next to it, and Tisty runs a copy kept in another folder."
        )
    )]
    Beside,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "What the person could do about it.")
)]
#[serde(rename_all = "kebab-case")]
pub enum MeterAdvice {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "See to an assistant that does not run it as it is registered.")
    )]
    Verify,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Have it run around fewer tools: to names which.")
    )]
    Narrow,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Make the script faster.")
    )]
    Faster,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Give it more seconds, or make the script faster.")
    )]
    Deadline,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Have it say why when it stops something.")
    )]
    Reason,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "Take the hook out, if it guards nothing they need: it never did anything."
        )
    )]
    Leave,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "A part of the grade of a hook.")
)]
pub struct MeterScorePart {
    #[cfg_attr(feature = "contract", schemars(description = "What it looks at."))]
    pub kind: MeterPartKind,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "From 1 to 5, or null when it cannot be told.")
    )]
    pub grade: Option<u8>,
    #[cfg_attr(feature = "contract", schemars(description = "Why."))]
    pub why: MeterWhy,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "What the person could do, or null.")
    )]
    pub advice: Option<MeterAdvice>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "How many calls it is about. It comes only when the reason counts them.",
            with = "u32"
        )
    )]
    pub count: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "Out of how many. It comes only with count.",
            with = "u32"
        )
    )]
    pub of: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "What part of the time limit it takes. It comes only when the reason is about that.",
            with = "f64"
        )
    )]
    pub share: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The tool or the assistant it is about. It comes only when there is one.",
            with = "String"
        )
    )]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The tools it could be narrowed to. It comes only with that advice.",
            with = "String"
        )
    )]
    pub to: Option<String>,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "What a script does that is worth a look.")
)]
#[serde(rename_all = "kebab-case")]
pub enum MeterSignalKind {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "It holds a password or a key Tisty knows.")
    )]
    Secret,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "It runs what it downloads.")
    )]
    Fetched,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "It reaches the network.")
    )]
    Network,
    #[cfg_attr(feature = "contract", schemars(description = "It reads credentials."))]
    Credentials,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Somebody else wrote it.")
    )]
    ThirdParty,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "How much it matters.")
)]
#[serde(rename_all = "kebab-case")]
pub enum MeterLevel {
    Critical,
    High,
    Medium,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "Something a script does that is worth a look.")
)]
pub struct MeterSignal {
    #[cfg_attr(feature = "contract", schemars(description = "What it does."))]
    pub kind: MeterSignalKind,
    #[cfg_attr(feature = "contract", schemars(description = "How much it matters."))]
    pub level: MeterLevel,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "What a hook still lacks before it has a grade.")
)]
#[serde(rename_all = "camelCase")]
pub struct MeterWait {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The hours it has been in use.")
    )]
    pub hours: u32,
    #[cfg_attr(feature = "contract", schemars(description = "The hours it takes."))]
    pub of_hours: u32,
    #[cfg_attr(feature = "contract", schemars(description = "The calls it has."))]
    pub calls: u32,
    #[cfg_attr(feature = "contract", schemars(description = "The calls it takes."))]
    pub of_calls: u32,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "The grade of one version of a hook.")
)]
pub struct MeterGraded {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "What names the version.")
    )]
    pub version: String,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "From 1 to 5, or null when it cannot be told.")
    )]
    pub grade: Option<u8>,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "What keeps a grade down.")
)]
#[serde(rename_all = "kebab-case")]
pub enum MeterCap {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "It holds a password or a key Tisty knows.")
    )]
    Secret,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "It runs what it downloads.")
    )]
    Fetched,
    #[cfg_attr(feature = "contract", schemars(description = "Its weakest part."))]
    Weakest,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "How good a hook is.")
)]
#[serde(rename_all = "camelCase")]
pub struct MeterScore {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "From 1 to 5, or null while it waits.")
    )]
    pub grade: Option<u8>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "What it still lacks, or null when it has a grade.")
    )]
    pub wait: Option<MeterWait>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The grade of the version before, or null.")
    )]
    pub before: Option<u8>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "What keeps the grade down, or null.")
    )]
    pub cap: Option<MeterCap>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "When the calls it looks at start, or null when it looks at all.")
    )]
    pub since_at: Option<String>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The parts of the grade.")
    )]
    pub parts: Vec<MeterScorePart>,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "What its script does that is worth a look, or null when nobody looked."
        )
    )]
    pub signals: Option<Vec<MeterSignal>>,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "Each version, the latest called first. Empty with fewer than two."
        )
    )]
    pub versions: Vec<MeterGraded>,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "What is amiss with a hook.")
)]
#[serde(rename_all = "camelCase")]
pub struct MeterWarning {
    #[cfg_attr(feature = "contract", schemars(description = "Whether it is slow."))]
    pub slow: bool,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "How many calls went through unchecked.")
    )]
    pub unchecked: u32,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "How most of those ended, or null.")
    )]
    pub most: Option<MeterOutcome>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "When the last of them was, or null.")
    )]
    pub last_at: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "How often a hook ran in the last month, and how it went.")
)]
#[serde(rename_all = "camelCase")]
pub struct HookMeter {
    #[cfg_attr(feature = "contract", schemars(description = "Its name."))]
    pub name: String,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The id of its document.")
    )]
    pub doc: Option<String>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "How many times it was called.")
    )]
    pub calls: u32,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "How many of them have a time.")
    )]
    pub timed: u32,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "How long half of them take at most, or null with none timed.")
    )]
    pub typical_ms: Option<u64>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "How long the slow ones take, or null with none timed.")
    )]
    pub slow_ms: Option<u64>,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "What part of its time limit the slow ones take, or null when that is not known."
        )
    )]
    pub slow_share: Option<f64>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "How many seconds it may take, or null when that is not known.")
    )]
    pub timeout_seconds: Option<u32>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "How many went through unchecked.")
    )]
    pub unchecked: u32,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "How the calls that did not just run ended.")
    )]
    pub counts: MeterCounts,
    #[cfg_attr(feature = "contract", schemars(description = "How many ran."))]
    pub ran: u32,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "How long all of them took together.")
    )]
    pub total_ms: u64,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "How many times it stopped a call or sent a turn back.")
    )]
    pub acted: u32,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "When the first call was.")
    )]
    pub first_at: String,
    #[cfg_attr(feature = "contract", schemars(description = "When the last one was."))]
    pub last_at: String,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Each day it was called.")
    )]
    pub days: Vec<MeterDay>,
    #[cfg_attr(feature = "contract", schemars(description = "Its slowest calls."))]
    pub slowest: Vec<MeterSlow>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Its calls around each tool.")
    )]
    pub tools: Vec<MeterTool>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The tools left out, or null.")
    )]
    pub tools_rest: Option<MeterRest>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Its calls in each WSL distribution. Empty without platform.wsl.")
    )]
    pub seats: Vec<MeterPart>,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "Its calls under each version. Empty with one, or with none known."
        )
    )]
    pub versions: Vec<MeterPart>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "What names the version the last call ran under, or null.")
    )]
    pub version: Option<String>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "What is amiss, or null.")
    )]
    pub warning: Option<MeterWarning>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "How good it is, or null when it has none.")
    )]
    pub score: Option<MeterScore>,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "How often a skill was used in the last month.")
)]
#[serde(rename_all = "camelCase")]
pub struct SkillMeter {
    #[cfg_attr(feature = "contract", schemars(description = "Its name."))]
    pub name: String,
    #[cfg_attr(feature = "contract", schemars(description = "How many times."))]
    pub uses: u32,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "How many the assistant chose it.")
    )]
    pub by_agent: u32,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "How many the person asked for it.")
    )]
    pub by_person: u32,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "When the last use was, or null.")
    )]
    pub last_at: Option<String>,
    #[cfg_attr(feature = "contract", schemars(description = "On how many days."))]
    pub used_days: u32,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The ids of the assistants whose use Tisty cannot see.")
    )]
    pub unseen_in: Vec<String>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "About how many tokens it takes in every session.")
    )]
    pub always_tokens: u32,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "About how many more when it is used.")
    )]
    pub on_use_tokens: u32,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "How often each hook and each skill ran in the last month.")
)]
#[serde(rename_all = "camelCase")]
pub struct AgentsMeters {
    #[cfg_attr(feature = "contract", schemars(description = "The hooks."))]
    pub hooks: Vec<HookMeter>,
    #[cfg_attr(feature = "contract", schemars(description = "The skills."))]
    pub skills: Vec<SkillMeter>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "False when the person turned the count of skills off.")
    )]
    pub counts_skills: bool,
}
