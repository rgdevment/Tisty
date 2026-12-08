use super::*;

#[test]
fn a_tisty_entry_is_never_listed_as_the_persons() {
    let text = r#"{"hooks":{"PreToolUse":[{"hooks":[{"type":"command","command":"tisty run-hook --name a.sh --agent claude-code"}]}]}}"#;
    assert!(entries(Kind::Claude, text).is_empty());
}
