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
        knew: "".into(),
        language: "charts".into(),
        plugin: plugin.into(),
    })
}

fn unsaved_by(views: &Views, label: &str) -> Option<String> {
    drawn_by(views, label).filter(|_| viewing::is_unsaved(views, label))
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
        for (leaving, silent) in [
            (Leaving::Window, false),
            (Leaving::Window, true),
            (Leaving::Tisty, false),
            (Leaving::Tisty, true),
        ] {
            let (question, yes) = leaving.words(silent);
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

#[test]
fn enter_stays_since_it_presses_the_first_button() {
    let MessageButtons::OkCancelCustom(first, second) = choices("Stay", "Leave") else {
        panic!("the question has two buttons");
    };

    assert_eq!((first.as_str(), second.as_str()), ("Stay", "Leave"));
}

#[test]
fn only_the_button_that_leaves_leaves_and_escape_or_closing_the_question_stays() {
    let pressed = |words: &str| MessageDialogResult::Custom(words.to_owned());

    assert!(leaves(&pressed("Leave"), "Leave"));
    for stays in [
        pressed("Stay"),
        MessageDialogResult::Cancel,
        MessageDialogResult::No,
        MessageDialogResult::Ok,
        MessageDialogResult::Yes,
    ] {
        assert!(!leaves(&stays, "Leave"), "{stays:?}");
    }
}

#[test]
fn staying_and_leaving_never_say_the_same_in_any_language() {
    for lang in ["en", "es", "fr"] {
        let stay = native::text(lang, "pluginUnsavedStay");
        for yes in ["pluginUnsavedCloseYes", "pluginUnsavedQuitYes"] {
            assert_ne!(stay, native::text(lang, yes), "{lang} {yes}");
        }
    }
}

#[test]
fn one_round_is_awaited_at_a_time_and_each_window_apart() {
    let views = Views::default();
    let first = awaits(&views, "block-1", Leaving::Window);
    let other = awaits(&views, "block-2", Leaving::Window);

    assert!(first.is_some());
    assert!(other.is_some());
    assert_ne!(first, other);
    assert_eq!(awaits(&views, "block-1", Leaving::Window), None);
}

#[test]
fn a_round_ends_once_and_says_how_its_window_was_leaving() {
    let views = Views::default();
    let round = awaits(&views, "block-1", Leaving::Window).unwrap();

    assert_eq!(ended(&views, "block-2", round), None);
    assert_eq!(ended(&views, "block-1", round), Some(Leaving::Window));
    assert_eq!(ended(&views, "block-1", round), None);
}

#[test]
fn an_old_round_does_not_end_the_new_one() {
    let views = Views::default();
    let old = awaits(&views, "block-1", Leaving::Window).unwrap();
    assert!(ended(&views, "block-1", old).is_some());
    let new = awaits(&views, "block-1", Leaving::Window).unwrap();

    assert_ne!(old, new);
    assert_eq!(ended(&views, "block-1", old), None);
    assert_eq!(ended(&views, "block-1", new), Some(Leaving::Window));
}

#[test]
fn quitting_tisty_wins_over_closing_the_window_while_a_round_is_awaited() {
    let views = Views::default();
    let closing = awaits(&views, "block-1", Leaving::Window).unwrap();
    assert_eq!(awaits(&views, "block-1", Leaving::Tisty), None);
    let quitting = awaits(&views, "block-2", Leaving::Tisty).unwrap();
    assert_eq!(awaits(&views, "block-2", Leaving::Window), None);

    assert_eq!(ended(&views, "block-1", closing), Some(Leaving::Tisty));
    assert_eq!(ended(&views, "block-2", quitting), Some(Leaving::Tisty));
}

#[test]
fn only_the_window_whose_round_just_ended_was_told_just_now() {
    let views = Views::default();
    let round = awaits(&views, "block-1", Leaving::Window).unwrap();
    assert!(!told_just_now(&views, "block-1"));

    ended(&views, "block-1", round);

    assert!(told_just_now(&views, "block-1"));
    assert!(!told_just_now(&views, "block-2"));
}

#[test]
fn what_was_told_a_while_ago_is_asked_for_again() {
    let views = Views::default();
    let before = Instant::now()
        .checked_sub(ANSWERS_WITHIN + Duration::from_millis(1))
        .unwrap();
    views
        .last_words
        .lock()
        .unwrap()
        .insert("block-1".into(), LastWords::Told(before));

    assert!(!told_just_now(&views, "block-1"));
    assert!(awaits(&views, "block-1", Leaving::Window).is_some());
}

#[test]
fn a_window_is_asked_only_while_its_question_is_open() {
    let views = Views::default();
    assert!(!is_asked(&views, "block-1"));

    asking(&views, "block-1", Leaving::Window);
    assert!(is_asked(&views, "block-1"));
    assert!(!is_asked(&views, "block-2"));

    asked(&views, "block-1");
    assert!(!is_asked(&views, "block-1"));
}

#[test]
fn a_forgotten_window_keeps_no_question_no_round_and_nothing_told() {
    let views = Views::default();
    asking(&views, "block-1", Leaving::Window);
    let round = awaits(&views, "block-1", Leaving::Window).unwrap();
    let told = awaits(&views, "block-2", Leaving::Window).unwrap();
    ended(&views, "block-2", told);
    let kept = awaits(&views, "block-3", Leaving::Window).unwrap();

    forgotten(&views, "block-1");
    forgotten(&views, "block-2");

    assert!(!is_asked(&views, "block-1"));
    assert_eq!(ended(&views, "block-1", round), None);
    assert!(!told_just_now(&views, "block-2"));
    assert_eq!(ended(&views, "block-3", kept), Some(Leaving::Window));
}

#[test]
fn only_a_window_whose_page_listens_is_waited_for_and_saying_it_again_ends_no_round() {
    let views = Views::default();
    assert!(!may_answer(&views, "block-1"));

    answers(&views, "block-1");
    assert!(may_answer(&views, "block-1"));
    assert!(!may_answer(&views, "block-2"));
    assert!(!told_just_now(&views, "block-1"));

    let round = awaits(&views, "block-1", Leaving::Window).unwrap();
    answers(&views, "block-1");
    assert_eq!(ended(&views, "block-1", round), Some(Leaving::Window));

    forgotten(&views, "block-1");
    assert!(!may_answer(&views, "block-1"));
}
