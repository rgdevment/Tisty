use serde_json::{Value, json};

use super::*;
use crate::manifest::{self, Manifest};

fn tree() -> Value {
    json!({
        "id": "agents", "root": "agents",
        "sections": [{"id": "rules", "title": "Rules"}],
        "states": [{"id": "synced", "title": "Up to date", "tone": "ok"}],
        "notes": [{"id": "only", "title": "Only {name}"}, {"id": "all", "title": "All"}],
        "actions": [{"id": "new-rule", "title": "New rule", "command": "rule-new"}],
    })
}

fn manifest_with(trees: Value, permissions: &[&str]) -> Result<Manifest, Refusal> {
    let asked: Vec<Value> = permissions
        .iter()
        .map(|id| json!({"id": id, "why": "It needs it.", "required": true}))
        .collect();
    let commands = match permissions.contains(&"ui.commands") {
        true => json!([{"id": "rule-new", "title": "New rule"}]),
        false => json!([]),
    };
    let bytes = json!({
        "id": "helpers", "name": "Helpers", "version": "1.0.0", "api": "1.0.0",
        "description": "Rows.",
        "author": {"name": "Ana", "url": "https://example.com"},
        "repository": "https://example.com/helpers", "license": "MIT", "tisty": ">=1.0.0",
        "platforms": ["windows"], "permissions": asked,
        "contributes": {"trees": trees, "commands": commands},
    });
    manifest::read(bytes.to_string().as_bytes())
}

fn with(change: impl FnOnce(&mut Value)) -> Result<Manifest, Refusal> {
    let mut one = tree();
    change(&mut one);
    manifest_with(json!([one]), &[PERMISSION, "ui.commands"])
}

fn why(got: Result<Manifest, Refusal>) -> &'static str {
    match got {
        Err(Refusal::BadContribution { why, .. }) => why,
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_tree_is_read_with_every_word_it_may_show() {
    let manifest = with(|_| ()).unwrap();
    let one = &manifest.contributes.trees[0];
    assert_eq!((one.id.as_str(), one.root), ("agents", Root::Agents));
    assert_eq!(one.states[0].tone, Tone::Ok);
    assert_eq!(one.actions[0].command, "rule-new");
    assert!(!manifest.contributes.is_empty());
}

#[test]
fn a_tree_alone_brings_the_page_that_says_its_rows() {
    let bare = json!([{"id": "agents", "root": "agents"}]);
    let manifest = manifest_with(bare, &[PERMISSION]).unwrap();
    assert_eq!(
        manifest
            .contributes
            .entries()
            .into_iter()
            .collect::<Vec<_>>(),
        ["index.html"]
    );
}

#[test]
fn a_tree_asks_for_its_permission() {
    let got = manifest_with(json!([tree()]), &["ui.commands"]);
    assert!(
        matches!(
            got,
            Err(Refusal::ContributionUnasked {
                kind: "trees",
                permission: PERMISSION
            })
        ),
        "{got:?}"
    );
}

#[test]
fn only_a_folder_of_tistys_own_takes_a_tree_and_only_one() {
    assert_eq!(
        why(with(|one| one["root"] = json!("Work"))),
        "its root is not a folder of Tisty's own"
    );
    let mut other = tree();
    other["id"] = json!("more");
    let got = manifest_with(json!([tree(), other]), &[PERMISSION, "ui.commands"]);
    assert!(
        matches!(
            got,
            Err(Refusal::TooManyContributions {
                kind: "trees",
                most: 1
            })
        ),
        "{got:?}"
    );
}

#[test]
fn an_action_runs_a_command_the_plugin_declares() {
    assert_eq!(
        why(with(|one| one["actions"][0]["command"] = json!("gone"))),
        "it runs a command the plugin does not declare"
    );
}

#[test]
fn a_note_leaves_room_for_one_name_and_no_other_brace() {
    for title in ["Only {who}", "{name} and {name}", "Only {name", "{} all"] {
        assert_eq!(
            why(with(|one| one["notes"][0]["title"] = json!(title))),
            "its title has braces other than one {name}",
            "{title}"
        );
    }
    assert_eq!(takes_a_name("Only {name}"), Some(true));
    assert_eq!(takes_a_name("All"), Some(false));
}

#[test]
fn a_tone_or_a_field_tisty_does_not_know_is_refused() {
    assert!(with(|one| one["states"][0]["tone"] = json!("pink")).is_err());
    assert!(with(|one| one["sections"][0]["color"] = json!("red")).is_err());
    assert!(with(|one| one["sections"][0]["title"] = json!("a\nb")).is_err());
    assert!(
        with(|one| {
            let twice = one["sections"][0].clone();
            one["sections"] = json!([twice.clone(), twice]);
        })
        .is_err()
    );
}
