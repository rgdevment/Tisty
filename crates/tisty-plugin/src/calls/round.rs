use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::json;

use super::contract::{Described, Example, Text, Who};
use super::{Call, ROUNDS_A_DAY, ROUNDS_APART_MS, Refused};

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SyncRun {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[schemars(description = "How a round of sync ended.")]
#[serde(rename_all = "kebab-case")]
pub enum Carried {
    #[schemars(description = "What another computer wrote arrived.")]
    Came,
    #[schemars(description = "What this one wrote went out.")]
    Sent,
    #[schemars(description = "Both.")]
    Both,
    #[schemars(description = "There was nothing to carry.")]
    Same,
    #[schemars(description = "A round was under way already, so this one did not set out.")]
    Busy,
    #[schemars(description = "This computer syncs through nothing.")]
    Off,
    #[schemars(
        description = "Tisty does not sync right now: it is paused or offline, a choice or a limit waits, or the round could not finish."
    )]
    Held,
}

#[derive(Debug, Serialize, JsonSchema)]
#[schemars(description = "What came of a round of sync.")]
pub struct RoundRun {
    #[schemars(description = "How it ended, never what moved.")]
    pub carried: Carried,
}

impl Call for SyncRun {
    const NAME: &'static str = "sync.run";
    type Value = RoundRun;
}

impl Described for SyncRun {
    const TEXT: Text = Text {
        summary: "Sets out a round of sync, both ways, as one of Tisty's own.",
        description: "Only while a command of the plugin runs or its view is in front, and only when Tisty itself would sync. One held back or with nothing to sync through does not count for the day.",
        who: Who::Window,
        since: "1.0",
        result: "round",
        refusals: &[
            (
                Refused::Denied,
                "The plugin lacks the permission, or asked with no command running and no view in front.",
            ),
            (Refused::Invalid, "It takes no arguments."),
            (Refused::Busy, "It asked less than a minute ago."),
            (Refused::Full, "It asked for all the rounds of the day."),
        ],
        limits: &[
            ("callsADay", ROUNDS_A_DAY as u64),
            ("apartMs", ROUNDS_APART_MS),
        ],
    };

    fn examples() -> Vec<Example<RoundRun>> {
        vec![
            Example {
                name: "Something came from the phone",
                args: json!({}),
                value: RoundRun {
                    carried: Carried::Came,
                },
            },
            Example {
                name: "The person paused the sync",
                args: json!({}),
                value: RoundRun {
                    carried: Carried::Held,
                },
            },
        ]
    }
}
