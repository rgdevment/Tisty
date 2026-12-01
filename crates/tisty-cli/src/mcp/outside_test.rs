use crate::mcp::{
    BRING_IT_IN, CARD_LEFT_OUTSIDE, COMMAND_LEAVES_OUTSIDE, COMMAND_LEAVES_OUTSIDE_FOR_AN_AGENT,
    FILE_LEFT_OUTSIDE, FILE_LEFT_OUTSIDE_FOR_AN_AGENT, FILES_LEFT_OUTSIDE, FILES_LEFT_THEN,
    WRITE_IT_IN,
};

const NOT_TOOLS: [&str; 3] = ["state", "link_for_the_person", "action: \"import_doc\""];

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
        (BRING_IT_IN, &["file_transfer"]),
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
