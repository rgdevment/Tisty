use super::*;

#[test]
fn an_entry_reads_back_from_what_was_kept_of_it() {
    let from = BroughtFrom {
        agent: "claude-code".into(),
        event: "PreToolUse".into(),
        matcher: Some("^Bash$".into()),
        command: "bash ~/a.sh".into(),
        timeout: Some(5),
        ..BroughtFrom::default()
    };
    let entry = entry_of(&from);
    assert_eq!(entry.event, "PreToolUse");
    assert_eq!(entry.matcher.as_deref(), Some("^Bash$"));
    assert_eq!(entry.timeout, Some(5));
}
