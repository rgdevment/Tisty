use super::*;
use crate::Refusal;
use crate::going::PERMISSIONS;
use crate::manifest::{Root, read};
use crate::runs::Platform;

const WHOLE: &str = r#"{"id":"kanban-board","name":"Kanban","version":"1.0.0","api":"1.0.0","description":"A board.",
    "author":{"name":"Ana","url":"https://example.com"},"repository":"https://example.com/kanban","license":"MIT",
    "tisty":">=1.0.0","platforms":["windows"],"permissions":[],"contributes":{}}"#;

fn fields() -> Value {
    told()["fields"].clone()
}

fn without(field: &str) -> Vec<u8> {
    let mut said: Value = serde_json::from_str(WHOLE).unwrap();
    said.as_object_mut().unwrap().remove(field);
    said.to_string().into_bytes()
}

#[test]
fn what_it_says_is_needed_is_what_reading_one_needs() {
    let fields = fields();
    let needed = fields["required"].as_array().unwrap();

    assert!(read(WHOLE.as_bytes()).is_ok());
    for field in fields["properties"].as_object().unwrap().keys() {
        let missing = read(&without(field)) == Err(Refusal::MissingField(field.clone()));
        assert_eq!(needed.contains(&json!(field)), missing, "{field}");
    }
}

#[test]
fn it_tells_every_field_down_to_the_last_one_and_takes_no_other() {
    let fields = fields();
    let bar = &fields["properties"]["contributes"]["properties"]["bars"]["items"];

    assert_eq!(fields["additionalProperties"], false);
    assert_eq!(bar["additionalProperties"], false);
    assert_eq!(bar["properties"]["where"]["enum"][0], "doc");
    assert!(bar["properties"]["when"].to_string().contains("archived"));
    assert!(!fields.to_string().contains("$ref"));
}

#[test]
fn a_type_of_document_offers_nothing_only_tistys_own_say() {
    let fields = fields();
    let document = &fields["properties"]["documents"]["items"]["properties"];

    for own in ["name", "entries", "texts"] {
        assert!(document.get(own).is_none(), "{own}");
    }
    assert!(document.get("madeBy").is_some());
}

#[test]
fn every_word_it_lists_is_one_a_manifest_takes() {
    for one in PLATFORMS {
        assert!(Platform::named(one).is_some(), "{one}");
    }
    for one in ROOTS {
        assert!(Root::named(one).is_some(), "{one}");
    }
    for one in SETTINGS {
        let mut said: Value = serde_json::from_str(WHOLE).unwrap();
        said["permissions"] = json!([{ "id": "settings.own", "required": true, "why": "Yours." }]);
        said["contributes"] = json!({ "settings": [{ "id": "a", "title": "A", "kind": one }] });
        let read = read(said.to_string().as_bytes());
        let unknown =
            matches!(&read, Err(Refusal::BadContribution { why, .. }) if why.contains("kind is"));
        assert!(!unknown, "{one}: {read:?}");
    }
}

#[test]
fn what_goes_away_is_told_by_the_list_it_is_in_and_is_there_to_go() {
    let gone = |name, instead| Going {
        name,
        since: "1.1",
        instead,
    };
    let two = [
        ("libraries", gone("mermaid@12", "mermaid@13")),
        (PERMISSIONS, gone("sync.linked", "sync.run")),
    ];
    assert_eq!(
        json!(going(&two)),
        json!({
            "libraries": { "mermaid@12": { "since": "1.1", "instead": "mermaid@13" } },
            "permissions": { "sync.linked": { "since": "1.1", "instead": "sync.run" } },
        })
    );
    let told = told();
    for (of, one) in IN_MANIFEST.iter().chain(&two) {
        let there = match *of {
            PERMISSIONS => told[of].get(one.name).is_some(),
            _ => told["words"][of]
                .as_array()
                .unwrap()
                .contains(&json!(one.name)),
        };
        assert!(there, "{of} {}", one.name);
    }
}

#[test]
fn a_permission_says_its_risk_and_what_narrows_it() {
    let all = permissions();

    assert_eq!(all.len(), TABLE.len());
    assert_eq!(
        all["tasks.read"],
        json!({ "risk": "minimal", "reach": { "by": "list", "needed": false } })
    );
    assert_eq!(
        all["network.fetch"],
        json!({ "risk": "risky", "reach": { "by": "hosts", "needed": true } })
    );
    assert_eq!(all["docs.locked"]["optionalOnly"], true);
    assert_eq!(all["docs.protect"]["changesTisty"], true);
}
