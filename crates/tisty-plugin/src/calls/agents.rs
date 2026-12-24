use serde::Deserialize;

use super::{Answered, Call, Few, Id, Listed, Maybe, Partly, Text};

pub mod cards;
pub mod hooks;
pub mod meters;
pub mod rows;

use cards::{AgentCopy, AgentDoc, AgentLine};
use hooks::{HookEvent, HookListed, HookLook, HookTools, HookTried};
use meters::AgentsMeters;
use rows::{
    AgentMade, AgentRow, AgentSessions, AgentWhom, AgentsImported, AgentsReaders, AgentsState,
    AgentsWaiting, SkillFolder,
};

pub const LONGEST_NAME: usize = 1_024;
pub const LONGEST_ABOUT: usize = 1_000;
pub const LONGEST_HOOK_SECONDS: u32 = 600;
pub const MOST_HOOK_AGENTS: usize = 32;
pub const MOST_LINES: usize = 2_000;
pub const MOST_ROWS: usize = 500;

#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "Which side stays.")
)]
#[serde(rename_all = "kebab-case")]
pub enum AgentKeep {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The document takes what the file says.")
    )]
    File,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The file takes what the document says.")
    )]
    Tisty,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "A copy kept of the file goes back over it.")
    )]
    Copy,
}

#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "Which hooks to list.")
)]
#[serde(rename_all = "kebab-case")]
pub enum HookKind {
    #[cfg_attr(feature = "contract", schemars(description = "The ones Tisty holds."))]
    Tisty,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The ones already in the files of the assistants.")
    )]
    Found,
}

#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "Where a hook comes from.")
)]
#[serde(rename_all = "kebab-case")]
pub enum HookSource {
    #[cfg_attr(feature = "contract", schemars(description = "It is made anew."))]
    New,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "It is brought from a file of an assistant.")
    )]
    Found,
}

#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "What to do with the entry a hook was brought from.")
)]
#[serde(rename_all = "kebab-case")]
pub enum HookEntryDo {
    #[cfg_attr(feature = "contract", schemars(description = "Takes it out."))]
    Take,
    #[cfg_attr(feature = "contract", schemars(description = "Puts it back."))]
    Return,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Leaves out for good one that is out with nothing in its place.")
    )]
    Forget,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct AgentsAddLead {}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct AgentsCheck {}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct AgentsCopyRule {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The id of the shared rule, as agents.list gives it.")
    )]
    pub id: Text<LONGEST_NAME>,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The id of the assistant, one of those copyTo tells in agents.get."
        )
    )]
    pub to: Text<LONGEST_NAME>,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct AgentsCreateHook {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Whether it is made anew or brought.")
    )]
    pub kind: HookSource,
    #[serde(default)]
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "What names the one to bring, as agents.listHooks gives it. Only with found, and then it is needed."
        )
    )]
    pub key: Maybe<Text<LONGEST_NAME>>,
    #[serde(default)]
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "Its name, as a file. Only with new, as every other but kind and key."
        )
    )]
    pub name: Maybe<Text<LONGEST_NAME>>,
    #[serde(default)]
    #[cfg_attr(feature = "contract", schemars(description = "When it runs."))]
    pub event: Maybe<HookEvent>,
    #[serde(default)]
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Which tools it runs around.")
    )]
    pub tools: Maybe<HookTools>,
    #[serde(default)]
    #[cfg_attr(feature = "contract", schemars(description = "How many seconds it may take.", range(min = 1, max = LONGEST_HOOK_SECONDS)))]
    pub timeout_seconds: Maybe<u32>,
    #[serde(default)]
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The ids of the assistants it is for.")
    )]
    pub agents: Maybe<Few<Text<LONGEST_NAME>, MOST_HOOK_AGENTS>>,
    #[serde(default)]
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Whether it is for all the person's computers.")
    )]
    pub everyone: Maybe<bool>,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct AgentsCreateRule {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The id of an assistant, or global for all of them.")
    )]
    pub to: Text<LONGEST_NAME>,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct AgentsCreateSkill {
    #[serde(default)]
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Its name: lowercase letters, digits and dashes.")
    )]
    pub name: Maybe<Text<LONGEST_NAME>>,
    #[serde(default)]
    #[cfg_attr(
        feature = "contract",
        schemars(description = "What it does, on one line.")
    )]
    pub about: Maybe<String>,
    #[serde(default)]
    #[cfg_attr(feature = "contract", schemars(description = "Whom it is for."))]
    pub to: Maybe<AgentWhom>,
    #[serde(default)]
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Whether it is for all the person's computers. Left out, it is.")
    )]
    pub everyone: Maybe<bool>,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct AgentsGet {
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The id of the document, as agents.list or agents.listHooks gives it."
        )
    )]
    pub id: Text<LONGEST_NAME>,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct AgentsGetCopy {
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The id of the document, as agents.list or agents.listHooks gives it."
        )
    )]
    pub id: Text<LONGEST_NAME>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The file, as path in AgentPlace names it.")
    )]
    pub path: Text<LONGEST_NAME>,
    #[serde(default)]
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The number of a copy kept of it, as agents.get tells it. Left out, the file as it is now."
        )
    )]
    pub copy: Maybe<u64>,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct AgentsGetDiff {
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The id of the document, as agents.list or agents.listHooks gives it."
        )
    )]
    pub id: Text<LONGEST_NAME>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The file, as path in AgentPlace names it.")
    )]
    pub path: Text<LONGEST_NAME>,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct AgentsGetHook {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The id of its document.")
    )]
    pub id: Text<LONGEST_NAME>,
    #[serde(default)]
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The id of the WSL distribution to do it in, as platform.listWsl gives it. It takes platform.wsl. Left out, this computer."
        )
    )]
    pub distro: Maybe<Text<LONGEST_NAME>>,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct AgentsGetMeters {}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct AgentsKeep {
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The id of the document, as agents.list or agents.listHooks gives it."
        )
    )]
    pub id: Text<LONGEST_NAME>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The file, as path in AgentPlace names it.")
    )]
    pub path: Text<LONGEST_NAME>,
    #[cfg_attr(feature = "contract", schemars(description = "Which side stays."))]
    pub keep: AgentKeep,
    #[serde(default)]
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The number of the copy, as agents.get tells it. Only to put one back, and then it is needed."
        )
    )]
    pub copy: Maybe<u64>,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct AgentsList {
    #[serde(default)]
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The ids of the documents to tell. Left out, all of them.")
    )]
    pub only: Maybe<Few<String, MOST_ROWS>>,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct AgentsListHooks {
    #[cfg_attr(feature = "contract", schemars(description = "Which hooks to list."))]
    pub kind: HookKind,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct AgentsGetReaders {}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct AgentsListSessions {
    #[cfg_attr(feature = "contract", schemars(description = "The id of the task."))]
    pub task: Id,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct AgentsGetWaiting {}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct AgentsMoveSkill {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The id of one document of the skill. One skill for each call.")
    )]
    pub id: Text<LONGEST_NAME>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Whom it is for from now on.")
    )]
    pub to: AgentWhom,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct AgentsOpenImport {}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct AgentsPlanSkill {
    #[cfg_attr(feature = "contract", schemars(description = "The name of the skill."))]
    pub name: Text<LONGEST_NAME>,
    #[serde(default)]
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Whom it is for now. Left out, it is a new one.")
    )]
    pub from: Maybe<AgentWhom>,
    #[cfg_attr(feature = "contract", schemars(description = "Whom it would be for."))]
    pub to: AgentWhom,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct AgentsRunHook {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The id of its document.")
    )]
    pub id: Text<LONGEST_NAME>,
    #[serde(default)]
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The id of the WSL distribution to do it in, as platform.listWsl gives it. It takes platform.wsl. Left out, this computer."
        )
    )]
    pub distro: Maybe<Text<LONGEST_NAME>>,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct AgentsSetHere {
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The id of the document, as agents.list or agents.listHooks gives it."
        )
    )]
    pub id: Text<LONGEST_NAME>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Whether it applies on this computer.")
    )]
    pub here: bool,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct AgentsSetHook {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The id of its document.")
    )]
    pub id: Text<LONGEST_NAME>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Whether it is registered.")
    )]
    pub on: bool,
    #[serde(default)]
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The id of the WSL distribution to do it in, as platform.listWsl gives it. It takes platform.wsl. Left out, this computer."
        )
    )]
    pub distro: Maybe<Text<LONGEST_NAME>>,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct AgentsSetHookEntry {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The id of the document of the hook.")
    )]
    pub id: Text<LONGEST_NAME>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The id of the assistant, as agents.getHook tells it.")
    )]
    pub agent: Text<LONGEST_NAME>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The file, as agents.getHook tells it.")
    )]
    pub path: Text<LONGEST_NAME>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "What to do with the entry.")
    )]
    pub r#do: HookEntryDo,
}

impl Call for AgentsAddLead {
    const NAME: &'static str = "agents.addLead";
    type Value = Answered;
}

impl Call for AgentsCheck {
    const NAME: &'static str = "agents.check";
    type Value = AgentsState;
}

impl Call for AgentsCopyRule {
    const NAME: &'static str = "agents.copyRule";
    type Value = AgentMade;
}

impl Call for AgentsCreateHook {
    const NAME: &'static str = "agents.createHook";
    type Value = AgentMade;
}

impl Call for AgentsCreateRule {
    const NAME: &'static str = "agents.createRule";
    type Value = AgentMade;
}

impl Call for AgentsCreateSkill {
    const NAME: &'static str = "agents.createSkill";
    type Value = AgentMade;
}

impl Call for AgentsGet {
    const NAME: &'static str = "agents.get";
    type Value = Option<AgentDoc>;
}

impl Call for AgentsGetCopy {
    const NAME: &'static str = "agents.getCopy";
    type Value = AgentCopy;
}

impl Call for AgentsGetDiff {
    const NAME: &'static str = "agents.getDiff";
    type Value = Partly<AgentLine>;
}

impl Call for AgentsGetHook {
    const NAME: &'static str = "agents.getHook";
    type Value = HookLook;
}

impl Call for AgentsGetMeters {
    const NAME: &'static str = "agents.getMeters";
    type Value = AgentsMeters;
}

impl Call for AgentsKeep {
    const NAME: &'static str = "agents.keep";
    type Value = Answered;
}

impl Call for AgentsList {
    const NAME: &'static str = "agents.list";
    type Value = Listed<AgentRow>;
}

impl Call for AgentsListHooks {
    const NAME: &'static str = "agents.listHooks";
    type Value = Listed<HookListed>;
}

impl Call for AgentsGetReaders {
    const NAME: &'static str = "agents.getReaders";
    type Value = AgentsReaders;
}

impl Call for AgentsListSessions {
    const NAME: &'static str = "agents.listSessions";
    type Value = AgentSessions;
}

impl Call for AgentsGetWaiting {
    const NAME: &'static str = "agents.getWaiting";
    type Value = AgentsWaiting;
}

impl Call for AgentsMoveSkill {
    const NAME: &'static str = "agents.moveSkill";
    type Value = Answered;
}

impl Call for AgentsOpenImport {
    const NAME: &'static str = "agents.openImport";
    type Value = AgentsImported;
}

impl Call for AgentsPlanSkill {
    const NAME: &'static str = "agents.planSkill";
    type Value = Listed<SkillFolder>;
}

impl Call for AgentsRunHook {
    const NAME: &'static str = "agents.runHook";
    type Value = HookTried;
}

impl Call for AgentsSetHere {
    const NAME: &'static str = "agents.setHere";
    type Value = Answered;
}

impl Call for AgentsSetHook {
    const NAME: &'static str = "agents.setHook";
    type Value = Answered;
}

impl Call for AgentsSetHookEntry {
    const NAME: &'static str = "agents.setHookEntry";
    type Value = Answered;
}

#[cfg(feature = "contract")]
mod told;
