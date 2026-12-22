use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::json;

use super::contract::{Described, Example, Text, Who};
use super::{Call, Maybe, Refused};

const LONGEST_ID: usize = 200;

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum OwnWindow {
    Settings,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(untagged, deny_unknown_fields)]
pub enum UiOpen {
    Own {
        #[schemars(
            description = "The plugin's own window where the person sets it up, and never another plugin's. It opens once for a click or a key in the frame that asks, within a second, or once for a command they ran while it runs; otherwise nothing opens."
        )]
        kind: OwnWindow,
    },
    Task {
        #[schemars(description = "The id of the task.", length(min = 1, max = LONGEST_ID))]
        task: String,
    },
    Doc {
        #[schemars(
            description = "The id of the document, as docs.list or the links give it.",
            length(min = 1, max = LONGEST_ID)
        )]
        doc: String,
    },
    Tag {
        #[schemars(description = "The name of the tag, without its #.", length(min = 1, max = LONGEST_ID))]
        tag: String,
    },
    File {
        #[schemars(description = "The id the links give the file.", length(min = 1, max = LONGEST_ID))]
        file: String,
        #[serde(default)]
        #[schemars(
            description = "Whether to open the folder that holds the file instead of the file."
        )]
        folder: Maybe<bool>,
    },
}

impl Call for UiOpen {
    const NAME: &'static str = "ui.open";
    type Value = ();
}

impl Described for UiOpen {
    const TEXT: Text = Text {
        summary: "Opens a task, a document, a tag, a file or the plugin's own settings in Tisty.",
        description: "It answers the same whether or not there is such a thing, so a plugin learns nothing it could not read.",
        who: Who::Window,
        since: "1.0",
        result: "nothing",
        refusals: &[
            (Refused::Denied, "The plugin lacks the permission."),
            (
                Refused::Invalid,
                "None of the five is named, or more than one is.",
            ),
        ],
        limits: &[],
    };

    fn examples() -> Vec<Example<()>> {
        vec![
            Example {
                name: "A task",
                args: json!({ "task": "01JH2Z8Q4W3N7RV5KX0M9TCDEF" }),
                value: (),
            },
            Example {
                name: "The plugin's own settings",
                args: json!({ "kind": "settings" }),
                value: (),
            },
            Example {
                name: "The folder a file is in",
                args: json!({ "file": "files/ticket.pdf", "folder": true }),
                value: (),
            },
        ]
    }
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(untagged, deny_unknown_fields)]
pub enum UiCopy {
    Task {
        #[schemars(description = "The id of the task.", length(min = 1, max = LONGEST_ID))]
        task: String,
    },
    Doc {
        #[schemars(
            description = "The id of the document, as docs.list or the links give it.",
            length(min = 1, max = LONGEST_ID)
        )]
        doc: String,
    },
}

impl Call for UiCopy {
    const NAME: &'static str = "ui.copy";
    type Value = ();
}

impl Described for UiCopy {
    const TEXT: Text = Text {
        summary: "Copies the link of a task or a document.",
        description: "It copies once for each click or key in the frame that asks, within a second of it, and otherwise nothing. It answers the same whether or not it copied, so a plugin learns nothing it could not read.",
        who: Who::Window,
        since: "1.0",
        result: "nothing",
        refusals: &[
            (Refused::Denied, "The plugin lacks the permission."),
            (
                Refused::Invalid,
                "Neither of the two is named, or both are.",
            ),
        ],
        limits: &[],
    };

    fn examples() -> Vec<Example<()>> {
        vec![Example {
            name: "The link of a task",
            args: json!({ "task": "01JH2Z8Q4W3N7RV5KX0M9TCDEF" }),
            value: (),
        }]
    }
}
