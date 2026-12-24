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

const NOTHING: Here<'static> = Here {
    folders: &|_| false,
    lists: &|_| false,
    saved: &|_, _| false,
};

#[test]
fn each_type_reads_with_its_default() {
    let toggle =
        read_one(r#"{"id":"compact","kind":"toggle","title":"Compact","default":true}"#).unwrap();
    assert_eq!(toggle.default_value(), json!(true));
    let choice = read_one(
        r#"{"id":"columns","kind":"choice","title":"Columns","options":[{"id":"three","title":"Three"},{"id":"five","title":"Five"}]}"#,
    )
    .unwrap();
    assert_eq!(choice.default_value(), json!("three"));
    let text = read_one(r#"{"id":"label","kind":"text","title":"Label"}"#).unwrap();
    assert_eq!(text.default_value(), json!(""));
    let number = read_one(
        r#"{"id":"days","kind":"number","title":"Days","min":1,"max":30,"step":1,"default":7,"hint":"How far ahead"}"#,
    )
    .unwrap();
    assert_eq!(number.default_value(), json!(7));
    assert_eq!(number.hint.as_deref(), Some("How far ahead"));
    let folder = read_one(r#"{"id":"home","kind":"folder","title":"Where it lives"}"#).unwrap();
    assert_eq!(folder.default_value(), Value::Null);
}

#[test]
fn settings_without_their_permission_do_not_install() {
    let asked = manifest_with("", r#"{"id":"compact","kind":"toggle","title":"Compact"}"#);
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
        r#"{"id":"home","kind":"path","title":"Home"}"#,
        r#"{"id":"home","kind":"folder","title":"Home","default":"C:/Users"}"#,
        r#"{"id":"Bad_Id","kind":"toggle","title":"Bad"}"#,
        r#"{"id":"compact","kind":"toggle","title":""}"#,
        r#"{"id":"compact","kind":"toggle","title":"Compact","default":"yes"}"#,
        r#"{"id":"compact","kind":"toggle","title":"Compact","min":1}"#,
        r#"{"id":"columns","kind":"choice","title":"Columns","options":[]}"#,
        r#"{"id":"columns","kind":"choice","title":"Columns","options":[{"id":"a","title":"A"},{"id":"a","title":"B"}]}"#,
        r#"{"id":"columns","kind":"choice","title":"Columns","options":[{"id":"a","title":"A"}],"default":"b"}"#,
        r#"{"id":"label","kind":"text","title":"Label","default":"two\nlines"}"#,
        r#"{"id":"days","kind":"number","title":"Days","max":30}"#,
        r#"{"id":"days","kind":"number","title":"Days","min":5,"max":1}"#,
        r#"{"id":"days","kind":"number","title":"Days","min":0,"max":10,"step":3,"default":4}"#,
        r#"{"id":"days","kind":"number","title":"Days","min":0,"max":10,"step":0}"#,
        r#"{"id":"days","kind":"number","title":"Days","min":0,"max":10000000000}"#,
    ] {
        assert!(refused(bad), "{bad}");
    }
    let many: Vec<String> = (0..13)
        .map(|n| format!(r#"{{"id":"o{n}","title":"O"}}"#))
        .collect();
    assert!(refused(&format!(
        r#"{{"id":"columns","kind":"choice","title":"Columns","options":[{}]}}"#,
        many.join(",")
    )));
    let twenty_one: Vec<String> = (0..21)
        .map(|n| format!(r#"{{"id":"s{n}","kind":"toggle","title":"S"}}"#))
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
        r#"{"id":"compact","kind":"toggle","title":"Compact"},
        {"id":"columns","kind":"choice","title":"Columns","options":[{"id":"three","title":"Three"},{"id":"five","title":"Five"}]},
        {"id":"label","kind":"text","title":"Label"},
        {"id":"days","kind":"number","title":"Days","min":1,"max":30,"step":2,"default":7},
        {"id":"home","kind":"folder","title":"Where it lives"}"#,
    )
    .unwrap()
    .contributes
    .settings
}

#[test]
fn only_a_value_its_type_takes_is_kept() {
    let settings = schema();
    let here = Here {
        folders: &|id| id == "01HQFOLDER",
        ..NOTHING
    };
    let mut chosen = Chosen::default();
    assert!(chosen.set(&settings, "compact", json!(true), &here));
    assert!(chosen.set(&settings, "columns", json!("five"), &here));
    assert!(chosen.set(&settings, "days", json!(9), &here));
    assert!(chosen.set(&settings, "home", json!("01HQFOLDER"), &here));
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
            !chosen.set(&settings, id, value.clone(), &here),
            "{id} {value}"
        );
    }
    let held = chosen.held(&settings, &here);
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
    let held = kept.held(&settings, &NOTHING);
    assert_eq!(held["columns"], json!("three"));
    assert_eq!(held["days"], json!(7));
    assert_eq!(held["home"], Value::Null);
    assert!(!held.contains_key("gone"));
    assert_eq!(
        Chosen::read(b"not json").held(&settings, &NOTHING)["compact"],
        json!(false)
    );
}

#[test]
fn a_text_that_looks_like_a_mark_is_only_a_text() {
    let settings = schema();
    let mut chosen = Chosen::default();
    let marks = "agent: claude/rule/CLAUDE.md kind: diary";
    assert!(chosen.set(&settings, "label", json!(marks), &NOTHING));
    assert!(!chosen.set(&settings, "label", json!("---\nagent: x\n---"), &NOTHING));
    let written: Value = serde_json::from_slice(&chosen.written()).unwrap();
    assert_eq!(written, json!({ "label": marks }));
}

#[test]
fn setting_one_lets_go_of_what_the_plugin_no_longer_declares() {
    let settings = schema();
    let mut chosen = Chosen::read(br#"{"gone":true,"compact":true}"#);
    assert!(chosen.set(&settings, "days", json!(11), &NOTHING));
    let written: Value = serde_json::from_slice(&chosen.written()).unwrap();
    assert_eq!(written, json!({ "compact": true, "days": 11 }));
}

const REACHES: &str = r#"{"id":"settings.own","why":"It needs it.","required":true},{"id":"network.fetch","why":"It asks there.","required":true,"hosts":["api.example.com"]}"#;

fn one_reaching(setting: &str) -> Result<Setting, Refusal> {
    manifest_with(REACHES, setting).map(|one| one.contributes.settings[0].clone())
}

#[test]
fn a_secret_names_a_host_the_plugin_asks_to_reach() {
    let secret =
        one_reaching(r#"{"id":"token","kind":"secret","title":"Token","host":"api.example.com"}"#)
            .unwrap();
    assert_eq!(secret.default_value(), json!(false));
    for bad in [
        r#"{"id":"token","kind":"secret","title":"Token"}"#,
        r#"{"id":"token","kind":"secret","title":"Token","host":"evil.example.net"}"#,
        r#"{"id":"token","kind":"secret","title":"Token","host":"localhost"}"#,
        r#"{"id":"token","kind":"secret","title":"Token","host":"https://api.example.com"}"#,
        r#"{"id":"token","kind":"secret","title":"Token","host":"api.example.com","default":"x"}"#,
        r#"{"id":"token","kind":"text","title":"Token","host":"api.example.com"}"#,
        r#"{"id":"into","kind":"list","title":"Into","host":"api.example.com"}"#,
        r#"{"id":"into","kind":"list","title":"Into","default":"01HQLIST"}"#,
    ] {
        assert!(one_reaching(bad).is_err(), "{bad}");
    }
    assert!(refused(
        r#"{"id":"token","kind":"secret","title":"Token","host":"api.example.com"}"#
    ));
}

#[test]
fn a_secret_is_only_told_as_there_being_one_for_its_host() {
    let settings = [one_reaching(
        r#"{"id":"token","kind":"secret","title":"Token","host":"api.example.com"}"#,
    )
    .unwrap()];
    let here = Here {
        saved: &|setting, host| setting == "token" && host == "api.example.com",
        ..NOTHING
    };
    let mut chosen = Chosen::read(br#"{"token":"written as a text by an older version"}"#);
    assert_eq!(chosen.held(&settings, &here)["token"], json!(true));
    assert_eq!(chosen.held(&settings, &NOTHING)["token"], json!(false));
    assert!(!chosen.set(&settings, "token", json!("x"), &here));
    assert!(!chosen.set(&settings, "token", json!(true), &here));
}

#[test]
fn a_list_is_one_the_plugin_reaches_or_none() {
    let settings = [read_one(r#"{"id":"into","kind":"list","title":"Into"}"#).unwrap()];
    let here = Here {
        lists: &|id| id == "01HQLIST",
        ..NOTHING
    };
    let mut chosen = Chosen::default();
    assert_eq!(chosen.held(&settings, &here)["into"], Value::Null);
    assert!(chosen.set(&settings, "into", json!("01HQLIST"), &here));
    assert!(!chosen.set(&settings, "into", json!("01HQOTHER"), &here));
    assert_eq!(chosen.held(&settings, &here)["into"], json!("01HQLIST"));
    assert_eq!(chosen.held(&settings, &NOTHING)["into"], Value::Null);
    assert!(chosen.set(&settings, "into", Value::Null, &here));
}
