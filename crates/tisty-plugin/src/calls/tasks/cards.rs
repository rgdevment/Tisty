use serde::Serialize;

use crate::calls::docs::Body;

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "How much a task asks of the person.")
)]
#[serde(rename_all = "kebab-case")]
pub enum Priority {
    #[cfg_attr(feature = "contract", schemars(description = "Do it first."))]
    Do,
    #[cfg_attr(feature = "contract", schemars(description = "Plan when to do it."))]
    Decide,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Let someone else do it.")
    )]
    Delegate,
    #[cfg_attr(feature = "contract", schemars(description = "It can wait."))]
    Minor,
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "Whose task it is.")
)]
#[serde(rename_all = "kebab-case")]
pub enum Owner {
    #[cfg_attr(feature = "contract", schemars(description = "The person's."))]
    Person,
    #[cfg_attr(feature = "contract", schemars(description = "An assistant's."))]
    Agent,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "A task, without what it holds.")
)]
#[serde(rename_all = "camelCase")]
pub struct TaskCard {
    #[cfg_attr(feature = "contract", schemars(description = "The id of the task."))]
    pub id: String,
    #[cfg_attr(feature = "contract", schemars(description = "What the task says."))]
    pub title: String,
    #[cfg_attr(feature = "contract", schemars(description = "Whether it is done."))]
    pub closed: bool,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The id of its list, or null when it is in none.")
    )]
    pub list: Option<String>,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The day it is for, or null. With an hour, it is in this computer's zone."
        )
    )]
    pub day: Option<String>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The day it is due by, or null, written as day is.")
    )]
    pub deadline: Option<String>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Its priority, or null when the person gave it none.")
    )]
    pub priority: Option<Priority>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Its tags, without their #.")
    )]
    pub tags: Vec<String>,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The id of the task it is a part of, or null. Null too when the plugin does not reach that one."
        )
    )]
    pub part_of: Option<String>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "When it was done, or null while it is open.")
    )]
    pub closed_at: Option<String>,
    #[cfg_attr(feature = "contract", schemars(description = "Whose task it is."))]
    pub owner: Owner,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "A step of a task.")
)]
#[serde(rename_all = "camelCase")]
pub struct StepCard {
    #[cfg_attr(feature = "contract", schemars(description = "The id of the step."))]
    pub id: String,
    #[cfg_attr(feature = "contract", schemars(description = "What the step says."))]
    pub text: String,
    #[cfg_attr(feature = "contract", schemars(description = "Whether it is ticked."))]
    pub done: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "A task with what it holds.")
)]
#[serde(rename_all = "camelCase")]
pub struct TaskRead {
    #[serde(flatten)]
    pub card: TaskCard,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "What was written to describe it, or null.")
    )]
    pub description: Option<String>,
    #[cfg_attr(feature = "contract", schemars(description = "Its steps, in order."))]
    pub steps: Vec<StepCard>,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "What its page says, or null when it has none. Null too when docs.read does not reach it, which a plugin kept to one folder never does."
        )
    )]
    pub page: Option<Body>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "A list of tasks.")
)]
#[serde(rename_all = "camelCase")]
pub struct ListCard {
    #[cfg_attr(feature = "contract", schemars(description = "The id of the list."))]
    pub id: String,
    #[cfg_attr(feature = "contract", schemars(description = "Its name."))]
    pub name: String,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Its color as Tisty names it, or null.")
    )]
    pub color: Option<String>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Whether the person put it away.")
    )]
    pub archived: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "The task that was written, or the one its source already had.")
)]
#[serde(rename_all = "camelCase")]
pub struct TaskWritten {
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The id of the task, or null when there is one already that the plugin does not reach, or that the person let go."
        )
    )]
    pub id: Option<String>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Whether it was written now. Always true without source.")
    )]
    pub created: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "The note that was written.")
)]
#[serde(rename_all = "camelCase")]
pub struct NoteWritten {
    #[cfg_attr(feature = "contract", schemars(description = "The id of the note."))]
    pub id: String,
}
