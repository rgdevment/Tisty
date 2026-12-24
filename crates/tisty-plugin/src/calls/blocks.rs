use serde::{Deserialize, Serialize};

use super::docs::DocCard;
use super::{Call, Maybe, Partly, Text};

pub const LONGEST_LANGUAGE: usize = 200;
pub const MOST_BLOCKS: usize = 200;
pub const MOST_CHARACTERS: usize = 400_000;

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct DocsListBlocks {
    #[serde(default)]
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "One of the plugin's own languages. Left out, all those its manifest declares."
        )
    )]
    pub language: Maybe<Text<LONGEST_LANGUAGE>>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "One block of the plugin's own in a document it reads.")
)]
pub struct BlockFound {
    #[cfg_attr(feature = "contract", schemars(description = "The document it is in."))]
    pub doc: DocCard,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The language it is written with, which may be mmd for mermaid.")
    )]
    pub language: String,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The heading it sits under, or null when there is none but the document's own title."
        )
    )]
    pub section: Option<String>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Its place among the document's blocks of that language, from 0.")
    )]
    pub nth: usize,
    #[cfg_attr(feature = "contract", schemars(description = "What the block holds."))]
    pub source: String,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Whether its source was longer than fits.")
    )]
    pub cut: bool,
}

impl Call for DocsListBlocks {
    const NAME: &'static str = "docs.listBlocks";
    type Value = Partly<BlockFound>;
}

#[cfg(feature = "contract")]
mod told {
    use serde_json::json;

    use super::{BlockFound, DocsListBlocks, MOST_BLOCKS, MOST_CHARACTERS};
    use crate::calls::contract::{Described, Example, Text, Who};
    use crate::calls::docs::DocCard;
    use crate::calls::{Partly, Refused};

    impl Described for DocsListBlocks {
        const MAY: &'static [&'static str] = &["docs.locked"];
        const ALSO: &'static [&'static str] = &["ui.blocks"];
        const TEXT: Text = Text {
            summary: "Finds the plugin's own blocks in the documents it reads.",
            description: "The mermaid and mmd blocks are the plugin's own only while it draws them. An archived document is never looked at, and a locked one only with docs.locked.",
            who: Who::Tisty,
            since: "1.0",
            result: "blocks",
            refusals: &[
                (
                    Refused::Denied,
                    "The plugin lacks one of the two permissions.",
                ),
                (Refused::Missing, "The language is not the plugin's own."),
                (Refused::Invalid, "The language is empty or not a text."),
                (
                    Refused::Busy,
                    "Another call of this method is under way, or there were 20 in the last 10 seconds.",
                ),
            ],
            limits: &[
                ("blocks", MOST_BLOCKS as u64),
                ("sourceCharacters", MOST_CHARACTERS as u64),
                ("callsAtOnce", 1),
                ("callsInAWhile", 20),
                ("whileMs", 10_000),
            ],
        };

        fn examples() -> Vec<Example<Partly<BlockFound>>> {
            vec![Example {
                name: "The boards of a plugin",
                args: json!({ "language": "kanban-board:board" }),
                value: Partly {
                    items: vec![BlockFound {
                        doc: DocCard::example(),
                        language: "kanban-board:board".to_owned(),
                        section: Some("Before we go".to_owned()),
                        nth: 0,
                        source: "todo: tickets".to_owned(),
                        cut: false,
                    }],
                    more: false,
                },
            }]
        }
    }
}
