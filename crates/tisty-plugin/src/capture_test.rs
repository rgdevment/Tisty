use std::collections::BTreeMap;

use super::*;
use crate::manifest::{self, Reach};
use crate::record::Grant;
use crate::trust::Provenance;

const MODE: &str =
    r#"{"id":"note","title":"Note","icon":"pencil","hint":"Say it","to":"the notebook"}"#;

fn manifest_with(permissions: &str, captures: &str) -> Result<manifest::Manifest, Refusal> {
    let bytes = format!(
        r#"{{"id":"notebook","name":"Notebook","version":"1.0.0","api":"1.0.0",
        "description":"A notebook.","author":{{"name":"Ana","url":"https://example.com"}},"repository":"https://example.com/notebook","license":"MIT","tisty":">=1.0.0","platforms":["windows"],
        "permissions":[{permissions}],"contributes":{{"captures":[{captures}]}}}}"#
    );
    manifest::read(bytes.as_bytes())
}

const ASKED: &str = r#"{"id":"ui.capture","why":"It keeps notes.","required":true}"#;

fn read_modes(captures: &str) -> Result<Vec<Capture>, Refusal> {
    manifest_with(ASKED, captures).map(|one| one.contributes.captures)
}

fn mode_with(field: &str, value: &str) -> String {
    let mut fields = vec![
        ("id", "note"),
        ("title", "Note"),
        ("icon", "pencil"),
        ("hint", "Say it"),
        ("to", "the notebook"),
    ];
    for one in &mut fields {
        if one.0 == field {
            one.1 = value;
        }
    }
    let body: Vec<String> = fields
        .iter()
        .map(|(name, text)| format!(r#""{name}":"{text}""#))
        .collect();
    format!("{{{}}}", body.join(","))
}

fn bad_one(result: Result<Vec<Capture>, Refusal>) {
    match result {
        Err(Refusal::BadContribution { kind, .. }) => assert_eq!(kind, "captures"),
        other => panic!("expected a bad capture, got {other:?}"),
    }
}

fn grant(id: &str) -> Grant {
    Grant {
        id: id.to_owned(),
        required: true,
        reach: Reach::Everything,
        within: None,
    }
}

fn holding(provenance: Provenance, granted: Vec<Grant>) -> Installed {
    Installed {
        id: "notebook".to_owned(),
        name: "Notebook".to_owned(),
        version: "1.0.0".to_owned(),
        api: "1.0.0".to_owned(),
        print: "abc".to_owned(),
        provenance,
        sealed_by: None,
        declared: granted.clone(),
        granted,
        guides: BTreeMap::new(),
        linked: Vec::new(),
        stated: crate::runs::Stated::default(),
    }
}

fn listed() -> Installed {
    holding(Provenance::Listed, vec![grant(PERMISSION)])
}

fn mode(id: &str, most: Option<usize>) -> Capture {
    Capture {
        id: id.to_owned(),
        title: "Note".to_owned(),
        icon: "pencil".to_owned(),
        hint: "Say it".to_owned(),
        to: "the notebook".to_owned(),
        most,
    }
}

#[test]
fn a_valid_mode_is_read_with_its_words_and_no_limit() {
    let got = read_modes(MODE).unwrap();

    assert_eq!(got, vec![mode("note", None)]);
}

#[test]
fn the_most_a_mode_takes_is_read_back() {
    let got = read_modes(&MODE.replace('}', r#","most":80}"#)).unwrap();

    assert_eq!(got[0].most, Some(80));
}

#[test]
fn modes_are_kept_in_the_order_they_were_written() {
    let two = format!("{},{}", mode_with("id", "zeta"), mode_with("id", "alpha"));

    let ids: Vec<String> = read_modes(&two)
        .unwrap()
        .into_iter()
        .map(|one| one.id)
        .collect();

    assert_eq!(ids, ["zeta", "alpha"]);
}

#[test]
fn a_mode_without_the_permission_is_refused() {
    let got = manifest_with(
        r#"{"id":"ui.views","why":"It needs it.","required":true}"#,
        MODE,
    );

    assert!(matches!(
        got,
        Err(Refusal::ContributionUnasked {
            kind: "captures",
            permission: "ui.capture"
        })
    ));
}

#[test]
fn an_icon_tisty_does_not_draw_is_refused() {
    bad_one(read_modes(&mode_with("icon", "rocket")));
}

#[test]
fn the_two_icons_the_captures_added_are_drawn() {
    for icon in ["pencil", "leaf"] {
        assert!(read_modes(&mode_with("icon", icon)).is_ok(), "{icon}");
    }
}

#[test]
fn the_most_a_mode_takes_must_be_between_one_and_a_hundred_thousand() {
    for most in [0, 100_001] {
        bad_one(read_modes(
            &MODE.replace('}', &format!(r#","most":{most}}}"#)),
        ));
    }
    for most in [1, 100_000] {
        assert!(
            read_modes(&MODE.replace('}', &format!(r#","most":{most}}}"#))).is_ok(),
            "{most}"
        );
    }
}

#[test]
fn a_title_hint_or_destination_that_is_empty_or_hides_something_is_refused() {
    for field in ["title", "hint", "to"] {
        for value in ["", " ", " padded ", "two\\nlines", "a\\u202eb", "a\\u200bb"] {
            bad_one(read_modes(&mode_with(field, value)));
        }
    }
}

#[test]
fn a_mode_declared_twice_is_refused() {
    bad_one(read_modes(&format!("{MODE},{MODE}")));
}

#[test]
fn more_than_five_modes_are_refused() {
    let six: Vec<String> = (0..6)
        .map(|n| mode_with("id", &format!("mode-{n}")))
        .collect();

    assert!(matches!(
        read_modes(&six.join(",")),
        Err(Refusal::TooManyContributions {
            kind: "captures",
            most: 5
        })
    ));
    assert!(read_modes(&six[..5].join(",")).is_ok());
}

#[test]
fn an_id_that_is_not_a_key_is_refused() {
    bad_one(read_modes(&mode_with("id", "Not A Key")));
}

#[test]
fn a_field_the_manifest_does_not_know_in_a_mode_is_refused() {
    assert!(read_modes(&MODE.replace('}', r#","color":"red"}"#)).is_err());
}

#[test]
fn a_package_with_modes_needs_its_main_page() {
    let got = manifest_with(ASKED, MODE).unwrap().contributes;

    assert!(got.entries().contains("index.html"));
    assert!(!got.is_empty());
}

#[test]
fn a_package_without_modes_asks_for_no_main_page_on_their_account() {
    let got = manifest_with(ASKED, "").unwrap().contributes;

    assert!(got.entries().is_empty());
}

#[test]
fn words_go_to_a_mode_of_the_plugin_that_it_lets_take_them() {
    let modes = [mode("note", None), mode("other", Some(5))];

    let got = taking(&listed(), &modes, "other", "hello").unwrap();

    assert_eq!(got.id, "other");
}

#[test]
fn without_the_permission_the_words_stay() {
    let record = holding(Provenance::Listed, vec![]);

    assert_eq!(
        taking(&record, &[mode("note", None)], "note", "hello"),
        Err(Kept::Denied)
    );
}

#[test]
fn a_permission_above_what_its_provenance_allows_does_not_count() {
    let record = holding(Provenance::Loose, vec![grant(PERMISSION)]);

    assert_eq!(
        taking(&record, &[mode("note", None)], "note", "hello"),
        Err(Kept::Denied)
    );
}

#[test]
fn a_mode_of_another_plugin_takes_nothing() {
    assert_eq!(
        taking(&listed(), &[mode("note", None)], "theirs", "hello"),
        Err(Kept::NoMode)
    );
}

#[test]
fn empty_words_are_not_handed_over() {
    for text in ["", "  ", "\n\t"] {
        assert_eq!(
            taking(&listed(), &[mode("note", None)], "note", text),
            Err(Kept::Empty),
            "{text:?}"
        );
    }
}

#[test]
fn words_past_the_most_of_the_mode_or_of_all_are_not_handed_over() {
    let short = [mode("note", Some(3))];
    assert!(taking(&listed(), &short, "note", "abc").is_ok());
    assert_eq!(
        taking(&listed(), &short, "note", "abcd"),
        Err(Kept::TooLong)
    );

    let open = [mode("note", None)];
    assert!(taking(&listed(), &open, "note", &"a".repeat(LONGEST)).is_ok());
    assert_eq!(
        taking(&listed(), &open, "note", &"a".repeat(LONGEST + 1)),
        Err(Kept::TooLong)
    );
}

#[test]
fn the_most_counts_characters_and_not_bytes() {
    let modes = [mode("note", Some(3))];

    assert!(taking(&listed(), &modes, "note", "ñññ").is_ok());
    assert!(taking(&listed(), &modes, "note", "日本語").is_ok());
    assert_eq!(
        taking(&listed(), &modes, "note", "ññññ"),
        Err(Kept::TooLong)
    );
}

#[test]
fn a_reason_of_two_hundred_characters_is_shown_and_one_more_is_not() {
    let fits = "a".repeat(200);

    assert_eq!(reason(&fits), Some(fits.as_str()));
    assert_eq!(reason(&"a".repeat(201)), None);
    assert_eq!(reason(&"ñ".repeat(200)), Some("ñ".repeat(200).as_str()));
}

#[test]
fn a_reason_with_a_line_break_or_nothing_to_show_is_not_shown() {
    for said in [
        "",
        " ",
        "one\ntwo",
        "one\r\ntwo",
        "tab\there",
        "a\u{202e}b",
        " padded",
    ] {
        assert_eq!(reason(said), None, "{said:?}");
    }
}
