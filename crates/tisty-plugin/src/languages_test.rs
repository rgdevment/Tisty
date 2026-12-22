use super::*;

#[test]
fn a_language_is_known_by_its_name_and_by_its_other_words() {
    for word in [
        "json",
        "python",
        "javascript",
        "yml",
        "toml",
        "shell",
        "c++",
    ] {
        assert!(coloured(word), "{word}");
    }
}

#[test]
fn what_tisty_does_not_colour_stays_free() {
    for word in ["", "kanban-board", "csv", "mermaid", "JSON"] {
        assert!(!coloured(word), "{word}");
    }
}

#[test]
fn the_list_of_the_window_is_read_whole_and_names_each_word_once() {
    let all: Vec<Language> = serde_json::from_str(LIST).unwrap();
    let words: usize = all.iter().map(|one| 1 + one.also.len()).sum();
    assert!(all.len() > 30, "{}", all.len());
    assert_eq!(TISTYS.len(), words);
}
