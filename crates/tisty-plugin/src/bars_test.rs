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

const CARD: &str = r#"{"kind":"kanban/card","marker":{"field":"kind","value":"kanban/card"},"madeBy":"plugin",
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
        ("task", Bar::Task),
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
        r#""where":"doc","when":{"kinds":["doc","kanban/card"],"locked":false,"archived":true}"#;
    let read = read_with(said, CARD).unwrap();
    assert_eq!(
        read.when,
        Some(When {
            kinds: vec!["doc".to_owned(), "kanban/card".to_owned()],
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
        ("task", r#"{"archived":true}"#),
        ("view", r#"{"archived":false}"#),
        ("folder", r#"{"locked":true}"#),
        ("list", r#"{"kinds":["doc"]}"#),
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
        r#"{"kinds":[]}"#,
        r#"{"kinds":"doc"}"#,
        r#"{"kinds":["doc",3]}"#,
        r#"{"kinds":["other/card"]}"#,
        r#"{"kinds":["kanban/Bad Name"]}"#,
        r#"{"kinds":["agents"]}"#,
    ] {
        let said = read_bar(&format!(r#""where":"doc","when":{when}"#));
        assert!(why(said).starts_with("its `when` takes"), "{when}");
    }
}

#[test]
fn a_type_of_the_plugin_is_waited_for_only_when_it_is_declared() {
    let said = r#""where":"doc","when":{"kinds":["kanban/card"]}"#;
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

fn read_block(bars: &str) -> Result<BarItem, Refusal> {
    let asked = ["ui.bars", "ui.blocks"]
        .map(|id| format!(r#"{{"id":"{id}","why":"It needs it.","required":true}}"#))
        .join(",");
    let bytes = format!(
        r#"{{"id":"kanban","name":"Kanban","version":"1.0.0","api":"1.0.0","description":"A board.",
        "author":{{"name":"Ana","url":"https://example.com"}},"repository":"https://example.com/kanban",
        "license":"MIT","tisty":">=1.0.0","platforms":["windows"],"permissions":[{asked}],
        "contributes":{{"bars":[{bars}],
        "blocks":[{{"language":"kanban:board","title":"T","entry":"a.html","window":"w.html"}}]}}}}"#
    );
    manifest::read(bytes.as_bytes()).map(|one| one.contributes.bars[0].clone())
}

fn in_block(fields: &str) -> Result<BarItem, Refusal> {
    read_block(&format!(
        r#"{{"id":"send","title":"Send","where":"block",{fields}}}"#
    ))
}

fn titled(title: &str, at: &str) -> String {
    format!(r#"{{"id":"send","title":"{title}","where":"{at}","command":"go"}}"#)
}

#[test]
fn a_button_of_a_block_window_runs_a_command_it_need_not_declare() {
    let read = in_block(r#""command":"send-it","menu":true,"reason":"Nothing to send""#).unwrap();
    assert_eq!(
        (read.at, read.command.as_deref(), read.menu),
        (Bar::Block, Some("send-it"), true)
    );
    let written = serde_json::to_string(&read).unwrap();
    assert_eq!(serde_json::from_str::<BarItem>(&written).unwrap(), read);
}

#[test]
fn words_of_a_block_window_are_read_with_no_command() {
    let read = read_block(r#"{"id":"draft","title":"Draft","where":"block"}"#).unwrap();
    assert_eq!((read.command.as_deref(), read.menu), (None, false));
    let written = serde_json::to_string(&read).unwrap();
    assert!(!written.contains("command") && !written.contains("menu"));
}

#[test]
fn the_command_of_a_button_of_a_block_window_is_well_formed() {
    for command in ["", "Send", "send_it", "-send", "send it"] {
        let said = in_block(&format!(r#""command":"{command}""#));
        assert_eq!(
            why(said),
            "its command is not lowercase letters, digits and dashes",
            "{command}"
        );
    }
}

#[test]
fn a_button_of_a_block_window_takes_no_icon() {
    let said = in_block(r#""command":"send","icon":"graph""#);
    assert_eq!(why(said), "a button of a block's window takes no icon");
}

#[test]
fn only_a_button_of_a_block_window_opens_a_menu() {
    let said = read_bar(r#""where":"doc","menu":true"#);
    assert_eq!(why(said), "only a button of a block's window opens a menu");
}

#[test]
fn words_with_no_command_take_no_menu_icon_or_reason() {
    for more in [r#""menu":true"#, r#""icon":"graph""#, r#""reason":"No""#] {
        assert_eq!(
            why(in_block(more)),
            "words with no command take no menu, icon or reason",
            "{more}"
        );
    }
}

#[test]
fn an_option_anywhere_else_runs_a_command() {
    for at in ["doc", "task", "folder", "list", "view"] {
        let said = read_block(&format!(r#"{{"id":"send","title":"Send","where":"{at}"}}"#));
        assert_eq!(why(said), "it runs no command", "{at}");
    }
}

#[test]
fn a_block_window_takes_three_buttons_and_words_do_not_count() {
    let button = |id: u8| format!(r#"{{"id":"b{id}","title":"B","where":"block","command":"go"}}"#);
    let words = |id: u8| format!(r#"{{"id":"w{id}","title":"W","where":"block"}}"#);
    let mut all = vec![words(1), button(1), button(2), button(3), words(2)];
    assert!(read_block(&all.join(",")).is_ok());
    all.push(button(4));
    assert_eq!(
        why(read_block(&all.join(","))),
        "a block's window takes 3 buttons"
    );
}

#[test]
fn a_title_of_a_block_window_names_the_document_once_and_takes_no_other_braces() {
    assert!(read_block(&titled("Send {document} now", "block")).is_ok());
    for title in [
        "{document} and {document}",
        "Send {name}",
        "Send {document} {",
        "Send }",
        "{{document}}",
    ] {
        assert_eq!(
            why(read_block(&titled(title, "block"))),
            "its title takes {document} once, in a block's window, and no other braces",
            "{title}"
        );
    }
}

#[test]
fn only_a_title_of_a_block_window_names_the_document() {
    let asked = ["ui.commands", "ui.bars"]
        .map(|id| format!(r#"{{"id":"{id}","why":"It needs it.","required":true}}"#))
        .join(",");
    for title in ["Send {document}", "Send {"] {
        let bar = titled(title, "doc");
        let bytes = format!(
            r#"{{"id":"kanban","name":"Kanban","version":"1.0.0","api":"1.0.0","description":"A board.",
            "author":{{"name":"Ana","url":"https://example.com"}},"repository":"https://example.com/kanban",
            "license":"MIT","tisty":">=1.0.0","platforms":["windows"],"permissions":[{asked}],
            "contributes":{{"commands":[{{"id":"go","title":"Go"}}],"bars":[{bar}]}}}}"#
        );
        let said = manifest::read(bytes.as_bytes()).map(|one| one.contributes.bars[0].clone());
        assert_eq!(
            why(said),
            "its title takes {document} once, in a block's window, and no other braces",
            "{title}"
        );
    }
}

#[test]
fn an_option_of_a_block_window_waits_for_no_condition() {
    for when in [
        r#"{"kinds":["doc"]}"#,
        r#"{"locked":true}"#,
        r#"{"archived":false}"#,
    ] {
        let said = in_block(&format!(r#""command":"send","when":{when}"#));
        assert_eq!(
            why(said),
            "its `when` names a condition that place does not have",
            "{when}"
        );
    }
}
