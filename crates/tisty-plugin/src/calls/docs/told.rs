use serde_json::json;

use super::*;
use crate::calls::Refused;
use crate::calls::contract::{Described, Example, Text, Who};

const DOC: &str = "4nnctnme-0354";
const FOLDER: &str = "01JH2ZB7E5T8QH3MWK6XVN4D0R";
const PRINT: &str = "5f2c1b7a9d3e4f60a1b2c3d4e5f60718293a4b5c6d7e8f90a1b2c3d4e5f60718";

fn card() -> DocCard {
    DocCard {
        id: DOC.to_owned(),
        title: Some("Trip to Valdivia".to_owned()),
        folder: None,
        page_of: None,
        kind: "doc".to_owned(),
        tags: vec!["travel".to_owned()],
        language: Some("en".to_owned()),
        created_at: Some("2026-12-01T12:00:00Z".to_owned()),
        changed_at: Some("2026-12-21T18:08:00Z".to_owned()),
        locked: false,
        archived: false,
        flagged: false,
    }
}

impl DocCard {
    pub(crate) fn example() -> Self {
        card()
    }
}

fn written() -> DocWritten {
    DocWritten {
        id: DOC.to_owned(),
        print: PRINT.to_owned(),
    }
}

impl Described for DocsList {
    const MAY: &'static [&'static str] = &["docs.locked"];
    const TEXT: Text = Text {
        summary: "Lists the documents the plugin reaches.",
        description: "Up to 500 at a time, oldest first, without their words. A locked or archived one comes only with docs.locked. A folder that is not there, or out of its reach, gives none.",
        who: Who::Tisty,
        since: "1.0",
        result: "documents",
        refusals: &[
            (Refused::Denied, "The plugin lacks the permission."),
            (
                Refused::Invalid,
                "The folder is not an id, or after is not what next said.",
            ),
        ],
        limits: &[("itemsAtOnce", 500)],
    };

    fn examples() -> Vec<Example<<Self as Call>::Value>> {
        vec![Example {
            name: "The documents of a folder",
            args: json!({ "folder": FOLDER }),
            value: Listed::whole(vec![DocCard {
                folder: Some(FOLDER.to_owned()),
                ..card()
            }]),
        }]
    }
}

impl Described for DocsGet {
    const MAY: &'static [&'static str] = &["docs.locked"];
    const TEXT: Text = Text {
        summary: "Reads one document the plugin reaches.",
        description: "A locked or archived document is read only with docs.locked.",
        who: Who::Tisty,
        since: "1.0",
        result: "document",
        refusals: &[
            (Refused::Denied, "The plugin lacks the permission."),
            (
                Refused::Behind,
                "The words of the document have not come down to this computer yet.",
            ),
            (
                Refused::Invalid,
                "The id is missing, empty or too long, or after is not what next said.",
            ),
            (
                Refused::Missing,
                "There is no such document, it is out of the reach of the plugin, or its words are not on this computer.",
            ),
            (Refused::TooBig, "The document is larger than Tisty opens."),
        ],
        limits: &[("bodyCharacters", LONGEST_BODY as u64)],
    };

    fn examples() -> Vec<Example<<Self as Call>::Value>> {
        vec![Example {
            name: "A short note",
            args: json!({ "id": DOC }),
            value: DocRead {
                card: card(),
                body: Body {
                    text: "# Trip to Valdivia\n\nThe bus leaves at nine.\n".to_owned(),
                    cut: false,
                },
                next: None,
                print: Some(PRINT.to_owned()),
                ideas_flagged: Vec::new(),
            },
        }]
    }
}

impl Described for DocsListFolders {
    const TEXT: Text = Text {
        summary: "Lists the folders the plugin reaches.",
        description: "In the person's order. With docs.private alone, the ones that hold a document of its type.",
        who: Who::Tisty,
        since: "1.0",
        result: "folders",
        refusals: &[(Refused::Denied, "The plugin lacks the permission.")],
        limits: &[],
    };

    fn examples() -> Vec<Example<<Self as Call>::Value>> {
        vec![Example {
            name: "The only folder",
            args: json!({}),
            value: Listed::whole(vec![FolderCard {
                id: FOLDER.to_owned(),
                name: "Travel".to_owned(),
                parent: None,
                icon: None,
                color: Some("green".to_owned()),
            }]),
        }]
    }
}

impl Described for DocsUpdate {
    const TEXT: Text = Text {
        summary: "Puts a text in place of all a document says.",
        description: "Only while print names what it says now. Tisty keeps what it said before in its history, and tells the person unless the entry is their own.",
        who: Who::Tisty,
        since: "1.0",
        result: "written",
        refusals: &[
            (Refused::Denied, "The plugin lacks the permission."),
            (
                Refused::Missing,
                "There is no such document, or it is out of the reach of the plugin.",
            ),
            (
                Refused::Invalid,
                "The text is empty or has control characters, or an entry in it is too long.",
            ),
            (
                Refused::Changed,
                "The document says something else than print names. What it says now is in data.print.",
            ),
            (
                Refused::Locked,
                "The document, or what holds it, is locked or archived.",
            ),
            (Refused::TooBig, "The document would pass 500 KB."),
            (
                Refused::Unfit,
                "The document also lives outside Tisty, waits for the person to keep a shorter version, takes only entries, or would turn into another type.",
            ),
            (
                Refused::Busy,
                "The document is being written by someone else right now.",
            ),
            (
                Refused::Behind,
                "The person's computers do not run the same Tisty, and nothing is written until they do.",
            ),
        ],
        limits: &[("documentBytes", MOST_BYTES)],
    };

    fn examples() -> Vec<Example<<Self as Call>::Value>> {
        vec![Example {
            name: "A line more",
            args: json!({ "id": DOC, "print": PRINT, "text": "# Trip to Valdivia\n\nThe bus leaves at ten.\n" }),
            value: written(),
        }]
    }
}

impl Described for DocsAppend {
    const TEXT: Text = Text {
        summary: "Adds a text at the end of a document.",
        description: "Tisty keeps what it said before in its history, and tells the person unless the entry is their own.",
        who: Who::Tisty,
        since: "1.0",
        result: "written",
        refusals: &[
            (Refused::Denied, "The plugin lacks the permission."),
            (
                Refused::Missing,
                "There is no such document, or it is out of the reach of the plugin.",
            ),
            (
                Refused::Invalid,
                "The text is empty or has control characters.",
            ),
            (
                Refused::Locked,
                "The document, or what holds it, is locked or archived.",
            ),
            (Refused::TooBig, "The document would pass 500 KB."),
            (
                Refused::Unfit,
                "The document also lives outside Tisty, waits for the person to keep a shorter version, takes only entries, or would turn into another type.",
            ),
            (
                Refused::Busy,
                "The document is being written by someone else right now.",
            ),
            (
                Refused::Behind,
                "The person's computers do not run the same Tisty, and nothing is written until they do.",
            ),
        ],
        limits: &[("documentBytes", MOST_BYTES)],
    };

    fn examples() -> Vec<Example<<Self as Call>::Value>> {
        vec![Example {
            name: "One more line",
            args: json!({ "id": DOC, "text": "Take the blue bag." }),
            value: written(),
        }]
    }
}

impl Described for DocsAddEntry {
    const TEXT: Text = Text {
        summary: "Adds an entry to a type, the way that type is written.",
        description: "Under today for a type written by days, or one more for a type written by entries. Through a plugin that comes with Tisty an entry is the person's own word; through any other it is the plugin's, and in the diary its words go under the minute and the plugin's name. An idea or a note holds up to 140 characters.",
        who: Who::Tisty,
        since: "1.0",
        result: "written",
        refusals: &[
            (Refused::Denied, "The plugin lacks the permission."),
            (
                Refused::Missing,
                "The type is out of the reach of the plugin.",
            ),
            (
                Refused::TooBig,
                "The text is longer than an entry of the type may be.",
            ),
            (
                Refused::Invalid,
                "There is no such type, the text is empty, title is missing where the type asks for it, or note goes with a type not written by days.",
            ),
            (
                Refused::Behind,
                "Another of the person's computers may hold something newer of this type.",
            ),
            (
                Refused::Locked,
                "The document, or what holds it, is locked or archived.",
            ),
            (
                Refused::Unfit,
                "The type takes no entries, or its document also lives outside Tisty or cannot grow more.",
            ),
            (
                Refused::Busy,
                "The document is being written by someone else right now.",
            ),
        ],
        limits: &[],
    };

    fn examples() -> Vec<Example<<Self as Call>::Value>> {
        vec![Example {
            name: "An idea",
            args: json!({ "kind": "ideas", "title": "Ideas", "text": "A map of every bus stop." }),
            value: written(),
        }]
    }
}

impl Described for DocsCreate {
    const TEXT: Text = Text {
        summary: "Creates a document in a folder the plugin reaches, or loose.",
        description: "Loose is only for a plugin that reaches every document: one kept to a folder has to name it. Tisty tells the person.",
        who: Who::Tisty,
        since: "1.0",
        result: "written",
        refusals: &[
            (Refused::Denied, "The plugin lacks the permission."),
            (
                Refused::Missing,
                "There is no such folder, or it is out of the reach of the plugin.",
            ),
            (
                Refused::Invalid,
                "The text is empty or has control characters, or the folder is not an id.",
            ),
            (Refused::Locked, "The folder is locked or archived."),
            (Refused::TooBig, "The document would pass 500 KB."),
            (
                Refused::Unfit,
                "The text claims a type that is not the plugin's own, or the folder takes no such document.",
            ),
            (
                Refused::Behind,
                "The person's computers do not run the same Tisty, and nothing is written until they do.",
            ),
        ],
        limits: &[("documentBytes", MOST_BYTES)],
    };

    fn examples() -> Vec<Example<<Self as Call>::Value>> {
        vec![Example {
            name: "A loose document",
            args: json!({ "text": "# Trip to Valdivia\n" }),
            value: written(),
        }]
    }
}

impl Described for DocsUnflag {
    const TEXT: Text = Text {
        summary: "Lifts the mark an assistant left on an idea.",
        description: "The words stay as they are.",
        who: Who::Tisty,
        since: "1.0",
        result: "written",
        refusals: &[
            (Refused::Denied, "The plugin lacks the permission."),
            (Refused::Invalid, "The heading or the text is missing."),
            (
                Refused::Missing,
                "There is no such mark on it, no such document, or it is out of the reach of the plugin.",
            ),
            (
                Refused::Locked,
                "The document, or what holds it, is locked or archived.",
            ),
            (
                Refused::Behind,
                "The person's computers do not run the same Tisty, and nothing is written until they do.",
            ),
        ],
        limits: &[],
    };

    fn examples() -> Vec<Example<<Self as Call>::Value>> {
        vec![Example {
            name: "A mark that was seen",
            args: json!({ "doc": DOC, "heading": "2026-12-21 09:30 · teal", "text": "A map of every bus stop." }),
            value: written(),
        }]
    }
}

impl Described for DocsMoveEntry {
    const MAY: &'static [&'static str] = &["tasks.write"];
    const TEXT: Text = Text {
        summary: "Moves an entry from a document written by entries, such as the ideas, or shown as notes, to a task, another document or the diary.",
        description: "It is written there first and taken off here next, so it may be in both places, never in none: removed says which. A task also needs tasks.write, and is the person's. Through a plugin that comes with Tisty it stays the person's own word; through any other it is told as the plugin's. In a task, its words are read as Tisty reads the ones a person captures: a date, a tag or the name of a list there is becomes the task's.",
        who: Who::Tisty,
        since: "1.0",
        result: "moved",
        refusals: &[
            (
                Refused::Denied,
                "The plugin lacks the permission, or tasks.write for a task.",
            ),
            (
                Refused::Invalid,
                "kind is none of the three, or to is missing, not the id of a list, or not a day up to today.",
            ),
            (
                Refused::Changed,
                "The document says something else than print names. What it says now is in data.print.",
            ),
            (
                Refused::Missing,
                "There is no entry with that heading on it, one of the two is not there or out of the reach of the plugin, or the diary has no page yet for the month of that day.",
            ),
            (
                Refused::Behind,
                "Another of the person's computers may hold something newer of the diary.",
            ),
            (
                Refused::Locked,
                "One of the two documents, or what holds it, is locked or archived.",
            ),
            (Refused::TooBig, "The other document would pass 500 KB."),
            (
                Refused::Unfit,
                "The document is neither written by entries nor shown as notes, several entries have that heading and text is none of theirs, the entry is empty, its words set the task a deadline or an end already past, one of the two waits for the person to keep a shorter version, or where it goes is a diary, a sheet of ideas or another that does not take the change.",
            ),
            (
                Refused::AgentsOff,
                "The task would be an assistant's, and the person turned assistants off in Settings, Agents.",
            ),
            (
                Refused::Busy,
                "One of the documents is being written by someone else right now, or the plugin changed the tasks too many times in a while.",
            ),
        ],
        limits: &[],
    };

    fn examples() -> Vec<Example<<Self as Call>::Value>> {
        vec![Example {
            name: "An idea that becomes a task",
            args: json!({ "doc": DOC, "print": PRINT, "heading": "2026-12-21 09:30 · teal", "kind": "task", "to": FOLDER }),
            value: EntryMoved {
                id: "01JH2Z8Q4W3N7RV5KX0M9TCDEF".to_owned(),
                removed: true,
                title: Some("A map of every bus stop.".to_owned()),
            },
        }]
    }
}
