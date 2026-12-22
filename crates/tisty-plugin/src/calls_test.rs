use std::collections::BTreeSet;

use serde_json::{Value, json};

use super::docs::{DocsRead, LONGEST_NAMED};
use super::tasks::{LONGEST_STEP, LONGEST_TITLE, MOST_STEPS, TasksCreate};
use super::*;

const ULID: &str = "01JH2Z8Q4W3N7RV5KX0M9TCDEF";

fn task(args: Value) -> Result<TasksCreate, Refused> {
    read::<TasksCreate>(&args)
}

fn titled(title: &str) -> Result<TasksCreate, Refused> {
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
        assert_eq!(read::<DocsRead>(&args).unwrap_err(), Refused::Invalid);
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
fn a_task_list_and_steps_left_out_or_null_read_as_absent() {
    for args in [
        json!({ "title": "a" }),
        json!({ "title": "a", "list": null, "steps": null }),
    ] {
        let made = task(args).unwrap();
        assert!(made.list.is_none());
        assert!(steps_of(made).is_empty());
    }
}

#[test]
fn a_task_keeps_its_list_and_its_steps_in_order() {
    let made = task(json!({ "title": "a", "list": " work ", "steps": [" one ", "two"] })).unwrap();
    assert_eq!(made.list.as_ref().map(Text::as_str), Some("work"));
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

#[test]
fn a_task_with_an_unknown_field_is_still_read_for_now() {
    let made = task(json!({ "title": "a", "colour": "red" })).unwrap();
    assert_eq!(made.title.as_str(), "a");
}

#[test]
fn a_document_is_asked_for_by_its_id_or_by_its_file() {
    for said in [ULID, "4nnctnme-0354"] {
        let asked = read::<DocsRead>(&json!({ "id": said })).unwrap();
        assert_eq!(asked.id.as_str(), said);
        assert_eq!(asked.after, None);
    }
}

#[test]
fn a_document_goes_on_from_what_next_said_and_from_nothing_else() {
    let after = |said: Value| read::<DocsRead>(&json!({ "id": ULID, "after": said }));
    assert_eq!(after(json!("200000")).unwrap().after, Some(Mark(200_000)));
    assert_eq!(after(json!(null)).unwrap().after, None);
    assert_eq!(Mark(200_000).to_string(), "200000");
    for said in [
        json!(200_000),
        json!(""),
        json!("-1"),
        json!("+1"),
        json!("1.5"),
        json!(" 1"),
        json!("x"),
        json!("9".repeat(40)),
    ] {
        assert_eq!(after(said).unwrap_err(), Refused::Invalid);
    }
}

#[test]
fn a_task_day_is_a_whole_day_or_one_with_its_hour() {
    let day = |said: Value| task(json!({ "title": "a", "day": said, "deadline": said }));
    let whole = day(json!("2026-12-21")).unwrap();
    let date = jiff::civil::date(2026, 12, 21);
    assert_eq!(whole.day, Some(Day::Whole(date)));
    assert_eq!(whole.deadline, whole.day);
    let at = day(json!("2026-12-21T09:30")).unwrap();
    assert_eq!(at.day, Some(Day::At(date.at(9, 30, 0, 0))));
    assert_eq!(day(json!(null)).unwrap().day, None);
    for said in [
        json!(""),
        json!("2026-13-01"),
        json!("2026-12-21T25:00"),
        json!("2026-12-21T09:30:00Z"),
        json!("tomorrow"),
        json!(20_261_221),
    ] {
        assert_eq!(day(said).unwrap_err(), Refused::Invalid);
    }
}

#[test]
fn a_document_id_that_is_missing_empty_or_too_long_is_invalid() {
    for args in [
        json!({}),
        json!({ "id": null }),
        json!({ "id": 7 }),
        json!({ "id": "" }),
        json!({ "id": "a".repeat(LONGEST_NAMED + 1) }),
    ] {
        assert_eq!(read::<DocsRead>(&args).unwrap_err(), Refused::Invalid);
    }
}

#[test]
fn every_refusal_has_its_own_code_word() {
    let all = [
        Refused::Unknown,
        Refused::Denied,
        Refused::Invalid,
        Refused::Busy,
        Refused::Cancelled,
        Refused::Unapproved,
        Refused::Missing,
        Refused::TooBig,
        Refused::Unfit,
        Refused::Changed,
        Refused::Full,
        Refused::Failed,
        Refused::Closed,
        Refused::Locked,
        Refused::Behind,
    ];
    let codes: BTreeSet<&str> = all.iter().map(|one| one.word()).collect();
    assert_eq!(codes.len(), all.len());
    assert!(codes.iter().all(|code| !code.is_empty()));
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
