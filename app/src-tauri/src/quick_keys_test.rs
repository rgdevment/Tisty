use super::{Door, shortcuts_offered};

#[test]
fn the_two_doors_never_offer_the_same_keys() {
    let task: Vec<&str> = shortcuts_offered(Some(Door::Task));
    let idea: Vec<&str> = shortcuts_offered(Some(Door::Idea));

    assert!(!task.is_empty() && !idea.is_empty());
    assert!(
        task.iter().all(|one| !idea.contains(one)),
        "{task:?} {idea:?}"
    );
}
