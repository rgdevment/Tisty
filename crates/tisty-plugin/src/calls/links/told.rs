use serde_json::json;

use super::cards::{Guess, LinkGroup, Near, Node, NodeKind, NodeState, UsedFile};
use super::*;
use crate::calls::Refused;
use crate::calls::contract::{Described, Example, Text, Who};

const DOC: &str = "4nnctnme-0354";
const TASK: &str = "01JH2Z8Q4W3N7RV5KX0M9TCDEF";
const FILE: &str = "attachments/ticket-1a2b3c4d.pdf";
const LIST: &str = "01JH2ZB7E5T8QH3MWK6XVN4D0R";

impl Described for LinksGetNetwork {
    const TEXT: Text = Text {
        summary: "Reads the links between the tasks and the documents the plugin reaches.",
        description: "With the tags and the files beside them. It is null while Tisty has not read the links yet.",
        who: Who::Tisty,
        since: "1.0",
        result: "network",
        refusals: &[
            (Refused::Denied, "The plugin lacks the permission."),
            (Refused::Invalid, "near is empty, too long or not a text."),
        ],
        limits: &[("nodes", 12_000), ("edges", 40_000)],
    };

    fn examples() -> Vec<Example<<Self as Call>::Value>> {
        vec![Example {
            name: "A task that cites a document",
            args: json!({}),
            value: Some(Network {
                nodes: vec![
                    Node {
                        id: TASK.to_owned(),
                        kind: NodeKind::Task,
                        title: "Buy the tickets".to_owned(),
                        group: Some(LIST.to_owned()),
                        state: Some(NodeState::Open),
                        day: Some("2026-12-21".to_owned()),
                    },
                    Node {
                        id: DOC.to_owned(),
                        kind: NodeKind::Doc,
                        title: "Trip to Valdivia".to_owned(),
                        group: None,
                        state: Some(NodeState::Open),
                        day: Some("2026-12-20".to_owned()),
                    },
                ],
                edges: vec![[0, 1, 0]],
                near: Some(0),
                left_out: None,
                guessed: vec![Guess {
                    from: 0,
                    to: 1,
                    score: 0.62,
                    shared: vec!["valdivia".to_owned()],
                }],
                groups: vec![LinkGroup {
                    id: LIST.to_owned(),
                    name: "Travel".to_owned(),
                    color: Some("green".to_owned()),
                    agents: false,
                }],
            }),
        }]
    }
}

impl Described for LinksGetCard {
    const TEXT: Text = Text {
        summary: "Reads what is beside one task or document.",
        description: "It names only what the plugin reaches. It is null for a tag or a file, and while Tisty has not read the links yet.",
        who: Who::Tisty,
        since: "1.0",
        result: "card",
        refusals: &[
            (Refused::Denied, "The plugin lacks the permission."),
            (
                Refused::Missing,
                "There is no such thing, or it is out of the reach of the plugin.",
            ),
            (Refused::Invalid, "The id is missing, empty or too long."),
        ],
        limits: &[("decisions", 60)],
    };

    fn examples() -> Vec<Example<<Self as Call>::Value>> {
        vec![Example {
            name: "A short document",
            args: json!({ "id": DOC }),
            value: Some(LinkCard {
                bytes: Some(47),
                lines: Some(3),
                words: Some(8),
                files: vec![UsedFile {
                    id: FILE.to_owned(),
                    shows: Some("The ticket".to_owned()),
                }],
                cited_by: vec![Near {
                    id: TASK.to_owned(),
                    kind: NodeKind::Task,
                    title: "Buy the tickets".to_owned(),
                    state: Some(NodeState::Open),
                }],
                address: Some(format!("tisty://doc/trip-to-valdivia?id={DOC}")),
                ..LinkCard::bare(
                    DOC.to_owned(),
                    NodeKind::Doc,
                    "Trip to Valdivia".to_owned(),
                    NodeState::Open,
                )
            }),
        }]
    }
}

impl Described for LinksGetFile {
    const TEXT: Text = Text {
        summary: "Reads the size of a file beside something the plugin reaches.",
        description: "",
        who: Who::Tisty,
        since: "1.0",
        result: "file",
        refusals: &[
            (Refused::Denied, "The plugin lacks the permission."),
            (
                Refused::Missing,
                "There is no such thing, or it is out of the reach of the plugin.",
            ),
            (Refused::Invalid, "The id is missing, empty or too long."),
        ],
        limits: &[],
    };

    fn examples() -> Vec<Example<<Self as Call>::Value>> {
        vec![Example {
            name: "A ticket",
            args: json!({ "id": FILE }),
            value: FileFacts {
                bytes: 48_213,
                changed_at: Some("2026-12-20T15:04:05Z".to_owned()),
            },
        }]
    }
}

impl Described for LinksGetPreview {
    const TEXT: Text = Text {
        summary: "Reads a small picture of a file beside something the plugin reaches.",
        description: "Tisty draws it anew from the picture, and never hands over the file. It is null for what is no picture, for one Tisty cannot draw anew, as an SVG or an AVIF, and for a file that is not on this computer.",
        who: Who::Tisty,
        since: "1.0",
        result: "preview",
        refusals: &[
            (Refused::Denied, "The plugin lacks the permission."),
            (
                Refused::Missing,
                "There is no such thing, or it is out of the reach of the plugin.",
            ),
            (Refused::Invalid, "The id is missing, empty or too long."),
            (
                Refused::Barred,
                "The system does not let Tisty into the folder that holds it.",
            ),
        ],
        limits: &[("widthMost", 640)],
    };

    fn examples() -> Vec<Example<<Self as Call>::Value>> {
        vec![Example {
            name: "What is no picture",
            args: json!({ "id": FILE }),
            value: None,
        }]
    }
}
