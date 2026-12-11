use super::*;
use tisty_core::standing::DUE_SOON_DAYS;

#[test]
fn the_rules_say_the_same_threshold_the_core_uses() {
    let days = DUE_SOON_DAYS;

    assert!(
        TAUGHT.contains(&format!("more than {days} days before")),
        "underway"
    );
    assert!(
        TAUGHT.contains(&format!("({days} days or less")),
        "due soon"
    );
}

#[test]
fn each_tool_says_the_hints_its_effect_gives() {
    let all = tools();
    let all = all.as_array().expect("the tools come back as a list");
    assert_eq!(
        all.len(),
        EFFECTS.len(),
        "EFFECTS and the tools differ in count"
    );
    for (name, effect) in EFFECTS {
        let one = all
            .iter()
            .find(|one| one["name"] == name)
            .unwrap_or_else(|| panic!("{name} is in EFFECTS but not listed"));
        assert_eq!(
            one["annotations"],
            effect.annotations(),
            "{name}'s hints in tool_list.rs differ from its effect in EFFECTS"
        );
    }
}

#[test]
fn the_old_names_of_resume_and_help_are_tools_that_only_read() {
    for old in ["workspace_catch_up", "workspace_guide"] {
        assert!(is_tool(old), "{old}");
        assert!(!writes(old), "{old}");
    }
    assert_eq!(known("workspace_catch_up"), Some("workspace_resume"));
    assert_eq!(known("workspace_guide"), Some("workspace_help"));
}
