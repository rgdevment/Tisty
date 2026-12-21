use super::*;

#[test]
fn lang_takes_the_language_part() {
    assert_eq!(lang(Some("es-CL")), "es");
    assert_eq!(lang(Some("en_US.UTF-8")), "en");
}

#[test]
fn lang_falls_back_to_english() {
    assert_eq!(lang(Some("xx")), "en");
}

#[test]
fn every_language_says_every_key_english_does() {
    let english = said_in("en").expect("English is built in");
    for (code, _, said) in LOCALES {
        for (key, _, _) in english {
            assert!(said.iter().any(|(one, _, _)| one == key), "{code}: {key}");
        }
    }
}

#[test]
fn text_falls_back_and_fills_variables() {
    assert_eq!(text("xx", "quit"), "Quit Tisty");
    assert_eq!(
        with("es", "missed", &[("n", "3")]),
        "3 recordatorios mientras no estabas"
    );
}

#[test]
fn the_question_about_unsaved_words_is_said_in_every_language_with_the_name_filled() {
    for lang in ["en", "es", "fr"] {
        for key in ["pluginUnsavedClose", "pluginUnsavedQuit"] {
            let asked = with(lang, key, &[("name", "Charts")]);
            assert!(asked.contains("Charts"), "{lang} {key}: {asked}");
            assert!(!asked.contains("{{"), "{lang} {key}: {asked}");
        }
        for key in [
            "pluginUnsavedCloseYes",
            "pluginUnsavedQuitYes",
            "pluginUnsavedStay",
        ] {
            assert!(!text(lang, key).is_empty(), "{lang} {key}");
        }
    }
}
