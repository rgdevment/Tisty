use super::*;

const CHART: Seek = Seek::Fence("probe:chart");

fn chart(words: &str) -> String {
    format!("```probe:chart\n{words}\n```\n")
}

fn known(knew: &str, nth: usize, text: &str) -> Option<(usize, String)> {
    let one = &diagrams::sought_in(knew, CHART)[nth];
    let place = Place {
        at: one.at.start,
        nth,
    };
    let (found, says) = known_again(knew, place, text, CHART, &one.source)?;
    assert!(text[found.at..].starts_with("```probe:chart"), "{text:?}");
    Some((found.nth, says))
}

fn two(first: &str, second: &str) -> String {
    format!(
        "# Plan\n\n{}\nprose\n\n{}\nthe end\n",
        chart(first),
        chart(second)
    )
}

#[test]
fn a_block_edited_in_place_is_known_with_what_it_says_now() {
    let was = two("a", "b");

    assert_eq!(
        known(&was, 0, &two("a2", "b")),
        Some((0, "a2\n".to_owned()))
    );
    assert_eq!(
        known(&was, 1, &two("a", "b2")),
        Some((1, "b2\n".to_owned()))
    );
}

#[test]
fn a_block_edited_while_the_text_around_it_grew_is_still_known() {
    let was = format!("# T\n\n{}\nthe end\n", chart("a"));

    for text in [
        format!("more\n\n# T\n\n{}\nnew words\n", chart("a2")),
        format!("other\n\n{}\nthe end\n", chart("a2")),
    ] {
        assert_eq!(
            known(&was, 0, &text),
            Some((0, "a2\n".to_owned())),
            "{text:?}"
        );
    }
}

#[test]
fn the_block_after_one_taken_out_is_never_taken_for_it_though_it_starts_where_it_stood() {
    let was = format!("# T\n\n{}{}\nthe end\n", chart("a"), chart("b"));
    let text = format!("# T\n\n{}\nthe end\n", chart("b"));

    assert_eq!(
        diagrams::sought_in(&was, CHART)[0].at.start,
        diagrams::sought_in(&text, CHART)[0].at.start
    );
    assert_eq!(known(&was, 0, &text), None);
}

#[test]
fn the_block_after_one_taken_out_is_not_taken_for_it_when_it_was_edited_too() {
    let text = format!("# T\n\n{}\nthe end\n", chart("b2"));
    let was = format!("# T\n\n{}{}\nthe end\n", chart("a"), chart("b"));

    assert_eq!(known(&was, 0, &text), None);
}

#[test]
fn the_block_before_one_taken_out_is_not_taken_for_it_either() {
    let was = two("a", "b");
    let text = format!("# Plan\n\n{}\nprose\n\nthe end\n", chart("a"));

    assert_eq!(known(&was, 1, &text), None);
}

#[test]
fn a_block_taken_out_from_between_two_that_say_the_same_is_gone() {
    let all = format!("{}\n{}\n{}", chart("a"), chart("b"), chart("b"));
    let text = format!("{}\n{}", chart("b"), chart("b"));

    assert_eq!(known(&all, 0, &text), None);
}

#[test]
fn a_block_written_elsewhere_after_this_one_was_taken_out_is_another() {
    let was = format!("# One\n\n{}\nafter one\n\n# Two\n\nend\n", chart("a"));
    let text = format!("# One\n\nafter one\n\n# Two\n\n{}\nend\n", chart("new"));

    assert_eq!(known(&was, 0, &text), None);
}

#[test]
fn a_block_edited_with_another_written_beside_it_is_not_guessed() {
    let was = format!("# T\n\n{}\nthe end\n", chart("a"));
    let text = format!("# T\n\n{}{}\nthe end\n", chart("new"), chart("a2"));

    assert_eq!(known(&was, 0, &text), None);
}

#[test]
fn a_block_that_still_says_the_known_words_somewhere_is_not_looked_for() {
    let was = two("a", "b");

    assert_eq!(known(&was, 0, &two("new", "a")), None);
}

#[test]
fn a_document_with_no_block_left_has_none_to_know() {
    assert_eq!(known(&two("a", "b"), 0, "# Plan\n"), None);
}

#[test]
fn the_blocks_of_another_language_do_not_count() {
    let plot = "```probe:plot\na\n```\n";
    let was = format!("# T\n\n{}\n{plot}", chart("a"));
    let text = format!("# T\n\n{}\n{plot}", chart("a2"));

    assert_eq!(known(&was, 0, &text), Some((0, "a2\n".to_owned())));
}

#[test]
fn a_document_with_carriage_returns_is_read_the_same() {
    let was = two("a", "b").replace('\n', "\r\n");
    let text = two("a2", "b").replace('\n', "\r\n");

    assert_eq!(known(&was, 0, &text), Some((0, "a2\n".to_owned())));
}

#[test]
fn a_block_the_window_already_knew_changed_is_known_again_over_its_older_words() {
    let now = two("a2", "b");
    let place = Place {
        at: now.find("```").unwrap(),
        nth: 0,
    };

    assert_eq!(
        known_again(&now, place, &now, CHART, "a\n"),
        Some((place, "a2\n".to_owned()))
    );
    assert_eq!(known_again(&now, place, &two("b", "c"), CHART, "a\n"), None);
}

fn doubtful(knew: &str, nth: usize, text: &str) -> bool {
    let at = diagrams::sought_in(knew, CHART)[nth].at.start;
    is_doubtful(knew, Place { at, nth }, text, CHART, "a\n")
}

#[test]
fn one_of_two_that_said_the_same_and_is_gone_leaves_the_other_in_doubt() {
    let apart = two("a", "a");
    let beside = format!("# T\n\n{}{}\nthe end\n", chart("a"), chart("a"));

    assert!(doubtful(
        &apart,
        0,
        &format!("# Plan\n\nprose\n\n{}\nthe end\n", chart("a"))
    ));
    assert!(doubtful(
        &beside,
        0,
        &format!("# T\n\n{}\nthe end\n", chart("a"))
    ));
}

#[test]
fn a_copy_that_was_only_edited_leaves_the_other_in_no_doubt() {
    let was = two("a", "a");

    assert!(!doubtful(&was, 0, &two("a", "a2")));
    assert!(!doubtful(&was, 1, &two("a2", "a")));
    assert!(!doubtful(&was, 0, &was));
}

#[test]
fn a_block_that_was_the_only_one_to_say_its_words_is_in_no_doubt() {
    assert!(!doubtful(&two("a", "b"), 0, &two("c", "b")));
}
