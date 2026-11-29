use super::{CATCH_UP, HANDOFF, TIDY, named};

#[test]
fn each_topic_names_its_recipe() {
    assert_eq!(named("catch-up"), Some(CATCH_UP));
    assert_eq!(named("handoff"), Some(HANDOFF));
    assert_eq!(named("tidy"), Some(TIDY));
}

#[test]
fn any_other_topic_names_none() {
    for topic in [
        "", "all", "tasks", "tidying", "Tidy", "catch_up", "hand-off",
    ] {
        assert_eq!(named(topic), None, "{topic}");
    }
}

#[test]
fn each_recipe_opens_with_its_own_heading() {
    assert!(CATCH_UP.starts_with("## Catch up"));
    assert!(HANDOFF.starts_with("## Hand off"));
    assert!(TIDY.starts_with("## Tidy"));
}
