use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::json;

use super::contract::{Described, Example, Text, Who};
use super::{Call, Maybe, Refused};

const LOOK_WITHIN_MS: u64 = 2_000;
const TASK: &str = "01JH2Z8Q4W3N7RV5KX0M9TCDEF";

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Ping {}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SettingsChanged {}

#[derive(Debug, Deserialize, JsonSchema)]
#[schemars(description = "The colors Tisty wears now, each as CSS writes it.")]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct Theme {
    #[schemars(description = "Behind everything.")]
    pub bg: String,
    #[schemars(description = "A panel that floats over the page.")]
    pub panel: String,
    #[schemars(description = "The bar at the side.")]
    pub rail: String,
    #[schemars(description = "Behind the sheet of a document.")]
    pub desk: String,
    #[schemars(description = "The sheet of a document.")]
    pub sheet: String,
    #[schemars(description = "The words.")]
    pub ink: String,
    #[schemars(description = "Words that matter less.")]
    pub soft: String,
    #[schemars(description = "Words that are barely there.")]
    pub faint: String,
    #[schemars(description = "What can be pressed, and what is chosen.")]
    pub accent: String,
    #[schemars(description = "A line between two things.")]
    pub line: String,
    #[schemars(description = "The thinnest line.")]
    pub hair: String,
    #[schemars(description = "Behind what the pointer is over.")]
    pub hover: String,
    #[schemars(description = "Behind what is pressed.")]
    pub active: String,
    #[schemars(description = "Behind what is chosen.")]
    pub accent_soft: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[schemars(description = "The colors a folder or a list can wear, each as CSS writes it.")]
#[serde(deny_unknown_fields)]
pub struct Hues {
    pub red: String,
    pub orange: String,
    pub amber: String,
    pub green: String,
    pub teal: String,
    pub blue: String,
    pub indigo: String,
    pub purple: String,
    pub pink: String,
    pub brown: String,
    pub gray: String,
    #[schemars(description = "The one Agents keep for their own.")]
    pub coral: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LookChanged {
    #[schemars(description = "The colors Tisty wears now.")]
    pub theme: Theme,
    #[schemars(description = "The colors a folder or a list can wear.")]
    pub hues: Hues,
    #[schemars(description = "The color of what is late.")]
    pub urgent: String,
    #[schemars(description = "The shadow of what floats, as CSS writes it.")]
    pub lift: String,
    #[schemars(description = "The shadow of what rests on the page, as CSS writes it.")]
    pub shade: String,
    #[schemars(
        description = "Behind a block at the side. It may let what is under it show. No theme sets it."
    )]
    pub block: String,
    #[serde(rename = "onAccent")]
    #[schemars(description = "The words written over the accent. No theme sets it.")]
    pub on_accent: String,
    #[schemars(
        description = "Whether it is dark. The frame wears that color scheme: a page that wears it too shows what is behind it, and one that names none is given a white ground in the dark."
    )]
    pub dark: bool,
    #[schemars(description = "The language Tisty speaks: en, es or fr.")]
    pub language: String,
    #[serde(default)]
    #[schemars(
        description = "How large the words around the page are, in pixels: those of its document for a block, those of the window for any other page."
    )]
    pub size: Maybe<f64>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CommandRun {
    #[schemars(description = "The id of the command, as the manifest names it.")]
    pub command: String,
    #[serde(default)]
    #[schemars(
        description = "The id of the document it was run on, or of the one the person was reading when they chose it in the palette. It comes only when the plugin may read it."
    )]
    pub doc: Maybe<String>,
    #[serde(default)]
    #[schemars(
        description = "The id of the task it was run on. It comes only when the plugin may read it."
    )]
    pub task: Maybe<String>,
    #[serde(default)]
    #[schemars(
        description = "The id of the folder it was run on. It comes only when the plugin may read it."
    )]
    pub folder: Maybe<String>,
    #[serde(default)]
    #[schemars(
        description = "The id of the list it was run on. It comes only when the plugin may read it."
    )]
    pub list: Maybe<String>,
    #[serde(default)]
    #[schemars(
        description = "The id of the plugin's own view, when it was run on that entry of the sidebar."
    )]
    pub view: Maybe<String>,
    #[serde(default)]
    #[schemars(
        description = "How many pixels in from the left edge of the page its button lies. It comes only to the window of a block, for a button that opens a menu."
    )]
    pub left: Maybe<f64>,
    #[serde(default)]
    #[schemars(
        description = "The value of the option the person took in the + of a section of tree.show."
    )]
    pub choice: Maybe<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, JsonSchema)]
#[schemars(description = "How a command that opened a menu ended.")]
pub struct CommandDone {
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(
        description = "Whether the keys go back to the button that opened the menu. Tisty reads it only in the window of a block, for a button of its bar that opens one."
    )]
    pub back: Option<bool>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CaptureKeep {
    #[schemars(description = "The id of the mode, as captures names it in the manifest.")]
    pub capture: String,
    #[schemars(description = "What the person wrote.")]
    pub text: String,
}

impl Call for Ping {
    const NAME: &'static str = "ping";
    type Value = ();
}

impl Call for SettingsChanged {
    const NAME: &'static str = "settings.changed";
    type Value = ();
}

impl Call for LookChanged {
    const NAME: &'static str = "look.changed";
    type Value = ();
}

impl Call for CommandRun {
    const NAME: &'static str = "command.run";
    type Value = Option<CommandDone>;
}

impl Call for CaptureKeep {
    const NAME: &'static str = "capture.keep";
    type Value = ();
}

impl Described for Ping {
    const TEXT: Text = Text {
        summary: "Asks the plugin whether it still answers.",
        description: "Any answer will do. A page that gives none stops, and Tisty tells the person.",
        who: Who::Plugin,
        since: "1.0",
        result: "nothing",
        refusals: &[],
        limits: &[],
    };

    fn examples() -> Vec<Example<()>> {
        vec![Example {
            name: "Are you there",
            args: json!({}),
            value: (),
        }]
    }
}

impl Described for SettingsChanged {
    const TEXT: Text = Text {
        summary: "Tells the plugin that the person changed one of its settings.",
        description: "In whichever window they did. Read them again with settings.get.",
        who: Who::Plugin,
        since: "1.0",
        result: "nothing",
        refusals: &[],
        limits: &[("timeoutMs", LOOK_WITHIN_MS)],
    };

    fn examples() -> Vec<Example<()>> {
        vec![Example {
            name: "One of them changed",
            args: json!({}),
            value: (),
        }]
    }
}

impl Described for LookChanged {
    const TEXT: Text = Text {
        summary: "Tells the plugin that Tisty changed its colors or its language.",
        description: "The first ones come in the hello a page starts with, in the same shape.",
        who: Who::Plugin,
        since: "1.0",
        result: "nothing",
        refusals: &[],
        limits: &[("timeoutMs", LOOK_WITHIN_MS)],
    };

    fn examples() -> Vec<Example<()>> {
        vec![Example {
            name: "The person went dark",
            args: json!({
                "theme": {
                    "bg": "#1b1b1d", "panel": "#242427", "rail": "#1f1f22", "desk": "#161618",
                    "sheet": "#1f1f22", "ink": "#e8e8ea", "soft": "#a9a9b0", "faint": "#77777f",
                    "accent": "#439bff", "line": "#34343a", "hair": "#2b2b30", "hover": "#2a2a2f",
                    "active": "#33333a", "accent-soft": "#439bff1c",
                },
                "hues": {
                    "red": "#e5544b", "orange": "#e8833a", "amber": "#d9a514", "green": "#3fa45b",
                    "teal": "#2f9e98", "blue": "#439bff", "indigo": "#6f7cf0", "purple": "#a06be0",
                    "pink": "#e0669f", "brown": "#a47b5b", "gray": "#8a8a93", "coral": "#ef7a63",
                },
                "urgent": "#e5544b",
                "lift": "0 8px 24px #00000066",
                "shade": "0 2px 14px #0000004d",
                "block": "#262628",
                "onAccent": "#1b1b1d",
                "dark": true,
                "language": "en",
            }),
            value: (),
        }]
    }
}

impl Described for CommandRun {
    const TEXT: Text = Text {
        summary: "Runs one of the plugin's commands, which the person chose.",
        description: "Answer when it is done, with null unless it opened a menu. If it fails, Tisty tells the person that the plugin did not do it. When it failed because Tisty refused one of its calls meanwhile, answer with the code and the message of that refusal, and Tisty tells them why in its own words; it shows no words of the plugin. Until then the plugin may open and ask what a click of the person lets it.",
        who: Who::Plugin,
        since: "1.0",
        result: "done",
        refusals: &[(Refused::Failed, "It could not be done.")],
        limits: &[],
    };

    fn examples() -> Vec<Example<Option<CommandDone>>> {
        vec![
            Example {
                name: "On the task that was open",
                args: json!({ "command": "send", "task": TASK }),
                value: None,
            },
            Example {
                name: "A menu closed with the keys",
                args: json!({ "command": "export", "left": 412 }),
                value: Some(CommandDone { back: Some(true) }),
            },
        ]
    }
}

impl Described for CaptureKeep {
    const TEXT: Text = Text {
        summary: "Hands the plugin what the person wrote in one of its modes of the quick capture.",
        description: "To answer is to say the words are kept, so answer once they are written. With an error or no answer they stay in the capture and the person may send them again: the same words can come twice, and are never lost. A plugin with no commands has its page opened when the person chooses the mode and closed a minute after its last answer: what is not written by then is lost.",
        who: Who::Plugin,
        since: "1.0",
        result: "nothing",
        refusals: &[(
            Refused::Unfit,
            "The words were not kept. Why goes in data.reason, on one line of up to 200 characters, and the person reads it under the plugin's name.",
        )],
        limits: &[],
    };

    fn examples() -> Vec<Example<()>> {
        vec![Example {
            name: "A few words",
            args: json!({ "capture": "stop", "text": "The 210 no longer passes by the school." }),
            value: (),
        }]
    }
}
