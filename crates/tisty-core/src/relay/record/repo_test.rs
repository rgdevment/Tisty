use super::*;

#[test]
fn the_key_is_sixteen_hex_characters_stable_and_tied_to_the_store() {
    let one = key("store-one", "github.com/a/b").unwrap();
    assert_eq!(one.len(), 16);
    assert!(one.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')));
    assert_eq!(Some(one.clone()), key("store-one", "github.com/a/b"));
    assert_ne!(Some(one.clone()), key("store-two", "github.com/a/b"));
    assert_ne!(Some(one), key("store-one", "github.com/a/c"));
}

#[test]
fn the_key_does_not_contain_the_name_it_hides() {
    let one = key("store-one", "github.com/acme/secret-repo").unwrap();
    assert!(!one.contains("acme") && !one.contains("github"));
}

#[test]
fn a_rule_matches_an_owner_or_one_repo_and_nothing_longer_by_prefix() {
    assert!(matches_rule("github.com/a/b", "github.com/a"));
    assert!(matches_rule("github.com/a/b", "github.com/a/b"));
    assert!(matches_rule("github.com/a/b", " /GitHub.com/A/ "));
    assert!(!matches_rule("github.com/ab/c", "github.com/a"));
    assert!(!matches_rule("github.com/a/bc", "github.com/a/b"));
    assert!(!matches_rule("github.com/a/b", ""));
    assert!(!matches_rule("github.com/a/b", "  "));
}
