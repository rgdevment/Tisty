use super::*;
use crate::bridge::Method;
use crate::manifest;

const LINKS: &str = r#"{"id":"links.read","why":"It needs it.","required":true}"#;

fn read_with(permission: &str, extra: &str) -> Result<View, Refusal> {
    let bytes = format!(
        r#"{{"id":"kanban-board","name":"Kanban","version":"1.0.0","api":"1.0.0",
        "description":"A board.","author":{{"name":"Ana","url":"https://example.com"}},"repository":"https://example.com/kanban","license":"MIT","tisty":">=1.0.0","platforms":["windows","macos","linux"],
        "permissions":[{{"id":"ui.views","why":"It needs it.","required":true}},{permission}],
        "contributes":{{"views":[{{"id":"board","title":"Board","icon":"kanban","entry":"board.html"{extra}}}]}}}}"#
    );
    manifest::read(bytes.as_bytes()).map(|said| said.contributes.views[0].clone())
}

fn why(extra: &str) -> &'static str {
    match read_with(LINKS, extra) {
        Err(Refusal::BadContribution {
            kind: "views",
            key,
            why,
        }) => {
            assert_eq!(key, "board");
            why
        }
        other => panic!("{extra}: {other:?}"),
    }
}

#[test]
fn any_plugin_asks_for_its_header_its_calls_ahead_and_how_it_opens() {
    let view = read_with(
        LINKS,
        r#","header":"own","ahead":[{"method":"links.getNetwork"}],"opening":"until-asked""#,
    )
    .unwrap();

    assert_eq!(view.header, Header::Own);
    assert_eq!(view.opening, Opening::UntilAsked);
    assert_eq!(view.ahead[0].method, "links.getNetwork");
    assert_eq!(
        serde_json::to_value(&view).unwrap(),
        serde_json::json!({
            "id": "board", "title": "Board", "icon": "kanban", "entry": "board.html",
            "header": "own", "ahead": [{ "method": "links.getNetwork" }], "opening": "until-asked",
        })
    );
}

#[test]
fn a_view_that_says_nothing_or_says_the_usual_is_drawn_as_tisty_draws_any() {
    for extra in ["", r#","header":"tisty","opening":"tisty","ahead":[]"#] {
        let view = read_with(LINKS, extra).unwrap();
        assert_eq!(
            serde_json::to_value(&view).unwrap(),
            serde_json::json!({ "id": "board", "title": "Board", "icon": "kanban", "entry": "board.html" })
        );
    }
    let own = read_with(LINKS, r#","opening":"own""#).unwrap();
    assert_eq!(own.opening, Opening::Own);
}

#[test]
fn what_a_view_asks_wrong_is_said() {
    for (extra, said) in [
        (r#","header":"none""#, "its header is not one Tisty knows"),
        (
            r#","opening":"untilAsked""#,
            "its opening is not one Tisty knows",
        ),
        (
            r#","ahead":[{"method":"links.getCard","args":{"id":"x"}}]"#,
            "it asks ahead for a call that cannot be made ahead",
        ),
        (
            r#","ahead":[{"method":"tasks.list"}]"#,
            "it asks ahead for a call whose permission it does not ask for",
        ),
        (
            r#","ahead":[{"method":"links.getNetwork","args":{"color":"red"}}]"#,
            "the arguments of a call it asks ahead are not valid",
        ),
        (
            r#","ahead":[{"method":"links.getNetwork"},{"method":"links.getNetwork"}]"#,
            "it asks ahead for the same call twice",
        ),
        (
            r#","ahead":[{"method":"a"},{"method":"b"},{"method":"c"},{"method":"d"}]"#,
            "it asks ahead for too many calls",
        ),
        (
            r#","opening":"until-asked""#,
            "it waits for calls it does not ask ahead",
        ),
    ] {
        assert_eq!(why(extra), said);
    }
    assert!(read_with(LINKS, r#","ahead":[{"method":"links.getNetwork","ms":1}]"#).is_err());
}

#[test]
fn a_private_type_opens_the_documents_ahead_as_it_does_in_the_page() {
    let private = r#"{"id":"docs.private","kind":"diary","why":"It needs it.","required":true}"#;
    let extra = r#","ahead":[{"method":"docs.list"}]"#;
    assert!(read_with(private, extra).is_ok());
}

#[test]
fn every_call_made_ahead_is_a_read_of_the_bridge() {
    for (name, _) in AHEAD {
        let method = Method::named(name).unwrap_or_else(|| panic!("{name}"));
        let permission = method.permission();
        assert!(
            permission.ends_with(".read")
                || matches!(*name, "store.get" | "store.list" | "settings.get"),
            "{name} opens with {permission}"
        );
    }
}
