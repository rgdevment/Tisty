use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::json;

use super::contract::{Described, Example, Text, Who};
use super::{Call, Change, Maybe, Refused};

const LONGEST_SOURCE: usize = 200_000;
const LONGEST_DRAWING: usize = 900_000;
const SHORTEST: u64 = 40;
const TALLEST: u64 = 12_000;
const MOST_LETTERS: u64 = 2_000;
const MOST_ABOVE: u64 = 200;
const DRAWN_WITHIN_MS: u64 = 8_000;
const HEARD_WITHIN_MS: u64 = 5_000;

const LACKS: (Refused, &str) = (Refused::Denied, "The plugin lacks the permission.");
const SOURCE: &str = "flowchart LR\n  A --> B\n";

fn said<'de, D: Deserializer<'de>>(from: D) -> Result<Change<String>, D::Error> {
    Change::deserialize(from)
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BlockGet {}

#[derive(Debug, Clone, Serialize, PartialEq, Eq, JsonSchema)]
#[schemars(description = "A block, as its document says it.")]
pub struct BlockSaid {
    #[schemars(description = "The language its fence is written in.")]
    pub language: String,
    #[schemars(description = "What the fence says.")]
    pub source: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(
        description = "Only on a page of a document: whether the block has a window of its own that can be opened from here."
    )]
    pub opens: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(
        description = "Only in the block's own window: whether the plugin writes nothing here by itself, as in a page of an agent's document. Then block.update is refused, and block.propose shows the change to the person."
    )]
    pub asks: Option<bool>,
}

impl Call for BlockGet {
    const NAME: &'static str = "block.get";
    type Value = BlockSaid;
}

impl Described for BlockGet {
    const TEXT: Text = Text {
        summary: "Gives the block this page draws, or this window works on.",
        description: "In its window it says the words the window last knew: those it opened with, those written from it, or those block.update was refused over as changed. A change made in the document meanwhile is learnt from that refusal. The next block.update goes over the words it gives.",
        who: Who::Window,
        since: "1.0",
        result: "block",
        refusals: &[LACKS],
        limits: &[],
    };

    fn examples() -> Vec<Example<BlockSaid>> {
        vec![Example {
            name: "On a page being written",
            args: json!({}),
            value: BlockSaid {
                language: "mermaid".to_owned(),
                source: SOURCE.to_owned(),
                opens: Some(true),
                asks: None,
            },
        }]
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BlockResize {
    #[schemars(description = "How tall the block is, in pixels.")]
    pub height: f64,
}

impl Call for BlockResize {
    const NAME: &'static str = "block.resize";
    type Value = ();
}

impl Described for BlockResize {
    const TEXT: Text = Text {
        summary: "Makes the block as tall as what it draws.",
        description: "Past the limits it stays at them, and a block that keeps growing by itself is held where it got to.",
        who: Who::Window,
        since: "1.0",
        result: "nothing",
        refusals: &[LACKS, (Refused::Invalid, "The height is not a number.")],
        limits: &[("heightLeast", SHORTEST), ("heightMost", TALLEST)],
    };

    fn examples() -> Vec<Example<()>> {
        vec![Example {
            name: "A drawing of 320 pixels",
            args: json!({ "height": 320 }),
            value: (),
        }]
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BlockOpen {
    #[serde(default)]
    #[schemars(
        description = "How many times the person pressed the block, when Tisty is to do what it does with its own drawings: one looks at it large, or opens its words in place while the document is written; two open its window. Without it, the window opens.",
        range(min = 1, max = 2)
    )]
    pub clicks: Maybe<u8>,
}

impl Call for BlockOpen {
    const NAME: &'static str = "block.open";
    type Value = ();
}

impl Described for BlockOpen {
    const TEXT: Text = Text {
        summary: "Opens the block: its window, or what a press on it opens.",
        description: "Once for a click or a key in the block's own frame, within a second. Do not send it for a press on a control of the block's own.",
        who: Who::Window,
        since: "1.0",
        result: "nothing",
        refusals: &[
            (
                Refused::Denied,
                "The plugin lacks the permission, or no click or key in its frame is left to spend.",
            ),
            (Refused::Invalid, "The clicks are neither one nor two."),
            (Refused::Stopped, "The block is no longer on the page."),
            (
                Refused::Missing,
                "It was asked with no clicks, and there is no window to open from here.",
            ),
        ],
        limits: &[],
    };

    fn examples() -> Vec<Example<()>> {
        vec![
            Example {
                name: "Its window",
                args: json!({}),
                value: (),
            },
            Example {
                name: "What a double press opens",
                args: json!({ "clicks": 2 }),
                value: (),
            },
        ]
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BlockSetDrawing {
    #[serde(deserialize_with = "said")]
    #[schemars(
        description = "How the block looks now, as an SVG with its size, or null for nothing to look at."
    )]
    pub svg: Change<String>,
}

impl Call for BlockSetDrawing {
    const NAME: &'static str = "block.setDrawing";
    type Value = ();
}

impl Described for BlockSetDrawing {
    const TEXT: Text = Text {
        summary: "Lends Tisty the drawing, so the person can look at it large among the page's pictures.",
        description: "Tisty keeps the last one, and only as an image. From then on a press on the block while the document is written opens its words in place.",
        who: Who::Window,
        since: "1.0",
        result: "nothing",
        refusals: &[
            LACKS,
            (
                Refused::Invalid,
                "It is not one SVG that says its size, or it is too heavy to draw. The last one is let go.",
            ),
        ],
        limits: &[("svgCharacters", LONGEST_DRAWING as u64)],
    };

    fn examples() -> Vec<Example<()>> {
        vec![
            Example {
                name: "A drawing",
                args: json!({ "svg": "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 320 80\"/>" }),
                value: (),
            },
            Example {
                name: "Nothing to look at",
                args: json!({ "svg": null }),
                value: (),
            },
        ]
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BlockHold {
    #[serde(deserialize_with = "said")]
    #[schemars(
        description = "What the window holds and has not saved, or null once nothing is left.",
        length(max = LONGEST_SOURCE)
    )]
    pub source: Change<String>,
}

impl Call for BlockHold {
    const NAME: &'static str = "block.hold";
    type Value = ();
}

impl Described for BlockHold {
    const TEXT: Text = Text {
        summary: "Says the block's window holds words not saved, so Tisty asks before it closes.",
        description: "Tisty asks before the window closes and before it quits. A page that stops holds nothing any more.",
        who: Who::Window,
        since: "1.0",
        result: "nothing",
        refusals: &[
            LACKS,
            (Refused::Invalid, "It is neither a text that fits nor null."),
        ],
        limits: &[("sourceCharacters", LONGEST_SOURCE as u64)],
    };

    fn examples() -> Vec<Example<()>> {
        vec![Example {
            name: "Nothing left",
            args: json!({ "source": null }),
            value: (),
        }]
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BlockPropose {
    #[schemars(
        description = "What the fence would say.",
        length(max = LONGEST_SOURCE)
    )]
    pub source: String,
}

impl Call for BlockPropose {
    const NAME: &'static str = "block.propose";
    type Value = ();
}

impl Described for BlockPropose {
    const TEXT: Text = Text {
        summary: "Shows the person a change to the block, which Tisty writes once they accept.",
        description: "The answer only says it was heard. What the person decided comes later, as block.decided.",
        who: Who::Window,
        since: "1.0",
        result: "nothing",
        refusals: &[
            LACKS,
            (Refused::Invalid, "It is not a text that fits."),
            (
                Refused::Busy,
                "Another change waits for the person, or is being written.",
            ),
        ],
        limits: &[("sourceCharacters", LONGEST_SOURCE as u64)],
    };

    fn examples() -> Vec<Example<()>> {
        vec![Example {
            name: "Another step",
            args: json!({ "source": "flowchart LR\n  A --> B --> C\n" }),
            value: (),
        }]
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BlockUpdate {
    #[schemars(
        description = "What the fence says from now on.",
        length(max = LONGEST_SOURCE)
    )]
    pub source: String,
}

impl Call for BlockUpdate {
    const NAME: &'static str = "block.update";
    type Value = ();
}

impl Described for BlockUpdate {
    const TEXT: Text = Text {
        summary: "Writes the block in its document, over the words the plugin last knew it by.",
        description: "Those are the ones block.get gave last, or the last ones written from this window. To write over what changed meanwhile, ask block.get first.",
        who: Who::Window,
        since: "1.0",
        result: "nothing",
        refusals: &[
            (Refused::Denied, "The plugin lacks the permission."),
            (Refused::Unfit, "This block takes only a proposal."),
            (Refused::Invalid, "It is not a text that fits."),
            (
                Refused::Busy,
                "Another change waits for the person, or is being written.",
            ),
            (
                Refused::Changed,
                "The block says something else now, and nothing was written.",
            ),
            (
                Refused::Failed,
                "Tisty could not write it, as when its document was locked or let go. The person reads why in the window.",
            ),
        ],
        limits: &[("sourceCharacters", LONGEST_SOURCE as u64)],
    };

    fn examples() -> Vec<Example<()>> {
        vec![Example {
            name: "Another step",
            args: json!({ "source": "flowchart LR\n  A --> B --> C\n" }),
            value: (),
        }]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[schemars(description = "How a proposal of a block ended.")]
#[serde(rename_all = "kebab-case")]
pub enum BlockAnswer {
    #[schemars(description = "The person said yes and it was written.")]
    Done,
    #[schemars(description = "The person said no.")]
    Declined,
    #[schemars(
        description = "The person said yes and it could not be written. Tisty told them why."
    )]
    Failed,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BlockDecided {
    #[schemars(description = "How it ended.")]
    pub answer: BlockAnswer,
    #[schemars(description = "What the fence says from now on.")]
    pub source: String,
}

impl Call for BlockDecided {
    const NAME: &'static str = "block.decided";
    type Value = ();
}

impl Described for BlockDecided {
    const TEXT: Text = Text {
        summary: "Tells the block's window what the person decided on its proposal.",
        description: "",
        who: Who::Plugin,
        since: "1.0",
        result: "nothing",
        refusals: &[],
        limits: &[],
    };

    fn examples() -> Vec<Example<()>> {
        vec![Example {
            name: "Accepted",
            args: json!({ "answer": "done", "source": SOURCE }),
            value: (),
        }]
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BlockChanged {
    #[schemars(description = "What the block would say, not saved yet.")]
    pub source: String,
}

impl Call for BlockChanged {
    const NAME: &'static str = "block.changed";
    type Value = ();
}

impl Described for BlockChanged {
    const TEXT: Text = Text {
        summary: "Tells the block's page what the person is writing in it, so it draws along.",
        description: "It comes while the words are written in place, and once more with the saved ones when they are left as they were.",
        who: Who::Plugin,
        since: "1.0",
        result: "nothing",
        refusals: &[],
        limits: &[("timeoutMs", HEARD_WITHIN_MS)],
    };

    fn examples() -> Vec<Example<()>> {
        vec![Example {
            name: "A step being written",
            args: json!({ "source": SOURCE }),
            value: (),
        }]
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BlockDraw {
    #[schemars(description = "The language its fence is written in.")]
    pub language: String,
    #[schemars(description = "What the fence says.")]
    pub source: String,
    #[schemars(description = "The room it has across, in pixels.")]
    pub width: u32,
    #[schemars(description = "Whether it is drawn for a dark page.")]
    pub dark: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq, JsonSchema)]
#[schemars(description = "A block as a drawing, for where no page runs.")]
pub struct Drawing {
    #[schemars(
        description = "One SVG that says its size in a viewBox or in pixels, with nothing it needs from outside. The root's own style is dropped.",
        length(max = LONGEST_DRAWING)
    )]
    pub svg: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(
        description = "How wide it is in the letters of the page around it, as CSS counts an em, so its words match the page's on paper and on the web. One that says it may run over several sheets."
    )]
    pub letters: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(
        description = "Whether it is read at once, as a chart is: a web page then fits it to a narrower room, and scrolls across any other."
    )]
    pub whole: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(
        description = "The room its block leaves above it in the document, in pixels, so the picture stands where the block draws it. Paper and the web leave none."
    )]
    pub above: Option<f64>,
}

impl Call for BlockDraw {
    const NAME: &'static str = "block.draw";
    type Value = Drawing;
}

impl Described for BlockDraw {
    const TEXT: Text = Text {
        summary: "Asks the block's picture page for one block as an SVG, for paper, Word, the web, Folio and the document itself.",
        description: "Answered late or in another way, the block leaves as its code. A page that says it cannot draw one is still asked for the next. In the document the picture stands for the block, whose own page opens as the person reaches it and may close once they leave it unused.",
        who: Who::Plugin,
        since: "1.0",
        result: "drawing",
        refusals: &[],
        limits: &[
            ("timeoutMs", DRAWN_WITHIN_MS),
            ("svgCharacters", LONGEST_DRAWING as u64),
            ("lettersMost", MOST_LETTERS),
            ("aboveMost", MOST_ABOVE),
        ],
    };

    fn examples() -> Vec<Example<Drawing>> {
        vec![Example {
            name: "A small flow, on paper",
            args: json!({ "language": "mermaid", "source": SOURCE, "width": 576, "dark": false }),
            value: Drawing {
                svg: "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 320 80\"/>"
                    .to_owned(),
                letters: Some(21.5),
                whole: None,
                above: Some(32.0),
            },
        }]
    }
}
