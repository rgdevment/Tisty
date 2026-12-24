use serde_json::json;

use super::*;
use crate::calls::contract::{Described, Example, Text, Who};
use crate::calls::docs::Body;
use crate::calls::items::{A_WHILE_MS, MOST_AT_A_TIME};
use crate::calls::{Call, Refused};

const TASK: &str = "01JH2Z8Q4W3N7RV5KX0M9TCDEF";
const LIST: &str = "01JH2ZB7E5T8QH3MWK6XVN4D0R";
const STEP: &str = "01JH2ZC1S9PJ6FAGY2B8E7KTXM";
const NOTE: &str = "01JH2ZDQ3HW5R0V9N4CZ7MA6PS";
const PACE: &[(&str, u64)] = &[
    ("callsInAWhile", MOST_AT_A_TIME as u64),
    ("whileMs", A_WHILE_MS),
];
const TOO_MANY: &str = "It changed the tasks too many times in a while.";

fn card() -> TaskCard {
    TaskCard {
        id: TASK.to_owned(),
        title: "Vaccinate Rina".to_owned(),
        closed: false,
        list: Some(LIST.to_owned()),
        day: Some("2026-12-21T09:30".to_owned()),
        deadline: None,
        priority: Some(Priority::Do),
        tags: vec!["pets".to_owned()],
        part_of: None,
        closed_at: None,
        owner: Owner::Agent,
    }
}

impl TaskCard {
    pub(crate) fn example() -> Self {
        card()
    }
}

fn written() -> TaskWritten {
    TaskWritten {
        id: TASK.to_owned(),
    }
}

fn hand() -> Hand {
    Hand {
        at: "2026-12-21T18:08:00Z".to_owned(),
        by: Author::Plugin,
        via: Some("open-tasks".to_owned()),
        step: None,
    }
}

impl Described for TasksList {
    const TEXT: Text = Text {
        summary: "Lists the tasks the plugin reaches.",
        description: "Up to 500 at a time, oldest first. One that was dropped, or put out of sight, is never told. A list that is not there, or out of its reach, gives none.",
        who: Who::Tisty,
        since: "1.0",
        result: "tasks",
        refusals: &[
            (Refused::Denied, "The plugin lacks the permission."),
            (
                Refused::Invalid,
                "A day is not a whole day, or from and to go without status closed.",
            ),
        ],
        limits: &[("itemsAtOnce", 500)],
    };

    fn examples() -> Vec<Example<<Self as Call>::Value>> {
        vec![
            Example {
                name: "What is still to do in a list",
                args: json!({ "list": LIST }),
                value: Listed::whole(vec![card()]),
            },
            Example {
                name: "What was done in a week",
                args: json!({ "status": "closed", "from": "2026-12-14", "to": "2026-12-20" }),
                value: Listed::whole(Vec::new()),
            },
        ]
    }
}

impl Described for TasksGet {
    const MAY: &'static [&'static str] = &["docs.read"];
    const TEXT: Text = Text {
        summary: "Reads one task whole: its description, its steps and its page.",
        description: "An open one or a done one.",
        who: Who::Tisty,
        since: "1.0",
        result: "task",
        refusals: &[
            (Refused::Denied, "The plugin lacks the permission."),
            (
                Refused::Missing,
                "There is no such task, or it is out of the reach of the plugin.",
            ),
            (Refused::Invalid, "The id is missing or is not one."),
        ],
        limits: &[("pageCharacters", crate::calls::docs::LONGEST_BODY as u64)],
    };

    fn examples() -> Vec<Example<<Self as Call>::Value>> {
        vec![Example {
            name: "A task with one step",
            args: json!({ "id": TASK }),
            value: TaskRead {
                card: card(),
                description: Some("Bring her card.".to_owned()),
                steps: vec![StepCard {
                    id: STEP.to_owned(),
                    text: "Book the visit".to_owned(),
                    done: true,
                }],
                page: Some(Body {
                    text: "# Vaccinate Rina\n".to_owned(),
                    cut: false,
                }),
            },
        }]
    }
}

impl Described for TasksListLists {
    const TEXT: Text = Text {
        summary: "Lists the lists of tasks the plugin reaches.",
        description: "In the person's order. They come all at once.",
        who: Who::Tisty,
        since: "1.0",
        result: "lists",
        refusals: &[(Refused::Denied, "The plugin lacks the permission.")],
        limits: &[],
    };

    fn examples() -> Vec<Example<<Self as Call>::Value>> {
        vec![Example {
            name: "The only list",
            args: json!({}),
            value: Listed::whole(vec![ListCard {
                id: LIST.to_owned(),
                name: "Home".to_owned(),
                color: Some("green".to_owned()),
                archived: false,
            }]),
        }]
    }
}

impl Described for TasksCreate {
    const TEXT: Text = Text {
        summary: "Creates a task of the person's in a list the plugin reaches.",
        description: "From then on the plugin only leaves notes on it, as on any other of theirs. Tisty writes it as this computer's agent, signed by the plugin, and tells the person.",
        who: Who::Tisty,
        since: "1.0",
        result: "written",
        refusals: &[
            (Refused::Denied, "The plugin lacks the permission."),
            (
                Refused::Missing,
                "There is no such list, or it is out of the reach of the plugin.",
            ),
            (
                Refused::Invalid,
                "The title is missing, a limit is passed, or no list is named by a plugin kept to one.",
            ),
            (
                Refused::AgentsOff,
                "The person turned assistants off in Settings, Agents.",
            ),
            (
                Refused::Behind,
                "The person's computers do not run the same Tisty, and nothing is written until they do.",
            ),
            (Refused::Busy, TOO_MANY),
        ],
        limits: PACE,
    };

    fn examples() -> Vec<Example<<Self as Call>::Value>> {
        vec![Example {
            name: "A task with two steps",
            args: json!({ "title": "Vaccinate Rina", "steps": ["Book the visit", "Bring her card"], "day": "2026-12-21T09:30" }),
            value: written(),
        }]
    }
}

impl Described for TasksUpdate {
    const TEXT: Text = Text {
        summary: "Changes the title, the days or the list of a task an assistant owns.",
        description: "On one of the person's it answers unfit, also on those the plugin created. What is left out stays as it was. Asking for what it already says writes nothing. Tisty writes it as this computer's agent and tells the person.",
        who: Who::Tisty,
        since: "1.0",
        result: "written",
        refusals: &[
            (Refused::Denied, "The plugin lacks the permission."),
            (
                Refused::Unfit,
                "The task is the person's, where a plugin only leaves notes, or it was said done and waits for their answer.",
            ),
            (Refused::Locked, "The task is closed."),
            (
                Refused::Missing,
                "There is no such task, or it is out of the reach of the plugin.",
            ),
            (
                Refused::Invalid,
                "Nothing is asked to change, or a limit is passed.",
            ),
            (
                Refused::AgentsOff,
                "The person turned assistants off in Settings, Agents.",
            ),
            (
                Refused::Behind,
                "The person's computers do not run the same Tisty, and nothing is written until they do.",
            ),
            (Refused::Busy, TOO_MANY),
        ],
        limits: PACE,
    };

    fn examples() -> Vec<Example<<Self as Call>::Value>> {
        vec![Example {
            name: "A new day, and no deadline",
            args: json!({ "id": TASK, "day": "2026-12-22", "deadline": null }),
            value: written(),
        }]
    }
}

impl Described for TasksUpdateSteps {
    const TEXT: Text = Text {
        summary: "Adds, ticks and unticks the steps of a task an assistant owns.",
        description: "On one of the person's it answers unfit, also on those the plugin created. All in one go, or nothing.",
        who: Who::Tisty,
        since: "1.0",
        result: "written",
        refusals: &[
            (Refused::Denied, "The plugin lacks the permission."),
            (
                Refused::Unfit,
                "The task is the person's, where a plugin only leaves notes, or it was said done and waits for their answer.",
            ),
            (Refused::Locked, "The task is closed."),
            (
                Refused::Missing,
                "There is no such task, or it is out of the reach of the plugin.",
            ),
            (
                Refused::Invalid,
                "Nothing is asked, a limit is passed, or a step is not in the task.",
            ),
            (
                Refused::AgentsOff,
                "The person turned assistants off in Settings, Agents.",
            ),
            (
                Refused::Behind,
                "The person's computers do not run the same Tisty, and nothing is written until they do.",
            ),
            (Refused::Busy, TOO_MANY),
        ],
        limits: PACE,
    };

    fn examples() -> Vec<Example<<Self as Call>::Value>> {
        vec![Example {
            name: "One done and one more",
            args: json!({ "task": TASK, "tick": [STEP], "add": ["Ask for the next dose"] }),
            value: written(),
        }]
    }
}

impl Described for TasksAddNote {
    const TEXT: Text = Text {
        summary: "Leaves a note in a task's journal.",
        description: "Also on a task of the person's. Tisty writes it as this computer's agent and tells the person.",
        who: Who::Tisty,
        since: "1.0",
        result: "written",
        refusals: &[
            (Refused::Denied, "The plugin lacks the permission."),
            (Refused::Locked, "The task is closed."),
            (
                Refused::Missing,
                "There is no such task, or it is out of the reach of the plugin.",
            ),
            (Refused::Invalid, "The text is missing or passes its limit."),
            (
                Refused::AgentsOff,
                "The person turned assistants off in Settings, Agents.",
            ),
            (
                Refused::Behind,
                "The person's computers do not run the same Tisty, and nothing is written until they do.",
            ),
            (Refused::Busy, TOO_MANY),
        ],
        limits: PACE,
    };

    fn examples() -> Vec<Example<<Self as Call>::Value>> {
        vec![Example {
            name: "A short note",
            args: json!({ "task": TASK, "text": "The vet opens at nine." }),
            value: NoteWritten {
                id: NOTE.to_owned(),
            },
        }]
    }
}

impl Described for TasksListNotes {
    const ALSO: &'static [&'static str] = &["tasks.read"];
    const TEXT: Text = Text {
        summary: "Lists the notes in a task's journal.",
        description: "Newest first, each cut past 10,000 characters. A secret Tisty knows by its shape comes cut out.",
        who: Who::Tisty,
        since: "1.0",
        result: "notes",
        refusals: &[
            (Refused::Denied, "The plugin lacks either permission."),
            (
                Refused::Missing,
                "There is no such task, or it is out of the reach of the plugin.",
            ),
            (
                Refused::Invalid,
                "The id is not one, or after is not a note of that task.",
            ),
        ],
        limits: &[
            ("itemsAtOnce", super::journal::NOTES_AT_ONCE as u64),
            ("noteCharacters", super::journal::LONGEST_NOTE_SHOWN as u64),
        ],
    };

    fn examples() -> Vec<Example<<Self as Call>::Value>> {
        vec![Example {
            name: "One note",
            args: json!({ "task": TASK }),
            value: Listed::whole(vec![TaskNote {
                id: NOTE.to_owned(),
                body: Body {
                    text: "The vet opens at nine.".to_owned(),
                    cut: false,
                },
                replaced_by: None,
                hand: hand(),
            }]),
        }]
    }
}

impl Described for TasksListRecords {
    const ALSO: &'static [&'static str] = &["tasks.read"];
    const TEXT: Text = Text {
        summary: "Lists the pull requests, issues and pending items filed on a task.",
        description: "They come all at once.",
        who: Who::Tisty,
        since: "1.0",
        result: "records",
        refusals: &[
            (Refused::Denied, "The plugin lacks either permission."),
            (
                Refused::Missing,
                "There is no such task, or it is out of the reach of the plugin.",
            ),
            (Refused::Invalid, "The id is not one."),
        ],
        limits: &[],
    };

    fn examples() -> Vec<Example<<Self as Call>::Value>> {
        vec![Example {
            name: "One pull request",
            args: json!({ "task": TASK }),
            value: Listed::whole(vec![TaskRecord {
                id: NOTE.to_owned(),
                kind: RecordKind::Pr,
                stage: RecordStage::Open,
                title: "fix: open the calendar at nine".to_owned(),
                url: Some("https://github.com/you/calendar/pull/7".to_owned()),
                repo: Some("github.com/you/calendar".to_owned()),
                branch: Some("fix/opening-hour".to_owned()),
                commit: None,
                why: None,
                hand: hand(),
            }]),
        }]
    }
}
