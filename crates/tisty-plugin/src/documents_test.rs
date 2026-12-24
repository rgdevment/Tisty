use serde_json::{Value, json};
use tisty_core::api::documents::kinds::{self, Declaration};
use tisty_core::api::documents::policy::{Indices as Counted, Word};

use super::*;
use crate::manifest;

fn valid() -> Value {
    json!({
        "kind": "kanban-board/minutes",
        "marker": {"field": "kind", "value": "kanban-board/minutes"},
        "madeBy": "person",
        "write": {"mode": "free", "signed": false, "rewrite": "yes", "attach": true},
    })
}

// Each edit sets the value at a JSON pointer, creating the last key if it is new.
fn with(edits: &[(&str, Value)]) -> Value {
    let mut one = valid();
    for (at, value) in edits {
        let (parent, key) = at.rsplit_once('/').unwrap();
        one.pointer_mut(parent).unwrap()[key] = value.clone();
    }
    one
}

// The manifest writes in camelCase what the core keeps in snake_case.
fn renamed(mut one: Value, pairs: [(&str, &str); 2]) -> Value {
    let [(maker, made), (pages, takes)] = pairs;
    let top = one.as_object_mut().unwrap();
    let said = top.remove(maker).unwrap();
    top.insert(made.to_owned(), said);
    if let Some(place) = top.get_mut("place").and_then(Value::as_object_mut)
        && let Some(said) = place.remove(pages)
    {
        place.insert(takes.to_owned(), said);
    }
    one
}

const TO_THE_CORE: [(&str, &str); 2] = [("madeBy", "made_by"), ("takesPages", "takes_pages")];
const TO_A_MANIFEST: [(&str, &str); 2] = [("made_by", "madeBy"), ("takes_pages", "takesPages")];

fn read_in(id: &str, documents: &[Value]) -> Result<manifest::Manifest, Refusal> {
    let bytes = json!({
        "id": id, "name": "Kanban", "version": "1.0.0", "api": "1.0.0",
        "description": "A board.",
        "author": {"name": "Ana", "url": "https://example.com"},
        "repository": "https://example.com/kanban", "license": "MIT", "tisty": ">=1.0.0",
        "platforms": ["windows", "macos", "linux"], "permissions": [], "contributes": {},
        "documents": documents,
    });
    manifest::read(bytes.to_string().as_bytes())
}

fn read_all(documents: &[Value]) -> Result<Vec<DocumentType>, Refusal> {
    read_in("kanban-board", documents).map(|one| one.documents)
}

fn why(one: Value) -> String {
    match read_all(&[one]) {
        Err(Refusal::BadContribution { kind, why, .. }) => {
            assert_eq!(kind, "documents");
            why.to_owned()
        }
        other => panic!("expected a bad contribution, got {other:?}"),
    }
}

#[test]
fn a_valid_declaration_is_read_and_its_place_defaults_to_open() {
    let got = read_all(&[valid()]).unwrap();

    assert_eq!(got.len(), 1);
    assert_eq!(got[0].kind, "kanban-board/minutes");
    assert_eq!(got[0].made_by, Maker::Person);
    assert_eq!(got[0].write.rewrite, Rewrite::Yes);
    assert_eq!(got[0].place, Place::OPEN);
    assert_eq!(got[0].policy, Proposal::default());
}

#[test]
fn signed_may_be_left_out_and_reads_as_not_signed() {
    let mut said = valid();
    said["write"].as_object_mut().unwrap().remove("signed");

    let read = read_all(&[said]).unwrap();

    assert!(!read[0].write.signed);
}

#[test]
fn a_manifest_without_documents_declares_none() {
    let bytes = json!({
        "id": "kanban-board", "name": "Kanban", "version": "1.0.0", "api": "1.0.0",
        "description": "A board.",
        "author": {"name": "Ana", "url": "https://example.com"},
        "repository": "https://example.com/kanban", "license": "MIT", "tisty": ">=1.0.0",
        "platforms": ["windows", "macos", "linux"], "permissions": [], "contributes": {},
    });

    assert!(
        manifest::read(bytes.to_string().as_bytes())
            .unwrap()
            .documents
            .is_empty()
    );
}

#[test]
fn what_is_accepted_reads_as_the_cores_declaration_and_its_policy_as_the_persons_own_word() {
    let policy = json!({"agents": "closed", "share": "never", "plugins": "own",
        "indices": ["brain", "review"],
        "notes": true});
    let none = json!({"mode": "none", "signed": false, "rewrite": "no", "attach": false});
    let cases = [
        valid(),
        with(&[("/policy", policy), ("/madeBy", json!("plugin"))]),
        with(&[("/write", none), ("/madeBy", json!("agents"))]),
    ];
    for one in cases {
        let got = read_all(std::slice::from_ref(&one)).unwrap();
        let mut ours = serde_json::to_value(&got[0]).unwrap();
        // Indices go by name, as in the log, so the proposal is read as a `doc.policy` is.
        let word = Word::from(ours["policy"].take());
        if one.get("policy").is_some() {
            let counted = Counted {
                brain: true,
                review: true,
                ..Counted::NONE
            };
            assert_eq!(word.0.indices, Some(counted));
        }
        ours["policy"] = serde_json::to_value(word.0).unwrap();
        let theirs: Declaration =
            serde_json::from_value(renamed(ours.clone(), TO_THE_CORE)).unwrap();
        let mut back = serde_json::to_value(theirs).unwrap();

        back.as_object_mut().unwrap().remove("texts");
        assert_eq!(renamed(back, TO_A_MANIFEST), ours, "from {one}");
    }
}

#[test]
fn tisty_s_own_types_are_known_in_shape_and_refused_for_what_they_say() {
    for own in kinds::built_in() {
        let mut json = renamed(serde_json::to_value(own).unwrap(), TO_A_MANIFEST);
        json["policy"]["indices"] = json!([]);

        let said: Result<Vec<SaidDocument>, _> = serde_json::from_value(json!([json]));
        assert!(said.is_ok(), "{} is not recognised in shape", own.kind);
        assert!(matches!(
            read_all(&[json]),
            Err(Refusal::BadContribution { .. })
        ));
    }
}

#[test]
fn a_declaration_is_refused_for_each_thing_only_tisty_s_own_types_have() {
    let open =
        json!({"makes": true, "takesPages": true, "moves": true, "copies": true, "goes": true});
    let kept = |flag: &str| {
        let mut one = with(&[("/place", open.clone())]);
        one["place"][flag] = json!(false);
        one
    };
    let bad_kind = |kind: &str| with(&[("/kind", json!(kind))]);
    let marked =
        |field: &str, value: &str| with(&[("/marker", json!({"field": field, "value": value}))]);
    let write = |field: &str, value: Value| with(&[(&format!("/write/{field}"), value)]);
    let mut cases = vec![
        (bad_kind("diary"), "its kind is not"),
        (bad_kind("ideas"), "its kind is not"),
        (bad_kind("mermaid"), "its kind is not"),
        (bad_kind("another-one/minutes"), "its kind is not"),
        (bad_kind("kanban-board/Bad_Name"), "its kind is not"),
        (marked("diary", "on"), "its marker is not"),
        (marked("brainstorm", "on"), "its marker is not"),
        (marked("kind", "kanban-board/other"), "its marker is not"),
        (with(&[("/name", json!({"one": true}))]), "reserve a name"),
        (
            write("mode", json!("append-dated")),
            "by days or by entries",
        ),
        (
            write("mode", json!("append-entries")),
            "by days or by entries",
        ),
        (
            write("rewrite", json!("keep-entries")),
            "by days or by entries",
        ),
        (with(&[("/entries", json!({}))]), "by days or by entries"),
        (write("signed", json!(true)), "signs only"),
        (write("persons", json!(true)), "the person's word"),
        (with(&[("/texts", json!({"makes": "x"}))]), "to word"),
        (
            with(&[("/policy", json!({"indices": ["brain", "calendar"]}))]),
            "an index that is not",
        ),
        (
            with(&[("/policy", json!({"indices": ["brain", "brain"]}))]),
            "an index twice",
        ),
    ];
    let none = |rewrite: &str, attach: bool| {
        with(&[(
            "/write",
            json!({"mode": "none", "signed": false, "rewrite": rewrite, "attach": attach}),
        )])
    };
    cases.push((none("yes", false), "nothing is written in"));
    cases.push((none("no", true), "nothing is written in"));
    for flag in ["makes", "takesPages", "moves", "copies", "goes"] {
        cases.push((kept(flag), "from being moved, copied"));
    }
    for (one, part) in cases {
        let said = why(one.clone());
        assert!(said.contains(part), "{one} was refused for `{said}`");
    }
}

#[test]
fn an_official_id_declaring_diary_is_refused_too() {
    let diary = with(&[("/kind", json!("diary"))]);

    assert!(matches!(
        read_in("diary", &[diary]),
        Err(Refusal::BadContribution { .. })
    ));
}

#[test]
fn a_kind_declared_twice_or_past_ten_is_refused() {
    assert_eq!(why_of(&[valid(), valid()]), "it is declared twice");

    let many: Vec<Value> = (0..11)
        .map(|n| {
            let kind = format!("kanban-board/type-{}", char::from(b'a' + n));
            with(&[
                ("/kind", json!(kind)),
                ("/marker", json!({"field": "kind", "value": kind})),
            ])
        })
        .collect();
    assert!(matches!(
        read_all(&many),
        Err(Refusal::TooManyContributions { most: 10, .. })
    ));
    assert_eq!(read_all(&many[..10]).unwrap().len(), 10);
}

fn why_of(documents: &[Value]) -> &'static str {
    match read_all(documents) {
        Err(Refusal::BadContribution { why, .. }) => why,
        other => panic!("expected a bad contribution, got {other:?}"),
    }
}

#[test]
fn an_unknown_field_in_any_object_is_unreadable() {
    let cases = [
        with(&[("/extra", json!(1))]),
        with(&[("/marker/extra", json!(1))]),
        with(&[("/write/extra", json!(1))]),
        with(&[("/policy", json!({"extra": 1}))]),
        with(&[(
            "/place",
            json!({"makes": true, "takesPages": true, "moves": true,
            "copies": true, "goes": true, "extra": true}),
        )]),
    ];
    for one in cases {
        assert!(
            matches!(
                read_all(std::slice::from_ref(&one)),
                Err(Refusal::Unreadable(_))
            ),
            "{one} was not unreadable"
        );
    }
}

#[test]
fn the_cores_spelling_of_a_key_is_not_one_a_manifest_takes() {
    let mut old = valid();
    let said = old.as_object_mut().unwrap().remove("madeBy").unwrap();
    old["made_by"] = said;
    let place =
        json!({"makes": true, "takes_pages": true, "moves": true, "copies": true, "goes": true});

    for one in [old, with(&[("/place", place)])] {
        assert!(
            matches!(
                read_all(std::slice::from_ref(&one)),
                Err(Refusal::Unreadable(_))
            ),
            "{one} was read"
        );
    }
}

#[test]
fn a_valid_title_is_kept_and_no_title_stays_none() {
    let titled = read_all(&[with(&[("/title", json!("Minutes"))])]).unwrap();

    assert_eq!(titled[0].title.as_deref(), Some("Minutes"));
    assert_eq!(read_all(&[valid()]).unwrap()[0].title, None);
}

#[test]
fn a_title_that_is_empty_multiline_long_or_hides_text_is_refused() {
    let long = "x".repeat(61);
    for said in [
        String::new(),
        "Min\nutes".to_owned(),
        long,
        "Min\u{202e}utes".to_owned(),
        "Min\u{200b}utes".to_owned(),
    ] {
        let one = with(&[("/title", json!(said))]);
        assert!(
            matches!(read_all(&[one]), Err(Refusal::BadContribution { .. })),
            "{said:?} was accepted"
        );
    }
}

#[test]
fn a_title_posing_as_tisty_or_another_type_is_text_and_the_kind_stays_the_manifests() {
    for said in ["Diario", "Tisty \u{b7} Ideas", "kanban-board/board"] {
        let got = read_all(&[with(&[("/title", json!(said))])]).unwrap();

        assert_eq!(got[0].title.as_deref(), Some(said));
        assert_eq!(got[0].kind, "kanban-board/minutes");
    }
}
