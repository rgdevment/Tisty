use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::json;

use super::contract::{Described, Example, Text, Who};
use super::{Call, Refused};
use crate::cards::TALLEST;

const TOLD_WITHIN_MS: u64 = 2_000;
const LONGEST_PLACE: usize = 1_024;

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CardResize {
    #[schemars(
        description = "How tall what the card says is, in pixels. With 0 it takes no room, as when it has nothing to say."
    )]
    pub height: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[schemars(description = "What a card points at.")]
#[serde(rename_all = "kebab-case")]
pub enum CardThing {
    #[schemars(
        description = "One place of a document of Agents, by the path agents.get tells it in."
    )]
    AgentPlace,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CardOpenMenu {
    #[schemars(description = "What the menu is of.")]
    pub kind: CardThing,
    #[schemars(
        description = "The place of the document the menu is of, as agents.get tells it in path.",
        length(min = 1, max = LONGEST_PLACE)
    )]
    pub path: String,
    #[schemars(
        description = "How far from the left of the page it opens, in pixels, such as where the button pressed is."
    )]
    pub x: f64,
    #[schemars(description = "How far from the top of the page it opens, in pixels.")]
    pub y: f64,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CardCopyPath {
    #[schemars(description = "What the path is of.")]
    pub kind: CardThing,
    #[schemars(
        description = "The place of the document whose path is copied, as agents.get tells it in path.",
        length(min = 1, max = LONGEST_PLACE)
    )]
    pub path: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct CardChanged {
    #[schemars(description = "The id of the document the card is over.")]
    pub doc: String,
    #[schemars(
        description = "Whether the document is locked or archived, so nothing the card asks to write will be."
    )]
    pub locked: bool,
    #[schemars(description = "Whether the person is writing in it now.")]
    pub editing: bool,
    #[serde(default)]
    #[schemars(
        description = "Whether Tisty drew rows of its own right above the card, in a box left open below. The card closes that box: its first box goes with no gap above, nor round corners at its top. Left out, there are none."
    )]
    pub rows_above: bool,
}

impl Call for CardResize {
    const NAME: &'static str = "card.resize";
    type Value = ();
}

impl Call for CardOpenMenu {
    const NAME: &'static str = "card.openMenu";
    type Value = ();
}

impl Call for CardCopyPath {
    const NAME: &'static str = "card.copyPath";
    type Value = ();
}

impl Call for CardChanged {
    const NAME: &'static str = "card.changed";
    type Value = ();
}

impl Described for CardResize {
    const TEXT: Text = Text {
        summary: "Says how tall the plugin's card over a document is.",
        description: "Say it once the card is drawn and after each card.changed. A page with no height is one the browser slows down, so measure it there and then, not when it is told of a new size. Tisty keeps the height for each document and opens it so the next time.",
        who: Who::Window,
        since: "1.0",
        result: "nothing",
        refusals: &[
            (
                Refused::Denied,
                "The plugin may not show a card, or this page is not one.",
            ),
            (Refused::Invalid, "The height is not a number."),
        ],
        limits: &[("heightMost", TALLEST)],
    };

    fn examples() -> Vec<Example<()>> {
        vec![
            Example {
                name: "Three lines",
                args: json!({ "height": 96 }),
                value: (),
            },
            Example {
                name: "Nothing to say of this one",
                args: json!({ "height": 0 }),
                value: (),
            },
        ]
    }
}

impl Described for CardOpenMenu {
    const TEXT: Text = Text {
        summary: "Opens Tisty's own menu of one place of the document, to pause or resume it.",
        description: "It opens once for a click or a key in the card, within a second, and never out of the card. Tisty draws it, names the place and does what the person chooses. It answers the same whatever they choose, or if there is nothing to choose there.",
        who: Who::Window,
        since: "1.0",
        result: "nothing",
        refusals: &[
            (
                Refused::Denied,
                "The plugin may not show a card, or no click or key of the person is behind the call.",
            ),
            (Refused::Missing, "The document has no such place."),
            (
                Refused::Invalid,
                "The kind is not one of these, path is not a text, or x or y is not a number.",
            ),
        ],
        limits: &[],
    };

    fn examples() -> Vec<Example<()>> {
        vec![Example {
            name: "The button of a folder was pressed",
            args: json!({ "kind": "agent-place", "path": "{home}/.claude/skills/review/SKILL.md", "x": 640, "y": 58 }),
            value: (),
        }]
    }
}

impl Described for CardCopyPath {
    const ALSO: &'static [&'static str] = &["ui.copy"];
    const TEXT: Text = Text {
        summary: "Copies the whole path of one place of the document, for the person to open it.",
        description: "Once for a click or a key in the card, within a second, and never out of the card. Tisty puts the person's own folder where the plugin sees {home}, and the plugin never receives the whole path.",
        who: Who::Window,
        since: "1.0",
        result: "nothing",
        refusals: &[
            (
                Refused::Denied,
                "The plugin lacks one of the two permissions, this page is not a card, or no click or key of the person is behind the call.",
            ),
            (Refused::Missing, "The document has no such place."),
            (
                Refused::Invalid,
                "The kind is not one of these, or path is not a text.",
            ),
            (Refused::Failed, "The clipboard did not take it."),
        ],
        limits: &[],
    };

    fn examples() -> Vec<Example<()>> {
        vec![Example {
            name: "The button beside a path was pressed",
            args: json!({ "kind": "agent-place", "path": "{home}/.claude/CLAUDE.md" }),
            value: (),
        }]
    }
}

impl Described for CardChanged {
    const TEXT: Text = Text {
        summary: "Tells the card over a document of the AGENTS folder to look at it again.",
        description: "It comes when any of these changes, and with the same ones when the words or the files of the document did. The first ones come in the hello of the page, as card. Another document is another page.",
        who: Who::Plugin,
        since: "1.0",
        result: "nothing",
        refusals: &[],
        limits: &[("timeoutMs", TOLD_WITHIN_MS)],
    };

    fn examples() -> Vec<Example<()>> {
        vec![Example {
            name: "The person began to write in it",
            args: json!({ "doc": "2026-10-04-rules.md", "locked": false, "editing": true, "rowsAbove": false }),
            value: (),
        }]
    }
}
