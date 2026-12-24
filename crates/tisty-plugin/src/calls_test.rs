use std::collections::BTreeSet;

use serde::Deserialize;
use serde_json::{Value, json};

use super::blocks::DocsListBlocks;
use super::docs::{
    DocsAddEntry, DocsAppend, DocsCreate, DocsGet, DocsList, DocsListFolders, DocsUnflag,
    DocsUpdate, IdeaReason, LONGEST_DOC_ID,
};
use super::links::{LinksGetCard, LinksGetFile, LinksGetNetwork, LinksGetPreview};
use super::search::{DocsSearch, LONGEST_QUERY, MOST_FOUND, TasksSearch};
use super::tasks::{LONGEST_STEP, LONGEST_TITLE, MOST_STEPS, TasksCreate};
use super::*;

const ULID: &str = "01JH2Z8Q4W3N7RV5KX0M9TCDEF";
const DOC: &str = "4nnctnme-0354";

fn task(args: Value) -> Result<TasksCreate, Fault> {
    read::<TasksCreate>(&args)
}

fn titled(title: &str) -> Result<TasksCreate, Fault> {
    task(json!({ "title": title }))
}

fn steps_of(made: TasksCreate) -> Vec<String> {
    made.steps.into_iter().map(Text::into_string).collect()
}

#[test]
fn read_refuses_anything_that_is_not_an_object() {
    for args in [
        json!(["Buy milk"]),
        json!("Buy milk"),
        json!(7),
        Value::Null,
    ] {
        assert_eq!(read::<TasksCreate>(&args).unwrap_err(), Refused::Invalid);
        assert_eq!(read::<DocsGet>(&args).unwrap_err(), Refused::Invalid);
    }
}

#[test]
fn a_task_title_is_trimmed() {
    let made = titled("  Buy milk \n").unwrap();
    assert_eq!(made.title.as_str(), "Buy milk");
}

#[test]
fn a_task_title_that_is_empty_or_only_spaces_is_invalid() {
    assert_eq!(titled("").unwrap_err(), Refused::Invalid);
    assert_eq!(titled("   \t ").unwrap_err(), Refused::Invalid);
}

#[test]
fn a_task_title_over_the_limit_is_invalid_and_one_at_the_limit_passes() {
    assert!(titled(&"a".repeat(LONGEST_TITLE)).is_ok());
    assert_eq!(
        titled(&"a".repeat(LONGEST_TITLE + 1)).unwrap_err(),
        Refused::Invalid
    );
}

#[test]
fn a_task_title_is_counted_in_characters_and_not_in_bytes() {
    let at_the_limit = "ñ".repeat(LONGEST_TITLE);
    assert!(at_the_limit.len() > LONGEST_TITLE);
    assert!(titled(&at_the_limit).is_ok());
    assert_eq!(
        titled(&"ñ".repeat(LONGEST_TITLE + 1)).unwrap_err(),
        Refused::Invalid
    );
}

#[test]
fn a_task_title_with_a_control_character_is_invalid() {
    assert_eq!(titled("Buy\u{0}milk").unwrap_err(), Refused::Invalid);
    assert_eq!(titled("Buy\u{7}milk").unwrap_err(), Refused::Invalid);
    assert_eq!(titled("Buy\r\nmilk\u{1b}").unwrap_err(), Refused::Invalid);
}

#[test]
fn a_task_title_may_hold_a_newline_and_a_tab() {
    let made = titled("Buy\nmilk\tnow").unwrap();
    assert_eq!(made.title.as_str(), "Buy\nmilk\tnow");
}

#[test]
fn a_task_title_that_is_a_number_or_missing_is_invalid() {
    assert_eq!(task(json!({ "title": 7 })).unwrap_err(), Refused::Invalid);
    assert_eq!(
        task(json!({ "title": null })).unwrap_err(),
        Refused::Invalid
    );
    assert_eq!(task(json!({})).unwrap_err(), Refused::Invalid);
}

#[test]
fn a_task_list_and_steps_left_out_read_as_absent() {
    let made = task(json!({ "title": "a" })).unwrap();
    assert!(made.list.0.is_none());
    assert!(steps_of(made).is_empty());
}

#[test]
fn null_for_an_optional_argument_is_refused_and_names_it() {
    for field in ["list", "steps"] {
        let mut args = json!({ "title": "a" });
        args[field] = Value::Null;
        assert_eq!(task(args).unwrap_err(), invalid_at(field));
    }
}

#[test]
fn a_task_keeps_its_list_and_its_steps_in_order() {
    let made = task(json!({ "title": "a", "list": ULID, "steps": [" one ", "two"] })).unwrap();
    assert_eq!(made.list.0, Some(Id(ULID.parse().unwrap())));
    assert_eq!(steps_of(made), ["one", "two"]);
}

#[test]
fn a_task_with_more_than_the_most_steps_is_invalid() {
    let at_the_limit = vec!["step"; MOST_STEPS];
    assert!(task(json!({ "title": "a", "steps": at_the_limit })).is_ok());
    let over = vec!["step"; MOST_STEPS + 1];
    assert_eq!(
        task(json!({ "title": "a", "steps": over })).unwrap_err(),
        Refused::Invalid
    );
}

#[test]
fn a_task_step_that_is_empty_or_over_the_limit_is_invalid() {
    assert_eq!(
        task(json!({ "title": "a", "steps": ["ok", "  "] })).unwrap_err(),
        Refused::Invalid
    );
    assert_eq!(
        task(json!({ "title": "a", "steps": ["a".repeat(LONGEST_STEP + 1)] })).unwrap_err(),
        Refused::Invalid
    );
    assert!(task(json!({ "title": "a", "steps": ["a".repeat(LONGEST_STEP)] })).is_ok());
}

fn invalid_at(field: &str) -> Fault {
    Fault::with(Refused::Invalid, json!({ "field": field }))
}

#[test]
fn an_invalid_call_names_the_argument_that_is_wrong() {
    for (args, field) in [
        (json!({}), "title"),
        (json!({ "steps": ["one"] }), "title"),
        (json!({ "title": "a", "colour": "red" }), "colour"),
        (json!({ "title": 7 }), "title"),
        (json!({ "title": "  " }), "title"),
        (json!({ "title": "a", "list": 7 }), "list"),
        (json!({ "title": "a", "list": "work" }), "list"),
        (json!({ "title": "a", "steps": ["ok", "  "] }), "steps"),
        (json!({ "title": "a", "steps": ["ok", 7] }), "steps"),
        (json!({ "title": "a", "steps": "one" }), "steps"),
        (json!({ "title": "a", "day": "tomorrow" }), "day"),
        (json!({ "title": "a", "deadline": 7 }), "deadline"),
    ] {
        assert_eq!(task(args.clone()).unwrap_err(), invalid_at(field), "{args}");
    }
}

#[test]
fn arguments_that_are_not_an_object_name_no_argument() {
    for args in [json!(["a"]), json!("a"), json!(7), Value::Null] {
        assert_eq!(
            read::<TasksCreate>(&args).unwrap_err(),
            Fault::from(Refused::Invalid)
        );
    }
}

#[test]
fn an_unknown_argument_of_a_document_read_is_refused() {
    assert_eq!(
        read::<DocsGet>(&json!({ "id": DOC, "colour": "red" })).unwrap_err(),
        invalid_at("colour")
    );
}

#[cfg(feature = "contract")]
#[test]
fn ui_open_takes_a_kind_and_an_id_and_none_of_the_names_it_had_before() {
    use super::ui::UiOpen;

    for args in [
        json!({ "kind": "settings" }),
        json!({ "kind": "tag", "id": "home" }),
        json!({ "kind": "file", "id": "files/a.pdf", "inFolder": true }),
    ] {
        assert!(read::<UiOpen>(&args).is_ok(), "{args}");
    }
    refused_naming::<UiOpen>(json!({}), "kind");
    refused_naming::<UiOpen>(json!({ "kind": "folder", "id": "f1" }), "kind");
    refused_naming::<UiOpen>(json!({ "kind": "task", "id": null }), "id");
    refused_naming::<UiOpen>(
        json!({ "kind": "file", "id": "a", "inFolder": null }),
        "inFolder",
    );
    refused_naming::<UiOpen>(json!({ "task": ULID }), "task");
}

#[cfg(feature = "contract")]
#[test]
fn ui_copy_takes_one_task_or_one_document_and_nothing_else() {
    use super::ui::UiCopy;

    assert!(read::<UiCopy>(&json!({ "task": ULID })).is_ok());
    assert!(read::<UiCopy>(&json!({ "doc": DOC })).is_ok());
    for args in [
        json!({ "task": ULID, "doc": DOC }),
        json!({ "tag": "home" }),
        json!({}),
    ] {
        assert_eq!(
            read::<UiCopy>(&args).unwrap_err(),
            Refused::Invalid,
            "{args}"
        );
    }
}

#[derive(Debug, Deserialize)]
struct Patch {
    #[serde(default)]
    due: Change<u8>,
}

impl Call for Patch {
    const NAME: &'static str = "test.patch";
    type Value = ();
}

#[test]
fn a_change_left_out_keeps_null_clears_and_a_value_sets() {
    for (args, change) in [
        (json!({}), Change::Keep),
        (json!({ "due": null }), Change::Clear),
        (json!({ "due": 3 }), Change::Set(3)),
    ] {
        assert_eq!(read::<Patch>(&args).unwrap().due, change);
    }
    assert_eq!(
        read::<Patch>(&json!({ "due": "soon" })).unwrap_err(),
        invalid_at("due")
    );
}

#[test]
fn a_fault_is_told_as_its_number_and_word_with_data_only_when_it_has_some() {
    assert_eq!(
        serde_json::to_value(Fault::from(Refused::Denied)).unwrap(),
        json!({ "code": 1, "message": "denied" })
    );
    assert_eq!(
        serde_json::to_value(invalid_at("title")).unwrap(),
        json!({ "code": -32602, "message": "invalid", "data": { "field": "title" } })
    );
}

#[test]
fn a_fault_equals_a_refusal_by_why_alone() {
    assert_eq!(invalid_at("title"), Refused::Invalid);
    assert_ne!(invalid_at("title"), Fault::from(Refused::Invalid));
    assert_ne!(invalid_at("title"), Refused::Denied);
}

#[test]
fn a_document_id_is_any_name_within_the_limit() {
    for id in [DOC, ULID, "not-an-id"] {
        let read = read::<DocsGet>(&json!({ "id": id })).unwrap();
        assert_eq!(read.id.as_str(), id);
        assert_eq!(read.after, Maybe(None));
    }
    let longest = "a".repeat(LONGEST_DOC_ID);
    assert!(read::<DocsGet>(&json!({ "id": longest })).is_ok());
}

#[test]
fn a_document_goes_on_from_what_next_said_and_from_nothing_else() {
    let after = |said: Value| read::<DocsGet>(&json!({ "id": ULID, "after": said }));
    assert_eq!(
        after(json!("200000")).unwrap().after,
        Maybe(Some(Mark(200_000)))
    );
    assert_eq!(Mark(200_000).to_string(), "200000");
    for said in [
        json!(null),
        json!(200_000),
        json!(""),
        json!("-1"),
        json!("+1"),
        json!("1.5"),
        json!(" 1"),
        json!("x"),
        json!("9".repeat(40)),
    ] {
        assert_eq!(after(said).unwrap_err(), invalid_at("after"));
    }
}

#[test]
fn a_task_day_is_a_whole_day_or_one_with_its_hour() {
    let day = |said: Value| task(json!({ "title": "a", "day": said, "deadline": said }));
    let whole = day(json!("2026-12-21")).unwrap();
    let date = jiff::civil::date(2026, 12, 21);
    assert_eq!(whole.day, Maybe(Some(Day::Whole(date))));
    assert_eq!(whole.deadline, whole.day);
    let at = day(json!("2026-12-21T09:30")).unwrap();
    assert_eq!(at.day, Maybe(Some(Day::At(date.at(9, 30, 0, 0)))));
    for said in [
        json!(null),
        json!(""),
        json!("2026-13-01"),
        json!("2026-12-21T25:00"),
        json!("2026-12-21T09:30:00Z"),
        json!("26-12-21"),
        json!("2026-1-05"),
        json!("+2026-12-21"),
        json!("-2026-12-21"),
        json!("2026-12- 21"),
        json!(" 2026-12-21"),
        json!("2026-12-21T9:30"),
        json!("tomorrow"),
        json!(20_261_221),
    ] {
        assert_eq!(day(said).unwrap_err(), Refused::Invalid);
    }
}

#[test]
fn a_document_id_that_is_missing_empty_too_long_or_not_text_is_invalid() {
    for args in [
        json!({}),
        json!({ "id": null }),
        json!({ "id": 7 }),
        json!({ "id": "" }),
        json!({ "id": "  " }),
        json!({ "id": "a".repeat(LONGEST_DOC_ID + 1) }),
    ] {
        assert_eq!(read::<DocsGet>(&args).unwrap_err(), invalid_at("id"));
    }
}

const REFUSALS: [(Refused, &str, i32); 21] = [
    (Refused::Unreadable, "unreadable", -32700),
    (Refused::Malformed, "malformed", -32600),
    (Refused::Unknown, "unknown", -32601),
    (Refused::Invalid, "invalid", -32602),
    (Refused::Failed, "failed", -32603),
    (Refused::Denied, "denied", 1),
    (Refused::Busy, "busy", 2),
    (Refused::Cancelled, "timeout", 3),
    (Refused::Stopped, "stopped", 4),
    (Refused::AgentsOff, "agents-off", 5),
    (Refused::Full, "full", 6),
    (Refused::Unapproved, "unapproved", 7),
    (Refused::Missing, "missing", 8),
    (Refused::TooBig, "too-big", 9),
    (Refused::Unfit, "unfit", 10),
    (Refused::Changed, "changed", 11),
    (Refused::Locked, "locked", 12),
    (Refused::Behind, "behind", 13),
    (Refused::Barred, "barred", 14),
    (Refused::Absent, "absent", 15),
    (Refused::NotRunning, "not-running", 16),
];

#[test]
fn every_refusal_keeps_its_own_word_and_number() {
    for (why, word, number) in REFUSALS {
        assert_eq!((why.word(), why.number()), (word, number));
        assert_eq!(why.code(), word);
    }
    let words: BTreeSet<&str> = REFUSALS.iter().map(|(_, word, _)| *word).collect();
    let numbers: BTreeSet<i32> = REFUSALS.iter().map(|(.., number)| *number).collect();
    assert_eq!(words.len(), REFUSALS.len());
    assert_eq!(numbers.len(), REFUSALS.len());
}

#[cfg(feature = "contract")]
#[test]
fn the_pinned_table_holds_every_refusal() {
    let pinned: Vec<Refused> = REFUSALS.iter().map(|(why, ..)| *why).collect();
    assert_eq!(Refused::ALL, pinned.as_slice());
}

#[cfg(feature = "contract")]
fn refused_naming<C: Call + std::fmt::Debug>(args: Value, field: &str) {
    assert_eq!(read::<C>(&args).unwrap_err(), invalid_at(field), "{args}");
}

#[cfg(feature = "contract")]
#[test]
fn every_call_of_a_block_refuses_an_argument_it_does_not_know() {
    use super::block::*;

    refused_naming::<BlockGet>(json!({ "more": 1 }), "more");
    refused_naming::<BlockResize>(json!({ "height": 1, "more": 1 }), "more");
    refused_naming::<BlockOpen>(json!({ "times": 1 }), "times");
    refused_naming::<BlockSetDrawing>(json!({ "svg": null, "more": 1 }), "more");
    refused_naming::<BlockHold>(json!({ "source": null, "more": 1 }), "more");
    refused_naming::<BlockPropose>(json!({ "source": "a", "more": 1 }), "more");
    refused_naming::<BlockUpdate>(json!({ "source": "a", "over": "b" }), "over");
    refused_naming::<BlockDecided>(
        json!({ "accepted": true, "source": "a", "more": 1 }),
        "more",
    );
    refused_naming::<BlockChanged>(json!({ "source": "a", "more": 1 }), "more");
    refused_naming::<BlockDraw>(
        json!({ "language": "a", "source": "b", "width": 1, "dark": false, "more": 1 }),
        "more",
    );
}

#[cfg(feature = "contract")]
#[test]
fn a_block_is_opened_with_no_clicks_or_with_a_number_and_never_with_null() {
    use super::block::BlockOpen;

    assert_eq!(read::<BlockOpen>(&json!({})).unwrap().clicks.0, None);
    for clicks in [1, 2] {
        let told = read::<BlockOpen>(&json!({ "clicks": clicks })).unwrap();
        assert_eq!(told.clicks.0, Some(clicks));
    }
    for wrong in [json!(null), json!("1"), json!(1.5), json!(-1)] {
        refused_naming::<BlockOpen>(json!({ "clicks": wrong }), "clicks");
    }
}

#[cfg(feature = "contract")]
#[test]
fn a_drawing_and_what_is_held_take_words_or_null() {
    use super::block::{BlockHold, BlockSetDrawing};

    let drawn = read::<BlockSetDrawing>(&json!({ "svg": "<svg/>" })).unwrap();
    assert_eq!(drawn.svg, Change::Set("<svg/>".to_owned()));
    let drawn = read::<BlockSetDrawing>(&json!({ "svg": null })).unwrap();
    assert_eq!(drawn.svg, Change::Clear);
    let held = read::<BlockHold>(&json!({ "source": "" })).unwrap();
    assert_eq!(held.source, Change::Set(String::new()));
    let held = read::<BlockHold>(&json!({ "source": null })).unwrap();
    assert_eq!(held.source, Change::Clear);
    refused_naming::<BlockSetDrawing>(json!({ "svg": 3 }), "svg");
    refused_naming::<BlockHold>(json!({ "source": 3 }), "source");
}

#[cfg(feature = "contract")]
#[test]
fn a_change_to_a_block_needs_its_words() {
    use super::block::{BlockPropose, BlockResize, BlockUpdate};

    for args in [json!({}), json!({ "source": null }), json!({ "source": 3 })] {
        refused_naming::<BlockUpdate>(args.clone(), "source");
        refused_naming::<BlockPropose>(args, "source");
    }
    refused_naming::<BlockResize>(json!({}), "height");
}

#[cfg(feature = "contract")]
#[test]
fn a_drawing_left_out_is_refused() {
    use super::block::BlockSetDrawing;

    refused_naming::<BlockSetDrawing>(json!({}), "svg");
}

#[cfg(feature = "contract")]
#[test]
fn what_is_held_left_out_is_refused() {
    use super::block::BlockHold;

    refused_naming::<BlockHold>(json!({}), "source");
}

#[test]
fn only_the_closed_kinds_of_file_are_read_and_each_is_its_own_ending() {
    for (said, kind) in [
        ("png", SaveKind::Png),
        ("jpg", SaveKind::Jpg),
        ("svg", SaveKind::Svg),
        ("csv", SaveKind::Csv),
        ("txt", SaveKind::Txt),
        ("md", SaveKind::Md),
    ] {
        assert_eq!(
            serde_json::from_value::<SaveKind>(json!(said)).unwrap(),
            kind
        );
        assert_eq!(kind.ending(), said);
    }
    for bad in [
        "exe", "html", "svgz", "PNG", "Png", "jpeg", "", " png", "png ", "js", "bat", "lnk",
        "csv\0",
    ] {
        assert!(
            serde_json::from_value::<SaveKind>(json!(bad)).is_err(),
            "{bad:?}"
        );
    }
}

#[cfg(feature = "contract")]
#[test]
fn a_file_to_save_needs_its_kind_and_text_and_takes_no_other_argument() {
    use super::ui::UiSave;

    let said = read::<UiSave>(&json!({ "kind": "md", "text": "" })).unwrap();
    assert_eq!(said.kind, SaveKind::Md);
    assert!(read::<UiSave>(&json!({ "kind": "md", "name": "n", "text": "x" })).is_ok());

    refused_naming::<UiSave>(json!({ "text": "x" }), "kind");
    refused_naming::<UiSave>(json!({ "kind": "txt" }), "text");
    refused_naming::<UiSave>(json!({ "kind": "exe", "text": "x" }), "kind");
    assert!(read::<UiSave>(&json!({ "kind": "txt", "text": "x", "svg": "x" })).is_err());
    assert!(read::<UiSave>(&json!({ "kind": "txt", "name": null, "text": "x" })).is_err());
}

#[cfg(feature = "contract")]
#[test]
fn ui_copy_reads_each_of_its_four_shapes_and_refuses_two_together_none_or_an_unknown_one() {
    use super::ui::UiCopy;

    assert!(matches!(
        read::<UiCopy>(&json!({ "task": ULID })),
        Ok(UiCopy::Task { task }) if task == ULID
    ));
    assert!(matches!(
        read::<UiCopy>(&json!({ "doc": DOC })),
        Ok(UiCopy::Doc { doc }) if doc == DOC
    ));
    assert!(matches!(
        read::<UiCopy>(&json!({ "text": "a" })),
        Ok(UiCopy::Text { text }) if text == "a"
    ));
    assert!(matches!(
        read::<UiCopy>(&json!({ "png": "<svg/>" })),
        Ok(UiCopy::Png { png }) if png == "<svg/>"
    ));
    for args in [
        json!({ "task": ULID, "doc": DOC }),
        json!({ "task": ULID, "text": "a" }),
        json!({ "text": "a", "png": "<svg/>" }),
        json!({ "text": "a", "colour": "red" }),
        json!({ "tag": "home" }),
        json!({ "html": "<b>a</b>" }),
        json!({ "text": null }),
        json!({ "png": 1 }),
        json!({}),
    ] {
        assert_eq!(
            read::<UiCopy>(&args).unwrap_err(),
            Refused::Invalid,
            "{args}"
        );
    }
}

#[test]
fn an_id_as_the_contract_writes_it_is_one_rust_reads() {
    let id = |said: &str| serde_json::from_value::<Id>(json!(said));
    for said in [ULID, &ULID.to_lowercase()] {
        assert!(id(said).is_ok());
    }
    for letter in ["I", "L", "O", "U"] {
        assert!(id(&format!("01JH2Z8Q4W3N7RV5KX0M9TCDE{letter}")).is_err());
    }
    assert!(id(&format!(" {ULID} ")).is_err());
    assert!(id(&format!("{ULID}0")).is_err());
}

#[test]
fn a_search_takes_a_blank_query_and_one_as_long_as_the_limit_but_no_longer() {
    let query = |said: Value| read::<DocsSearch>(&json!({ "query": said }));
    for said in ["", "   ", "\"a phrase\" word"] {
        assert_eq!(query(json!(said)).unwrap().query.into_string(), said);
    }
    assert!(query(json!("ñ".repeat(LONGEST_QUERY))).is_ok());
    for said in [json!("ñ".repeat(LONGEST_QUERY + 1)), json!(5), json!(null)] {
        assert_eq!(query(said).unwrap_err(), Refused::Invalid);
    }
    assert_eq!(
        read::<DocsSearch>(&json!({})).unwrap_err(),
        Refused::Invalid
    );
}

#[test]
fn a_search_limit_goes_from_one_to_the_most_and_names_itself_when_it_does_not() {
    let limit = |said: Value| read::<DocsSearch>(&json!({ "query": "a", "limit": said }));
    for said in [1, MOST_FOUND] {
        assert_eq!(limit(json!(said)).unwrap().limit, Maybe(Some(Count(said))));
    }
    for said in [
        json!(0),
        json!(MOST_FOUND + 1),
        json!(-1),
        json!(1.5),
        json!("5"),
        json!(null),
    ] {
        let fault = limit(said).unwrap_err();
        assert_eq!(fault.data, Some(json!({ "field": "limit" })));
    }
    let left_out = read::<DocsSearch>(&json!({ "query": "a" })).unwrap();
    assert_eq!(left_out.limit, Maybe(None));
}

#[test]
fn the_blocks_are_asked_for_in_one_language_or_in_all() {
    let all = read::<DocsListBlocks>(&json!({})).unwrap();
    assert_eq!(all.language, Maybe(None));
    let one = read::<DocsListBlocks>(&json!({ "language": "kanban" })).unwrap();
    assert_eq!(one.language.0.unwrap().as_str(), "kanban");
    for args in [
        json!({ "language": "" }),
        json!({ "language": null }),
        json!({ "language": 3 }),
        json!({ "languages": "kanban" }),
    ] {
        assert_eq!(read::<DocsListBlocks>(&args).unwrap_err(), Refused::Invalid);
    }
}

use super::tasks::{
    LONGEST_NOTE, TaskStatus, TasksAddNote, TasksGet, TasksList, TasksListLists, TasksListNotes,
    TasksListRecords, TasksUpdate, TasksUpdateSteps,
};

fn refused_at<C: Call>(args: Value) -> Option<Fault> {
    read::<C>(&args).err()
}

#[test]
fn every_argument_of_a_task_write_with_a_wrong_type_is_named() {
    let writes: [(Check, Value, &[&str]); 4] = [
        (
            refused_at::<TasksCreate>,
            json!({ "title": "a" }),
            &["title", "list", "steps", "day", "deadline"],
        ),
        (
            refused_at::<TasksUpdate>,
            json!({ "id": ULID }),
            &["id", "title", "list", "day", "deadline"],
        ),
        (
            refused_at::<TasksUpdateSteps>,
            json!({ "task": ULID }),
            &["task", "add", "tick", "untick"],
        ),
        (
            refused_at::<TasksAddNote>,
            json!({ "task": ULID, "text": "a" }),
            &["task", "text"],
        ),
    ];
    for (refused, good, fields) in writes {
        assert_eq!(refused(good.clone()), None, "{good}");
        for field in fields {
            for bad in [json!(7), json!(true), json!({}), json!([7])] {
                let mut args = good.clone();
                args[*field] = bad;
                assert_eq!(refused(args.clone()), Some(invalid_at(field)), "{args}");
            }
        }
    }
}

#[test]
fn only_the_days_of_a_task_update_take_null() {
    for field in ["day", "deadline"] {
        let mut args = json!({ "id": ULID });
        args[field] = Value::Null;
        assert_eq!(refused_at::<TasksUpdate>(args), None, "{field}");
    }
    for field in ["id", "title", "list"] {
        let mut args = json!({ "id": ULID });
        args[field] = Value::Null;
        assert_eq!(refused_at::<TasksUpdate>(args), Some(invalid_at(field)));
    }
    for field in ["add", "tick", "untick"] {
        let mut args = json!({ "task": ULID });
        args[field] = Value::Null;
        assert_eq!(
            refused_at::<TasksUpdateSteps>(args),
            Some(invalid_at(field))
        );
    }
}

#[test]
fn a_task_call_missing_what_it_needs_names_it() {
    assert_eq!(refused_at::<TasksGet>(json!({})), Some(invalid_at("id")));
    assert_eq!(refused_at::<TasksUpdate>(json!({})), Some(invalid_at("id")));
    assert_eq!(
        refused_at::<TasksUpdateSteps>(json!({})),
        Some(invalid_at("task"))
    );
    assert_eq!(
        refused_at::<TasksAddNote>(json!({ "task": ULID })),
        Some(invalid_at("text"))
    );
    assert_eq!(
        refused_at::<TasksListNotes>(json!({})),
        Some(invalid_at("task"))
    );
    assert_eq!(
        refused_at::<TasksListRecords>(json!({})),
        Some(invalid_at("task"))
    );
}

#[test]
fn no_call_of_the_tasks_area_takes_an_unknown_argument() {
    let extra = |mut args: Value| {
        args["colour"] = json!("red");
        args
    };
    let found = [
        refused_at::<TasksList>(extra(json!({}))),
        refused_at::<TasksGet>(extra(json!({ "id": ULID }))),
        refused_at::<TasksListLists>(extra(json!({}))),
        refused_at::<TasksCreate>(extra(json!({ "title": "a" }))),
        refused_at::<TasksUpdate>(extra(json!({ "id": ULID }))),
        refused_at::<TasksUpdateSteps>(extra(json!({ "task": ULID }))),
        refused_at::<TasksAddNote>(extra(json!({ "task": ULID, "text": "a" }))),
        refused_at::<TasksListNotes>(extra(json!({ "task": ULID }))),
        refused_at::<TasksListRecords>(extra(json!({ "task": ULID }))),
    ];
    for one in found {
        assert_eq!(one, Some(invalid_at("colour")));
    }
}

#[test]
fn a_task_listing_reads_its_status_and_whole_days() {
    let asked = read::<TasksList>(&json!({})).unwrap();
    assert_eq!(asked.status, Maybe(None));
    let asked = read::<TasksList>(
        &json!({ "status": "closed", "from": "2026-12-14", "to": "2026-12-20", "after": ULID }),
    )
    .unwrap();
    assert_eq!(asked.status, Maybe(Some(TaskStatus::Closed)));
    assert!(asked.from.0.is_some() && asked.to.0.is_some() && asked.after.0.is_some());
    for (field, bad) in [
        ("status", json!("done")),
        ("from", json!("2026-12-14T09:00")),
        ("to", json!(7)),
        ("list", json!("home")),
        ("after", Value::Null),
    ] {
        let mut args = json!({});
        args[field] = bad;
        assert_eq!(refused_at::<TasksList>(args), Some(invalid_at(field)));
    }
}

#[test]
fn a_note_is_bounded_and_may_not_be_blank() {
    let said = |text: String| refused_at::<TasksAddNote>(json!({ "task": ULID, "text": text }));
    assert_eq!(said("a".repeat(LONGEST_NOTE)), None);
    assert_eq!(said("a".repeat(LONGEST_NOTE + 1)), Some(invalid_at("text")));
    assert_eq!(said("  ".to_owned()), Some(invalid_at("text")));
}

type Check = fn(Value) -> Option<Fault>;

fn calls_of_documents_and_links() -> [(Check, Value, Value); 12] {
    let text = || json!([7, true, {}, ["a"], ""]);
    let id = || json!([7, true, {}, ["a"], "work"]);
    [
        (
            refused_at::<DocsList>,
            json!({}),
            json!({ "folder": id(), "after": text() }),
        ),
        (
            refused_at::<DocsGet>,
            json!({ "id": DOC }),
            json!({ "id": text(), "after": text() }),
        ),
        (refused_at::<DocsListFolders>, json!({}), json!({})),
        (
            refused_at::<DocsUpdate>,
            json!({ "id": DOC, "print": "p", "text": "a" }),
            json!({ "id": text(), "print": [7, true, {}, ["a"]], "text": [7, true, {}, ["a"]] }),
        ),
        (
            refused_at::<DocsAppend>,
            json!({ "id": DOC, "text": "a" }),
            json!({ "id": text(), "text": [7, true, {}, ["a"]] }),
        ),
        (
            refused_at::<DocsAddEntry>,
            json!({ "kind": "diary", "text": "a" }),
            json!({
                "kind": text(),
                "text": [7, true, {}, ["a"]],
                "title": text(),
                "note": [7, "true", {}, [true]],
            }),
        ),
        (
            refused_at::<DocsCreate>,
            json!({ "text": "a" }),
            json!({ "text": [7, true, {}, ["a"]], "folder": id() }),
        ),
        (
            refused_at::<DocsUnflag>,
            json!({ "doc": DOC, "heading": "h", "text": "a" }),
            json!({ "doc": text(), "heading": [7, true, {}, ["a"]], "text": [7, true, {}, ["a"]] }),
        ),
        (
            refused_at::<LinksGetNetwork>,
            json!({}),
            json!({ "near": text() }),
        ),
        (
            refused_at::<LinksGetCard>,
            json!({ "id": DOC }),
            json!({ "id": text() }),
        ),
        (
            refused_at::<LinksGetFile>,
            json!({ "id": DOC }),
            json!({ "id": text() }),
        ),
        (
            refused_at::<LinksGetPreview>,
            json!({ "id": DOC }),
            json!({ "id": text() }),
        ),
    ]
}

#[test]
fn every_call_of_documents_and_links_takes_its_least_arguments() {
    for (refused, good, _) in calls_of_documents_and_links() {
        assert_eq!(refused(good.clone()), None, "{good}");
    }
}

#[test]
fn every_call_of_documents_and_links_names_an_unknown_argument() {
    for (refused, good, _) in calls_of_documents_and_links() {
        let mut args = good;
        args["colour"] = json!("red");
        assert_eq!(refused(args.clone()), Some(invalid_at("colour")), "{args}");
    }
}

#[test]
fn every_argument_of_documents_and_links_that_is_null_or_of_another_type_is_named() {
    for (refused, good, bad) in calls_of_documents_and_links() {
        for (field, values) in bad.as_object().unwrap() {
            for value in values.as_array().unwrap().iter().chain([&Value::Null]) {
                let mut args = good.clone();
                args[field.as_str()] = value.clone();
                assert_eq!(refused(args.clone()), Some(invalid_at(field)), "{args}");
            }
        }
    }
}

#[test]
fn a_call_of_documents_and_links_missing_what_it_needs_names_it() {
    for (refused, good, _) in calls_of_documents_and_links() {
        for field in good.as_object().unwrap().keys() {
            let mut args = good.clone();
            args.as_object_mut().unwrap().remove(field);
            assert_eq!(refused(args.clone()), Some(invalid_at(field)), "{args}");
        }
    }
}

#[test]
fn the_text_of_a_write_keeps_its_leading_spaces_and_line_endings() {
    let said = "    code\r\n\r\n";
    let update = read::<DocsUpdate>(&json!({ "id": DOC, "print": "p", "text": said })).unwrap();
    let append = read::<DocsAppend>(&json!({ "id": DOC, "text": said })).unwrap();
    let entry = read::<DocsAddEntry>(&json!({ "kind": "diary", "text": said })).unwrap();
    let create = read::<DocsCreate>(&json!({ "text": said })).unwrap();
    let unflag = read::<DocsUnflag>(&json!({ "doc": DOC, "heading": "h", "text": said })).unwrap();
    for text in [
        update.text,
        append.text,
        entry.text,
        create.text,
        unflag.text,
    ] {
        assert_eq!(text, said);
    }
}

#[test]
fn tasks_are_searched_with_the_same_arguments_as_documents() {
    for args in [
        json!({ "query": "a" }),
        json!({ "query": "", "limit": 1 }),
        json!({ "query": "ñ".repeat(LONGEST_QUERY), "limit": MOST_FOUND }),
        json!({}),
        json!({ "query": "ñ".repeat(LONGEST_QUERY + 1) }),
        json!({ "query": "a", "limit": 0 }),
        json!({ "query": "a", "limit": MOST_FOUND + 1 }),
        json!({ "query": "a", "limit": null }),
        json!({ "query": "a", "status": "open" }),
    ] {
        assert_eq!(
            refused_at::<TasksSearch>(args.clone()),
            refused_at::<DocsSearch>(args.clone()),
            "{args}"
        );
    }
    assert_eq!(
        refused_at::<TasksSearch>(json!({ "query": "a", "limit": 1 })),
        None
    );
    assert_eq!(
        refused_at::<TasksSearch>(json!({})),
        Some(invalid_at("query"))
    );
}

#[test]
fn a_mark_reason_is_told_by_its_closed_word_and_one_from_a_later_tisty_as_none() {
    for (said, told) in [
        ("duplicate_of", "duplicate"),
        ("moved", "moved"),
        ("superseded", "superseded"),
        ("wrong", "wrong"),
        ("obsolete", "obsolete"),
        ("scratch", "scratch"),
    ] {
        let reason = IdeaReason::named(said).unwrap();
        assert_eq!(serde_json::to_value(reason).unwrap(), told, "{said}");
    }
    for said in ["duplicate", "stale", ""] {
        assert_eq!(IdeaReason::named(said), None, "{said}");
    }
}

#[test]
fn a_denial_says_what_it_lacks_and_an_unfit_answer_why() {
    let denied = Fault::from(Refused::Lacks(Lacks::host()));
    assert_eq!(
        serde_json::to_value(denied).unwrap()["data"],
        json!({"lacks": {"by": "person", "permission": "hosts", "ask": "never"}})
    );
    for (why, cause) in [
        (Refused::For(Cause::Secret), "secret"),
        (Refused::For(Cause::Link), "link"),
        (Refused::For(Cause::Change), "change"),
        (Refused::Unfit, "change"),
    ] {
        let said = serde_json::to_value(Fault::from(why)).unwrap();
        assert_eq!(
            (&said["message"], &said["data"]),
            (&json!("unfit"), &json!({ "cause": cause }))
        );
    }
}
