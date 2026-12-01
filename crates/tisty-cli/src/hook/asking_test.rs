use std::path::PathBuf;

use serde_json::{Value, json};

use super::*;
use crate::mcp::{
    CARD_LEFT_OUTSIDE, COMMAND_LEAVES_OUTSIDE, COMMAND_LEAVES_OUTSIDE_FOR_AN_AGENT,
    FILE_LEFT_OUTSIDE, FILE_LEFT_OUTSIDE_FOR_AN_AGENT,
};

fn nowhere() -> PathBuf {
    match cfg!(windows) {
        true => PathBuf::from(r"X:\Nowhere"),
        false => PathBuf::from("/nowhere"),
    }
}

fn here() -> Here {
    Here {
        home: Some(nowhere().join("Person")),
        temp: nowhere().join("scratch"),
    }
}

fn folder(name: &str) -> PathBuf {
    nowhere().join("Person").join(name)
}

fn writing(path: &Path) -> Call {
    let heard = json!({ "tool_input": { "file_path": path.display().to_string() } });
    Call::read(heard.to_string().as_bytes())
}

fn running(command: &str, cwd: &str) -> Call {
    let heard = json!({ "tool_input": { "command": command }, "cwd": cwd });
    Call::read(heard.to_string().as_bytes())
}

fn card(initiation: &str) -> Call {
    let heard = json!({ "tool_input": { "initiation": initiation } });
    Call::read(heard.to_string().as_bytes())
}

struct Cache {
    tmp: tempfile::TempDir,
}

fn cache() -> Cache {
    Cache {
        tmp: tempfile::tempdir().unwrap(),
    }
}

impl Cache {
    fn session(&self, name: &str) -> Session {
        Session::of(self.tmp.path(), name)
    }
}

fn ask_file(session: &Session, name: &str, at: i128) -> Option<&'static str> {
    asked(
        session,
        &here(),
        &writing(&folder(name).join("a.md")),
        Some("Write"),
        "",
        at,
    )
}

#[test]
fn the_first_file_in_a_folder_asks_and_leaves_its_mark_and_the_same_call_again_does_not() {
    let cache = cache();
    let session = cache.session("s1");
    let call = writing(&folder("Documents").join("a.md"));

    assert_eq!(
        asked(&session, &here(), &call, Some("Write"), "", 7),
        Some(FILE_LEFT_OUTSIDE)
    );
    assert_eq!(session.marks().asked, Some(7));
    assert_eq!(asked(&session, &here(), &call, Some("Write"), "", 8), None);
    assert_eq!(session.marks().asked, Some(7));
}

#[test]
fn a_folder_below_one_already_asked_about_does_not_ask_and_another_folder_does() {
    let cache = cache();
    let session = cache.session("s1");

    assert!(ask_file(&session, "Documents", 1).is_some());
    assert_eq!(ask_file(&session, "Documents/sub", 2), None);
    assert_eq!(ask_file(&session, "Documents/sub/deeper", 3), None);
    assert_eq!(ask_file(&session, "Other", 4), Some(FILE_LEFT_OUTSIDE));
    assert_eq!(session.marks().asked, Some(4));
}

#[test]
fn a_folder_above_one_already_asked_about_asks_again() {
    let cache = cache();
    let session = cache.session("s1");

    assert!(ask_file(&session, "Documents/sub", 1).is_some());
    assert!(ask_file(&session, "Documents", 2).is_some());
}

#[test]
fn a_session_asks_about_three_folders_at_most() {
    let cache = cache();
    let session = cache.session("s1");

    let all: Vec<bool> = ["One", "Two", "Three", "Four", "Five"]
        .iter()
        .zip(1..)
        .map(|(name, at)| ask_file(&session, name, at).is_some())
        .collect();

    assert_eq!(all, [true, true, true, false, false]);
    assert_eq!(session.marks().asked, Some(3));
}

#[test]
fn another_session_asks_about_the_same_folder_again() {
    let cache = cache();

    assert!(ask_file(&cache.session("s1"), "Documents", 1).is_some());
    assert_eq!(ask_file(&cache.session("s1"), "Documents", 2), None);
    assert!(ask_file(&cache.session("s2"), "Documents", 3).is_some());
}

#[test]
fn a_file_that_would_not_ask_leaves_no_mark() {
    let cache = cache();
    let session = cache.session("s1");
    let call = writing(&folder("Documents").join("a.rs"));

    assert_eq!(asked(&session, &here(), &call, Some("Write"), "", 1), None);
    assert_eq!(session.marks().asked, None);
    assert!(!cache.tmp.path().join("turns").exists());
}

#[test]
fn a_card_the_agent_started_on_its_own_asks_once_a_session() {
    let cache = cache();
    let session = cache.session("s1");
    let tool = Some("mcp__ccd_session__start_session");

    let first = asked(&session, &here(), &card("own_initiative"), tool, "", 1);
    let again = asked(&session, &here(), &card("own_initiative"), tool, "", 2);
    let other = asked(
        &cache.session("s2"),
        &here(),
        &card("own_initiative"),
        tool,
        "",
        3,
    );

    assert_eq!(first, Some(CARD_LEFT_OUTSIDE));
    assert_eq!(session.marks().asked, Some(1));
    assert_eq!(again, None);
    assert_eq!(session.marks().asked, Some(1));
    assert_eq!(other, Some(CARD_LEFT_OUTSIDE));
}

#[test]
fn a_card_the_person_asked_for_never_asks() {
    let cache = cache();
    let session = cache.session("s1");
    let tool = Some("mcp__ccd_session__start_session");

    for initiation in ["user_asked", "offer"] {
        assert_eq!(
            asked(&session, &here(), &card(initiation), tool, "", 1),
            None
        );
    }
}

#[test]
fn a_session_whose_marks_cannot_be_kept_never_asks() {
    let tmp = tempfile::tempdir().unwrap();
    let blocked = tmp.path().join("a-file");
    std::fs::write(&blocked, "x").unwrap();
    let session = Session::of(&blocked, "s1");
    let tool = Some("mcp__ccd_session__start_session");

    assert_eq!(ask_file(&session, "Documents", 1), None);
    assert_eq!(
        asked(&session, &here(), &card("own_initiative"), tool, "", 2),
        None
    );
    assert_eq!(session.marks().asked, None);
}

#[test]
fn a_command_that_writes_a_text_file_outside_asks_with_its_own_words() {
    let cache = cache();
    let session = cache.session("s1");
    let target = folder("Documents").join("a.md").display().to_string();
    let call = running(&format!("echo x > {target}"), "");

    let said = asked(&session, &here(), &call, Some("Bash"), "", 1);

    assert_eq!(said, Some(COMMAND_LEAVES_OUTSIDE));
    assert_eq!(asked(&session, &here(), &call, Some("Bash"), "", 2), None);
}

#[test]
fn a_command_with_no_tool_named_asks_too() {
    let cache = cache();
    let session = cache.session("s1");
    let target = folder("Documents").join("a.md").display().to_string();
    let heard = json!({ "command": format!("echo x > {target}"), "cwd": "" });
    let call = Call::read(heard.to_string().as_bytes());

    assert_eq!(
        asked(&session, &here(), &call, None, "", 1),
        Some(COMMAND_LEAVES_OUTSIDE)
    );
}

#[test]
fn a_command_that_writes_nothing_of_its_own_or_not_prose_never_asks() {
    let cache = cache();
    let session = cache.session("s1");
    let target = folder("Documents").display().to_string();

    for command in [
        "git status".to_string(),
        format!("python x.py > {target}/a.md"),
        format!("echo x > {target}/a.rs"),
        format!("echo x 2> {target}/a.md"),
        String::new(),
    ] {
        let call = running(&command, "");
        assert_eq!(
            asked(&session, &here(), &call, Some("Bash"), "", 1),
            None,
            "{command}"
        );
    }
    assert_eq!(session.marks().asked, None);
}

#[test]
fn a_relative_path_in_a_command_is_placed_from_where_it_runs() {
    let cache = cache();
    let cwd = folder("Documents").display().to_string();

    let session = cache.session("s1");
    let plain = running("echo x > a.md", &cwd);
    assert_eq!(
        asked(&session, &here(), &plain, Some("Bash"), "", 1),
        Some(COMMAND_LEAVES_OUTSIDE)
    );

    let session = cache.session("s2");
    assert_eq!(
        asked(
            &session,
            &here(),
            &running("echo x > a.md", ""),
            Some("Bash"),
            "",
            1
        ),
        None
    );
}

#[test]
fn a_relative_path_after_a_move_cannot_be_placed_but_an_absolute_one_can() {
    let cache = cache();
    let cwd = folder("Documents").display().to_string();
    let absolute = folder("Other").join("a.md").display().to_string();

    let relative = running("cd /somewhere && echo y > a.md", &cwd);
    assert_eq!(
        asked(
            &cache.session("s1"),
            &here(),
            &relative,
            Some("Bash"),
            "",
            1
        ),
        None
    );

    let named = running(&format!("cd /somewhere && echo y > {absolute}"), &cwd);
    assert_eq!(
        asked(&cache.session("s1"), &here(), &named, Some("Bash"), "", 2),
        Some(COMMAND_LEAVES_OUTSIDE)
    );

    let home = running("cd /somewhere && echo y > ~/Notes/a.md", &cwd);
    assert_eq!(
        asked(&cache.session("s2"), &here(), &home, Some("Bash"), "", 3),
        Some(COMMAND_LEAVES_OUTSIDE)
    );
}

fn everything_under(at: &Path, found: &mut Vec<(String, String)>) {
    for one in std::fs::read_dir(at).unwrap().flatten() {
        let name = one.file_name().to_string_lossy().to_lowercase();
        match one.path().is_dir() {
            true => {
                found.push((name, String::new()));
                everything_under(&one.path(), found);
            }
            false => {
                let content = std::fs::read_to_string(one.path()).unwrap_or_default();
                found.push((name, content.to_lowercase()));
            }
        }
    }
}

#[test]
fn neither_a_file_name_nor_a_folder_is_kept_anywhere_in_the_session() {
    let cache = cache();
    let session = cache.session("s1");
    let secret: Value = json!("Confidential-Roadmap");
    let at = folder("Confidential-Folder").join(format!("{}.md", secret.as_str().unwrap()));
    let call = writing(&at);
    let typed = running(
        &format!(
            "echo x > {}",
            folder("Hidden-Place").join("Private-Plan.md").display()
        ),
        "",
    );

    assert!(asked(&session, &here(), &call, Some("Write"), "", 1).is_some());
    assert!(asked(&session, &here(), &typed, Some("Bash"), "", 2).is_some());

    let mut found = Vec::new();
    everything_under(cache.tmp.path(), &mut found);
    assert!(!found.is_empty());
    for (name, content) in found {
        for word in [
            "confidential",
            "roadmap",
            "hidden",
            "private",
            "nowhere",
            "person",
            ".md",
        ] {
            assert!(!name.contains(word), "{name} holds {word}");
            assert!(!content.contains(word), "{name} holds {word}");
        }
    }
}

#[test]
fn a_session_that_already_wrote_in_tisty_is_never_asked_about_a_card_of_its_own() {
    let cache = cache();
    let session = cache.session("s1");
    let tool = Some("mcp__ccd_session__start_session");
    session.mark(Mark::Wrote, 1);

    let first = asked(&session, &here(), &card("own_initiative"), tool, "", 2);
    let again = asked(&session, &here(), &card("own_initiative"), tool, "", 3);

    assert_eq!(first, None);
    assert_eq!(again, None);
    assert_eq!(session.marks().asked, None);
}

#[test]
fn a_session_that_wrote_in_tisty_still_has_its_files_asked_about() {
    let cache = cache();
    let session = cache.session("s1");
    session.mark(Mark::Wrote, 1);

    assert_eq!(ask_file(&session, "Documents", 2), Some(FILE_LEFT_OUTSIDE));
}

#[test]
fn a_card_asked_about_before_the_session_wrote_is_not_asked_again_after_it_does() {
    let cache = cache();
    let session = cache.session("s1");
    let tool = Some("mcp__ccd_session__start_session");

    let first = asked(&session, &here(), &card("own_initiative"), tool, "", 1);
    session.mark(Mark::Wrote, 2);
    let later = asked(&session, &here(), &card("own_initiative"), tool, "", 3);

    assert_eq!(first, Some(CARD_LEFT_OUTSIDE));
    assert_eq!(later, None);
    assert_eq!(session.marks().asked, Some(1));
}

fn ask_by(session: &Session, name: &str, by: &str, at: i128) -> Option<&'static str> {
    asked(
        session,
        &here(),
        &writing(&folder(name).join("a.md")),
        Some("Write"),
        by,
        at,
    )
}

#[test]
fn a_subagent_is_asked_about_a_folder_the_main_agent_was_already_asked_about() {
    let cache = cache();
    let session = cache.session("s1");

    assert_eq!(
        ask_by(&session, "Documents", "", 1),
        Some(FILE_LEFT_OUTSIDE)
    );
    assert_eq!(
        ask_by(&session, "Documents", "agent-a", 2),
        Some(FILE_LEFT_OUTSIDE_FOR_AN_AGENT)
    );
    assert_eq!(ask_by(&session, "Documents", "agent-a", 3), None);
    assert_eq!(ask_by(&session, "Documents", "", 4), None);
}

#[test]
fn every_subagent_is_asked_once_about_the_same_folder() {
    let cache = cache();
    let session = cache.session("s1");

    for (by, at) in ["agent-a", "agent-b", "agent-c", "agent-d"].iter().zip(1..) {
        assert_eq!(
            ask_by(&session, "Relevo", by, at),
            Some(FILE_LEFT_OUTSIDE_FOR_AN_AGENT),
            "{by}"
        );
        assert_eq!(ask_by(&session, "Relevo", by, at + 10), None, "{by}");
    }
}

#[test]
fn the_budget_of_a_subagent_does_not_spend_the_one_of_the_main_agent() {
    let cache = cache();
    let session = cache.session("s1");
    let names = ["One", "Two", "Three", "Four"];
    let run = |by: &str, from: i128| -> Vec<bool> {
        names
            .iter()
            .zip(from..)
            .map(|(name, at)| ask_by(&session, name, by, at).is_some())
            .collect()
    };

    assert_eq!(run("agent-a", 1), [true, true, true, false]);
    assert_eq!(run("agent-b", 10), [true, true, true, false]);
    assert_eq!(run("", 20), [true, true, true, false]);
}

#[test]
fn a_subagent_asked_about_a_command_is_told_in_the_words_for_an_agent() {
    let cache = cache();
    let target = folder("Documents").join("a.md").display().to_string();
    let call = running(&format!("echo x > {target}"), "");

    let helper = asked(
        &cache.session("s1"),
        &here(),
        &call,
        Some("Bash"),
        "agent-a",
        1,
    );
    let main = asked(&cache.session("s2"), &here(), &call, Some("Bash"), "", 1);

    assert_eq!(helper, Some(COMMAND_LEAVES_OUTSIDE_FOR_AN_AGENT));
    assert_eq!(main, Some(COMMAND_LEAVES_OUTSIDE));
}

#[test]
fn a_card_asks_once_whoever_makes_it() {
    let cache = cache();
    let session = cache.session("s1");
    let tool = Some("mcp__ccd_session__start_session");
    let call = card("own_initiative");

    let first = asked(&session, &here(), &call, tool, "agent-a", 1);
    let again = asked(&session, &here(), &call, tool, "", 2);

    assert_eq!(first, Some(CARD_LEFT_OUTSIDE));
    assert_eq!(again, None);
}

#[test]
fn a_first_ask_records_no_file_and_a_repeat_records_it() {
    let cache = cache();
    let session = cache.session("s1");
    let at = folder("Documents").join("a.md");

    assert!(ask_by(&session, "Documents", "agent-a", 1).is_some());
    assert!(session.left_files().is_empty());
    assert_eq!(ask_by(&session, "Documents", "agent-a", 2), None);

    assert_eq!(session.left_files(), vec![at]);
}

#[test]
fn a_file_below_a_folder_already_asked_about_is_recorded() {
    let cache = cache();
    let session = cache.session("s1");

    assert!(ask_file(&session, "Documents", 1).is_some());
    assert_eq!(ask_file(&session, "Documents/sub", 2), None);

    assert_eq!(
        session.left_files(),
        vec![folder("Documents/sub").join("a.md")]
    );
}

#[test]
fn a_file_past_the_budget_of_three_folders_is_recorded() {
    let cache = cache();
    let session = cache.session("s1");

    for (name, at) in ["One", "Two", "Three", "Four"].iter().zip(1..) {
        ask_file(&session, name, at);
    }

    assert_eq!(session.left_files(), vec![folder("Four").join("a.md")]);
}

#[test]
fn a_command_writing_two_files_outside_records_both_on_a_repeat() {
    let cache = cache();
    let session = cache.session("s1");
    let one = folder("Documents").join("a.md");
    let two = folder("Documents").join("b.md");
    let command = format!("echo x > {}; echo y > {}", one.display(), two.display());
    let call = running(&command, "");

    assert_eq!(
        asked(&session, &here(), &call, Some("Bash"), "", 1),
        Some(COMMAND_LEAVES_OUTSIDE)
    );
    assert!(session.left_files().is_empty());
    assert_eq!(asked(&session, &here(), &call, Some("Bash"), "", 2), None);

    assert_eq!(session.left_files(), vec![one, two]);
}

#[test]
fn a_file_that_would_not_ask_is_never_recorded() {
    let cache = cache();
    let session = cache.session("s1");
    let call = writing(&folder("Documents").join("a.rs"));

    for at in 1..3 {
        let said = asked(&session, &here(), &call, Some("Write"), "agent-a", at);
        assert_eq!(said, None);
    }
    assert!(session.left_files().is_empty());
}
