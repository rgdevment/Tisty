use super::*;
use crate::viewing::Paper;
use tisty_markdown::diagrams::Place;

fn fenced(plugin: &str) -> Shown {
    Shown::Block(viewing::Fenced {
        paper: Paper {
            id: "01D".into(),
            file: "a.md".into(),
            title: "A".into(),
            place: String::new(),
        },
        place: Place { at: 0, nth: 0 },
        was: "a=1".into(),
        language: "charts".into(),
        plugin: plugin.into(),
    })
}

fn show(views: &Views, label: &str, shown: Shown) {
    views.shown.lock().unwrap().insert(label.into(), shown);
}

#[test]
fn a_block_window_that_holds_words_names_its_plugin() {
    let views = Views::default();
    show(&views, "block-1", fenced("charts-one"));
    assert_eq!(unsaved_by(&views, "block-1"), None);

    viewing::mark_unsaved(&views, "block-1", true);
    assert_eq!(unsaved_by(&views, "block-1").as_deref(), Some("charts-one"));

    viewing::mark_unsaved(&views, "block-1", false);
    assert_eq!(unsaved_by(&views, "block-1"), None);
}

#[test]
fn a_window_that_is_not_a_blocks_is_never_asked_about() {
    let views = Views::default();
    show(&views, "file-1", Shown::File("a.md".into()));
    viewing::mark_unsaved(&views, "file-1", true);
    viewing::mark_unsaved(&views, "unknown", true);

    assert_eq!(unsaved_by(&views, "file-1"), None);
    assert_eq!(unsaved_by(&views, "unknown"), None);
}

#[test]
fn a_window_let_go_forgets_both_the_block_and_what_it_held() {
    let views = Views::default();
    show(&views, "block-1", fenced("charts-one"));
    show(&views, "block-2", fenced("charts-two"));
    viewing::mark_unsaved(&views, "block-1", true);
    viewing::mark_unsaved(&views, "block-2", true);

    let_go(&views, "block-1");

    assert!(viewing::shown_in(&views, "block-1").is_err());
    assert!(!viewing::is_unsaved(&views, "block-1"));
    assert_eq!(unsaved_by(&views, "block-2").as_deref(), Some("charts-two"));
}

#[test]
fn what_a_plugin_says_after_its_window_was_let_go_reaches_nothing() {
    let views = Views::default();
    show(&views, "block-1", fenced("charts-one"));
    viewing::mark_unsaved(&views, "block-1", true);
    let_go(&views, "block-1");

    viewing::mark_unsaved(&views, "block-1", true);

    assert_eq!(unsaved_by(&views, "block-1"), None);
    assert!(viewing::shown_in(&views, "block-1").is_err());
}

#[test]
fn a_window_is_asked_one_question_at_a_time_and_each_window_apart() {
    let views = Views::default();
    assert!(asking(&views, "block-1", Leaving::Window));
    assert!(!asking(&views, "block-1", Leaving::Window));
    assert!(asking(&views, "block-2", Leaving::Window));

    assert_eq!(asked(&views, "block-1"), Some(Leaving::Window));
    assert_eq!(asked(&views, "block-1"), None);
    assert!(asking(&views, "block-1", Leaving::Window));
}

#[test]
fn quitting_while_a_window_asks_leaves_tisty_with_the_same_yes() {
    let views = Views::default();
    assert!(asking(&views, "block-1", Leaving::Window));
    assert!(!asking(&views, "block-1", Leaving::Tisty));
    assert_eq!(asked(&views, "block-1"), Some(Leaving::Tisty));
}

#[test]
fn closing_a_window_that_already_asks_to_quit_still_quits() {
    let views = Views::default();
    assert!(asking(&views, "block-1", Leaving::Tisty));
    assert!(!asking(&views, "block-1", Leaving::Window));
    assert_eq!(asked(&views, "block-1"), Some(Leaving::Tisty));
}

#[test]
fn first_unsaved_names_a_window_that_holds_words_and_none_once_they_are_let_go() {
    let views = Views::default();
    assert_eq!(viewing::first_unsaved(&views), None);
    show(&views, "block-1", fenced("charts-one"));
    viewing::mark_unsaved(&views, "block-1", true);
    assert_eq!(viewing::first_unsaved(&views).as_deref(), Some("block-1"));

    let_go(&views, "block-1");

    assert_eq!(viewing::first_unsaved(&views), None);
}

#[test]
fn every_question_has_its_words_in_every_language_with_the_plugin_named() {
    for lang in ["en", "es", "fr"] {
        for leaving in [Leaving::Window, Leaving::Tisty] {
            let (question, yes) = leaving.words();
            let asked = native::with(lang, question, &[("name", "Charts")]);
            assert!(asked.contains("Charts"), "{lang} {question}: {asked}");
            assert!(!asked.contains("{{"), "{lang} {question}: {asked}");
            assert!(!native::text(lang, yes).is_empty(), "{lang} {yes}");
        }
        assert!(
            !native::text(lang, "pluginUnsavedStay").is_empty(),
            "{lang}"
        );
    }
}
