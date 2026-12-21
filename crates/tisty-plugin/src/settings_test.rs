use serde_json::{Value, json};

use super::*;
use crate::manifest;

const ASKED: &str = r#"{"id":"settings.own","why":"It needs it.","required":true}"#;

fn manifest_with(permissions: &str, settings: &str) -> Result<manifest::Manifest, Refusal> {
    let bytes = format!(
        r#"{{"id":"kanban-board","name":"Kanban","version":"1.0.0","api":"1.0.0",
        "description":"A board.","author":{{"name":"Ana","url":"https://example.com"}},"repository":"https://example.com/kanban","license":"MIT","tisty":">=1.0.0","platforms":["windows","macos","linux"],
        "permissions":[{permissions}],"contributes":{{"settings":[{settings}]}}}}"#
    );
    manifest::read(bytes.as_bytes())
}

fn read_one(setting: &str) -> Result<Setting, Refusal> {
    manifest_with(ASKED, setting).map(|one| one.contributes.settings[0].clone())
}

fn refused(setting: &str) -> bool {
    matches!(
        manifest_with(ASKED, setting),
        Err(Refusal::BadContribution {
            kind: "settings",
            ..
        })
    )
}

const NO_FOLDER: &dyn Fn(&str) -> bool = &|_| false;

#[test]
fn each_type_reads_with_its_default() {
    let toggle =
        read_one(r#"{"id":"compact","type":"toggle","title":"Compact","default":true}"#).unwrap();
    assert_eq!(toggle.default_value(), json!(true));
    let choice = read_one(
        r#"{"id":"columns","type":"choice","title":"Columns","options":[{"id":"three","title":"Three"},{"id":"five","title":"Five"}]}"#,
    )
    .unwrap();
    assert_eq!(choice.default_value(), json!("three"));
    let text = read_one(r#"{"id":"label","type":"text","title":"Label"}"#).unwrap();
    assert_eq!(text.default_value(), json!(""));
    let number = read_one(
        r#"{"id":"days","type":"number","title":"Days","min":1,"max":30,"step":1,"default":7,"hint":"How far ahead"}"#,
    )
    .unwrap();
    assert_eq!(number.default_value(), json!(7));
    assert_eq!(number.hint.as_deref(), Some("How far ahead"));
    let folder = read_one(r#"{"id":"home","type":"folder","title":"Where it lives"}"#).unwrap();
    assert_eq!(folder.default_value(), Value::Null);
}

#[test]
fn settings_without_their_permission_do_not_install() {
    let asked = manifest_with("", r#"{"id":"compact","type":"toggle","title":"Compact"}"#);
    assert!(matches!(
        asked,
        Err(Refusal::ContributionUnasked {
            kind: "settings",
            permission: "settings.own"
        })
    ));
}

#[test]
fn a_setting_tisty_cannot_draw_does_not_install() {
    for bad in [
        r#"{"id":"home","type":"path","title":"Home"}"#,
        r#"{"id":"home","type":"folder","title":"Home","default":"C:/Users"}"#,
        r#"{"id":"Bad_Id","type":"toggle","title":"Bad"}"#,
        r#"{"id":"compact","type":"toggle","title":""}"#,
        r#"{"id":"compact","type":"toggle","title":"Compact","default":"yes"}"#,
        r#"{"id":"compact","type":"toggle","title":"Compact","min":1}"#,
        r#"{"id":"columns","type":"choice","title":"Columns","options":[]}"#,
        r#"{"id":"columns","type":"choice","title":"Columns","options":[{"id":"a","title":"A"},{"id":"a","title":"B"}]}"#,
        r#"{"id":"columns","type":"choice","title":"Columns","options":[{"id":"a","title":"A"}],"default":"b"}"#,
        r#"{"id":"label","type":"text","title":"Label","default":"two\nlines"}"#,
        r#"{"id":"days","type":"number","title":"Days","max":30}"#,
        r#"{"id":"days","type":"number","title":"Days","min":5,"max":1}"#,
        r#"{"id":"days","type":"number","title":"Days","min":0,"max":10,"step":3,"default":4}"#,
        r#"{"id":"days","type":"number","title":"Days","min":0,"max":10,"step":0}"#,
        r#"{"id":"days","type":"number","title":"Days","min":0,"max":10000000000}"#,
    ] {
        assert!(refused(bad), "{bad}");
    }
    let many: Vec<String> = (0..13)
        .map(|n| format!(r#"{{"id":"o{n}","title":"O"}}"#))
        .collect();
    assert!(refused(&format!(
        r#"{{"id":"columns","type":"choice","title":"Columns","options":[{}]}}"#,
        many.join(",")
    )));
    let twenty_one: Vec<String> = (0..21)
        .map(|n| format!(r#"{{"id":"s{n}","type":"toggle","title":"S"}}"#))
        .collect();
    assert!(matches!(
        manifest_with(ASKED, &twenty_one.join(",")),
        Err(Refusal::TooManyContributions {
            kind: "settings",
            most: 20
        })
    ));
}

fn schema() -> Vec<Setting> {
    manifest_with(
        ASKED,
        r#"{"id":"compact","type":"toggle","title":"Compact"},
        {"id":"columns","type":"choice","title":"Columns","options":[{"id":"three","title":"Three"},{"id":"five","title":"Five"}]},
        {"id":"label","type":"text","title":"Label"},
        {"id":"days","type":"number","title":"Days","min":1,"max":30,"step":2,"default":7},
        {"id":"home","type":"folder","title":"Where it lives"}"#,
    )
    .unwrap()
    .contributes
    .settings
}

#[test]
fn only_a_value_its_type_takes_is_kept() {
    let settings = schema();
    let folders = |id: &str| id == "01HQFOLDER";
    let mut chosen = Chosen::default();
    assert!(chosen.set(&settings, "compact", json!(true), &folders));
    assert!(chosen.set(&settings, "columns", json!("five"), &folders));
    assert!(chosen.set(&settings, "days", json!(9), &folders));
    assert!(chosen.set(&settings, "home", json!("01HQFOLDER"), &folders));
    for (id, value) in [
        ("compact", json!("true")),
        ("columns", json!("seven")),
        ("days", json!(8)),
        ("days", json!(31)),
        ("days", json!(9.5)),
        ("home", json!("C:/Users/someone")),
        ("home", json!("01HQGONE")),
        ("label", json!("a\nsecond line")),
        ("label", json!("x".repeat(LONGEST_TEXT + 1))),
        ("nobody", json!(true)),
    ] {
        assert!(
            !chosen.set(&settings, id, value.clone(), &folders),
            "{id} {value}"
        );
    }
    let held = chosen.held(&settings, &folders);
    assert_eq!(held["compact"], json!(true));
    assert_eq!(held["columns"], json!("five"));
    assert_eq!(held["days"], json!(9));
    assert_eq!(held["home"], json!("01HQFOLDER"));
    assert_eq!(held["label"], json!(""));
}

#[test]
fn what_no_longer_fits_reads_as_its_default() {
    let settings = schema();
    let kept = Chosen::read(br#"{"columns":"seven","days":8,"home":"01HQFOLDER","gone":1}"#);
    let held = kept.held(&settings, NO_FOLDER);
    assert_eq!(held["columns"], json!("three"));
    assert_eq!(held["days"], json!(7));
    assert_eq!(held["home"], Value::Null);
    assert!(!held.contains_key("gone"));
    assert_eq!(
        Chosen::read(b"not json").held(&settings, NO_FOLDER)["compact"],
        json!(false)
    );
}

#[test]
fn a_text_that_looks_like_a_mark_is_only_a_text() {
    let settings = schema();
    let mut chosen = Chosen::default();
    let marks = "agent: claude/rule/CLAUDE.md kind: diary";
    assert!(chosen.set(&settings, "label", json!(marks), NO_FOLDER));
    assert!(!chosen.set(&settings, "label", json!("---\nagent: x\n---"), NO_FOLDER));
    let written: Value = serde_json::from_slice(&chosen.written()).unwrap();
    assert_eq!(written, json!({ "label": marks }));
}

#[test]
fn setting_one_lets_go_of_what_the_plugin_no_longer_declares() {
    let settings = schema();
    let mut chosen = Chosen::read(br#"{"gone":true,"compact":true}"#);
    assert!(chosen.set(&settings, "days", json!(11), NO_FOLDER));
    let written: Value = serde_json::from_slice(&chosen.written()).unwrap();
    assert_eq!(written, json!({ "compact": true, "days": 11 }));
}
