use super::*;
use crate::manifest;

fn read_with(bar: &str, documents: &str) -> Result<BarItem, Refusal> {
    let asked = ["ui.commands", "ui.bars"]
        .map(|id| format!(r#"{{"id":"{id}","why":"It needs it.","required":true}}"#))
        .join(",");
    let bytes = format!(
        r#"{{"id":"kanban","name":"Kanban","version":"1.0.0","api":"1.0.0","description":"A board.",
        "author":{{"name":"Ana","url":"https://example.com"}},"repository":"https://example.com/kanban",
        "license":"MIT","tisty":">=1.0.0","platforms":["windows"],"permissions":[{asked}],
        "contributes":{{"commands":[{{"id":"go","title":"Go"}}],
        "bars":[{{"id":"send","title":"Send","command":"go",{bar}}}]}},"documents":[{documents}]}}"#
    );
    manifest::read(bytes.as_bytes()).map(|one| one.contributes.bars[0].clone())
}

fn read_bar(bar: &str) -> Result<BarItem, Refusal> {
    read_with(bar, "")
}

const CARD: &str = r#"{"kind":"kanban/card","marker":{"field":"kind","value":"kanban/card"},"made_by":"plugin",
    "write":{"mode":"free","signed":false,"rewrite":"yes","attach":true}}"#;

fn why(said: Result<BarItem, Refusal>) -> &'static str {
    match said {
        Err(Refusal::BadContribution {
            kind: "bars", why, ..
        }) => why,
        other => panic!("{other:?}"),
    }
}

#[test]
fn an_option_goes_in_each_menu_tisty_opens_to_plugins() {
    for (named, at) in [
        ("doc", Bar::Doc),
        ("tasks", Bar::Tasks),
        ("folder", Bar::Folder),
        ("list", Bar::List),
        ("view", Bar::View),
    ] {
        let read = read_bar(&format!(r#""where":"{named}""#)).unwrap();
        assert_eq!((read.at, read.icon, read.when), (at, None, None), "{named}");
    }
}

#[test]
fn its_icon_is_one_tisty_draws() {
    for icon in ["network", "robot", "idea", "book-heart", "graph", "puzzle"] {
        let read = read_bar(&format!(r#""where":"doc","icon":"{icon}""#)).unwrap();
        assert_eq!(read.icon.as_deref(), Some(icon));
    }
    let said = read_bar(r#""where":"doc","icon":"<svg>""#);
    assert_eq!(why(said), "its icon is not one Tisty draws");
}

#[test]
fn its_conditions_are_read_as_declared() {
    let said =
        r#""where":"doc","when":{"types":["doc","kanban/card"],"locked":false,"archived":true}"#;
    let read = read_with(said, CARD).unwrap();
    assert_eq!(
        read.when,
        Some(When {
            types: vec!["doc".to_owned(), "kanban/card".to_owned()],
            locked: Some(false),
            archived: Some(true),
        })
    );
    let written = serde_json::to_string(&read).unwrap();
    assert_eq!(serde_json::from_str::<BarItem>(&written).unwrap(), read);
}

#[test]
fn a_condition_tisty_does_not_know_is_refused_by_name() {
    for when in [r#"{"pinned":true}"#, r#"{"locked":true,"mood":"calm"}"#] {
        let said = read_bar(&format!(r#""where":"doc","when":{when}"#));
        assert_eq!(
            why(said),
            "its `when` names a condition Tisty does not know",
            "{when}"
        );
    }
    assert_eq!(
        why(read_bar(r#""where":"doc","when":{}"#)),
        "its `when` names no condition"
    );
}

#[test]
fn a_condition_goes_only_where_the_place_has_it() {
    for (at, when) in [
        ("tasks", r#"{"archived":true}"#),
        ("view", r#"{"archived":false}"#),
        ("folder", r#"{"locked":true}"#),
        ("list", r#"{"types":["doc"]}"#),
    ] {
        let said = read_bar(&format!(r#""where":"{at}","when":{when}"#));
        assert_eq!(
            why(said),
            "its `when` names a condition that place does not have",
            "{at}"
        );
    }
    for at in ["folder", "list"] {
        let said = format!(r#""where":"{at}","when":{{"archived":false}}"#);
        assert!(read_bar(&said).is_ok(), "{at}");
    }
}

#[test]
fn a_condition_takes_only_the_value_it_means() {
    for when in [
        r#"{"locked":"yes"}"#,
        r#"{"archived":null}"#,
        r#"{"types":[]}"#,
        r#"{"types":"doc"}"#,
        r#"{"types":["doc",3]}"#,
        r#"{"types":["other/card"]}"#,
        r#"{"types":["kanban/Bad Name"]}"#,
        r#"{"types":["agents"]}"#,
    ] {
        let said = read_bar(&format!(r#""where":"doc","when":{when}"#));
        assert!(why(said).starts_with("its `when` takes"), "{when}");
    }
}

#[test]
fn a_type_of_the_plugin_is_waited_for_only_when_it_is_declared() {
    let said = r#""where":"doc","when":{"types":["kanban/card"]}"#;
    assert_eq!(
        why(read_bar(said)),
        "its `when` names a type the plugin does not declare"
    );
    assert!(read_with(said, CARD).is_ok());
}

#[test]
fn its_reason_is_a_text_as_its_title_is() {
    let read = read_bar(r#""where":"doc","reason":"No board is open""#).unwrap();
    assert_eq!(read.reason.as_deref(), Some("No board is open"));
    let said = read_bar(r#""where":"doc","reason":" ""#);
    assert_eq!(
        why(said),
        "its title is empty, too long or carries control characters"
    );
}
