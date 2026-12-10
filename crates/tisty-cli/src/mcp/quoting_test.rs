use serde_json::json;

use super::*;

#[test]
fn a_long_text_quoted_back_is_cut_however_it_was_quoted() {
    let long = format!("  Ab\"c{}  ", "x".repeat(5_000));
    let params = json!({ "name": "t", "arguments": { "ref": long } });

    for why in [
        format!("{long:?} is not a step."),
        format!("{:?} is not a step.", long.trim()),
        format!("no step reads {}.", long.trim().to_lowercase()),
    ] {
        let cut = clipped(why, &params);
        assert!(cut.chars().count() < QUOTED_UP_TO + 40, "{cut}");
        assert!(cut.contains('…'), "{cut}");
    }
}

#[test]
fn a_short_text_and_the_rest_of_the_refusal_stay_as_they_are() {
    let params = json!({ "arguments": { "ref": "s-abc123", "body": "y".repeat(300) } });
    let why = "\"s-abc123\" is not a step of this task.".to_string();
    assert_eq!(clipped(why.clone(), &params), why);
}
