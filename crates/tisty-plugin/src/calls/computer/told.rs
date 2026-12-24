use serde_json::json;

use super::*;
use crate::calls::Refused;
use crate::calls::contract::{Described, Example, Text, Who};

impl Described for SyncCheck {
    const TEXT: Text = Text {
        summary: "Tells how this computer syncs and when it last did.",
        description: "It never tells where, with whom or under which account.",
        who: Who::Tisty,
        since: "1.0",
        result: "state",
        refusals: &[(Refused::Denied, "The plugin lacks the permission.")],
        limits: &[],
    };

    fn examples() -> Vec<Example<<Self as Call>::Value>> {
        vec![Example {
            name: "Through a folder",
            args: json!({}),
            value: SyncState {
                mode: SyncMode::Folder,
                last_at: Some("2026-12-21T09:30:00Z".to_owned()),
            },
        }]
    }
}

impl Described for PlatformListWsl {
    const TEXT: Text = Text {
        summary: "Lists every Linux the person has on Windows.",
        description: "It reads what is registered and what runs, and starts none.",
        who: Who::Tisty,
        since: "1.0",
        result: "distros",
        refusals: &[
            (Refused::Denied, "The plugin lacks the permission."),
            (Refused::Absent, "This computer is not on Windows."),
        ],
        limits: &[],
    };

    fn examples() -> Vec<Example<<Self as Call>::Value>> {
        vec![Example {
            name: "One that is asleep",
            args: json!({}),
            value: Listed::whole(vec![WslDistro {
                id: "{6f1c2c0e-5a55-4b7e-9d37-0d3f4b9b8a10}".to_owned(),
                name: "Ubuntu-24.04".to_owned(),
                running: false,
            }]),
        }]
    }
}

impl Described for NetworkFetch {
    const TEXT: Text = Text {
        summary: "Sends a request to a host the person approved.",
        description: "Tisty sends it, since a frame reaches nothing by itself. A redirect is followed only to another approved host, and with a secret only to its own: to any other, the answer is the redirect itself, with its location. One that fails may have reached the host all the same, so think before sending it again.",
        who: Who::Tisty,
        since: "1.0",
        result: "answer",
        refusals: &[
            (
                Refused::Denied,
                "The plugin lacks the permission, or the host is not one the person approved.",
            ),
            (
                Refused::Invalid,
                "The address is not one, a header is Tisty's to say or passes a limit, GET or HEAD has a body, or the secret is not in the settings, is for another host, goes in a header the call already gives, or in one no server reads a key from.",
            ),
            (
                Refused::Unfit,
                "The person has not saved the secret, or saved it for another host.",
            ),
            (Refused::TooBig, "What it sends passes the limit."),
            (
                Refused::Busy,
                "Two requests of the plugin are under way, or four of every plugin together.",
            ),
            (
                Refused::Failed,
                "There was no whole answer within answerMs, or the host could not be reached.",
            ),
        ],
        limits: &[
            ("answerMs", 8_000),
            ("sentBytes", LONGEST_SENT as u64),
            ("headers", MOST_HEADERS as u64),
            ("requests", 2),
        ],
    };

    fn examples() -> Vec<Example<<Self as Call>::Value>> {
        let nothing = || Fetched {
            status: 200,
            headers: BTreeMap::from([("content-type".to_owned(), "application/json".to_owned())]),
            body: Body {
                text: "[]".to_owned(),
                cut: false,
            },
        };
        vec![
            Example {
                name: "A page that is there",
                args: json!({ "url": "https://api.example.com/stops", "headers": { "accept": "application/json" } }),
                value: nothing(),
            },
            Example {
                name: "With a secret the person saved",
                args: json!({ "url": "https://api.example.com/mine", "secret": { "as": "bearer", "setting": "token" } }),
                value: nothing(),
            },
        ]
    }
}
