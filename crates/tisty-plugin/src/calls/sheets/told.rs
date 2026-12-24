use schemars::JsonSchema;
use serde::{Deserialize, Deserializer};
use serde_json::json;

use super::SheetChanged;
use crate::calls::contract::{Described, Example, Text, Who};
use crate::calls::{Call, Change, Refused};
use crate::sheets::OTHERS;

const LONGEST_HELD: usize = 500_000;
const SHORTEST: u64 = 40;
const TALLEST: u64 = 12_000;
const HEARD_WITHIN_MS: u64 = 2_000;
const LACKS: &str = "The plugin may not show this sheet.";

fn said<'de, D: Deserializer<'de>>(from: D) -> Result<Change<String>, D::Error> {
    Change::deserialize(from)
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SheetHold {
    #[serde(deserialize_with = "said")]
    #[schemars(
        description = "The whole text as the plugin would write it, or null once nothing is left.",
        length(max = LONGEST_HELD)
    )]
    pub text: Change<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SheetResize {
    #[schemars(description = "How tall the sheet is, in pixels.")]
    pub height: f64,
}

impl Call for SheetChanged {
    const NAME: &'static str = "sheet.changed";
    type Value = ();
}

impl Call for SheetHold {
    const NAME: &'static str = "sheet.hold";
    type Value = ();
}

impl Call for SheetResize {
    const NAME: &'static str = "sheet.resize";
    type Value = ();
}

impl Described for SheetChanged {
    const OR: &'static [&'static str] = &[OTHERS];
    const TEXT: Text = Text {
        summary: "Tells a sheet to look at its document again.",
        description: "It comes when any of these changes, and with the same ones when the document says something else: read it then with docs.get. The first ones come in the hello of the page, as sheet.",
        who: Who::Plugin,
        since: "1.0",
        result: "nothing",
        refusals: &[],
        limits: &[("timeoutMs", HEARD_WITHIN_MS)],
    };

    fn examples() -> Vec<Example<()>> {
        vec![Example {
            name: "A page of the diary",
            args: json!({
                "doc": "2026-10-04-diary.md",
                "title": "4 October",
                "pageOfTitle": "Diary",
                "today": "2026-10-04",
                "writable": true,
            }),
            value: (),
        }]
    }
}

impl Described for SheetHold {
    const OR: &'static [&'static str] = &[OTHERS];
    const TEXT: Text = Text {
        summary: "Says what the sheet holds and has not saved, so Tisty can save it if the page goes.",
        description: "Only a sheet that draws the document itself has it. Say it at each change, before its docs.update, and null once nothing is left. If the page goes before that write lands, Tisty makes it, under the same rules; refused, the words wait for the person.",
        who: Who::Window,
        since: "1.0",
        result: "nothing",
        refusals: &[
            (Refused::Denied, "The plugin may not show this sheet."),
            (Refused::Locked, "Nobody may write in the document now."),
            (Refused::Invalid, "The text is missing."),
            (Refused::TooBig, "The text passes the limit."),
        ],
        limits: &[("textCharacters", LONGEST_HELD as u64)],
    };

    fn examples() -> Vec<Example<()>> {
        vec![Example {
            name: "What was just typed",
            args: json!({ "text": "Rye bread, 20 minutes at 220." }),
            value: (),
        }]
    }
}

impl Described for SheetResize {
    const OR: &'static [&'static str] = &[OTHERS];
    const TEXT: Text = Text {
        summary: "Makes the sheet as tall as what it draws.",
        description: "Only a sheet laid out by days has it. Past the limits it stays at them, and one that keeps growing by itself is held where it got to. Tisty opens it at that height the next time.",
        who: Who::Window,
        since: "1.0",
        result: "nothing",
        refusals: &[
            (Refused::Denied, LACKS),
            (Refused::Invalid, "The height is not a number."),
        ],
        limits: &[("heightLeast", SHORTEST), ("heightMost", TALLEST)],
    };

    fn examples() -> Vec<Example<()>> {
        vec![Example {
            name: "A page of 640 pixels",
            args: json!({ "height": 640 }),
            value: (),
        }]
    }
}
