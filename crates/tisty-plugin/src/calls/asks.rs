use serde::{Deserialize, Serialize};

use super::docs::Body;
use super::{Answer, Call, Maybe, Text};

pub const LONGEST_NOTICE: usize = 120;
pub const LONGEST_OPENED: usize = 200;
pub const SCRIPT_AT_MOST: usize = 64 * 1024;
pub const SHORTEST_RUN_MS: u64 = 1_000;
pub const LONGEST_RUN_MS: u64 = 600_000;
pub const RUN_MS: u64 = 60_000;

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "What a notice opens when it is pressed.")
)]
#[serde(rename_all = "kebab-case")]
pub enum NoticeKind {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "A task. It needs ui.open.")
    )]
    Task,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "A document. It needs ui.open.")
    )]
    Doc,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "One of the plugin's own views. It needs ui.views.")
    )]
    View,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "Where a notice takes the person.")
)]
#[serde(deny_unknown_fields)]
pub struct NoticeOpens {
    #[cfg_attr(feature = "contract", schemars(description = "What it opens."))]
    pub kind: NoticeKind,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Its id, or that of the view in the manifest.")
    )]
    pub id: Text<LONGEST_OPENED>,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct NoticesShow {
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "What it says, up to 120 characters and shown on one line. The heading is the plugin's name, which Tisty writes.",
            length(min = 1, max = LONGEST_NOTICE)
        )
    )]
    pub text: String,
    #[serde(default)]
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "Where it takes the person when it is pressed. Left out, it brings Tisty to the front."
        )
    )]
    pub open: Maybe<NoticeOpens>,
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "Whether a notice went out.")
)]
pub struct Shown {
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "False when the person is in focus mode: say it in the plugin's own page."
        )
    )]
    pub shown: bool,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ProcessesRun {
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The name of the script. It ends in .ps1, .sh, .py or .js, and that says what runs it."
        )
    )]
    pub name: String,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The script, whole, up to 64 KB of UTF-8. The person reads all of it before they say yes."
        )
    )]
    pub script: String,
    #[serde(default)]
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "How long it may run, from 1,000 to 600,000 milliseconds. Left out, it is 60,000.",
            range(min = SHORTEST_RUN_MS, max = LONGEST_RUN_MS)
        )
    )]
    pub timeout_ms: Maybe<u64>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "How a script ended.")
)]
#[serde(rename_all = "camelCase")]
pub struct ProcessEnded {
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "Done when they said yes and it ran, however it ended; declined when they said no, which is no error."
        )
    )]
    pub answer: Answer,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The code it ended with, or null when it was cut, by its time or by the person, or did not run."
        )
    )]
    pub code: Option<i32>,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "What it wrote to its error output, up to 64 KB, or null when it did not run. Its standard output is not kept."
        )
    )]
    pub error: Option<Body>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Whether it was cut for running too long.")
    )]
    pub timed_out: bool,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "How long it ran, in milliseconds, or null when it did not.")
    )]
    pub took_ms: Option<u64>,
}

impl Call for NoticesShow {
    const NAME: &'static str = "notices.show";
    type Value = Shown;
}

impl Call for ProcessesRun {
    const NAME: &'static str = "processes.run";
    type Value = ProcessEnded;
}

#[cfg(feature = "contract")]
mod told;
