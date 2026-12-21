use serde::{Deserialize, Serialize};

use super::{Call, Text};

pub const LONGEST_BODY: usize = 200_000;
pub const LONGEST_DOC_ID: usize = 200;

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct DocsRead {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The id of the document, as docs.list gives it.")
    )]
    pub id: Text<LONGEST_DOC_ID>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "A document, without its words.")
)]
pub struct DocCard {
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The id of the document, the same the links and the other calls name it by."
        )
    )]
    pub id: String,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Its title, or null when it has none.")
    )]
    pub title: Option<String>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The id of the folder it is in, or null when it is loose.")
    )]
    pub folder: Option<String>,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "Words that may be cut.")
)]
pub struct Body {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The words, up to 200,000 characters.", length(max = LONGEST_BODY))
    )]
    pub text: String,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Whether there was more than fits.")
    )]
    pub cut: bool,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "A document with its words.")
)]
pub struct DocRead {
    #[serde(flatten)]
    pub card: DocCard,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "What the document says, in Markdown.")
    )]
    pub body: Body,
}

impl Call for DocsRead {
    const NAME: &'static str = "docs.read";
    type Value = DocRead;
}

#[cfg(feature = "contract")]
mod told {
    use serde_json::json;

    use super::{Body, DocCard, DocRead, DocsRead, LONGEST_BODY};
    use crate::calls::Refused;
    use crate::calls::contract::{Described, Example, Text, Who};

    impl Described for DocsRead {
        const TEXT: Text = Text {
            summary: "Reads one document the plugin reaches.",
            description: "A locked or archived document is read only with docs.locked.",
            who: Who::Tisty,
            since: "1.0",
            result: "document",
            refusals: &[
                (
                    Refused::Denied,
                    "The plugin lacks the permission, there is no such document, or it is out of its reach.",
                ),
                (Refused::Invalid, "The id is missing or is not one."),
            ],
            limits: &[("bodyCharacters", LONGEST_BODY as u64)],
        };

        fn examples() -> Vec<Example<DocRead>> {
            vec![Example {
                name: "A short note",
                args: json!({ "id": "4nnctnme-0354" }),
                value: DocRead {
                    card: DocCard {
                        id: "4nnctnme-0354".to_owned(),
                        title: Some("Trip to Valdivia".to_owned()),
                        folder: None,
                    },
                    body: Body {
                        text: "# Trip to Valdivia\n\nThe bus leaves at nine.\n".to_owned(),
                        cut: false,
                    },
                },
            }]
        }
    }
}
