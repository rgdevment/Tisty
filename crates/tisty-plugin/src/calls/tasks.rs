use serde::{Deserialize, Serialize};

use super::{Call, Day, Few, Maybe, Text};

pub const LONGEST_TITLE: usize = 500;
pub const LONGEST_STEP: usize = 500;
pub const MOST_STEPS: usize = 50;
pub const LONGEST_ID: usize = 64;

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct TasksCreate {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "What the task says, with no control characters.")
    )]
    pub title: Text<LONGEST_TITLE>,
    #[serde(default)]
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The id of the list it goes in. Left out, the task goes in no list."
        )
    )]
    pub list: Maybe<Text<LONGEST_ID>>,
    #[serde(default)]
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Its first steps, in order.")
    )]
    pub steps: Few<Text<LONGEST_STEP>, MOST_STEPS>,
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
}

#[derive(Debug, Serialize)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "The task that was written.")
)]
pub struct TaskWritten {
    #[cfg_attr(feature = "contract", schemars(description = "The id of the task."))]
    pub id: String,
}

impl Call for TasksCreate {
    const NAME: &'static str = "tasks.create";
    type Value = TaskWritten;
}

#[cfg(feature = "contract")]
mod told {
    use serde_json::json;

    use super::{TaskWritten, TasksCreate};
    use crate::calls::Refused;
    use crate::calls::contract::{Described, Example, Text, Who};

    impl Described for TasksCreate {
        const TEXT: Text = Text {
            summary: "Creates a task in a list the plugin reaches.",
            description: "Tisty writes it as this computer's agent and tells the person.",
            who: Who::Tisty,
            since: "1.0",
            result: "written",
            refusals: &[
                (
                    Refused::Denied,
                    "The plugin lacks the permission, or the list is out of its reach.",
                ),
                (
                    Refused::Invalid,
                    "The title is missing, a limit is passed, there is no such list, or no list is named by a plugin kept to one.",
                ),
                (
                    Refused::Closed,
                    "The person turned assistants off in Settings, Agents.",
                ),
                (
                    Refused::Behind,
                    "The person's computers do not run the same Tisty, and nothing is written until they do.",
                ),
            ],
            limits: &[],
        };

        fn examples() -> Vec<Example<TaskWritten>> {
            vec![Example {
                name: "A task with two steps",
                args: json!({
                    "title": "Vaccinate Rina",
                    "steps": ["Book the visit", "Bring her card"],
                    "day": "2026-12-21T09:30",
                }),
                value: TaskWritten {
                    id: "01JH2Z8Q4W3N7RV5KX0M9TCDEF".to_owned(),
                },
            }]
        }
    }
}
