use serde_json::{Value, json};

use crate::Refusal;
use crate::manifest::{Manifest, read};

fn saying(field: &str, said: Value) -> Result<Manifest, Refusal> {
    let mut whole = json!({
        "id": "kanban-board", "name": "Kanban", "version": "1.0.0", "api": "1.0.0", "description": "A board.",
        "author": { "name": "Ana", "url": "https://example.com" }, "repository": "https://example.com/kanban",
        "license": "MIT", "tisty": ">=1.0.0", "platforms": ["windows"], "permissions": [], "contributes": {},
    });
    whole[field] = said;
    read(whole.to_string().as_bytes())
}

#[test]
fn a_category_no_tisty_knows_yet_is_passed_over_and_the_plugin_still_opens() {
    let read = saying("categories", json!(["gardening", "planning"])).unwrap();
    assert_eq!(read.categories, ["planning"]);

    let read = saying("categories", json!(["gardening"])).unwrap();
    assert!(read.categories.is_empty());
}

#[test]
fn a_plugin_may_say_none_of_the_three() {
    let read = saying("awake", json!(false)).unwrap();
    assert!(read.categories.is_empty() && read.keywords.is_empty() && read.about.is_none());
}

#[test]
fn categories_are_two_at_most_and_told_apart() {
    assert!(saying("categories", json!(["agents", "developers"])).is_ok());
    for wrong in [
        json!(["agents", "developers", "writing"]),
        json!(["agents", "agents"]),
        json!(["Agents"]),
        json!([""]),
        json!(["a".repeat(31)]),
    ] {
        assert_eq!(
            saying("categories", wrong.clone()),
            Err(Refusal::BadField("categories")),
            "{wrong}"
        );
    }
}

#[test]
fn keywords_are_eight_at_most_and_told_apart_whatever_their_case() {
    let read = saying("keywords", json!(["mermaid", "flow chart", "gráfico"])).unwrap();
    assert_eq!(read.keywords, ["mermaid", "flow chart", "gráfico"]);

    let nine: Vec<String> = (0..9).map(|one| format!("word {one}")).collect();
    for wrong in [
        json!(nine),
        json!(["UML", "uml"]),
        json!(["Árbol", "árbol"]),
        json!([" uml"]),
        json!(["a\nb"]),
        json!(["a\u{202e}b"]),
        json!(["a".repeat(31)]),
    ] {
        assert_eq!(
            saying("keywords", wrong.clone()),
            Err(Refusal::BadField("keywords")),
            "{wrong}"
        );
    }
}

#[test]
fn what_it_is_about_breaks_its_lines_and_hides_nothing() {
    let read = saying("about", json!("First.\n\n<b>Second</b>.")).unwrap();
    assert_eq!(read.about.as_deref(), Some("First.\n\n<b>Second</b>."));
    assert!(saying("about", json!("ñ".repeat(1000))).is_ok());

    for wrong in [
        json!(""),
        json!("\n"),
        json!("First.\n"),
        json!("a\r\nb"),
        json!("a\tb"),
        json!("a\u{2028}b"),
        json!("a\u{202e}b"),
        json!("a".repeat(1001)),
    ] {
        assert_eq!(
            saying("about", wrong.clone()),
            Err(Refusal::BadField("about")),
            "{wrong}"
        );
    }
}
