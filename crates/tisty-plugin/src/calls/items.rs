use serde::{Deserialize, Serialize};

use super::{Call, Change, Few, Maybe, Text};
use crate::bars;
use crate::contributes::MOST_VIEWS;

pub const MOST_ITEMS: usize = bars::MOST + MOST_VIEWS;
pub const HIGHEST_COUNT: u32 = 9_999;
pub const MOST_AT_A_TIME: usize = 20;
pub const A_WHILE_MS: u64 = 10_000;
const LONGEST_ID: usize = 40;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "Where the plugin declares it: contributes.views or contributes.bars.")
)]
#[serde(rename_all = "kebab-case")]
pub enum ItemKind {
    View,
    Bar,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(
        description = "What changes of one of the plugin's own entries. What is left out stays as it was."
    )
)]
#[serde(deny_unknown_fields)]
pub struct ItemChange {
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "view for its entry in the sidebar, bar for its option in a menu or its button in a block's window."
        )
    )]
    pub kind: ItemKind,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Its id in the manifest.")
    )]
    pub id: Text<LONGEST_ID>,
    #[serde(default)]
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "Whether it is out of sight. The person can hide it too, and theirs wins."
        )
    )]
    pub hidden: Maybe<bool>,
    #[serde(default)]
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "Whether the option stays in its place and only says the reason the manifest gives. Only for a bar that declares a reason."
        )
    )]
    pub disabled: Maybe<bool>,
    #[serde(default)]
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "Whether the option is marked as on. Only for a bar. Words with no command show only while they are."
        )
    )]
    pub active: Maybe<bool>,
    #[serde(default)]
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The number beside it, up to 9,999. 0 or null shows none.",
            range(max = HIGHEST_COUNT)
        )
    )]
    pub count: Change<u32>,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct UiSetItems {
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The entries that change, each named once. All of them change, or none."
        )
    )]
    pub items: Few<ItemChange, MOST_ITEMS>,
}

impl Call for UiSetItems {
    const NAME: &'static str = "ui.setItems";
    type Value = ();
}

#[cfg(feature = "contract")]
mod told {
    use serde_json::json;

    use super::{A_WHILE_MS, MOST_AT_A_TIME, UiSetItems};
    use crate::calls::Refused;
    use crate::calls::contract::{Described, Example, Text, Who};

    impl Described for UiSetItems {
        const MAY: &'static [&'static str] = &["ui.blocks", "ui.commands"];
        const TEXT: Text = Text {
            summary: "Shows, hides, disables, marks or counts the plugin's own entries.",
            description: "Only what its manifest declares, and never its words: titles and reasons come from the manifest. It lasts while the plugin is on, so a plugin says it again when it starts. What is in a block's window changes from the page of that window and only there: each window has its own.",
            who: Who::Tisty,
            since: "1.0",
            result: "nothing",
            refusals: &[
                (
                    Refused::Denied,
                    "The plugin lacks ui.views for a view, ui.bars or ui.commands for a bar, or ui.bars or ui.blocks for one in a block's window.",
                ),
                (
                    Refused::Invalid,
                    "An entry is named twice, a count is too high, a view is disabled or marked, a bar with no reason in the manifest is disabled, words with no command change in anything but active, or what is in a block's window changes from another page.",
                ),
                (Refused::Missing, "The manifest declares no such entry."),
                (Refused::Busy, "It was called too many times in a while."),
            ],
            limits: &[
                ("callsInAWhile", MOST_AT_A_TIME as u64),
                ("whileMs", A_WHILE_MS),
            ],
        };

        fn examples() -> Vec<Example<()>> {
            vec![
                Example {
                    name: "Three cards wait in the board",
                    args: json!({ "items": [{ "kind": "view", "id": "board", "count": 3 }] }),
                    value: (),
                },
                Example {
                    name: "An option that cannot be chosen now",
                    args: json!({ "items": [{ "kind": "bar", "id": "send", "disabled": true }] }),
                    value: (),
                },
            ]
        }
    }
}
