use super::*;

#[test]
fn lang_takes_the_language_part() {
    assert_eq!(lang(Some("es-CL")), "es");
    assert_eq!(lang(Some("en_US.UTF-8")), "en");
}

#[test]
fn lang_falls_back_to_english() {
    assert_eq!(lang(Some("fr")), "en");
}

#[test]
fn tables_have_the_same_keys() {
    for (key, _) in EN {
        assert!(ES.iter().any(|(k, _)| k == key), "missing in ES: {key}");
    }
    for (key, _) in ES {
        assert!(EN.iter().any(|(k, _)| k == key), "missing in EN: {key}");
    }
}

#[test]
fn text_falls_back_and_keeps_placeholders() {
    assert_eq!(text("fr", "quit"), "Quit Tisty");
    assert!(text("es", "missed").contains("{n}"));
}
