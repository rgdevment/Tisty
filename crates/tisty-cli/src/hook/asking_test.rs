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

fn stop(text: &'static str) -> Option<Asked> {
    Some(Asked::Stopped(text))
}

fn stopped(said: Option<Asked>) -> Option<&'static str> {
    match said {
        Some(Asked::Stopped(text)) => Some(text),
        _ => None,
    }
}

fn ask_file(session: &Session, name: &str, at: i128) -> Option<&'static str> {
    stopped(asked(
        session,
        &here(),
        &writing(&folder(name).join("a.md")),
        Some("Write"),
        Writer::Known(""),
        at,
    ))
}

#[test]
fn the_first_file_in_a_folder_asks_and_leaves_its_mark_and_the_same_call_again_does_not() {
    let cache = cache();
    let session = cache.session("s1");
    let call = writing(&folder("Documents").join("a.md"));

    assert_eq!(
        asked(
            &session,
            &here(),
            &call,
            Some("Write"),
            Writer::Known(""),
            7
        ),
        stop(FILE_LEFT_OUTSIDE)
    );
    assert_eq!(session.marks().asked, Some(7));
    assert_eq!(
        asked(
            &session,
            &here(),
            &call,
            Some("Write"),
            Writer::Known(""),
            8
        ),
        None
    );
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

    assert_eq!(
        asked(
            &session,
            &here(),
            &call,
            Some("Write"),
            Writer::Known(""),
            1
        ),
        None
    );
    assert_eq!(session.marks().asked, None);
    assert!(!cache.tmp.path().join("turns").exists());
}

#[test]
fn a_card_the_agent_started_on_its_own_asks_once_a_session() {
    let cache = cache();
    let session = cache.session("s1");
    let tool = Some("mcp__ccd_session__start_session");

    let first = asked(
        &session,
        &here(),
        &card("own_initiative"),
        tool,
        Writer::Known(""),
        1,
    );
    let again = asked(
        &session,
        &here(),
        &card("own_initiative"),
        tool,
        Writer::Known(""),
        2,
    );
    let other = asked(
        &cache.session("s2"),
        &here(),
        &card("own_initiative"),
        tool,
        Writer::Known(""),
        3,
    );

    assert_eq!(first, stop(CARD_LEFT_OUTSIDE));
    assert_eq!(session.marks().asked, Some(1));
    assert_eq!(again, None);
    assert_eq!(session.marks().asked, Some(1));
    assert_eq!(other, stop(CARD_LEFT_OUTSIDE));
}

#[test]
fn a_card_the_person_asked_for_never_asks() {
    let cache = cache();
    let session = cache.session("s1");
    let tool = Some("mcp__ccd_session__start_session");

    for initiation in ["user_asked", "offer"] {
        assert_eq!(
            asked(
                &session,
                &here(),
                &card(initiation),
                tool,
                Writer::Known(""),
                1
            ),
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
        asked(
            &session,
            &here(),
            &card("own_initiative"),
            tool,
            Writer::Known(""),
            2
        ),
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

    let said = asked(&session, &here(), &call, Some("Bash"), Writer::Known(""), 1);

    assert_eq!(said, stop(COMMAND_LEAVES_OUTSIDE));
    assert_eq!(
        asked(&session, &here(), &call, Some("Bash"), Writer::Known(""), 2),
        None
    );
}

#[test]
fn a_command_with_no_tool_named_asks_too() {
    let cache = cache();
    let session = cache.session("s1");
    let target = folder("Documents").join("a.md").display().to_string();
    let heard = json!({ "command": format!("echo x > {target}"), "cwd": "" });
    let call = Call::read(heard.to_string().as_bytes());

    assert_eq!(
        asked(&session, &here(), &call, None, Writer::Known(""), 1),
        stop(COMMAND_LEAVES_OUTSIDE)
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
            asked(&session, &here(), &call, Some("Bash"), Writer::Known(""), 1),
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
        asked(
            &session,
            &here(),
            &plain,
            Some("Bash"),
            Writer::Known(""),
            1
        ),
        stop(COMMAND_LEAVES_OUTSIDE)
    );

    let session = cache.session("s2");
    assert_eq!(
        asked(
            &session,
            &here(),
            &running("echo x > a.md", ""),
            Some("Bash"),
            Writer::Known(""),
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
            Writer::Known(""),
            1
        ),
        None
    );

    let named = running(&format!("cd /somewhere && echo y > {absolute}"), &cwd);
    assert_eq!(
        asked(
            &cache.session("s1"),
            &here(),
            &named,
            Some("Bash"),
            Writer::Known(""),
            2
        ),
        stop(COMMAND_LEAVES_OUTSIDE)
    );

    let home = running("cd /somewhere && echo y > ~/Notes/a.md", &cwd);
    assert_eq!(
        asked(
            &cache.session("s2"),
            &here(),
            &home,
            Some("Bash"),
            Writer::Known(""),
            3
        ),
        stop(COMMAND_LEAVES_OUTSIDE)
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

    assert!(
        asked(
            &session,
            &here(),
            &call,
            Some("Write"),
            Writer::Known(""),
            1
        )
        .is_some()
    );
    assert!(
        asked(
            &session,
            &here(),
            &typed,
            Some("Bash"),
            Writer::Known(""),
            2
        )
        .is_some()
    );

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

    let first = asked(
        &session,
        &here(),
        &card("own_initiative"),
        tool,
        Writer::Known(""),
        2,
    );
    let again = asked(
        &session,
        &here(),
        &card("own_initiative"),
        tool,
        Writer::Known(""),
        3,
    );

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

    let first = asked(
        &session,
        &here(),
        &card("own_initiative"),
        tool,
        Writer::Known(""),
        1,
    );
    session.mark(Mark::Wrote, 2);
    let later = asked(
        &session,
        &here(),
        &card("own_initiative"),
        tool,
        Writer::Known(""),
        3,
    );

    assert_eq!(first, stop(CARD_LEFT_OUTSIDE));
    assert_eq!(later, None);
    assert_eq!(session.marks().asked, Some(1));
}

fn ask_by(session: &Session, name: &str, by: &str, at: i128) -> Option<&'static str> {
    stopped(asked(
        session,
        &here(),
        &writing(&folder(name).join("a.md")),
        Some("Write"),
        Writer::Known(by),
        at,
    ))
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
        Writer::Known("agent-a"),
        1,
    );
    let main = asked(
        &cache.session("s2"),
        &here(),
        &call,
        Some("Bash"),
        Writer::Known(""),
        1,
    );

    assert_eq!(helper, stop(COMMAND_LEAVES_OUTSIDE_FOR_AN_AGENT));
    assert_eq!(main, stop(COMMAND_LEAVES_OUTSIDE));
}

#[test]
fn a_card_asks_once_whoever_makes_it() {
    let cache = cache();
    let session = cache.session("s1");
    let tool = Some("mcp__ccd_session__start_session");
    let call = card("own_initiative");

    let first = asked(&session, &here(), &call, tool, Writer::Known("agent-a"), 1);
    let again = asked(&session, &here(), &call, tool, Writer::Known(""), 2);

    assert_eq!(first, stop(CARD_LEFT_OUTSIDE));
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
        asked(&session, &here(), &call, Some("Bash"), Writer::Known(""), 1),
        stop(COMMAND_LEAVES_OUTSIDE)
    );
    assert!(session.left_files().is_empty());
    assert_eq!(
        asked(&session, &here(), &call, Some("Bash"), Writer::Known(""), 2),
        None
    );

    assert_eq!(session.left_files(), vec![one, two]);
}

#[test]
fn a_file_that_would_not_ask_is_never_recorded() {
    let cache = cache();
    let session = cache.session("s1");
    let call = writing(&folder("Documents").join("a.rs"));

    for at in 1..3 {
        let said = asked(
            &session,
            &here(),
            &call,
            Some("Write"),
            Writer::Known("agent-a"),
            at,
        );
        assert_eq!(said, None);
    }
    assert!(session.left_files().is_empty());
}

fn ask_unseen(session: &Session, folder_name: &str, file: &str, at: i128) -> Option<&'static str> {
    stopped(asked(
        session,
        &here(),
        &writing(&folder(folder_name).join(file)),
        Some("Write"),
        Writer::Unseen,
        at,
    ))
}

#[test]
fn an_unseen_writer_is_asked_once_per_file_even_in_the_same_folder() {
    let cache = cache();
    let session = cache.session("s1");

    assert_eq!(
        ask_unseen(&session, "Documents", "a.md", 1),
        Some(FILE_LEFT_OUTSIDE)
    );
    assert_eq!(
        ask_unseen(&session, "Documents", "b.md", 2),
        Some(FILE_LEFT_OUTSIDE)
    );
    assert_eq!(session.marks().asked, Some(2));
}

#[test]
fn an_unseen_writer_repeating_a_file_passes_and_the_file_is_recorded() {
    let cache = cache();
    let session = cache.session("s1");

    assert!(ask_unseen(&session, "Documents", "a.md", 1).is_some());
    assert!(session.left_files().is_empty());
    assert_eq!(ask_unseen(&session, "Documents", "a.md", 2), None);

    assert_eq!(session.left_files(), vec![folder("Documents").join("a.md")]);
}

#[test]
fn an_unseen_writer_does_not_skip_a_file_below_a_folder_already_asked_about() {
    let cache = cache();
    let session = cache.session("s1");

    assert!(ask_unseen(&session, "Documents", "a.md", 1).is_some());
    assert!(ask_unseen(&session, "Documents/sub", "a.md", 2).is_some());
}

#[test]
fn an_unseen_writer_is_told_in_the_words_for_the_main_agent() {
    let cache = cache();
    let target = folder("Documents").join("a.md").display().to_string();
    let call = running(&format!("echo x > {target}"), "");

    let said = asked(
        &cache.session("s1"),
        &here(),
        &call,
        Some("Bash"),
        Writer::Unseen,
        1,
    );

    assert_eq!(said, stop(COMMAND_LEAVES_OUTSIDE));
}

#[test]
fn one_ask_of_an_unseen_writer_claims_every_file_of_the_command() {
    let cache = cache();
    let session = cache.session("s1");
    let one = folder("Documents").join("a.md");
    let two = folder("Other").join("b.md");
    let command = format!("echo x > {}; echo y > {}", one.display(), two.display());
    let call = running(&command, "");
    let again = |at| asked(&session, &here(), &call, Some("Bash"), Writer::Unseen, at);

    assert_eq!(again(1), stop(COMMAND_LEAVES_OUTSIDE));
    assert!(session.left_files().is_empty());
    assert_eq!(again(2), None);

    assert_eq!(session.left_files(), vec![one.clone(), two.clone()]);
    assert_eq!(ask_unseen(&session, "Other", "b.md", 3), None);
    assert_eq!(ask_unseen(&session, "Documents", "a.md", 4), None);
}

#[test]
fn a_command_with_one_new_file_among_claimed_ones_asks_for_the_unseen_writer() {
    let cache = cache();
    let session = cache.session("s1");
    let one = folder("Documents").join("a.md");
    let two = folder("Documents").join("b.md");

    assert!(ask_unseen(&session, "Documents", "a.md", 1).is_some());
    let command = format!("echo x > {}; echo y > {}", one.display(), two.display());
    let call = running(&command, "");

    let said = asked(&session, &here(), &call, Some("Bash"), Writer::Unseen, 2);

    assert_eq!(said, stop(COMMAND_LEAVES_OUTSIDE));
}

#[test]
fn an_unseen_writer_is_asked_about_eight_files_at_most_and_the_rest_are_recorded() {
    let cache = cache();
    let session = cache.session("s1");

    for (n, at) in (0..8).zip(1..) {
        assert!(
            ask_unseen(&session, "Documents", &format!("f{n}.md"), at).is_some(),
            "file {n}"
        );
    }
    assert_eq!(ask_unseen(&session, "Documents", "f8.md", 9), None);
    assert_eq!(ask_unseen(&session, "Documents", "f9.md", 10), None);

    assert_eq!(
        session.left_files(),
        vec![
            folder("Documents").join("f8.md"),
            folder("Documents").join("f9.md")
        ]
    );
    assert_eq!(session.marks().asked, Some(8));
}

#[test]
fn a_known_writer_is_still_asked_once_per_folder_not_per_file() {
    let cache = cache();
    let session = cache.session("s1");
    let ask = |file: &str, at| {
        asked(
            &session,
            &here(),
            &writing(&folder("Documents").join(file)),
            Some("Write"),
            Writer::Known(""),
            at,
        )
    };

    assert!(ask("a.md", 1).is_some());
    assert!(matches!(ask("b.md", 2), Some(Asked::Told(_))));
    assert_eq!(session.left_files(), vec![folder("Documents").join("b.md")]);
}

#[test]
fn a_known_subagent_is_told_in_the_words_for_an_agent_and_an_unseen_writer_is_not() {
    let cache = cache();
    let call = writing(&folder("Documents").join("a.md"));

    let sub = asked(
        &cache.session("s1"),
        &here(),
        &call,
        Some("Write"),
        Writer::Known("agent-a"),
        1,
    );
    let unseen = asked(
        &cache.session("s2"),
        &here(),
        &call,
        Some("Write"),
        Writer::Unseen,
        1,
    );

    assert_eq!(sub, stop(FILE_LEFT_OUTSIDE_FOR_AN_AGENT));
    assert_eq!(unseen, stop(FILE_LEFT_OUTSIDE));
}

#[test]
fn keyed_is_stable_and_tells_two_files_apart() {
    let one = folder("Documents").join("a.md");
    let two = folder("Documents").join("b.md");

    assert_eq!(keyed(&one), keyed(&one));
    assert_ne!(keyed(&one), keyed(&two));
}

fn calling(tool: &str, input: Value, cwd: &str) -> Call {
    let heard = json!({ "tool_name": tool, "tool_input": input, "cwd": cwd });
    Call::read(heard.to_string().as_bytes())
}

fn may(tool: &str, input: Value) -> bool {
    may_ask(
        &here(),
        &calling(tool, input, &folder("work").display().to_string()),
        Some(tool),
    )
}

fn may_run(tool: &str, command: &str) -> bool {
    may(tool, json!({ "command": command }))
}

#[test]
fn a_shell_command_that_writes_no_prose_cannot_ask() {
    for command in [
        "git status",
        "cargo build --release",
        "ls > out.log",
        "echo x > a.rs",
        "cat a.md",
    ] {
        assert!(!may_run("Bash", command), "{command}");
    }
    assert!(!may_run("PowerShell", "Get-ChildItem"));
}

#[test]
fn a_file_that_is_not_prose_cannot_ask() {
    assert!(!may(
        "Write",
        json!({ "file_path": folder("Docs").join("main.rs").display().to_string() })
    ));
}

#[test]
fn a_tool_nobody_knows_cannot_ask() {
    assert!(!may(
        "Read",
        json!({ "file_path": folder("Docs").join("a.md").display().to_string() })
    ));
    assert!(!may("mcp__tisty__workspace_read", json!({})));
}

#[test]
fn a_session_card_can_ask_only_when_it_starts_on_its_own() {
    assert!(!may(
        "mcp__ccd_session__start_session",
        json!({ "initiation": "offer" })
    ));
    assert!(!may("mcp__ccd_session__start_session", json!({})));
    assert!(may(
        "mcp__ccd_session__start_session",
        json!({ "initiation": "own_initiative" })
    ));
}

#[test]
fn a_shell_command_that_writes_prose_can_ask() {
    assert!(may_run("Bash", "echo x > notes.md"));
    assert!(may_run("PowerShell", "Set-Content -Path plan.md -Value x"));
}

#[test]
fn a_prose_file_can_ask() {
    let at = folder("Docs").join("plan.md").display().to_string();
    assert!(may("Write", json!({ "file_path": at })));
}

#[test]
fn a_command_with_no_tool_named_can_ask_when_it_writes_prose() {
    let call = |command: &str| {
        let heard = json!({ "command": command, "cwd": folder("work").display().to_string() });
        Call::read(heard.to_string().as_bytes())
    };

    assert!(may_ask(&here(), &call("echo x > notes.md"), None));
    assert!(!may_ask(&here(), &call("git status"), None));
}

#[test]
fn whatever_may_not_ask_never_asks() {
    let cwd = folder("work").display().to_string();
    let commands = [
        "git status",
        "cargo build",
        "ls > out.log",
        "echo x > notes.md",
        "echo x > ~/notas.md",
        "cd sub && echo > a.md",
        "echo > a.md/..",
        "echo > x/notes.md/..",
        "echo > ../notes.md",
        "cat a.md | tee b.txt",
        "cp a.rs b.md",
        "mv a.md b.rs",
        "echo hi > $HOME/plan.md",
        r"echo hi > %USERPROFILE%\plan.md",
        "touch todo",
        "echo x >> handoff",
        "printf x | tee -a brief.org",
    ];
    let paths = [
        "a.md".to_string(),
        "~/notas.md".to_string(),
        "x/notes.md/..".to_string(),
        "sub/..".to_string(),
        "../plan.txt".to_string(),
        "main.rs".to_string(),
        "".to_string(),
        folder("Docs").join("a.md").display().to_string(),
        folder("Docs").join("a.rs").display().to_string(),
        format!("{}/..", folder("Docs").join("notes.md").display()),
    ];
    let mut calls: Vec<(String, Call, &str)> = Vec::new();
    for command in commands {
        calls.push((command.to_string(), running(command, &cwd), "Bash"));
        calls.push((command.to_string(), running(command, "~/sub"), "Bash"));
    }
    for path in &paths {
        calls.push((
            path.clone(),
            calling("Write", json!({ "file_path": path }), &cwd),
            "Write",
        ));
    }
    let cache = cache();
    let mut asking = 0;
    for (n, (what, call, tool)) in calls.iter().enumerate() {
        let session = cache.session(&format!("s{n}"));
        let said = asked(&session, &here(), call, Some(tool), Writer::Unseen, 1);
        if said.is_some() {
            asking += 1;
        }
        if !may_ask(&here(), call, Some(tool)) {
            assert_eq!(said, None, "{what}");
        }
    }
    assert!(asking > 0);
}

#[test]
fn a_write_after_a_cd_to_a_relative_path_cannot_ask_because_it_depends_on_where_it_runs() {
    assert!(!may_run("Bash", "cd sub && echo > a.md"));
}

fn ask_command(session: &Session, command: &str, at: i128) -> Option<Asked> {
    asked(
        session,
        &here(),
        &running(command, ""),
        Some("Bash"),
        Writer::Known(""),
        at,
    )
}

fn ask_write(session: &Session, folder_name: &str, file: &str, at: i128) -> Option<Asked> {
    asked(
        session,
        &here(),
        &writing(&folder(folder_name).join(file)),
        Some("Write"),
        Writer::Known(""),
        at,
    )
}

#[test]
fn a_copy_into_a_folder_outside_asks_for_the_file_it_lands_as() {
    let cache = cache();
    let there = format!("{}/", folder("Documents").display());

    assert_eq!(
        ask_command(&cache.session("s1"), &format!("cp a.md {there}"), 1),
        stop(COMMAND_LEAVES_OUTSIDE)
    );
    assert_eq!(
        ask_command(&cache.session("s2"), &format!("mv notes.txt {there}"), 1),
        stop(COMMAND_LEAVES_OUTSIDE)
    );
    assert_eq!(
        ask_command(
            &cache.session("s3"),
            &format!("cp a.md {}", folder("Documents").join("b.md").display()),
            1
        ),
        stop(COMMAND_LEAVES_OUTSIDE)
    );
}

#[test]
fn a_destination_that_is_an_existing_folder_is_joined_with_the_name_it_receives() {
    let tmp = tempfile::tempdir().unwrap();
    let existing = tmp.path().join("Docs");
    std::fs::create_dir_all(&existing).unwrap();
    let written = |path: &Path, name: &str| Written {
        path: path.display().to_string(),
        moved: false,
        copied: Some(name.to_string()),
    };

    assert_eq!(
        landing(&here(), &written(&existing, "a.md"), ""),
        format!("{}/a.md", existing.display())
    );
    assert_eq!(
        landing(&here(), &written(&existing.join("b.md"), "a.md"), ""),
        existing.join("b.md").display().to_string()
    );
    assert_eq!(
        landing(&here(), &written(&tmp.path().join("None"), "a.md"), ""),
        tmp.path().join("None").display().to_string()
    );
}

#[test]
fn a_copy_that_lands_in_a_repository_or_temp_or_over_a_file_or_as_source_is_silent() {
    let cache = cache();
    let tmp = tempfile::tempdir().unwrap();
    let existing = tmp.path().join("b.md");
    std::fs::write(&existing, "x").unwrap();
    let scratch = nowhere().join("scratch");
    let docs = folder("Documents").display().to_string();

    for command in [
        format!("cp a.md {}/", scratch.display()),
        format!("cp a.md {}", existing.display()),
        format!("cp a.rs {docs}/"),
        format!("cp a.md {docs}/b.rs"),
        format!("cp *.md {docs}/"),
        format!("cp a.md {docs}/.git/"),
        "cp a.md b.md".to_string(),
        "cp a.md".to_string(),
    ] {
        assert_eq!(
            ask_command(&cache.session("s1"), &command, 1),
            None,
            "{command}"
        );
    }
    assert_eq!(cache.session("s1").marks().asked, None);
}

#[test]
fn a_second_file_in_a_folder_already_asked_about_is_told_and_only_once() {
    let cache = cache();
    let session = cache.session("s1");

    assert_eq!(
        ask_write(&session, "Documents", "a.md", 1),
        stop(FILE_LEFT_OUTSIDE)
    );
    let told = ask_write(&session, "Documents", "b.md", 2);

    let Some(Asked::Told(note)) = told else {
        panic!("{told:?}");
    };
    assert!(note.contains("b.md"), "{note}");
    assert!(!note.contains("a.md"), "{note}");
    assert!(note.ends_with(crate::mcp::LEFT_OUTSIDE_UNASKED), "{note}");
    assert_eq!(ask_write(&session, "Documents", "b.md", 3), None);
    assert_eq!(session.marks().asked, Some(1));
}

#[test]
fn a_file_in_a_fourth_folder_goes_through_with_a_note() {
    let cache = cache();
    let session = cache.session("s1");
    for (name, at) in [("One", 1), ("Two", 2), ("Three", 3)] {
        assert_eq!(
            ask_write(&session, name, "a.md", at),
            stop(FILE_LEFT_OUTSIDE),
            "{name}"
        );
    }

    let told = ask_write(&session, "Four", "a.md", 4);

    assert!(
        matches!(&told, Some(Asked::Told(note)) if note.contains("a.md")),
        "{told:?}"
    );
    assert_eq!(ask_write(&session, "Four", "a.md", 5), None);
    assert_eq!(session.marks().asked, Some(3));
}

#[test]
fn insisting_on_the_very_same_file_stays_silent() {
    let cache = cache();
    let session = cache.session("s1");

    assert_eq!(
        ask_write(&session, "Documents", "a.md", 1),
        stop(FILE_LEFT_OUTSIDE)
    );
    assert_eq!(ask_write(&session, "Documents", "a.md", 2), None);
    assert_eq!(ask_write(&session, "Documents", "a.md", 3), None);
}

#[test]
fn a_command_that_leaves_a_second_file_in_the_same_folder_is_told() {
    let cache = cache();
    let session = cache.session("s1");
    let there = format!("{}/", folder("Documents").display());

    assert_eq!(
        ask_command(&session, &format!("cp a.md {there}"), 1),
        stop(COMMAND_LEAVES_OUTSIDE)
    );
    let told = ask_command(&session, &format!("cp b.md {there}"), 2);

    assert!(
        matches!(&told, Some(Asked::Told(note)) if note.contains("b.md")),
        "{told:?}"
    );
    assert_eq!(ask_command(&session, &format!("cp b.md {there}"), 3), None);
}

#[test]
fn a_powershell_command_that_writes_a_text_file_outside_asks_once() {
    let cache = cache();
    let session = cache.session("s1");
    let target = folder("Documents").join("notes.md").display().to_string();
    let call = running(
        &format!("powershell -Command \"[IO.File]::WriteAllText('{target}','x')\""),
        "",
    );

    assert_eq!(
        asked(&session, &here(), &call, Some("Bash"), Writer::Known(""), 1),
        stop(COMMAND_LEAVES_OUTSIDE)
    );
    assert_eq!(
        asked(&session, &here(), &call, Some("Bash"), Writer::Known(""), 2),
        None
    );
}

#[test]
fn a_python_with_a_version_and_bundled_flags_asks_when_it_writes_outside() {
    let cache = cache();
    let session = cache.session("s1");
    let target = folder("Documents").join("notes.md").display().to_string();
    let call = running(&format!("python3.12 -Ic \"open(r'{target}','w')\""), "");

    assert_eq!(
        asked(&session, &here(), &call, Some("Bash"), Writer::Known(""), 1),
        stop(COMMAND_LEAVES_OUTSIDE)
    );
}

fn docs_file(name: &str) -> String {
    folder("Documents").join(name).display().to_string()
}

fn ran(session: &Session, command: &str, writer: Writer) {
    handed_later(session, &here(), command, "", writer);
}

#[test]
fn a_command_that_writes_and_hands_the_same_file_to_gh_never_asks_nor_records() {
    let cache = cache();
    let session = cache.session("s1");
    let body = docs_file("body.md");

    for command in [
        format!("echo x > {body} && gh pr create --body-file {body}"),
        format!("echo x > {body}\ngh pr create -F {body}"),
        format!("echo x > {body} && git commit -F {body}"),
        format!("gh pr create --body \"$(cat {body})\" ; echo x > {body}"),
    ] {
        assert_eq!(ask_command(&session, &command, 1), None, "{command}");
    }
    assert_eq!(session.marks().asked, None);
    assert!(!session.claimed(&print("", &folder("Documents"))));
    assert!(!session.claimed(&budget("", 0)));
    assert!(session.left_files().is_empty());
    assert_eq!(
        ask_write(&session, "Documents", "a.md", 2),
        stop(FILE_LEFT_OUTSIDE)
    );
}

#[test]
fn a_command_that_hands_another_file_to_gh_still_asks_for_the_one_it_writes() {
    let cache = cache();
    let session = cache.session("s1");
    let command = format!(
        "echo x > {} && gh pr create --body-file {}",
        docs_file("notes.md"),
        docs_file("other.md")
    );

    assert_eq!(
        ask_command(&session, &command, 1),
        stop(COMMAND_LEAVES_OUTSIDE)
    );
    assert_eq!(session.marks().asked, Some(1));
}

#[test]
fn a_command_with_two_files_asks_only_for_the_one_it_does_not_hand_over() {
    let cache = cache();
    let session = cache.session("s1");
    let command = format!(
        "echo x > {} && echo y > {} && gh pr create -F {}",
        docs_file("body.md"),
        folder("Elsewhere").join("keep.md").display(),
        docs_file("body.md")
    );

    assert_eq!(
        ask_command(&session, &command, 1),
        stop(COMMAND_LEAVES_OUTSIDE)
    );
    // The folder asked about is the one of the file that stays.
    assert!(session.claimed(&print("", &folder("Elsewhere"))));
    assert!(!session.claimed(&print("", &folder("Documents"))));
}

#[test]
fn a_file_handed_over_later_gives_the_folders_question_back_once() {
    let cache = cache();
    let session = cache.session("s1");

    assert_eq!(
        ask_write(&session, "Documents", "a.md", 1),
        stop(FILE_LEFT_OUTSIDE)
    );
    assert_eq!(stopped(ask_write(&session, "Documents", "b.md", 2)), None);
    assert!(session.claimed(&budget("", 0)));

    ran(
        &session,
        &format!("gh pr create --body-file {}", docs_file("a.md")),
        Writer::Known(""),
    );
    assert!(!session.claimed(&print("", &folder("Documents"))));
    assert!(!session.claimed(&budget("", 0)));
    assert_eq!(
        ask_write(&session, "Documents", "c.md", 3),
        stop(FILE_LEFT_OUTSIDE)
    );

    // The second time nothing is given back, so the folder stays asked about.
    ran(
        &session,
        &format!("gh pr create --body-file {}", docs_file("a.md")),
        Writer::Known(""),
    );
    assert!(session.claimed(&print("", &folder("Documents"))));
    assert_eq!(stopped(ask_write(&session, "Documents", "d.md", 4)), None);
}

#[test]
fn a_file_the_question_was_not_spent_on_gives_nothing_back() {
    let cache = cache();
    let session = cache.session("s1");
    assert_eq!(
        ask_write(&session, "Documents", "a.md", 1),
        stop(FILE_LEFT_OUTSIDE)
    );

    ran(
        &session,
        &format!("gh pr create --body-file {}", docs_file("b.md")),
        Writer::Known(""),
    );
    ran(&session, "echo hi", Writer::Known(""));

    assert!(session.claimed(&print("", &folder("Documents"))));
    assert!(session.claimed(&budget("", 0)));
}

#[test]
fn a_file_handed_over_by_another_writer_gives_nothing_back() {
    let cache = cache();
    let session = cache.session("s1");
    assert_eq!(
        ask_by(&session, "Documents", "agent-1", 1),
        Some(FILE_LEFT_OUTSIDE_FOR_AN_AGENT)
    );
    let by = "agent-1";
    assert!(session.claimed(&budget(by, 0)));

    let command = format!("gh pr create --body-file {}", docs_file("a.md"));
    ran(&session, &command, Writer::Known(""));
    ran(&session, &command, Writer::Known("agent-2"));
    ran(&session, &command, Writer::Unseen);
    assert!(session.claimed(&budget(by, 0)));
    assert!(session.claimed(&print(by, &folder("Documents"))));

    ran(&session, &command, Writer::Known(by));
    assert!(!session.claimed(&budget(by, 0)));
    assert!(!session.claimed(&print(by, &folder("Documents"))));
}

#[test]
fn an_unseen_writer_gets_a_file_back_when_its_file_is_handed_over() {
    let cache = cache();
    let session = cache.session("s1");
    assert_eq!(
        ask_unseen(&session, "Documents", "a.md", 1),
        Some(FILE_LEFT_OUTSIDE)
    );
    assert!(session.claimed("outside-file-0"));

    let command = format!("git commit -F {}", docs_file("a.md"));
    ran(&session, &command, Writer::Unseen);
    assert!(!session.claimed("outside-file-0"));

    ran(&session, &command, Writer::Unseen);
    assert!(!session.claimed("outside-file-0"));
    assert_eq!(
        ask_unseen(&session, "Documents", "b.md", 2),
        Some(FILE_LEFT_OUTSIDE)
    );
}

#[test]
fn a_file_handed_over_later_leaves_the_end_of_the_turn_list() {
    let cache = cache();
    let session = cache.session("s1");
    let kept = cache.tmp.path().join("kept.md");
    let body = cache.tmp.path().join("body.md");
    std::fs::write(&kept, "x").unwrap();
    std::fs::write(&body, "x").unwrap();
    session.left(&kept);
    session.left(&body);

    ran(
        &session,
        &format!("gh pr create --body-file {}", body.display()),
        Writer::Known(""),
    );

    let said = left::behind(&session, |_| false).unwrap();
    assert!(said.contains("kept.md"), "{said}");
    assert!(!said.contains("body.md"), "{said}");
    assert_eq!(left::behind(&session, |_| false), None);
}

#[test]
fn a_file_handed_over_that_nothing_left_behind_changes_nothing() {
    let cache = cache();
    let session = cache.session("s1");
    let body = cache.tmp.path().join("body.md");
    std::fs::write(&body, "x").unwrap();

    ran(
        &session,
        &format!("gh pr create --body-file {}", body.display()),
        Writer::Known(""),
    );
    assert_eq!(left::behind(&session, |_| false), None);
    session.left(&body);
    assert!(left::behind(&session, |_| false).is_some());
}
