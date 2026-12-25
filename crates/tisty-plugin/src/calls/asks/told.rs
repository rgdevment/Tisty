use serde_json::json;

use super::*;
use crate::calls::Refused;
use crate::calls::contract::{Described, Example, Text as Words, Who};

const SCRIPT: &str = "npm run build\n";

impl Described for NoticesShow {
    const MAY: &'static [&'static str] = &["ui.open", "ui.views"];
    const TEXT: Words = Words {
        summary: "Shows a notice of the system under the plugin's own name.",
        description: "None goes out while the person writes in focus mode. A newer one of the plugin takes the place of the last.",
        who: Who::Window,
        since: "1.0",
        result: "shown",
        refusals: &[
            (
                Refused::Denied,
                "The plugin lacks the permission, or the one that opens what it names; or notices are off in Tisty or in the system, which data.lacks tells.",
            ),
            (
                Refused::Invalid,
                "The text is missing or too long, or what it opens is not one of the three.",
            ),
            (
                Refused::Busy,
                "The plugin showed another less than 30 seconds ago.",
            ),
            (Refused::Full, "The plugin showed 30 today."),
        ],
        limits: &[("apartMs", 30_000), ("callsADay", 30)],
    };

    fn examples() -> Vec<Example<<Self as Call>::Value>> {
        vec![Example {
            name: "One that opens a view",
            args: json!({ "text": "Your bus leaves in 10 minutes", "open": { "kind": "view", "id": "stops" } }),
            value: Shown { shown: true },
        }]
    }
}

impl Described for ProcessesRun {
    const ASKS_THE_PERSON: bool = true;
    const TEXT: Words = Words {
        summary: "Asks the person to run a script once on this computer.",
        description: "They read it whole every time, and a yes is never remembered. It reads no input and runs in an empty folder of its own. When it ends, or the plugin or Tisty does, Tisty ends what it started too, but for what steps out on purpose.",
        who: Who::Window,
        since: "1.0",
        result: "ended",
        refusals: &[
            (
                Refused::Denied,
                "The plugin lacks the permission, or asked without a click of the person or a command they ran.",
            ),
            (
                Refused::Invalid,
                "The name is not one a script can have, the script is empty, or the time is out of its limits.",
            ),
            (
                Refused::Missing,
                "This computer has nothing that runs that kind of script. It is told before anyone is asked.",
            ),
            (Refused::TooBig, "The script passes 64 KB."),
            (
                Refused::Unfit,
                "The script holds a password or a key Tisty knows, or ends a line in a way the person would not see.",
            ),
        ],
        limits: &[
            ("scriptBytes", SCRIPT_AT_MOST as u64),
            ("runMs", LONGEST_RUN_MS),
        ],
    };

    fn examples() -> Vec<Example<<Self as Call>::Value>> {
        vec![
            Example {
                name: "One that went well",
                args: json!({ "name": "build.sh", "script": SCRIPT, "timeoutMs": 120_000 }),
                value: ProcessEnded {
                    answer: Answer::Done,
                    code: Some(0),
                    error: Some(Body {
                        text: String::new(),
                        cut: false,
                    }),
                    timed_out: false,
                    took_ms: Some(8_412),
                },
            },
            Example {
                name: "The person said no",
                args: json!({ "name": "build.sh", "script": SCRIPT }),
                value: ProcessEnded {
                    answer: Answer::Declined,
                    code: None,
                    error: None,
                    timed_out: false,
                    took_ms: None,
                },
            },
        ]
    }
}
