use super::super::open_task::{PUBLISHED_ASK, TURN_LEFT_UNWRITTEN};
use super::{CATCH_UP, COMPACT, DAILY, GRILL, HANDOFF, IDEA, KICKOFF, PLAN, TIDY, named};

#[test]
fn each_topic_names_its_recipe() {
    assert_eq!(named("plan"), Some(PLAN));
    assert_eq!(named("catch-up"), Some(CATCH_UP));
    assert_eq!(named("handoff"), Some(HANDOFF));
    assert_eq!(named("tidy"), Some(TIDY));
    assert_eq!(named("idea"), Some(IDEA));
    assert_eq!(named("grill"), Some(GRILL));
    assert_eq!(named("kickoff"), Some(KICKOFF));
    assert_eq!(named("daily"), Some(DAILY));
    assert_eq!(named("compact"), Some(COMPACT));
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
        "Idea",
        "ideas",
        "Grill",
        "kick-off",
        "Kickoff",
        "dailies",
        "Daily",
        "Compact",
        "compacting",
        "consolidate",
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
    assert!(IDEA.starts_with("## Idea"));
    assert!(GRILL.starts_with("## Grill"));
    assert!(KICKOFF.starts_with("## Kickoff"));
    assert!(DAILY.starts_with("## Daily"));
    assert!(COMPACT.starts_with("## Compact"));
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

#[test]
fn the_idea_recipe_jots_only_when_asked_in_short_notes() {
    assert!(IDEA.contains("Only then"));
    assert!(IDEA.contains("an idea is never jotted unasked"));
    assert!(IDEA.contains("140 characters at most"));
    assert!(IDEA.contains("3 to 7 notes"));
    assert!(IDEA.contains("`topic: \"grill\"`"));
    assert!(IDEA.contains("`topic: \"kickoff\"`"));
}

#[test]
fn the_grill_recipe_keeps_the_plan_in_pages_and_asks_one_question_at_a_time() {
    assert!(GRILL.contains("`page_of`"));
    assert!(GRILL.contains("`| Fecha {date} | Decisión | Por qué | Qué se descartó |`"));
    assert!(GRILL.contains("`doc_edit_table`"));
    assert!(GRILL.contains("Ask one question per message"));
    assert!(GRILL.contains("Never two questions at once"));
    assert!(GRILL.contains("never only into the chat"));
}

#[test]
fn the_kickoff_recipe_files_parts_and_cites_each_task_card_in_the_whitepaper() {
    assert!(KICKOFF.contains("`parts`"));
    assert!(KICKOFF.contains("`![Its title](tisty:task/<id>)`"));
    assert!(KICKOFF.contains("`mermaid`"));
    assert!(KICKOFF.contains("`source`"));
    assert!(KICKOFF.contains("`doc_annotate`"));
}

#[test]
fn the_daily_recipe_never_reads_transcripts_and_writes_in_the_diary_only_when_asked() {
    assert!(DAILY.contains("Never read other agents' transcripts"));
    assert!(DAILY.contains("nothing is written unless they ask"));
    assert!(DAILY.contains("Only when they ask, keep it in the diary"));
    assert!(DAILY.contains("`since`"));
    assert!(DAILY.contains("`workspace_catch_up`"));
}

#[test]
fn the_compact_recipe_asks_the_person_diagnoses_first_and_deletes_nothing() {
    assert!(COMPACT.contains("`person_asked: true`"));
    assert!(COMPACT.contains("«Compacting»"));
    assert!(COMPACT.contains("`topic: \"tidying\"`"));
    assert!(COMPACT.contains("Nothing is deleted"));
    assert!(COMPACT.contains("`mode: \"compact\"`"));
    assert!(COMPACT.contains("Wait for their word"));
}

#[test]
fn every_shipped_skill_calls_a_topic_that_names_a_recipe() {
    let skills = tisty_core::agents::shipped();
    assert_eq!(skills.len(), 6);
    let mut called = Vec::new();
    for one in &skills {
        let text = String::from_utf8(tisty_core::agents::rendered(&one.body).unwrap()).unwrap();
        let topic = text
            .split("topic: \"")
            .nth(1)
            .and_then(|rest| rest.split('"').next())
            .unwrap_or_else(|| panic!("{} names no topic", one.skill));
        assert!(named(topic).is_some(), "{}: {topic}", one.skill);
        called.push(topic.to_string());
    }
    called.sort();
    assert_eq!(
        called,
        ["compact", "daily", "grill", "handoff", "idea", "kickoff"]
    );
}
