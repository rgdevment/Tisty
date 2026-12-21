use serde::{Deserialize, Serialize};

use super::{Call, Id};

pub const LONGEST_BODY: usize = 200_000;

#[derive(Debug, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
pub struct DocsRead {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The id of the document, as docs.list gives it.")
    )]
    pub id: Id,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "A document, without its words.")
)]
pub struct DocCard {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The id of the document.")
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
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The id of the document it is a page of, or null: it is none's, or the plugin may not read that one."
        )
    )]
    pub page_of: Option<String>,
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
    schemars(description = "Why an assistant left a mark, waiting for the person.")
)]
pub struct IdeaMark {
    #[cfg_attr(feature = "contract", schemars(description = "When it was left."))]
    pub at: String,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "What the assistant said.")
    )]
    pub said: String,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The assistant that left it.")
    )]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub via: Option<String>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "Why it asks for a look.")
    )]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    #[cfg_attr(
        feature = "contract",
        schemars(description = "What it points to in its place.")
    )]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instead: Option<String>,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
#[cfg_attr(
    feature = "contract",
    derive(schemars::JsonSchema),
    schemars(description = "An idea with a mark on it.")
)]
pub struct MarkedIdea {
    #[cfg_attr(
        feature = "contract",
        schemars(description = "The heading of the idea.")
    )]
    pub heading: String,
    #[cfg_attr(feature = "contract", schemars(description = "What the idea says."))]
    pub text: String,
    #[cfg_attr(feature = "contract", schemars(description = "The mark on it."))]
    pub mark: IdeaMark,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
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
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "Names these exact words, for docs.update to change them only while they stand. Left out when the body is cut."
        )
    )]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub print: Option<String>,
    #[cfg_attr(
        feature = "contract",
        schemars(
            description = "The ideas on it an assistant left a mark on, waiting for the person. Left out when there are none."
        )
    )]
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ideas_flagged: Vec<MarkedIdea>,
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
                args: json!({ "id": "01JH2Z8Q4W3N7RV5KX0M9TCDEF" }),
                value: DocRead {
                    card: DocCard {
                        id: "01JH2Z8Q4W3N7RV5KX0M9TCDEF".to_owned(),
                        title: Some("Trip to Valdivia".to_owned()),
                        folder: None,
                        page_of: None,
                    },
                    body: Body {
                        text: "# Trip to Valdivia\n\nThe bus leaves at nine.\n".to_owned(),
                        cut: false,
                    },
                    print: Some(
                        "5f2c1b7a9d3e4f60a1b2c3d4e5f60718293a4b5c6d7e8f90a1b2c3d4e5f60718"
                            .to_owned(),
                    ),
                    ideas_flagged: Vec::new(),
                },
            }]
        }
    }
}
