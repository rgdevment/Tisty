use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::json;

use super::contract::{Described, Example, Text, Who};
use super::{Answer, Answered, Call, Maybe, Refused, SaveKind};

const LONGEST_ID: usize = 200;
const LONGEST_NAME: usize = 200;
const LONGEST_FILE: usize = 900_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[schemars(description = "What Tisty opens.")]
#[serde(rename_all = "kebab-case")]
pub enum OpenKind {
    #[schemars(description = "A task.")]
    Task,
    #[schemars(description = "A document.")]
    Doc,
    #[schemars(description = "What carries a tag.")]
    Tag,
    #[schemars(description = "A file, in the program that opens it on this computer.")]
    File,
    #[schemars(
        description = "The plugin's own window where the person sets it up, and never another plugin's. It opens once for a click or a key in the frame that asks, within a second, or once for a command they ran while it runs; otherwise nothing opens."
    )]
    Settings,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct UiOpen {
    #[schemars(description = "What to open.")]
    pub kind: OpenKind,
    #[serde(default)]
    #[schemars(
        description = "The id of the task, of the document or of the file, as Tisty gives it, or the name of the tag without its #. Every kind needs it but settings, which takes none.",
        length(min = 1, max = LONGEST_ID)
    )]
    pub id: Maybe<String>,
    #[serde(default)]
    #[schemars(
        description = "Whether to open the folder that holds the file instead of the file. Only for a file."
    )]
    pub in_folder: Maybe<bool>,
}

impl Call for UiOpen {
    const NAME: &'static str = "ui.open";
    type Value = ();
}

impl Described for UiOpen {
    const TEXT: Text = Text {
        summary: "Opens a task, a document, a tag, a file or the plugin's own settings in Tisty.",
        description: "It answers the same whether or not there is such a thing, so a plugin learns nothing it could not read. A file and the plugin's own settings open only right after the person presses something in the page.",
        who: Who::Window,
        since: "1.0",
        result: "nothing",
        refusals: &[
            (Refused::Denied, "The plugin lacks the permission."),
            (
                Refused::Invalid,
                "The kind is not one of these, the id is missing or comes with settings, or inFolder comes with what is not a file.",
            ),
        ],
        limits: &[],
    };

    fn examples() -> Vec<Example<()>> {
        vec![
            Example {
                name: "A task",
                args: json!({ "kind": "task", "id": "01JH2Z8Q4W3N7RV5KX0M9TCDEF" }),
                value: (),
            },
            Example {
                name: "The plugin's own settings",
                args: json!({ "kind": "settings" }),
                value: (),
            },
            Example {
                name: "The folder a file is in",
                args: json!({ "kind": "file", "id": "files/ticket.pdf", "inFolder": true }),
                value: (),
            },
        ]
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(untagged, deny_unknown_fields)]
pub enum UiCopy {
    Task {
        #[schemars(
            description = "The id of a task the plugin reads, to copy its link.",
            length(min = 1, max = LONGEST_ID)
        )]
        task: String,
    },
    Doc {
        #[schemars(
            description = "The id of a document the plugin reads, to copy its link.",
            length(min = 1, max = LONGEST_ID)
        )]
        doc: String,
    },
    Text {
        #[schemars(
            description = "Words to copy as plain text, never as HTML and without control characters.",
            length(min = 1, max = LONGEST_FILE)
        )]
        text: String,
    },
    Png {
        #[schemars(
            description = "One SVG that says its size, which Tisty paints and copies as a PNG image.",
            length(min = 1, max = LONGEST_FILE)
        )]
        png: String,
    },
}

impl Call for UiCopy {
    const NAME: &'static str = "ui.copy";
    type Value = ();
}

impl Described for UiCopy {
    const TEXT: Text = Text {
        summary: "Copies the link of a task or a document, a text or an image for the person to paste.",
        description: "Once for a click or a key in the frame that asks, within a second. A link is answered the same whether or not it was copied, so a plugin learns nothing it could not read.",
        who: Who::Window,
        since: "1.0",
        result: "nothing",
        refusals: &[
            (
                Refused::Denied,
                "The plugin lacks the permission or, for a text or an image, no click or key in its frame is left to spend.",
            ),
            (
                Refused::Invalid,
                "None of the four is named, or more than one is, or the image is not one SVG that says its size.",
            ),
            (
                Refused::TooBig,
                "The text, or the image painted from it, does not fit.",
            ),
            (Refused::Failed, "The clipboard did not take it."),
        ],
        limits: &[("textCharacters", LONGEST_FILE as u64)],
    };

    fn examples() -> Vec<Example<()>> {
        vec![
            Example {
                name: "The link of a task",
                args: json!({ "task": "01JH2Z8Q4W3N7RV5KX0M9TCDEF" }),
                value: (),
            },
            Example {
                name: "A text",
                args: json!({ "text": "create table customer (id int primary key);" }),
                value: (),
            },
            Example {
                name: "A drawing as an image",
                args: json!({ "png": "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 320 80\"/>" }),
                value: (),
            },
        ]
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct UiSave {
    #[schemars(description = "What kind of file it is, which is also its ending.")]
    pub kind: SaveKind,
    #[serde(default)]
    #[schemars(
        description = "The name the dialog comes up with, without its ending. Without it, the title of the document the block is in and its order there, or the plugin's own name in a view.",
        length(max = LONGEST_NAME)
    )]
    pub name: Maybe<String>,
    #[schemars(
        description = "What the file says. For a png, a jpg or an svg, one SVG that says its size.",
        length(max = LONGEST_FILE)
    )]
    pub text: String,
}

impl Call for UiSave {
    const NAME: &'static str = "ui.save";
    type Value = Answered;
}

impl Described for UiSave {
    const ASKS_THE_PERSON: bool = true;
    const TEXT: Text = Text {
        summary: "Saves a file the plugin made where the person says, in Tisty's own dialog.",
        description: "Once for a click or a key in the frame that asks, within a second. Tisty paints a png or a jpg from the SVG, at twice its size where that fits and a jpg on white; an svg is saved without what it could run or fetch. The plugin is never told where it was saved.",
        who: Who::Window,
        since: "1.0",
        result: "answer",
        refusals: &[
            (
                Refused::Denied,
                "The plugin lacks the permission, or no click or key in its frame is left to spend.",
            ),
            (
                Refused::Invalid,
                "The kind is not one of these, the name is too long, or the text is not one SVG that says its size where the kind asks for it.",
            ),
            (
                Refused::TooBig,
                "The text, or the image painted from it, does not fit.",
            ),
            (
                Refused::Busy,
                "Another file waits for the person to say where.",
            ),
            (Refused::Failed, "It could not be written there."),
        ],
        limits: &[("textCharacters", LONGEST_FILE as u64)],
    };

    fn examples() -> Vec<Example<Answered>> {
        vec![
            Example {
                name: "A drawing as an image, named after its document",
                args: json!({ "kind": "png", "text": "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 320 80\"/>" }),
                value: Answered {
                    answer: Answer::Done,
                },
            },
            Example {
                name: "A table the person chose not to save",
                args: json!({ "kind": "csv", "name": "Hours", "text": "day,hours\nMonday,6\n" }),
                value: Answered {
                    answer: Answer::Declined,
                },
            },
        ]
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct UiLeave {}

impl Call for UiLeave {
    const NAME: &'static str = "ui.leave";
    type Value = ();
}

impl Described for UiLeave {
    const TEXT: Text = Text {
        summary: "Goes back where the person was before the plugin's view.",
        description: "As Escape does in Tisty's own views. It does nothing out of a view in front.",
        who: Who::Window,
        since: "1.0",
        result: "nothing",
        refusals: &[(Refused::Denied, "The plugin lacks the permission.")],
        limits: &[],
    };

    fn examples() -> Vec<Example<()>> {
        vec![Example {
            name: "The person closed the board",
            args: json!({}),
            value: (),
        }]
    }
}
