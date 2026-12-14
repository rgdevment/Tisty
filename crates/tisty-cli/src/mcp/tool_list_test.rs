use std::collections::BTreeSet;

use serde_json::Value;

use super::*;

fn named<'a>(all: &'a Value, tool: &str) -> &'a Value {
    all.as_array()
        .unwrap()
        .iter()
        .find(|one| one["name"] == tool)
        .unwrap_or_else(|| panic!("no tool is called {tool}"))
}

fn keys(of: &Value) -> BTreeSet<String> {
    of.as_object()
        .map(|all| all.keys().cloned().collect())
        .unwrap_or_default()
}

#[test]
fn the_shown_and_the_vetted_lists_hold_the_same_tools_with_the_same_top_level_fields() {
    let shown = tools();
    let vetted = tools_for_vetting();
    let names = |all: &Value| -> Vec<String> {
        all.as_array()
            .unwrap()
            .iter()
            .map(|one| one["name"].as_str().unwrap().to_string())
            .collect()
    };
    assert_eq!(names(&shown), names(&vetted));

    for tool in names(&shown) {
        let one = &named(&shown, &tool)["inputSchema"];
        let whole = &named(&vetted, &tool)["inputSchema"];
        assert_eq!(
            keys(&one["properties"]),
            keys(&whole["properties"]),
            "{tool}'s fields differ between the two lists"
        );
        assert_eq!(one["required"], whole["required"], "{tool}'s required");
    }
}

#[test]
fn an_item_shown_to_a_client_names_only_what_the_full_item_also_takes_and_requires_the_same() {
    let shown = tools();
    let vetted = tools_for_vetting();

    for (tool, field) in [("task_create", "tasks"), ("task_create", "parts")] {
        let one = &named(&shown, tool)["inputSchema"]["properties"][field];
        let whole = &named(&vetted, tool)["inputSchema"]["properties"][field];
        assert!(one.is_object() && whole.is_object(), "{tool}.{field}");
        let (one, whole) = (&one["items"], &whole["items"]);
        let (small, full) = (keys(&one["properties"]), keys(&whole["properties"]));
        assert!(!small.is_empty(), "{tool}.{field}");
        assert!(
            small.is_subset(&full),
            "{tool}.{field} shows {:?} that the full item lacks",
            small.difference(&full).collect::<Vec<_>>()
        );
        assert!(small.len() < full.len(), "{tool}.{field} shows it all");
        let told = one["description"].as_str().unwrap_or_default();
        for rest in full.difference(&small) {
            assert!(
                told.split([' ', ',']).any(|word| word == rest),
                "{tool}.{field} hides `{rest}`: its description must name it"
            );
        }
        assert_eq!(one["required"], whole["required"], "{tool}.{field}");
    }
}
