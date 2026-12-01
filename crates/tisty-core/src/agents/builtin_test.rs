use super::*;
use crate::agents::rendered;

const SIX: [&str; 6] = [
    "tisty-consolidate",
    "tisty-daily",
    "tisty-handoff",
    "tisty-idea",
    "tisty-plan",
    "tisty-task",
];

#[test]
fn the_release_ships_the_six_files_of_the_six_skills_in_order() {
    let names: Vec<String> = shipped().into_iter().map(|one| one.name).collect();
    let expected: Vec<String> = SIX.iter().map(|one| format!("{one}/SKILL.md")).collect();
    assert_eq!(names, expected);
}

#[test]
fn every_shipped_file_sits_in_the_folder_of_its_skill() {
    for one in shipped() {
        assert_eq!(one.name, format!("{}/SKILL.md", one.skill));
        assert_eq!(one.skill, skill_of(&one.name));
    }
}

#[test]
fn the_shipped_skills_are_the_six_names() {
    let expected: BTreeSet<String> = SIX.iter().map(|one| one.to_string()).collect();
    assert_eq!(shipped_skills(), expected);
    assert!(!shipped_skills().contains("tisty"));
    assert!(!shipped_skills().contains("tisty-catch-up"));
}

#[test]
fn each_embedded_text_opens_with_its_own_name_and_a_description() {
    for (name, text) in SHIPPED {
        let folder = skill_of(name);
        assert!(!text.contains('\r'), "{name}");
        assert!(
            text.starts_with(&format!("---\nname: {folder}\n")),
            "{name}"
        );
        assert!(text.contains("\ndescription:"), "{name}");
    }
}

#[test]
fn every_shipped_file_renders_back_to_the_embedded_bytes() {
    let found = shipped();
    assert_eq!(found.len(), SHIPPED.len());
    for (one, (name, text)) in found.iter().zip(SHIPPED) {
        assert_eq!(one.name, name);
        assert_eq!(rendered(&one.body).expect("it renders"), text.as_bytes());
        assert!(builtin(&one.file()));
    }
}

#[test]
fn only_the_consolidating_skill_is_kept_from_the_model() {
    for (name, text) in SHIPPED {
        let marked = text.contains("disable-model-invocation: true");
        assert_eq!(marked, skill_of(name) == "tisty-consolidate", "{name}");
    }
}

#[test]
fn no_key_of_tistys_own_skills_can_name_a_document() {
    for one in shipped() {
        let file = format!("{BUILTIN}{}", one.name);
        assert!(!crate::docs::well_formed(&file), "{file}");
        assert!(builtin(&file));
    }
    assert!(!crate::docs::well_formed("tisty:skill/x-1"));
    assert!(!builtin("dev_here-0001"));
}
