use serde_json::json;

use super::*;
use crate::calls::contract::{Described, Example, Text, Who};
use crate::calls::docs::{Body, MOST_BYTES};
use crate::calls::{Answer, Refused};

const PATTERN: &str = "{home}/.notes/**";
const FILE: &str = "{home}/.notes/today.md";
const OTHER: &str = "{home}/.notes/old.md";
const DOC: &str = "2026-10-04-today.md";

const NOT_APPROVED: (Refused, &str) = (
    Refused::Unapproved,
    "The person has not approved a name that reaches the file.",
);
const NOT_A_NAME: &str = "The file is not named from a base Tisty knows, such as {home}.";
const NOT_ONE_BY_ONE: &str =
    "The changes are none, too many or not well formed, or two name the same file.";
const ONE_ALONE: &str = "Of one file alone: something is wrong with the file there, without saying what, its document may not go there, the document holds a password or a key Tisty knows, or the plugin never wrote the file it would take away.";

impl Described for LinkedListArgs {
    const TEXT: Text = Text {
        summary: "Lists the files outside Tisty the person approved for the plugin on this computer.",
        description: "It follows no link. A name the system keeps from Tisty comes in barred, and with nothing left to list the call is refused instead.",
        who: Who::Tisty,
        since: "1.0",
        result: "files",
        refusals: &[
            (Refused::Denied, "The plugin lacks the permission."),
            (
                Refused::Barred,
                "The system does not let Tisty into any of the approved places.",
            ),
        ],
        limits: &[("files", MOST_FILES as u64)],
    };

    fn examples() -> Vec<Example<LinkedList>> {
        vec![Example {
            name: "Two files of one folder",
            args: json!({}),
            value: LinkedList {
                items: vec![
                    LinkedFile {
                        path: OTHER.to_owned(),
                        bytes: 912,
                    },
                    LinkedFile {
                        path: FILE.to_owned(),
                        bytes: 1_204,
                    },
                ],
                more: false,
                barred: Vec::new(),
            },
        }]
    }
}

impl Described for LinkedGet {
    const TEXT: Text = Text {
        summary: "Reads a file outside Tisty the person approved.",
        description: "It is judged on the file as it stands then, not on an earlier list.",
        who: Who::Tisty,
        since: "1.0",
        result: "file",
        refusals: &[
            (Refused::Denied, "The plugin lacks the permission."),
            (Refused::Changed, "The file changed while it was read."),
            (
                Refused::Unfit,
                "A link lies on the way, it is not UTF-8 text, or it holds a password or a key Tisty knows.",
            ),
            (
                Refused::Invalid,
                "The path is missing or names no base Tisty knows.",
            ),
            NOT_APPROVED,
            (Refused::Missing, "There is no such file."),
            (Refused::TooBig, "The file passes the limit."),
            (
                Refused::Barred,
                "The system does not let Tisty through to it.",
            ),
        ],
        limits: &[("fileBytes", MOST_BYTES)],
    };

    fn examples() -> Vec<Example<LinkedText>> {
        vec![Example {
            name: "A short file",
            args: json!({ "path": FILE }),
            value: LinkedText {
                path: FILE.to_owned(),
                body: Body {
                    text: "Buy the tickets.\n".to_owned(),
                    cut: false,
                },
            },
        }]
    }
}

impl Described for LinkedCheck {
    const OR: &'static [&'static str] = &["linked.read", "linked.write", "linked.resolve"];
    const TEXT: Text = Text {
        summary: "Tells how the files the plugin wrote outside Tisty stand.",
        description: "It never says a word, a size or a print of what the file holds now. A file the person no longer approves is left out.",
        who: Who::Tisty,
        since: "1.0",
        result: "files",
        refusals: &[
            (
                Refused::Denied,
                "The plugin has none of the permissions over files outside Tisty.",
            ),
            (Refused::Invalid, NOT_A_NAME),
            NOT_APPROVED,
        ],
        limits: &[],
    };

    fn examples() -> Vec<Example<Listed<LinkedStatus>>> {
        vec![Example {
            name: "One the person changed outside",
            args: json!({ "path": FILE }),
            value: Listed::whole(vec![LinkedStatus {
                path: FILE.to_owned(),
                doc: Some(DOC.to_owned()),
                state: LinkedState::Outside {
                    mine: true,
                    gone: false,
                },
                copies: vec![LinkedBackup {
                    copy: 1,
                    bytes: 1_180,
                    pinned: false,
                    saved_at: Some("2026-10-04T09:12:00Z".to_owned()),
                }],
            }]),
        }]
    }
}

impl Described for LinkedAsk {
    const ASKS_THE_PERSON: bool = true;
    const OR: &'static [&'static str] = &["linked.read", "linked.write", "linked.resolve"];
    const TEXT: Text = Text {
        summary: "Asks the person for files outside Tisty the manifest names, and waits for their answer.",
        description: "Once for a click or a key in the view that asks, within a second, or while one of its commands runs; a yes makes room for one more. It answers at once when there is nothing left to ask. A no stands until Tisty opens again, and so does a name the person left out or took back. The plugin learns which names it may use, never where they are.",
        who: Who::Window,
        since: "1.0",
        result: "approved",
        refusals: &[
            (
                Refused::Denied,
                "The plugin has none of the permissions over files outside Tisty, or no click or key of the person, nor a command they ran, is behind the call.",
            ),
            (
                Refused::Invalid,
                "One of the names is not in the manifest, or they are too many.",
            ),
        ],
        limits: &[("names", targets::MOST as u64)],
    };

    fn examples() -> Vec<Example<LinkedApproved>> {
        vec![Example {
            name: "The person approved the only one",
            args: json!({ "patterns": [PATTERN] }),
            value: LinkedApproved {
                answer: Answer::Done,
                approved: vec![PATTERN.to_owned()],
            },
        }]
    }
}

const CHANGES: &[(&str, u64)] = &[
    ("files", MOST_CHANGES as u64),
    ("togetherBytes", MOST_TOGETHER_BYTES as u64),
    ("eachFileTogetherBytes", MOST_THERE_BYTES as u64),
    ("documentBytes", MOST_BYTES),
];

impl Described for LinkedPropose {
    const MAY: &'static [&'static str] = &["docs.read"];
    const ASKS_THE_PERSON: bool = true;
    const TEXT: Text = Text {
        summary: "Asks the person to write documents into files outside Tisty, or to take away files the plugin wrote.",
        description: "Tisty works out the bytes and shows what changes; the plugin learns only how each file ended. All go in one question, where the person may leave out any of them, and one that cannot be written stops no other. One alone that cannot be asked for is refused as a call; one that was ends as done, declined or failed, and its item tells why. It is asked for as linked.ask is. A change the person said no to is not asked for again, and after three noes in a row nothing is until Tisty opens again: both are answered as declined.",
        who: Who::Window,
        since: "1.0",
        result: "changed",
        refusals: &[
            (
                Refused::Denied,
                "The plugin lacks the permission, or no click or key of the person, nor a command they ran, is behind the call.",
            ),
            (Refused::Invalid, NOT_ONE_BY_ONE),
            NOT_APPROVED,
            (Refused::Unfit, ONE_ALONE),
            (
                Refused::TooBig,
                "Of one file alone: its document is too large to show or to write.",
            ),
            (
                Refused::Missing,
                "Of one file alone: its document cannot be read, or is out of the reach of the plugin.",
            ),
            (
                Refused::Barred,
                "Of one file alone: the system does not let Tisty through to it.",
            ),
        ],
        limits: CHANGES,
    };

    fn examples() -> Vec<Example<LinkedChanged>> {
        vec![Example {
            name: "One written, and one the person left out",
            args: json!({ "changes": [
                { "path": FILE, "do": "write", "doc": DOC },
                { "path": OTHER, "do": "delete" },
            ] }),
            value: LinkedChanged {
                answer: LinkedOutcome::Done,
                items: vec![
                    LinkedEnded {
                        path: FILE.to_owned(),
                        answer: LinkedAnswer::Done,
                    },
                    LinkedEnded {
                        path: OTHER.to_owned(),
                        answer: LinkedAnswer::Declined,
                    },
                ],
            },
        }]
    }
}

impl Described for LinkedResolve {
    const MAY: &'static [&'static str] = &["docs.read", "docs.write"];
    const ASKS_THE_PERSON: bool = true;
    const TEXT: Text = Text {
        summary: "Asks the person to settle files the plugin wrote that moved outside Tisty.",
        description: "They are asked for, and end, as those of linked.propose. To write the document over the file again, propose it. Leaving a file as it is, with neither, asks nothing.",
        who: Who::Window,
        since: "1.0",
        result: "changed",
        refusals: &[
            (
                Refused::Denied,
                "The plugin lacks the permission, or no click or key of the person, nor a command they ran, is behind the call.",
            ),
            (Refused::Invalid, NOT_ONE_BY_ONE),
            NOT_APPROVED,
            (
                Refused::Unfit,
                "Of one file alone: the plugin never wrote it, or something is wrong with the file there or its document may not take it, without saying which.",
            ),
            (
                Refused::Missing,
                "Of one file alone: there is no copy with that number, or the document its words would go into cannot be read, or is out of the reach of docs.write.",
            ),
            (
                Refused::TooBig,
                "Of one file alone: the copy passes the limit.",
            ),
            (
                Refused::Barred,
                "Of one file alone: the system does not let Tisty through to it.",
            ),
        ],
        limits: CHANGES,
    };

    fn examples() -> Vec<Example<LinkedChanged>> {
        vec![Example {
            name: "What the file says now, into its document",
            args: json!({ "changes": [{ "path": FILE, "keep": "file" }] }),
            value: LinkedChanged {
                answer: LinkedOutcome::Done,
                items: vec![LinkedEnded {
                    path: FILE.to_owned(),
                    answer: LinkedAnswer::Done,
                }],
            },
        }]
    }
}
