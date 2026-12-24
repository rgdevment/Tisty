use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::json;

use super::contract::{Described, Example, Text, Who};
use super::{Call, Lacks, Maybe, Refused};
use crate::share::{LONGEST_LINK, LONGEST_SHARE, LONGEST_TEXT, LONGEST_TITLE};

const ANSWERED_WITHIN_MS: u64 = 60_000;
const LONGEST_DOC: usize = 200;
const DOC: &str = "4nnctnme-0341";
const SHARE: &str = "b7Qx2";
const LINK: &str = "https://share.example.com/b7Qx2";

const LATER: (Refused, &str) = (
    Refused::Busy,
    "The service asks to slow down. data.untilAt may say when to try again.",
);
const OFF: (Refused, &str) = (
    Refused::Absent,
    "The service is not there now. data.untilAt may say when to try again.",
);

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ShareCreate {
    #[schemars(description = "The id of the document, as docs.list gives it.", length(min = 1, max = LONGEST_DOC))]
    pub doc: String,
    #[schemars(description = "What the document is called.", length(max = LONGEST_TITLE))]
    pub title: String,
    #[schemars(
        description = "The document as Markdown, not encrypted by Tisty.",
        length(max = LONGEST_TEXT)
    )]
    pub text: String,
    #[serde(default)]
    #[schemars(
        description = "How many days the person wants it to last. Left out, the plugin decides."
    )]
    pub ttl_days: Maybe<u32>,
    #[serde(default)]
    #[schemars(
        description = "The share the plugin already holds of this document, which this one takes the place of.",
        length(min = 1, max = LONGEST_SHARE)
    )]
    pub share: Maybe<String>,
}

#[derive(Debug, Serialize, JsonSchema)]
#[schemars(description = "What the plugin shared.")]
pub struct ShareMade {
    #[schemars(
        description = "The plugin's own name for the share, which Tisty gives back in the other calls.",
        length(min = 1, max = LONGEST_SHARE)
    )]
    pub share: String,
    #[schemars(
        description = "An https address with no port and no user, on a host approved for network.fetch. Tisty refuses any other.",
        length(max = LONGEST_LINK)
    )]
    pub link: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ShareRenew {
    #[schemars(
        description = "The share, as the plugin named it.",
        length(min = 1, max = LONGEST_SHARE)
    )]
    pub share: String,
}

#[derive(Debug, Serialize, JsonSchema)]
#[schemars(description = "Where a share is now.")]
pub struct ShareRenewed {
    #[schemars(
        description = "An address held to the same as the one of share.create.",
        length(max = LONGEST_LINK)
    )]
    pub link: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ShareDelete {
    #[schemars(
        description = "The share, as the plugin named it.",
        length(min = 1, max = LONGEST_SHARE)
    )]
    pub share: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ShareCheck {
    #[schemars(
        description = "The share, as the plugin named it.",
        length(min = 1, max = LONGEST_SHARE)
    )]
    pub share: String,
}

#[derive(Debug, Serialize, JsonSchema)]
#[schemars(description = "How a share stands.")]
pub struct ShareStanding {
    #[schemars(description = "Whether its link still opens the document.")]
    pub live: bool,
}

#[derive(Debug, Serialize, JsonSchema)]
#[schemars(description = "Which limit was reached.")]
#[serde(rename_all = "kebab-case")]
pub enum FullKind {
    #[schemars(description = "What the person may share in a while.")]
    Quota,
    #[schemars(description = "What the service holds.")]
    Full,
}

#[derive(Debug, Serialize, JsonSchema)]
#[schemars(description = "What a plugin tells when a limit keeps it from sharing.")]
#[serde(rename_all = "camelCase")]
pub struct FullData {
    #[schemars(description = "Which limit it is.")]
    pub kind: FullKind,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(
        with = "String",
        description = "The instant to try again, as 2026-12-21T18:08:00Z."
    )]
    pub until_at: Option<String>,
}

#[derive(Debug, Serialize, JsonSchema)]
#[schemars(
    description = "What comes with something that is not here: what Tisty lacks, or when a plugin can share again."
)]
#[serde(rename_all = "camelCase")]
pub struct AbsentData {
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(
        with = "Lacks",
        description = "What Tisty lacks, when it is Tisty that refuses."
    )]
    pub lacks: Option<Lacks>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(
        with = "String",
        description = "The instant to try again, as 2026-12-21T18:08:00Z, when it is the plugin that refuses."
    )]
    pub until_at: Option<String>,
}

#[derive(Debug, Serialize, JsonSchema)]
#[schemars(description = "What a plugin tells when it cannot share for now.")]
#[serde(rename_all = "camelCase")]
pub struct LaterData {
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(
        with = "String",
        description = "The instant to try again, as 2026-12-21T18:08:00Z."
    )]
    pub until_at: Option<String>,
}

impl Call for ShareCreate {
    const NAME: &'static str = "share.create";
    type Value = ShareMade;
}

impl Described for ShareCreate {
    const MAY: &'static [&'static str] = &["network.fetch"];
    const TEXT: Text = Text {
        summary: "Asks the plugin to share a document the person sends through it.",
        description: "It comes once the person picks the plugin in the Share dialog and reads what leaves. Sent again, it brings the share it takes the place of.",
        who: Who::Plugin,
        since: "1.0",
        result: "shared",
        refusals: &[
            (
                Refused::TooBig,
                "The document is larger than the service takes.",
            ),
            (
                Refused::Full,
                "A limit was reached. data.kind says which, and data.untilAt may say when to try again.",
            ),
            LATER,
            OFF,
        ],
        limits: &[("timeoutMs", ANSWERED_WITHIN_MS)],
    };

    fn examples() -> Vec<Example<ShareMade>> {
        let shared = || ShareMade {
            share: SHARE.to_owned(),
            link: LINK.to_owned(),
        };
        vec![
            Example {
                name: "A document for a week",
                args: json!({ "doc": DOC, "title": "Trip to Valdivia", "text": "# Trip to Valdivia\n", "ttlDays": 7 }),
                value: shared(),
            },
            Example {
                name: "The same document, sent again",
                args: json!({ "doc": DOC, "title": "Trip to Valdivia", "text": "# Trip to Valdivia\n\nBy train.\n", "share": SHARE }),
                value: shared(),
            },
        ]
    }
}

impl Call for ShareRenew {
    const NAME: &'static str = "share.renew";
    type Value = ShareRenewed;
}

impl Described for ShareRenew {
    const MAY: &'static [&'static str] = &["network.fetch"];
    const TEXT: Text = Text {
        summary: "Asks the plugin to make a share last longer.",
        description: "The document is not sent again.",
        who: Who::Plugin,
        since: "1.0",
        result: "renewed",
        refusals: &[
            (
                Refused::Full,
                "A limit was reached. data.kind says which, and data.untilAt may say when to try again.",
            ),
            LATER,
            OFF,
        ],
        limits: &[("timeoutMs", ANSWERED_WITHIN_MS)],
    };

    fn examples() -> Vec<Example<ShareRenewed>> {
        vec![Example {
            name: "A share that was about to end",
            args: json!({ "share": SHARE }),
            value: ShareRenewed {
                link: LINK.to_owned(),
            },
        }]
    }
}

impl Call for ShareDelete {
    const NAME: &'static str = "share.delete";
    type Value = ();
}

impl Described for ShareDelete {
    const MAY: &'static [&'static str] = &["network.fetch"];
    const TEXT: Text = Text {
        summary: "Asks the plugin to stop a share, so its link opens nothing.",
        description: "It is asked even of a plugin that lost its hosts, and then network.fetch answers denied. Answer only once the service stopped it, since Tisty forgets the share: refuse it as busy when you could not. A share the service no longer holds is stopped already: answer as done.",
        who: Who::Plugin,
        since: "1.0",
        result: "nothing",
        refusals: &[LATER, OFF],
        limits: &[("timeoutMs", ANSWERED_WITHIN_MS)],
    };

    fn examples() -> Vec<Example<()>> {
        vec![Example {
            name: "A share the person stops",
            args: json!({ "share": SHARE }),
            value: (),
        }]
    }
}

impl Call for ShareCheck {
    const NAME: &'static str = "share.check";
    type Value = ShareStanding;
}

impl Described for ShareCheck {
    const TEXT: Text = Text {
        summary: "Asks the plugin whether a share is still there.",
        description: "It changes nothing.",
        who: Who::Plugin,
        since: "1.0",
        result: "standing",
        refusals: &[LATER, OFF],
        limits: &[("timeoutMs", ANSWERED_WITHIN_MS)],
    };

    fn examples() -> Vec<Example<ShareStanding>> {
        vec![Example {
            name: "A share that ended",
            args: json!({ "share": SHARE }),
            value: ShareStanding { live: false },
        }]
    }
}
