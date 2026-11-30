use super::super::open_task::{PUBLISHED_ASK, TURN_LEFT_UNWRITTEN};
use super::{CATCH_UP, HANDOFF, PLAN, TIDY, named};

#[test]
fn each_topic_names_its_recipe() {
    assert_eq!(named("plan"), Some(PLAN));
    assert_eq!(named("catch-up"), Some(CATCH_UP));
    assert_eq!(named("handoff"), Some(HANDOFF));
    assert_eq!(named("tidy"), Some(TIDY));
}

#[test]
fn any_other_topic_names_none() {
    for topic in [
        "",
        "all",
        "tasks",
        "tidying",
        "Tidy",
        "catch_up",
        "hand-off",
        "Plan",
        "plan_task",
    ] {
        assert_eq!(named(topic), None, "{topic}");
    }
}

#[test]
fn each_recipe_opens_with_its_own_heading() {
    assert!(PLAN.starts_with("## Plan"));
    assert!(CATCH_UP.starts_with("## Catch up"));
    assert!(HANDOFF.starts_with("## Hand off"));
    assert!(TIDY.starts_with("## Tidy"));
}

#[test]
fn the_sentence_for_leaving_a_task_whole_lives_once_and_every_text_carries_it() {
    let sentence = left_whole!();

    for (name, text) in [
        ("PUBLISHED_ASK", PUBLISHED_ASK),
        ("TURN_LEFT_UNWRITTEN", TURN_LEFT_UNWRITTEN),
        ("PLAN", PLAN),
        ("HANDOFF", HANDOFF),
    ] {
        assert_eq!(text.matches(sentence).count(), 1, "{name}: {text}");
    }
}

#[test]
fn the_handoff_says_the_first_line_shows_on_the_card_and_names_blocked() {
    assert!(HANDOFF.contains("Only the first line shows on the task's card"));
    assert!(HANDOFF.contains("«Blocked:»"));
}
