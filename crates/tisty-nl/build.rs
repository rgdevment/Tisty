use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value};

const SINGLE_WORDS: &[&str] = &[
    "today",
    "tomorrow",
    "day_after",
    "spelled_day",
    "plural_endings",
    "next",
    "first",
    "ordinal_endings",
    "noon",
    "am",
    "pm",
    "day_part",
    "pm_part",
    "night_part",
    "part_prep",
    "time_prep",
    "clock_prep",
    "date_prep",
    "deadline_prep",
    "ends_prep",
    "past_prep",
    "in_prep",
    "spans_prep",
    "one",
    "days_unit",
    "weeks_unit",
    "months_unit",
    "years_unit",
    "article",
    "genitive",
    "linker",
    "loose_ends",
    "idioms",
];

const SPACED_PHRASES: &[&str] = &[
    "this_week",
    "next_week",
    "next_month",
    "weekend",
    "end_of_month",
    "every",
];

const WEEKDAYS: &[&str] = &[
    "monday",
    "tuesday",
    "wednesday",
    "thursday",
    "friday",
    "saturday",
    "sunday",
];

const MONTHS: &[&str] = &[
    "january",
    "february",
    "march",
    "april",
    "may",
    "june",
    "july",
    "august",
    "september",
    "october",
    "november",
    "december",
];

const PRIORITIES: &[&str] = &["do", "decide", "delegate", "minor", "unset"];

const CADENCES: &[(&str, &str)] = &[
    ("day", "Day"),
    ("week", "Week"),
    ("month", "Month"),
    ("year", "Year"),
];

struct Reader<'a> {
    file: &'a str,
}

impl Reader<'_> {
    fn fail(&self, field: &str, why: &str) -> ! {
        panic!("locales/{}: «{field}» {why}", self.file)
    }

    fn object<'v>(&self, field: &str, value: Option<&'v Value>) -> &'v Map<String, Value> {
        match value {
            Some(Value::Object(map)) => map,
            Some(_) => self.fail(field, "must be a group in braces { }"),
            None => self.fail(field, "is missing"),
        }
    }

    fn texts(&self, field: &str, value: Option<&Value>) -> Vec<String> {
        let Some(value) = value else {
            self.fail(field, "is missing");
        };
        let Value::Array(items) = value else {
            self.fail(field, "must be a list in brackets [ ]");
        };
        items
            .iter()
            .map(|item| match item {
                Value::String(text) if text.trim().is_empty() => {
                    self.fail(field, "has an empty entry")
                }
                Value::String(text) if *text != text.to_lowercase() => {
                    self.fail(field, &format!("has «{text}»: write it in lowercase"))
                }
                Value::String(text) if *text != text.trim() => {
                    self.fail(field, &format!("has «{text}» with spaces around it"))
                }
                Value::String(text) => text.clone(),
                _ => self.fail(field, "must hold only text in quotes"),
            })
            .collect()
    }

    fn words(&self, field: &str, value: Option<&Value>) -> String {
        let texts = self.texts(field, value);
        if let Some(text) = texts.iter().find(|text| text.contains(char::is_whitespace)) {
            self.fail(field, &format!("has «{text}»: one word per entry here"));
        }
        quoted(&texts)
    }

    fn phrases(&self, field: &str, value: Option<&Value>) -> String {
        let said: Vec<String> = self
            .texts(field, value)
            .iter()
            .map(|text| {
                quoted(
                    &text
                        .split_whitespace()
                        .map(str::to_string)
                        .collect::<Vec<_>>(),
                )
            })
            .collect();
        format!("&[{}]", said.join(", "))
    }

    fn keyed(&self, field: &str, value: Option<&Value>, keys: &[&str]) -> Vec<String> {
        let map = self.object(field, value);
        if let Some(stray) = map.keys().find(|key| !keys.contains(&key.as_str())) {
            self.fail(&format!("{field}.{stray}"), "is not a known field");
        }
        keys.iter()
            .map(|key| self.words(&format!("{field}.{key}"), map.get(*key)))
            .collect()
    }
}

fn quoted(texts: &[String]) -> String {
    let inner: Vec<String> = texts.iter().map(|text| format!("{text:?}")).collect();
    format!("&[{}]", inner.join(", "))
}

fn vocabulary(file: &str, text: &str) -> String {
    let reader = Reader { file };
    let parsed: Value = serde_json::from_str(text)
        .unwrap_or_else(|why| panic!("locales/{file}: not valid JSON: {why}"));
    let root = reader.object("the file", Some(&parsed));
    let known: Vec<&str> = SINGLE_WORDS
        .iter()
        .chain(SPACED_PHRASES)
        .chain(&["weekdays", "months", "priorities", "cadences"])
        .copied()
        .collect();
    if let Some(stray) = root.keys().find(|key| !known.contains(&key.as_str())) {
        reader.fail(stray, "is not a known field");
    }

    let mut out = String::from("Vocabulary {\n");
    for field in SINGLE_WORDS {
        let _ = writeln!(
            out,
            "    {field}: {},",
            reader.words(field, root.get(*field))
        );
    }
    for field in SPACED_PHRASES {
        let _ = writeln!(
            out,
            "    {field}: {},",
            reader.phrases(field, root.get(*field))
        );
    }
    for (field, keys) in [
        ("weekdays", WEEKDAYS),
        ("months", MONTHS),
        ("priorities", PRIORITIES),
    ] {
        let lists = reader.keyed(field, root.get(field), keys);
        let _ = writeln!(out, "    {field}: [{}],", lists.join(", "));
    }
    let keys: Vec<&str> = CADENCES.iter().map(|(key, _)| *key).collect();
    let lists = reader.keyed("cadences", root.get("cadences"), &keys);
    let cadences: Vec<String> = lists
        .iter()
        .zip(CADENCES)
        .map(|(list, (_, unit))| format!("({list}, Unit::{unit})"))
        .collect();
    let _ = writeln!(out, "    cadences: &[{}],", cadences.join(", "));
    out.push('}');
    out
}

fn languages(folder: &Path) -> Vec<(String, PathBuf)> {
    let entries =
        std::fs::read_dir(folder).unwrap_or_else(|why| panic!("{}: {why}", folder.display()));
    let mut found: Vec<(String, PathBuf)> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "json"))
        .map(|path| {
            let code = path
                .file_stem()
                .and_then(|stem| stem.to_str())
                .unwrap_or_default()
                .to_string();
            if !(2..=3).contains(&code.len()) || !code.chars().all(|c| c.is_ascii_lowercase()) {
                panic!(
                    "locales/{code}.json: name the file with the language's two or three \
                     letter code in lowercase, like fr.json"
                );
            }
            (code, path)
        })
        .collect();
    found.sort();
    if !found.iter().any(|(code, _)| code == "en") {
        panic!("locales/en.json is missing: every other language falls back to it");
    }
    found
}

fn main() {
    let manifest = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default());
    let folder = manifest.join("locales");
    println!("cargo::rerun-if-changed={}", folder.display());

    let mut out = String::new();
    let mut table = String::new();
    for (code, path) in languages(&folder) {
        let text = std::fs::read_to_string(&path)
            .unwrap_or_else(|why| panic!("{}: {why}", path.display()));
        let name = code.to_uppercase();
        let built = vocabulary(&format!("{code}.json"), &text);
        let _ = writeln!(out, "pub const {name}: Vocabulary = {built};\n");
        let _ = writeln!(table, "    ({code:?}, &{name}),");
    }
    let _ = writeln!(
        out,
        "static LANGUAGES: &[(&str, &Vocabulary)] = &[\n{table}];"
    );

    let target = PathBuf::from(std::env::var("OUT_DIR").unwrap_or_default()).join("locales.rs");
    std::fs::write(&target, out).unwrap_or_else(|why| panic!("{}: {why}", target.display()));
}
