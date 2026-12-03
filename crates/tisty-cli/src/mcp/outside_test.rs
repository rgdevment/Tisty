use crate::mcp::{
    BRING_IT_IN, CARD_LEFT_OUTSIDE, COMMAND_LEAVES_OUTSIDE, COMMAND_LEAVES_OUTSIDE_FOR_AN_AGENT,
    FILE_LEFT_OUTSIDE, FILE_LEFT_OUTSIDE_FOR_AN_AGENT, FILES_LEFT_OUTSIDE, FILES_LEFT_THEN,
    HAND_IT_OVER, LEFT_OUTSIDE_UNASKED, WRITE_IT_IN,
};

const NOT_TOOLS: [&str; 4] = [
    "state",
    "link_for_the_person",
    "action: \"import_doc\"",
    "for: \"agent\"",
];

fn named(said: &str) -> Vec<&str> {
    said.split('`').skip(1).step_by(2).collect()
}

#[test]
fn every_call_it_names_is_one_tisty_answers() {
    for said in [
        FILE_LEFT_OUTSIDE,
        COMMAND_LEAVES_OUTSIDE,
        CARD_LEFT_OUTSIDE,
        FILE_LEFT_OUTSIDE_FOR_AN_AGENT,
        COMMAND_LEAVES_OUTSIDE_FOR_AN_AGENT,
        FILES_LEFT_OUTSIDE,
        BRING_IT_IN,
        WRITE_IT_IN,
        FILES_LEFT_THEN,
        HAND_IT_OVER,
        LEFT_OUTSIDE_UNASKED,
    ] {
        for one in named(said) {
            assert!(
                NOT_TOOLS.contains(&one) || crate::mcp::is_tool(one),
                "{one}"
            );
        }
        assert!(!said.contains("  "), "{said}");
    }
}

#[test]
fn the_tools_the_texts_send_the_agent_to_are_real_ones() {
    for (said, tools) in [
        (
            FILE_LEFT_OUTSIDE,
            &["task_create", "doc_edit", "doc_create"][..],
        ),
        (
            FILE_LEFT_OUTSIDE_FOR_AN_AGENT,
            &["doc_edit", "doc_create", "task_note"],
        ),
        (BRING_IT_IN, &["file_transfer", "doc_edit"]),
        (WRITE_IT_IN, &["file_transfer", "doc_edit", "doc_create"]),
    ] {
        for tool in tools {
            assert!(crate::mcp::is_tool(tool), "{tool}");
            assert!(said.contains(&format!("`{tool}`")), "{tool}: {said}");
        }
    }
}

#[test]
fn what_lets_a_second_call_through_says_so() {
    for said in [
        FILE_LEFT_OUTSIDE,
        COMMAND_LEAVES_OUTSIDE,
        CARD_LEFT_OUTSIDE,
        FILE_LEFT_OUTSIDE_FOR_AN_AGENT,
        COMMAND_LEAVES_OUTSIDE_FOR_AN_AGENT,
    ] {
        assert!(
            said.contains("make the same call again: it goes through"),
            "{said}"
        );
    }
}

#[test]
fn a_command_is_told_that_none_of_it_ran() {
    assert!(COMMAND_LEAVES_OUTSIDE.contains("none of it ran"));
    assert!(COMMAND_LEAVES_OUTSIDE_FOR_AN_AGENT.contains("none of it ran"));
    assert!(!FILE_LEFT_OUTSIDE.contains("command"));
    assert!(!FILE_LEFT_OUTSIDE_FOR_AN_AGENT.contains("command"));
}

#[test]
fn an_agent_is_told_it_works_for_another_agent_and_the_main_agent_is_not() {
    for said in [
        FILE_LEFT_OUTSIDE_FOR_AN_AGENT,
        COMMAND_LEAVES_OUTSIDE_FOR_AN_AGENT,
    ] {
        assert!(said.contains("working for another agent"), "{said}");
        assert!(said.contains("link_for_the_person"), "{said}");
    }
    for said in [FILE_LEFT_OUTSIDE, COMMAND_LEAVES_OUTSIDE] {
        assert!(!said.contains("working for another agent"), "{said}");
        assert!(said.contains("link_for_the_person"), "{said}");
    }
}

#[test]
fn the_end_of_the_turn_names_how_to_get_a_file_in_and_what_to_hand_over() {
    assert!(BRING_IT_IN.contains("import_doc"));
    assert!(FILES_LEFT_THEN.contains("link_for_the_person"));
}

#[test]
fn the_file_left_outside_text_stays_short() {
    assert!(FILE_LEFT_OUTSIDE.len() < 600, "{}", FILE_LEFT_OUTSIDE.len());
}

#[test]
fn the_hand_over_text_asks_for_a_task_for_an_agent() {
    assert!(HAND_IT_OVER.contains("`task_create`"));
    assert!(HAND_IT_OVER.contains("for: \"agent\""));
}

#[test]
fn the_unasked_note_says_the_file_goes_through() {
    assert!(LEFT_OUTSIDE_UNASKED.contains("goes through"));
    assert!(LEFT_OUTSIDE_UNASKED.contains("link_for_the_person"));
}

#[test]
fn every_text_the_hook_says_is_kept_as_it_reads() {
    insta::assert_snapshot!("file_left_outside", FILE_LEFT_OUTSIDE);
    insta::assert_snapshot!("command_leaves_outside", COMMAND_LEAVES_OUTSIDE);
    insta::assert_snapshot!(
        "file_left_outside_for_an_agent",
        FILE_LEFT_OUTSIDE_FOR_AN_AGENT
    );
    insta::assert_snapshot!(
        "command_leaves_outside_for_an_agent",
        COMMAND_LEAVES_OUTSIDE_FOR_AN_AGENT
    );
    insta::assert_snapshot!("card_left_outside", CARD_LEFT_OUTSIDE);
    insta::assert_snapshot!("files_left_outside", FILES_LEFT_OUTSIDE);
    insta::assert_snapshot!("bring_it_in", BRING_IT_IN);
    insta::assert_snapshot!("write_it_in", WRITE_IT_IN);
    insta::assert_snapshot!("hand_it_over", HAND_IT_OVER);
    insta::assert_snapshot!("left_outside_unasked", LEFT_OUTSIDE_UNASKED);
    insta::assert_snapshot!("files_left_then", FILES_LEFT_THEN);
}
