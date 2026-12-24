use super::*;

fn block(language: &str) -> Block {
    Block {
        language: language.to_owned(),
        title: "Chart".to_owned(),
        entry: "chart.html".to_owned(),
        window: None,
        picture: None,
        starter: None,
    }
}

fn claiming(languages: &[&str]) -> Contributes {
    Contributes {
        blocks: languages.iter().map(|one| block(one)).collect(),
        ..Contributes::default()
    }
}

fn languages(contributes: &Contributes) -> Vec<&str> {
    contributes
        .blocks
        .iter()
        .map(|one| one.language.as_str())
        .collect()
}

#[test]
fn only_mermaid_is_handed_over() {
    assert!(!never_handed(MERMAID));
    for language in [MMD, "widget", "math"] {
        assert!(never_handed(language), "{language}");
    }
}

#[test]
fn a_plugin_claims_the_fence_by_a_block_named_mermaid() {
    assert!(claims(&claiming(&["mermaid"])));
    assert!(claims(&claiming(&["kanban-board", "mermaid"])));
    assert!(!claims(&claiming(&["kanban-board", "kanban-board:chart"])));
    assert!(!claims(&claiming(&[])));
}

#[test]
fn only_a_reviewed_plugin_or_above_may_claim_it() {
    assert!(!may_claim(Provenance::Loose));
    assert!(!may_claim(Provenance::Listed));
    assert!(may_claim(Provenance::Reviewed));
}

#[test]
fn withheld_takes_both_names_of_the_fence_and_leaves_the_rest() {
    let mut all = claiming(&["kanban-board", "mermaid", "mmd", "kanban-board:chart"]);
    withheld(&mut all);
    assert_eq!(languages(&all), ["kanban-board", "kanban-board:chart"]);
}

#[test]
fn spelled_out_adds_mmd_beside_mermaid_with_the_same_block() {
    let mut all = claiming(&["mermaid"]);
    spelled_out(&mut all);
    assert_eq!(languages(&all), ["mermaid", "mmd"]);
    assert_eq!(all.blocks[0].entry, all.blocks[1].entry);
    assert_eq!(all.blocks[0].title, all.blocks[1].title);
}

#[test]
fn spelled_out_leaves_a_plugin_that_does_not_claim_it_as_it_was() {
    let mut all = claiming(&["kanban-board"]);
    spelled_out(&mut all);
    assert_eq!(languages(&all), ["kanban-board"]);
}

#[test]
fn with_nobody_chosen_only_tistys_own_draws() {
    assert_eq!(drawer(&["a"], None, |_| true), None);
    assert_eq!(drawer(&["diagrams"], None, |_| true), Some("diagrams"));
    assert_eq!(drawer(&["a", "diagrams"], None, |_| true), Some("diagrams"));
}

#[test]
fn one_whose_id_starts_as_tisty_s_own_draws_like_the_others_of_its_own() {
    assert_eq!(
        drawer(&["a", "tisty-charts"], None, |_| true),
        Some("tisty-charts")
    );
}

#[test]
fn one_the_person_chose_draws_instead_of_tistys_own() {
    assert_eq!(drawer(&["a", "diagrams"], Some("a"), |_| true), Some("a"));
}

#[test]
fn two_claimants_with_nobody_chosen_draw_nothing() {
    assert_eq!(drawer(&["a", "b"], None, |_| true), None);
}

#[test]
fn nobody_claiming_draws_nothing() {
    assert_eq!(drawer(&[], None, |_| true), None);
    assert_eq!(drawer(&[], Some("a"), |_| false), None);
}

#[test]
fn the_chosen_one_keeps_the_fence_when_a_second_turns_on() {
    assert_eq!(drawer(&["a", "b"], Some("a"), |_| true), Some("a"));
    assert_eq!(drawer(&["b", "a"], Some("a"), |_| true), Some("a"));
}

#[test]
fn the_chosen_one_installed_but_closed_leaves_the_fence_as_code() {
    assert_eq!(drawer(&["b"], Some("a"), |id| id == "a"), None);
}

#[test]
fn a_chosen_one_that_is_gone_hands_the_fence_back_to_tisty() {
    assert_eq!(drawer(&["b"], Some("a"), |_| false), None);
    assert_eq!(
        drawer(&["b", "diagrams"], Some("a"), |_| false),
        Some("diagrams")
    );
    assert_eq!(drawer(&["b", "c"], Some("a"), |_| false), None);
}

#[test]
fn withheld_takes_what_would_write_either_name_of_the_fence() {
    let writes = |language: &str| crate::create::Create {
        id: language.replace(':', "-"),
        title: "New".to_owned(),
        language: language.to_owned(),
        folder: None,
        starts: Vec::new(),
    };
    let mut all = Contributes {
        create: ["mermaid", "kanban-board", "mmd", "kanban-board:chart"]
            .into_iter()
            .map(writes)
            .collect(),
        ..Contributes::default()
    };

    withheld(&mut all);

    let left: Vec<&str> = all.create.iter().map(|one| one.language.as_str()).collect();
    assert_eq!(left, ["kanban-board", "kanban-board:chart"]);
}
