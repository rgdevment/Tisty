use super::spellable;

#[test]
fn only_one_word_of_reasonable_length_is_spelled() {
    assert_eq!(spellable("  prueva ").as_deref(), Some("prueva"));
    assert_eq!(spellable(""), None);
    assert_eq!(spellable("dos palabras"), None);
    assert_eq!(spellable(&"a".repeat(65)), None);
}
