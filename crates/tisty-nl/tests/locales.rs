use std::collections::BTreeSet;
use std::path::PathBuf;

use jiff::{ZonedDateTime, civil::Time};
use serde_json::Value;

fn languages() -> Vec<(String, Value)> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("locales");
    let mut found: Vec<(String, Value)> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "json"))
        .map(|path| {
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            let text = std::fs::read_to_string(&path).unwrap();
            (name, serde_json::from_str(&text).unwrap())
        })
        .collect();
    found.sort_by(|a, b| a.0.cmp(&b.0));
    found
}

fn keys(value: &Value, prefix: &str, out: &mut BTreeSet<String>) {
    if let Value::Object(map) = value {
        for (key, inner) in map {
            let path = if prefix.is_empty() {
                key.clone()
            } else {
                format!("{prefix}.{key}")
            };
            out.insert(path.clone());
            keys(inner, &path, out);
        }
    }
}

fn fields(value: &Value) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    keys(value, "", &mut out);
    out
}

fn now() -> ZonedDateTime {
    "2026-08-05T09:00:00[America/Santiago]".parse().unwrap()
}

#[test]
fn english_and_spanish_files_exist() {
    let names: Vec<String> = languages().into_iter().map(|(name, _)| name).collect();
    assert!(names.contains(&"en.json".to_string()), "en.json is missing");
    assert!(names.contains(&"es.json".to_string()), "es.json is missing");
}

#[test]
fn every_language_file_has_the_fields_of_english() {
    let all = languages();
    let english = all
        .iter()
        .find(|(name, _)| name == "en.json")
        .map(|(_, value)| fields(value))
        .expect("en.json is missing");
    for (name, value) in &all {
        let own = fields(value);
        let missing: Vec<_> = english.difference(&own).collect();
        let extra: Vec<_> = own.difference(&english).collect();
        assert!(missing.is_empty(), "{name} is missing fields: {missing:?}");
        assert!(extra.is_empty(), "{name} has extra fields: {extra:?}");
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
