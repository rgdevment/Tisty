use serde_json::json;

use super::*;
use crate::manifest::Root;
use crate::trees::{Action, Stated, Titled, Tone};

fn titled(id: &str, title: &str) -> Titled {
    Titled {
        id: id.into(),
        title: title.into(),
    }
}

fn tree() -> Tree {
    Tree {
        id: "agents".into(),
        root: Root::Agents,
        sections: vec![titled("rules", "Rules"), titled("skills", "Skills")],
        states: vec![Stated {
            id: "synced".into(),
            title: "Up to date".into(),
            tone: Tone::Ok,
        }],
        notes: vec![titled("only", "Only {name}"), titled("all", "All")],
        actions: vec![Action {
            id: "new-rule".into(),
            title: "New rule".into(),
            command: "rule-new".into(),
        }],
    }
}

fn said(rows: Value) -> Result<(), Fault> {
    let asked = TreeShow::read(&json!({ "tree": "agents", "rows": rows }))?;
    fits(&tree(), &asked.rows)
}

fn doc(id: usize) -> Value {
    json!({ "doc": format!("d{id}") })
}

#[test]
fn the_rows_agents_needs_are_taken() {
    let rows = json!([
        { "folder": "f1", "rows": [
            { "section": "skills", "rows": [{ "tisty": "skills-unused" }, { "doc": "d1", "state": "synced" }] },
            { "section": "rules", "rows": [{ "folder": "f2", "rows": [
                { "section": "rules", "rows": [{ "doc": "d2" }] },
            ] }] },
        ] },
        { "section": "rules",
          "add": { "action": "new-rule", "choices": [{ "name": "Claude", "value": "claude" }] },
          "rows": [{ "name": "Claude", "rows": [{ "doc": "d3", "note": { "id": "only", "name": "Claude" } }] }] },
        { "section": "skills", "rows": [{ "doc": "d4", "note": { "id": "all" } }, { "tisty": "skill-readers" }] },
        { "tisty": "tisty-own" },
    ]);
    said(rows.clone()).unwrap();
    let asked = TreeShow::read(&json!({ "tree": "agents", "rows": rows })).unwrap();
    assert_eq!(serde_json::to_value(&asked.rows).unwrap(), rows);
}

#[test]
fn no_rows_are_a_tree_too() {
    said(json!([])).unwrap();
}

#[test]
fn what_the_manifest_does_not_declare_is_refused() {
    for rows in [
        json!([{ "section": "hooks", "rows": [] }]),
        json!([{ "section": "rules", "add": { "action": "gone" }, "rows": [] }]),
        json!([{ "doc": "d1", "state": "gone" }]),
        json!([{ "doc": "d1", "note": { "id": "gone" } }]),
        json!([{ "tisty": "all-of-it" }]),
        json!([{ "text": "free" }]),
        json!([{ "section": "rules", "rows": [], "title": "Mine" }]),
        json!([{ "section": "rules", "folder": "f", "rows": [] }]),
        json!([{ "folder": "f" }]),
        json!("rows"),
    ] {
        assert_eq!(said(rows.clone()), Err(Fault::invalid("rows")), "{rows}");
    }
}

#[test]
fn each_thing_goes_in_one_place() {
    for rows in [
        json!([doc(1), { "name": "Claude", "rows": [doc(1)] }]),
        json!([{ "folder": "f", "rows": [{ "folder": "f", "rows": [] }] }]),
        json!([{ "section": "rules", "rows": [] }, { "section": "rules", "rows": [] }]),
        json!([{ "tisty": "tisty-own" }, { "tisty": "tisty-own" }]),
        json!([{ "section": "rules", "rows": [], "add": { "action": "new-rule", "choices": [
            { "name": "A", "value": "a" }, { "name": "B", "value": "a" },
        ] } }]),
    ] {
        assert_eq!(said(rows.clone()), Err(Fault::invalid("rows")), "{rows}");
    }
    said(json!([
        { "folder": "f", "rows": [{ "section": "rules", "rows": [] }] },
        { "section": "rules", "rows": [] },
    ]))
    .unwrap();
}

#[test]
fn a_note_is_given_a_name_when_it_says_one_and_only_then() {
    for note in [
        json!({ "id": "only" }),
        json!({ "id": "all", "name": "Claude" }),
    ] {
        assert!(
            said(json!([{ "doc": "d1", "note": note }])).is_err(),
            "{note}"
        );
    }
}

#[test]
fn a_name_is_one_line_that_hides_and_reorders_nothing() {
    let long = "a".repeat(LONGEST_NAME + 1);
    for name in ["", " Claude", "a\nb", "a\u{202e}b", long.as_str()] {
        for rows in [
            json!([{ "name": name, "rows": [] }]),
            json!([{ "doc": "d1", "note": { "id": "only", "name": name } }]),
            json!([{ "section": "rules", "rows": [], "add": { "action": "new-rule", "choices": [{ "name": name, "value": "a" }] } }]),
        ] {
            assert!(said(rows).is_err(), "{name:?}");
        }
    }
}

#[test]
fn the_rows_the_levels_and_the_weight_have_a_ceiling() {
    let many = |most: usize| Value::Array((0..most).map(doc).collect());
    said(many(MOST_ROWS)).unwrap();
    assert_eq!(said(many(MOST_ROWS + 1)), Err(Refused::TooBig.into()));

    let deep = |levels: usize| {
        (1..levels).fold(
            json!([doc(0)]),
            |rows, at| json!([{ "folder": format!("f{at}"), "rows": rows }]),
        )
    };
    said(deep(MOST_LEVELS)).unwrap();
    assert_eq!(said(deep(MOST_LEVELS + 1)), Err(Refused::TooBig.into()));

    let heavy = json!([{ "doc": "a".repeat(MOST_BYTES) }]);
    assert_eq!(said(heavy), Err(Refused::TooBig.into()));
}
