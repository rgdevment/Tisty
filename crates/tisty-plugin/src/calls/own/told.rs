use std::borrow::Cow;

use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde_json::json;

use super::*;
use crate::calls::Refused;
use crate::calls::contract::{Described, Example, Text, Who};
use crate::own::{LARGEST_STORE, LARGEST_VALUE, LONGEST_KEY, MOST_KEYS};

const KEY: &str = "zoom";

impl JsonSchema for Key {
    fn inline_schema() -> bool {
        true
    }

    fn schema_name() -> Cow<'static, str> {
        "Key".into()
    }

    fn json_schema(_: &mut SchemaGenerator) -> Schema {
        json_schema!({ "type": "string", "minLength": 1, "maxLength": LONGEST_KEY })
    }
}

impl JsonSchema for Choice {
    fn inline_schema() -> bool {
        true
    }

    fn schema_name() -> Cow<'static, str> {
        "Choice".into()
    }

    fn json_schema(_: &mut SchemaGenerator) -> Schema {
        json_schema!({ "type": ["boolean", "string", "number", "null"] })
    }
}

impl Described for StoreGet {
    const TEXT: Text = Text {
        summary: "Reads what the plugin kept under a name.",
        description: "What a plugin keeps is its own, stays on this computer and leaves with the plugin.",
        who: Who::Tisty,
        since: "1.0",
        result: "stored",
        refusals: &[
            (Refused::Denied, "The plugin lacks the permission."),
            (Refused::Invalid, "The key is missing or is not a name."),
        ],
        limits: &[],
    };

    fn examples() -> Vec<Example<<Self as Call>::Value>> {
        vec![
            Example {
                name: "Something that was kept",
                args: json!({ "key": KEY }),
                value: Stored { value: json!(1.5) },
            },
            Example {
                name: "Nothing there",
                args: json!({ "key": "theme" }),
                value: Stored { value: Value::Null },
            },
        ]
    }
}

impl Described for StoreSet {
    const TEXT: Text = Text {
        summary: "Keeps something under a name, in place of what was there.",
        description: "It is never synced to the person's other computers, so a plugin has to work with nothing kept.",
        who: Who::Tisty,
        since: "1.0",
        result: "nothing",
        refusals: &[
            (Refused::Denied, "The plugin lacks the permission."),
            (
                Refused::Invalid,
                "The key is missing or is not a name, or the value is missing or too large.",
            ),
            (Refused::Full, "It would hold too many names or too much."),
        ],
        limits: &[
            ("valueBytes", LARGEST_VALUE as u64),
            ("storeBytes", LARGEST_STORE as u64),
            ("keys", MOST_KEYS as u64),
        ],
    };

    fn examples() -> Vec<Example<()>> {
        vec![Example {
            name: "How near the view is",
            args: json!({ "key": KEY, "value": 1.5 }),
            value: (),
        }]
    }
}

impl Described for StoreDelete {
    const TEXT: Text = Text {
        summary: "Lets go of what the plugin kept under a name.",
        description: "Every other name stays as it is.",
        who: Who::Tisty,
        since: "1.0",
        result: "deleted",
        refusals: &[
            (Refused::Denied, "The plugin lacks the permission."),
            (Refused::Invalid, "The key is missing or is not a name."),
        ],
        limits: &[],
    };

    fn examples() -> Vec<Example<<Self as Call>::Value>> {
        vec![Example {
            name: "A name that was there",
            args: json!({ "key": KEY }),
            value: Deleted { deleted: true },
        }]
    }
}

impl Described for StoreList {
    const TEXT: Text = Text {
        summary: "Lists the names the plugin kept something under.",
        description: "In alphabetical order. They come all at once.",
        who: Who::Tisty,
        since: "1.0",
        result: "keys",
        refusals: &[(Refused::Denied, "The plugin lacks the permission.")],
        limits: &[],
    };

    fn examples() -> Vec<Example<<Self as Call>::Value>> {
        vec![Example {
            name: "Two names",
            args: json!({}),
            value: Listed::whole(vec![Key("theme".to_owned()), Key(KEY.to_owned())]),
        }]
    }
}

impl Described for SettingsGet {
    const TEXT: Text = Text {
        summary: "Reads what the person chose for this plugin.",
        description: "Every setting its manifest names, each with its default where nothing was chosen. Only the person writes them. When one changes, Tisty calls the plugin with settings.changed.",
        who: Who::Tisty,
        since: "1.0",
        result: "settings",
        refusals: &[(Refused::Denied, "The plugin lacks the permission.")],
        limits: &[],
    };

    fn examples() -> Vec<Example<<Self as Call>::Value>> {
        vec![Example {
            name: "A plugin with two settings",
            args: json!({}),
            value: BTreeMap::from([
                ("columns".to_owned(), Choice(json!(3))),
                ("weekend".to_owned(), Choice(json!(false))),
            ]),
        }]
    }
}
