use super::*;

const CHARTS: &str = "# T\n\n```chart\none\n```\n\n```mermaid\nflowchart LR\n  A --> B\n```\n\n```chart\ntwo\n```\n\n```plot\nthree\n```\n";

fn at_of(text: &str, needle: &str) -> usize {
    text.find(needle).unwrap()
}

#[test]
fn a_plugins_fence_is_sought_by_its_language_and_a_piece_of_tistys_by_its_kind() {
    assert_eq!(sought(Held::Diagram, None), Seek::Held(Held::Diagram));
    assert_eq!(sought(Held::Formula, None), Seek::Held(Held::Formula));
    assert_eq!(sought(Held::Diagram, Some("chart")), Seek::Fence("chart"));
    assert_eq!(sought(Held::Formula, Some("chart")), Seek::Fence("chart"));
}

#[test]
fn a_block_is_read_in_its_place_among_the_fences_of_its_language_alone() {
    let first = at_of(CHARTS, "```chart");
    let second = at_of(&CHARTS[first + 3..], "```chart") + first + 3;

    let one = piece_in_place(CHARTS.into(), Held::Diagram, first, 0, Some("chart".into()));
    let two = piece_in_place(
        CHARTS.into(),
        Held::Diagram,
        second,
        1,
        Some("chart".into()),
    );

    assert_eq!(one.as_deref(), Some("one\n"));
    assert_eq!(two.as_deref(), Some("two\n"));
}

#[test]
fn a_block_is_read_by_its_number_when_the_page_is_a_save_behind() {
    let two = piece_in_place(CHARTS.into(), Held::Diagram, 9_999, 1, Some("chart".into()));

    assert_eq!(two.as_deref(), Some("two\n"));
}

#[test]
fn no_block_is_found_for_a_language_the_document_does_not_hold_or_a_number_past_the_last() {
    for (language, nth) in [("absent", 0), ("chart", 2), ("plot", 1)] {
        assert_eq!(
            piece_in_place(CHARTS.into(), Held::Diagram, 0, nth, Some(language.into())),
            None,
            "{language} {nth}"
        );
    }
}

#[test]
fn a_diagram_without_a_language_is_still_a_mermaid_one_and_never_a_plugins_fence() {
    let at = at_of(CHARTS, "```mermaid");

    let found = piece_in_place(CHARTS.into(), Held::Diagram, at, 0, None);
    let past = piece_in_place(CHARTS.into(), Held::Diagram, 9_999, 1, None);

    assert_eq!(found.as_deref(), Some("flowchart LR\n  A --> B\n"));
    assert_eq!(past, None);
}

#[test]
fn a_formula_and_a_widget_are_read_as_before_with_no_language() {
    let text = "```math\nx^2\n```\n\n```widget\n<p>hi</p>\n```\n";

    assert_eq!(
        piece_in_place(text.into(), Held::Formula, 0, 0, None).as_deref(),
        Some("x^2\n")
    );
    assert_eq!(
        piece_in_place(text.into(), Held::Widget, at_of(text, "```widget"), 0, None).as_deref(),
        Some("<p>hi</p>\n")
    );
}

#[test]
fn a_block_is_put_back_in_its_fence_alone_and_nothing_else_changes() {
    let second = at_of(CHARTS, "```chart\ntwo");

    let body = piece_put_back(
        CHARTS.into(),
        Held::Diagram,
        second,
        1,
        "two\n".into(),
        "two plus\nlines".into(),
        Some("chart".into()),
    )
    .unwrap();

    assert_eq!(
        body,
        CHARTS.replace("```chart\ntwo\n```", "```chart\ntwo plus\nlines\n```")
    );
}

#[test]
fn a_block_is_not_put_back_over_words_it_was_not_opened_on() {
    let first = at_of(CHARTS, "```chart");

    let moved = piece_put_back(
        CHARTS.into(),
        Held::Diagram,
        first,
        0,
        "other\n".into(),
        "x".into(),
        Some("chart".into()),
    );
    let language = piece_put_back(
        CHARTS.into(),
        Held::Diagram,
        first,
        0,
        "one\n".into(),
        "x".into(),
        Some("plot".into()),
    );

    assert_eq!(moved, None);
    assert_eq!(language, None);
}

#[test]
fn a_block_whose_words_are_said_again_is_written_the_same() {
    let first = at_of(CHARTS, "```chart");

    let same = piece_put_back(
        CHARTS.into(),
        Held::Diagram,
        first,
        0,
        "one\n".into(),
        "one".into(),
        Some("chart".into()),
    );

    assert_eq!(same.as_deref(), Some(CHARTS));
}

#[test]
fn a_block_whose_twin_says_the_same_is_never_taken_for_the_other_one() {
    let text = "```chart\nsame\n```\n\n```chart\nsame\n```\n";
    let second = text.rfind("```chart").unwrap();

    let body = piece_put_back(
        text.into(),
        Held::Diagram,
        second,
        1,
        "same\n".into(),
        "changed".into(),
        Some("chart".into()),
    )
    .unwrap();

    assert_eq!(body, "```chart\nsame\n```\n\n```chart\nchanged\n```\n");
}

#[test]
fn a_native_diagram_is_put_back_as_before_with_no_language() {
    let at = at_of(CHARTS, "```mermaid");

    let body = piece_put_back(
        CHARTS.into(),
        Held::Diagram,
        at,
        0,
        "flowchart LR\n  A --> B\n".into(),
        "flowchart LR\n  A --> C".into(),
        None,
    )
    .unwrap();

    assert!(body.contains("```mermaid\nflowchart LR\n  A --> C\n```"));
    assert!(body.contains("```chart\none\n```"));
}
