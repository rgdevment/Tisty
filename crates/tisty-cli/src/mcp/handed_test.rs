use serde_json::{Value, json};

use super::*;

fn line(value: Value) -> String {
    value.to_string()
}

fn initialize() -> String {
    line(json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {} }))
}

fn initialized() -> String {
    line(json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }))
}

fn request(id: u64, method: &str) -> String {
    line(json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": {} }))
}

fn plain() -> Value {
    json!({ "jsonrpc": "2.0", "id": 2, "result": { "content": [{ "type": "text", "text": "done" }] } })
}

fn structured() -> Value {
    json!({ "jsonrpc": "2.0", "id": 2, "result": {
        "content": [{ "type": "text", "text": "done" }],
        "structuredContent": { "ok": true } } })
}

fn never() -> bool {
    panic!("the parent was asked about");
}

fn announced(handed: &mut Handed) {
    handed.heard(&initialize(), never);
    assert_eq!(
        handed.heard(&request(2, "tools/call"), || true),
        Some(LIST_CHANGED)
    );
}

fn text(said: &Value) -> &str {
    said["result"]["content"][0]["text"].as_str().unwrap()
}

#[test]
fn a_marked_door_announces_on_the_first_line_after_the_greeting() {
    let mut handed = Handed::told(true);

    assert_eq!(handed.heard(&initialize(), never), None);
    assert_eq!(
        handed.heard(&request(2, "tools/list"), never),
        Some(LIST_CHANGED)
    );
}

#[test]
fn a_marked_door_announces_only_once() {
    let mut handed = Handed::told(true);
    handed.heard(&initialize(), never);
    handed.heard(&request(2, "tools/list"), never);

    assert_eq!(handed.heard(&request(3, "tools/list"), never), None);
    assert_eq!(handed.heard(&request(4, "tools/call"), never), None);
}

#[test]
fn a_marked_door_announces_even_before_the_client_says_it_is_initialized() {
    let mut handed = Handed::told(true);
    handed.heard(&initialize(), never);

    assert_eq!(
        handed.heard(&initialized(), never),
        None,
        "a notification is not a line to announce before"
    );
    assert_eq!(handed.heard(&request(2, "ping"), never), Some(LIST_CHANGED));
}

#[test]
fn nothing_is_announced_before_the_greeting() {
    let mut handed = Handed::told(true);

    assert_eq!(handed.heard(&request(1, "ping"), never), None);
}

#[test]
fn a_fresh_client_is_never_announced_to_nor_is_the_parent_asked() {
    let mut handed = Handed::told(false);

    assert_eq!(handed.heard(&initialize(), never), None);
    assert_eq!(handed.heard(&initialized(), never), None);
    assert_eq!(handed.heard(&request(2, "tools/call"), never), None);
    assert_eq!(handed.heard(&request(3, "tools/list"), never), None);
    assert!(!handed.owes_word());
}

#[test]
fn an_unmarked_door_that_missed_initialized_and_has_a_tisty_parent_announces() {
    let mut handed = Handed::told(false);
    handed.heard(&initialize(), never);

    assert_eq!(
        handed.heard(&request(2, "tools/list"), || true),
        Some(LIST_CHANGED)
    );
}

#[test]
fn an_unmarked_door_whose_parent_is_not_tisty_stays_quiet() {
    let mut handed = Handed::told(false);
    handed.heard(&initialize(), never);

    assert_eq!(handed.heard(&request(2, "tools/list"), || false), None);
    assert_eq!(handed.heard(&request(3, "tools/list"), never), None);
    assert!(!handed.owes_word());
}

#[test]
fn the_parent_is_asked_only_once() {
    let mut handed = Handed::told(false);
    handed.heard(&initialize(), never);
    let mut asked = 0;

    handed.heard(&request(2, "ping"), || {
        asked += 1;
        false
    });
    handed.heard(&request(3, "ping"), never);

    assert_eq!(asked, 1);
}

#[test]
fn a_notification_without_an_id_does_not_settle_an_unmarked_door() {
    let mut handed = Handed::told(false);
    handed.heard(&initialize(), never);
    let note = line(json!({ "jsonrpc": "2.0", "method": "notifications/cancelled" }));

    assert_eq!(handed.heard(&note, never), None);
    assert_eq!(
        handed.heard(&request(2, "ping"), || true),
        Some(LIST_CHANGED)
    );
}

#[test]
fn a_line_that_is_not_json_is_ignored() {
    let mut handed = Handed::told(true);

    assert_eq!(handed.heard("not json", never), None);
    assert_eq!(handed.heard(&initialize(), never), None);
    assert_eq!(handed.heard("{broken", never), None);
}

#[test]
fn discovering_greets_only_a_marked_door() {
    let discover = request(1, "server/discover");
    let mut marked = Handed::told(true);
    let mut fresh = Handed::told(false);

    assert_eq!(marked.heard(&discover, never), None);
    assert_eq!(marked.heard(&request(2, "tools/list"), never), None);
    assert_eq!(fresh.heard(&discover, never), None);
    assert_eq!(fresh.heard(&request(2, "tools/list"), never), None);
}

#[test]
fn a_marked_door_greeted_by_discovering_sends_no_notice_but_the_next_call_carries_the_sentence() {
    let mut handed = Handed::told(true);
    handed.heard(&request(1, "server/discover"), never);
    let mut said = plain();

    assert_eq!(handed.heard(&request(2, "tools/call"), never), None);
    assert!(handed.owes_word());
    handed.answered("tools/call", &mut said);

    assert!(text(&said).starts_with(
        "done

Tisty was updated to "
    ));
}

#[test]
fn a_marked_door_greeted_by_discovering_and_listing_tools_first_owes_nothing() {
    let mut handed = Handed::told(true);
    handed.heard(&request(1, "server/discover"), never);

    assert_eq!(handed.heard(&request(2, "tools/list"), never), None);
    assert!(!handed.owes_word());
}

#[test]
fn a_door_that_hears_discover_and_then_initialize_is_legacy_and_announces() {
    let mut handed = Handed::told(true);
    handed.heard(&request(1, "server/discover"), never);
    handed.heard(&initialize(), never);

    assert_eq!(
        handed.heard(&request(2, "tools/list"), never),
        Some(LIST_CHANGED)
    );
}

#[test]
fn an_unmarked_door_greeted_by_discovering_never_announces() {
    let mut handed = Handed::told(false);
    handed.heard(&request(1, "server/discover"), never);

    assert_eq!(handed.heard(&request(2, "tools/call"), never), None);
    assert_eq!(handed.heard(&request(3, "tools/list"), never), None);
    assert!(!handed.owes_word());
}

#[test]
fn the_first_tool_answer_after_the_announcement_carries_the_sentence() {
    let mut handed = Handed::told(true);
    announced(&mut handed);
    let mut said = plain();

    assert!(handed.owes_word());
    handed.answered("tools/call", &mut said);

    assert!(text(&said).starts_with("done\n\nTisty was updated to "));
    assert!(!handed.owes_word());
}

#[test]
fn the_sentence_is_said_only_once() {
    let mut handed = Handed::told(true);
    announced(&mut handed);
    handed.answered("tools/call", &mut plain());
    let mut again = plain();

    handed.answered("tools/call", &mut again);

    assert_eq!(text(&again), "done");
}

#[test]
fn other_methods_do_not_carry_the_sentence_nor_use_it_up() {
    let mut handed = Handed::told(true);
    announced(&mut handed);
    let mut said = plain();

    handed.answered("ping", &mut said);
    handed.answered("prompts/get", &mut said);

    assert_eq!(text(&said), "done");
    assert!(handed.owes_word());
}

#[test]
fn a_tool_list_after_the_announcement_spares_the_sentence() {
    let mut handed = Handed::told(true);
    announced(&mut handed);
    handed.heard(&request(3, "tools/list"), never);
    let mut said = plain();

    assert!(!handed.owes_word());
    handed.answered("tools/call", &mut said);

    assert_eq!(text(&said), "done");
}

#[test]
fn the_announcing_tool_list_itself_spares_the_sentence() {
    let mut handed = Handed::told(true);
    handed.heard(&initialize(), never);
    handed.heard(&request(2, "tools/list"), never);

    assert!(!handed.owes_word());
}

#[test]
fn an_announcing_call_owes_the_sentence() {
    let mut handed = Handed::told(true);
    handed.heard(&initialize(), never);
    handed.heard(&request(2, "tools/call"), never);

    assert!(handed.owes_word());
}

#[test]
fn a_structured_answer_gets_the_sentence_in_both_places() {
    let mut handed = Handed::told(true);
    announced(&mut handed);
    let mut said = structured();

    handed.answered("tools/call", &mut said);

    let sentence = said["result"]["structuredContent"]["updated"]["said"]
        .as_str()
        .unwrap();
    assert!(sentence.starts_with("Tisty was updated to "));
    assert_eq!(said["result"]["structuredContent"]["ok"], true);
    assert_eq!(text(&said), format!("done\n\n{sentence}"));
}

#[test]
fn an_error_answer_without_a_result_keeps_the_sentence_owed() {
    let mut handed = Handed::told(true);
    announced(&mut handed);
    let mut said =
        json!({ "jsonrpc": "2.0", "id": 2, "error": { "code": -32601, "message": "no" } });
    let before = said.clone();

    handed.answered("tools/call", &mut said);

    assert_eq!(said, before);
    assert!(handed.owes_word());
}

#[test]
fn a_door_never_announced_owes_nothing() {
    let mut handed = Handed::told(false);
    let mut said = plain();

    handed.answered("tools/call", &mut said);

    assert_eq!(text(&said), "done");
}
