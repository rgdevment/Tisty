use serde::{Deserialize, Serialize};

use super::docs::DocCard;
use super::tasks::TaskCard;
use super::{Call, Count, Maybe, Partly, Sought};

pub const LONGEST_QUERY: usize = 200;
pub const FOUND: usize = 20;
pub const MOST_FOUND: usize = 50;

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct DocsSearch {
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The words to find, every one of them, with a \"quoted phrase\" whole. Blank, it finds nothing."
        )
    )]
    pub query: Sought<LONGEST_QUERY>,
    #[serde(default)]
    #[cfg_attr(
        feature = "contract",
        schemars(description = "How many to tell at most. Left out, 20.")
    )]
    pub limit: Maybe<Count<MOST_FOUND>>,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct TasksSearch {
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The words to find, every one of them, with a \"quoted phrase\" whole. Blank, it finds nothing."
        )
    )]
    pub query: Sought<LONGEST_QUERY>,
    #[serde(default)]
    #[cfg_attr(
        feature = "contract",
        schemars(description = "How many to tell at most. Left out, 20.")
    )]
    pub limit: Maybe<Count<MOST_FOUND>>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "A document that holds the words.")
)]
pub struct DocFound {
    #[serde(flatten)]
    pub card: DocCard,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "A line that holds at least one of the words, or null when there is none to show, as when the title holds them all."
        )
    )]
    pub line: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "A task that holds the words.")
)]
pub struct TaskFound {
    #[serde(flatten)]
    pub card: TaskCard,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "A line that holds at least one of the words, or null when there is none to show, as when the title holds them all."
        )
    )]
    pub line: Option<String>,
}

impl Call for DocsSearch {
    const NAME: &'static str = "docs.search";
    type Value = Partly<DocFound>;
}

impl Call for TasksSearch {
    const NAME: &'static str = "tasks.search";
    type Value = Partly<TaskFound>;
}

#[cfg(feature = "contract")]
mod told {
    use serde_json::json;

    use super::{DocFound, DocsSearch, TaskFound, TasksSearch};
    use crate::calls::contract::{Described, Example, Text, Who};
    use crate::calls::docs::DocCard;
    use crate::calls::tasks::TaskCard;
    use crate::calls::{Partly, Refused};

    const LIMITS: &[(&str, u64)] = &[
        ("callsAtOnce", 1),
        ("callsInAWhile", 20),
        ("whileMs", 10_000),
    ];

    impl Described for DocsSearch {
        const MAY: &'static [&'static str] = &["docs.locked"];
        const TEXT: Text = Text {
            summary: "Searches the documents the plugin reads, best match first.",
            description: "It looks in titles and words with Tisty's own search, and never says that something out of reach matched. A locked or archived document is found only with docs.locked.",
            who: Who::Tisty,
            since: "1.0",
            result: "found",
            refusals: &[
                (Refused::Denied, "The plugin lacks the permission."),
                (
                    Refused::Invalid,
                    "The query is missing or too long, or the limit is not from 1 to 50.",
                ),
                (
                    Refused::Busy,
                    "Another search of documents is under way, or there were 20 in the last 10 seconds.",
                ),
            ],
            limits: LIMITS,
        };

        fn examples() -> Vec<Example<Partly<DocFound>>> {
            vec![Example {
                name: "A phrase found in one document",
                args: json!({ "query": "\"leaves at nine\"", "limit": 5 }),
                value: Partly {
                    items: vec![DocFound {
                        card: DocCard::example(),
                        line: Some("The bus leaves at nine.".to_owned()),
                    }],
                    more: false,
                },
            }]
        }
    }

    impl Described for TasksSearch {
        const MAY: &'static [&'static str] = &["docs.read"];
        const TEXT: Text = Text {
            summary: "Searches the tasks the plugin reads, open and done.",
            description: "It finds a task by what tasks.get tells of it: its title, description, tags, steps and, where docs.read reaches it, its page. It never says that something out of reach matched.",
            who: Who::Tisty,
            since: "1.0",
            result: "found",
            refusals: &[
                (Refused::Denied, "The plugin lacks the permission."),
                (
                    Refused::Invalid,
                    "The query is missing or too long, or the limit is not from 1 to 50.",
                ),
                (
                    Refused::Busy,
                    "Another search of tasks is under way, or there were 20 in the last 10 seconds.",
                ),
            ],
            limits: LIMITS,
        };

        fn examples() -> Vec<Example<Partly<TaskFound>>> {
            vec![Example {
                name: "A task found by one of its steps",
                args: json!({ "query": "vaccination card" }),
                value: Partly {
                    items: vec![TaskFound {
                        card: TaskCard::example(),
                        line: Some("Bring the vaccination card".to_owned()),
                    }],
                    more: false,
                },
            }]
        }
    }
}
