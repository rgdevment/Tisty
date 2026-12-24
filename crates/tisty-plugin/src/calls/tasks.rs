use serde::{Deserialize, Serialize};

use super::{Call, Day, Few, Id, Line, Listed, Maybe, Text, WholeDay};

pub mod cards;
pub mod journal;

pub use cards::{
    ListCard, NoteWritten, Owner, Priority, StepCard, TaskCard, TaskRead, TaskWritten,
};
pub use journal::{Author, Hand, RecordKind, RecordStage, TaskNote, TaskRecord};

pub const LONGEST_TITLE: usize = 500;
pub const LONGEST_STEP: usize = 500;
pub const LONGEST_NOTE: usize = 10_000;
pub const LONGEST_SOURCE: usize = 2_000;
pub const MOST_STEPS: usize = 50;

#[derive(Debug, Clone, Copy, Default, Deserialize, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "Which tasks to list.")
)]
#[serde(rename_all = "kebab-case")]
pub enum TaskStatus {
    #[default]
    #[cfg_attr(feature = "contract", schemars(description = "Those still to do."))]
    Open,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Those done. One that was dropped is never told.")
    )]
    Closed,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct TasksList {
    #[serde(default)]
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The id of a list, for the tasks in it alone.")
    )]
    pub list: Maybe<Id>,
    #[serde(default)]
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Which ones to list. Left out, the open ones.")
    )]
    pub status: Maybe<TaskStatus>,
    #[serde(default)]
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "With status closed, the first day they were done on, that day too."
        )
    )]
    pub from: Maybe<WholeDay>,
    #[serde(default)]
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "With status closed, the last day they were done on, that day too."
        )
    )]
    pub to: Maybe<WholeDay>,
    #[serde(default)]
    #[cfg_attr(
        feature = "contract",
        schemars(description = "What next said, for the page that follows.")
    )]
    pub after: Maybe<Id>,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct TasksGet {
    #[cfg_attr(feature = "contract", schemars(description = "The id of the task."))]
    pub id: Id,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct TasksListLists {}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct TasksCreate {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "What the task says, in one line of up to 500 characters.")
    )]
    pub title: Line<LONGEST_TITLE>,
    #[serde(default)]
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The id of the list it goes in. Left out, the task goes in no list."
        )
    )]
    pub list: Maybe<Id>,
    #[serde(default)]
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "Its first steps, in order: up to 50, each one line of up to 500 characters."
        )
    )]
    pub steps: Few<Line<LONGEST_STEP>, MOST_STEPS>,
    #[serde(default)]
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The day it is for, as 2026-12-21, or 2026-12-21T09:30 with an hour in this computer's zone."
        )
    )]
    pub day: Maybe<Day>,
    #[serde(default)]
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The day it is due by, written as day is.")
    )]
    pub deadline: Maybe<Day>,
    #[serde(default)]
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The https:// page the task comes from, up to 2000 characters, with its host in ASCII as `new URL()` writes it. A page makes one task: with one already, nothing is written and created is false. Tisty takes away only what tracks, and takes GitHub's ways to write a page as one. The rest is kept whole in the task, where the person reads it, so never send a page with a key in it or a link that works once: one where Tisty sees a password or a key is refused."
        )
    )]
    pub source: Maybe<Text<LONGEST_SOURCE>>,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct TasksAddNote {
    #[cfg_attr(feature = "contract", schemars(description = "The id of the task."))]
    pub task: Id,
    #[cfg_attr(feature = "contract", schemars(description = "What the note says."))]
    pub text: Text<LONGEST_NOTE>,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct TasksListNotes {
    #[cfg_attr(feature = "contract", schemars(description = "The id of the task."))]
    pub task: Id,
    #[serde(default)]
    #[cfg_attr(
        feature = "contract",
        schemars(description = "What next said, for the notes before those.")
    )]
    pub after: Maybe<Id>,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct TasksListRecords {
    #[cfg_attr(feature = "contract", schemars(description = "The id of the task."))]
    pub task: Id,
}

impl Call for TasksList {
    const NAME: &'static str = "tasks.list";
    type Value = Listed<TaskCard>;
}

impl Call for TasksGet {
    const NAME: &'static str = "tasks.get";
    type Value = TaskRead;
}

impl Call for TasksListLists {
    const NAME: &'static str = "tasks.listLists";
    type Value = Listed<ListCard>;
}

impl Call for TasksCreate {
    const NAME: &'static str = "tasks.create";
    type Value = TaskWritten;
}

impl Call for TasksAddNote {
    const NAME: &'static str = "tasks.addNote";
    type Value = NoteWritten;
}

impl Call for TasksListNotes {
    const NAME: &'static str = "tasks.listNotes";
    type Value = Listed<TaskNote>;
}

impl Call for TasksListRecords {
    const NAME: &'static str = "tasks.listRecords";
    type Value = Listed<TaskRecord>;
}

#[cfg(feature = "contract")]
mod told;
