use std::path::PathBuf;

use jiff::{ZonedDateTime, civil::Time};
use serde_json::Value;

fn texts(value: &Value, at: &str, out: &mut Vec<(String, String)>) {
    match value {
        Value::Object(map) => map
            .iter()
            .for_each(|(key, inner)| texts(inner, &format!("{at}.{key}"), out)),
        Value::String(text) => out.push((at.to_string(), text.clone())),
        _ => panic!("{at} must be text in quotes"),
    }
}

fn vocabularies() -> Vec<(String, Vec<(String, String)>)> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../locales");
    let mut found: Vec<(String, Vec<(String, String)>)> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.join("shell/nl.json").is_file())
        .map(|path| {
            let code = path.file_name().unwrap().to_string_lossy().into_owned();
            let raw = std::fs::read_to_string(path.join("shell/nl.json")).unwrap();
            let mut out = Vec::new();
            texts(&serde_json::from_str(&raw).unwrap(), "nl", &mut out);
            (code, out)
        })
        .collect();
    found.sort();
    found
}

fn now() -> ZonedDateTime {
    "2026-08-05T09:00:00[America/Santiago]".parse().unwrap()
}

#[test]
fn english_and_spanish_carry_a_vocabulary() {
    let codes: Vec<String> = vocabularies().into_iter().map(|(code, _)| code).collect();
    assert!(
        codes.contains(&"en".to_string()),
        "locales/en/shell/nl.json is missing"
    );
    assert!(
        codes.contains(&"es".to_string()),
        "locales/es/shell/nl.json is missing"
    );
}

const PHRASES: [&str; 6] = [
    "every",
    "this_week",
    "next_week",
    "next_month",
    "weekend",
    "end_of_month",
];

#[test]
fn every_entry_is_lowercase_and_only_phrase_fields_hold_several_words() {
    for (code, fields) in vocabularies() {
        for (key, text) in fields {
            let phrase = PHRASES.iter().any(|name| key == format!("nl.{name}"));
            let at = format!("locales/{code}/shell/nl.json «{key}»");
            let entries: Vec<&str> = text.split(',').map(str::trim).collect();
            for entry in &entries {
                assert_eq!(
                    *entry,
                    entry.to_lowercase(),
                    "{at}: «{entry}» must be lowercase"
                );
                assert!(
                    !entry.contains("  ") && (phrase || !entry.contains(' ')),
                    "{at}: «{entry}» holds several words in a one-word field"
                );
            }
            assert!(
                text.is_empty() || entries.iter().all(|entry| !entry.is_empty()),
                "{at}: has an empty entry, from a doubled or trailing comma"
            );
        }
    }
}

#[test]
fn every_language_builds_its_vocabulary() {
    for (code, _) in vocabularies() {
        tisty_nl::parse("call tomorrow", &now(), &code);
    }
}

#[test]
fn a_spanish_and_an_english_sentence_still_parse_with_their_pm_time() {
    let spanish = tisty_nl::parse("pagar mañana a las 9pm", &now(), "es");
    let english = tisty_nl::parse("deploy tomorrow at 9pm", &now(), "en");
    for parsed in [spanish, english] {
        let date = parsed.date.expect("the sentence has a date");
        assert!(date.has_time);
        assert_eq!(date.at.time(), Time::constant(21, 0, 0, 0));
    }
}

#[test]
fn region_encoding_and_case_still_resolve_to_spanish_and_unknown_falls_back_to_english() {
    for locale in ["es_CL.UTF-8", "ES"] {
        let parsed = tisty_nl::parse("pagar mañana a las 9pm", &now(), locale);
        let date = parsed.date.expect("the sentence has a date");
        assert_eq!(date.at.time(), Time::constant(21, 0, 0, 0));
    }
    let parsed = tisty_nl::parse("deploy tomorrow at 9pm", &now(), "xx");
    let date = parsed.date.expect("the sentence has a date");
    assert_eq!(date.at.time(), Time::constant(21, 0, 0, 0));
}
