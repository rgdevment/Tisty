use std::collections::BTreeMap;

use serde_json::{Value, json};

use super::*;
use crate::locale;
use crate::manifest::{self, Manifest};
use crate::package::Package;
use crate::record::Grant;
use crate::trust::Provenance;

fn asking(id: &str) -> Value {
    json!({"id": id, "why": "It shows them.", "required": true})
}

fn reading(more: Value) -> Value {
    let mut all = asking("docs.read");
    all.as_object_mut()
        .unwrap()
        .extend(more.as_object().unwrap().clone());
    all
}

fn card(id: &str) -> Value {
    json!({"id": id, "title": "Agents", "root": "agents", "entry": "card.html"})
}

fn written(permissions: &[Value], cards: &[Value]) -> Vec<u8> {
    json!({
        "id": "notebook", "name": "Notebook", "version": "1.0.0", "api": "1.0.0",
        "description": "A notebook.",
        "author": {"name": "Ana", "url": "https://example.com"},
        "repository": "https://example.com/notebook", "license": "MIT", "tisty": ">=1.0.0",
        "platforms": ["windows"], "permissions": permissions,
        "contributes": {"cards": cards},
    })
    .to_string()
    .into_bytes()
}

fn read_with(permissions: &[Value], cards: &[Value]) -> Result<Manifest, Refusal> {
    manifest::read(&written(permissions, cards))
}

fn over_agents() -> Vec<Value> {
    vec![asking(PERMISSION), reading(json!({"root": "agents"}))]
}

fn why(read: Result<Manifest, Refusal>) -> &'static str {
    match read {
        Err(Refusal::BadContribution {
            kind: "cards", why, ..
        }) => why,
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_card_over_the_agents_folder_is_read_and_its_page_is_one_tisty_opens() {
    let read = read_with(&over_agents(), &[card("agent")]).unwrap();

    let one = &read.contributes.cards[0];
    assert_eq!(
        (one.id.as_str(), one.title.as_str(), one.root),
        ("agent", "Agents", Root::Agents)
    );
    assert!(!read.contributes.is_empty());
    assert!(read.contributes.entries().contains("card.html"));
}

#[test]
fn a_card_needs_its_permission_and_to_read_the_folder_it_stands_in() {
    let whole = [asking(PERMISSION), asking("docs.read")];
    assert!(read_with(&whole, &[card("agent")]).is_ok());

    assert_eq!(
        read_with(&over_agents()[1..], &[card("agent")]),
        Err(Refusal::ContributionUnasked {
            kind: "cards",
            permission: PERMISSION
        })
    );
    let unread = "it stands in a folder the plugin does not ask to read";
    assert_eq!(
        why(read_with(&[asking(PERMISSION)], &[card("agent")])),
        unread
    );
    let elsewhere = [asking(PERMISSION), reading(json!({"folder": "Recipes"}))];
    assert_eq!(why(read_with(&elsewhere, &[card("agent")])), unread);
}

#[test]
fn a_card_stands_only_in_a_folder_tisty_knows_and_one_to_each() {
    let mut other = card("agent");
    other["root"] = json!("recipes");
    assert_eq!(
        why(read_with(&over_agents(), &[other])),
        "its root is not a folder Tisty itself knows"
    );
    assert_eq!(
        why(read_with(&over_agents(), &[card("agent"), card("second")])),
        "its folder already has a card"
    );
}

#[test]
fn a_card_with_a_page_a_title_or_a_field_it_may_not_have_is_refused() {
    for (field, value) in [
        ("entry", json!("../card.html")),
        ("entry", json!("card.js")),
        ("title", json!(" ")),
        ("title", json!("Approved\u{202e}")),
        ("id", json!("Not An Id")),
    ] {
        let mut one = card("agent");
        one[field] = value.clone();
        assert!(
            matches!(
                read_with(&over_agents(), &[one]),
                Err(Refusal::BadContribution { kind: "cards", .. })
            ),
            "{field}: {value}"
        );
    }
    let mut more = card("agent");
    more["folder"] = json!("Recipes");
    assert!(matches!(
        read_with(&over_agents(), &[more]),
        Err(Refusal::Unreadable(_))
    ));
}

#[test]
fn its_title_is_said_in_each_language_and_only_of_a_card_it_adds() {
    let read = |said: &str| {
        let manifest = written(&over_agents(), &[card("agent")]);
        let package = Package::from_contents(BTreeMap::from([
            ("manifest.json".to_owned(), manifest.clone()),
            ("locales/es.json".to_owned(), said.as_bytes().to_vec()),
        ]))
        .unwrap();
        locale::read(&manifest::read(&manifest).unwrap(), &package)
    };

    let said = read(r#"{"cards":{"agent":"Agentes"}}"#).unwrap();
    assert_eq!(said["es"].cards["agent"], "Agentes");
    assert!(matches!(
        read(r#"{"cards":{"other":"Agentes"}}"#),
        Err(Refusal::BadLocale { .. })
    ));
}

#[test]
fn a_card_shows_only_while_the_person_leaves_it_on() {
    let holding = |granted: Vec<Grant>| Installed {
        id: "notebook".to_owned(),
        name: "Notebook".to_owned(),
        version: "1.0.0".to_owned(),
        api: "1.0.0".to_owned(),
        print: "abc".to_owned(),
        provenance: Provenance::Loose,
        sealed_by: None,
        declared: granted.clone(),
        granted,
        guides: BTreeMap::new(),
        linked: Vec::new(),
        stated: crate::runs::Stated::default(),
    };
    let granted = Grant {
        id: PERMISSION.to_owned(),
        required: true,
        reach: crate::manifest::Reach::Everything,
        within: None,
    };

    assert!(may_show(&holding(vec![granted])));
    assert!(!may_show(&holding(Vec::new())));
}

fn asks_ahead(permissions: &[Value], ahead: Value) -> Result<Manifest, Refusal> {
    let mut one = card("agent");
    one["ahead"] = ahead;
    read_with(permissions, &[one])
}

#[test]
fn any_card_asks_ahead_for_what_it_reads_of_its_document() {
    let ahead = json!([{"method": "docs.get"}, {"method": "agents.get"}]);
    let reads = [
        asking(PERMISSION),
        asking("docs.read"),
        asking("agents.read"),
    ];

    let read = asks_ahead(&reads, ahead.clone()).unwrap();
    let said = serde_json::to_value(&read.contributes.cards[0]).unwrap();
    assert_eq!(said["ahead"], ahead);

    let none = read_with(&reads, &[card("agent")]).unwrap();
    assert_eq!(
        serde_json::to_value(&none.contributes.cards[0]).unwrap(),
        card("agent")
    );
}

#[test]
fn what_a_card_asks_ahead_wrong_is_said() {
    for (ahead, said) in [
        (
            json!([{"method": "docs.list"}]),
            "it asks ahead for a call that cannot be made ahead",
        ),
        (
            json!([{"method": "docs.update"}]),
            "it asks ahead for a call that cannot be made ahead",
        ),
        (
            json!([{"method": "agents.get"}]),
            "it asks ahead for a call whose permission it does not ask for",
        ),
        (
            json!([{"method": "docs.get", "args": {"id": "other.md"}}]),
            "it gives arguments to a call it asks ahead, and Tisty gives its document",
        ),
        (
            json!([{"method": "docs.get"}, {"method": "docs.get"}]),
            "it asks ahead for the same call twice",
        ),
        (
            json!([{"method": "a"}, {"method": "b"}, {"method": "c"}, {"method": "d"}]),
            "it asks ahead for too many calls",
        ),
    ] {
        assert_eq!(why(asks_ahead(&over_agents(), ahead)), said);
    }
}

#[test]
fn every_call_a_card_makes_ahead_is_a_read_that_takes_only_its_document() {
    for (name, fits) in AHEAD {
        let method = crate::bridge::Method::named(name).unwrap_or_else(|| panic!("{name}"));
        assert!(method.permission().ends_with(".read"), "{name}");
        assert!(fits(&json!({"id": "a-document.md"})).is_ok(), "{name}");
        assert!(fits(&json!({})).is_err(), "{name}");
    }
}
