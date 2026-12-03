use std::collections::BTreeMap;
use std::sync::{LazyLock, Mutex, PoisonError};

use icu_locale_core::Locale;
use icu_plurals::{PluralCategory, PluralRules};

include!(concat!(env!("OUT_DIR"), "/locales.rs"));

pub const FALLBACK: &str = "en";

fn plurals_of(name: &str) -> Option<PluralRules> {
    let locale = Locale::try_from_str(name).ok()?;
    PluralRules::try_new_cardinal((&locale).into()).ok()
}

struct Said(&'static [(&'static str, &'static str, &'static str)]);

impl Said {
    fn entry(&self, key: &str) -> Option<&'static (&'static str, &'static str, &'static str)> {
        self.0
            .binary_search_by_key(&key, |(one, _, _)| one)
            .ok()
            .map(|at| &self.0[at])
    }

    fn get(&self, key: &str) -> Option<&'static str> {
        self.entry(key).map(|(_, text, _)| *text)
    }
}

fn said_in(name: &str) -> Option<Said> {
    LOCALES
        .iter()
        .find(|(one, _, _)| *one == name)
        .map(|(_, _, said)| Said(said))
}

pub fn languages() -> impl Iterator<Item = &'static str> {
    LOCALES.iter().map(|(code, _, _)| *code)
}

pub fn language_name(code: &str) -> Option<&'static str> {
    LOCALES
        .iter()
        .find(|(one, _, _)| *one == code)
        .map(|(_, name, _)| *name)
}

fn canonical(code: &str) -> String {
    let cut = code.trim().split(['.', '@']).next().unwrap_or_default();
    cut.split(['-', '_'])
        .enumerate()
        .map(|(at, part)| match (at, part.len()) {
            (0, _) => part.to_ascii_lowercase(),
            (_, 4) if part.bytes().all(|one| one.is_ascii_alphabetic()) => {
                let lower = part.to_ascii_lowercase();
                lower[..1].to_ascii_uppercase() + &lower[1..]
            }
            (_, 2) => part.to_ascii_uppercase(),
            _ => part.to_ascii_lowercase(),
        })
        .collect::<Vec<_>>()
        .join("-")
}

pub fn known(code: &str) -> Option<&'static str> {
    let mut at = canonical(code);
    loop {
        if let Some(found) = languages().find(|one| *one == at) {
            return Some(found);
        }
        at.truncate(at.rfind('-')?);
    }
}

pub fn lang_of(code: &str) -> &'static str {
    known(code).unwrap_or(FALLBACK)
}

pub fn t(lang: &str, key: &str) -> &'static str {
    found(lang, key).unwrap_or_else(|| unfound(key))
}

pub fn found(lang: &str, key: &str) -> Option<&'static str> {
    said_in(lang_of(lang))?.get(key)
}

pub fn t_with(lang: &str, key: &str, vars: &[(&str, &str)]) -> String {
    filled(t(lang, key), vars)
}

pub fn t_count(lang: &str, key: &str, count: u64, vars: &[(&str, &str)]) -> String {
    let counted = count.to_string();
    let mut all: Vec<(&str, &str)> = vec![("count", counted.as_str())];
    all.extend_from_slice(vars);
    let text = plural_in(lang_of(lang), key, count).unwrap_or_else(|| unfound(key));
    filled(text, &all)
}

fn plural_in(lang: &str, key: &str, count: u64) -> Option<&'static str> {
    let said = said_in(lang)?;
    let forms: Vec<String> = ["zero", "one", "two", "few", "many", "other"]
        .iter()
        .map(|form| format!("{key}_{form}"))
        .collect();
    let rules = forms
        .iter()
        .find_map(|one| said.entry(one))
        .map_or(lang, |(_, _, rules)| *rules);
    let category =
        plurals_of(rules).map_or(PluralCategory::Other, |rules| rules.category_for(count));
    let zero = (count == 0).then(|| format!("{key}_zero"));
    [
        zero,
        Some(format!("{key}_{}", category_name(category))),
        Some(format!("{key}_other")),
        Some(key.to_string()),
    ]
    .into_iter()
    .flatten()
    .find_map(|one| said.get(&one))
}

fn category_name(category: PluralCategory) -> &'static str {
    match category {
        PluralCategory::Zero => "zero",
        PluralCategory::One => "one",
        PluralCategory::Two => "two",
        PluralCategory::Few => "few",
        PluralCategory::Many => "many",
        PluralCategory::Other => "other",
    }
}

pub fn every(key: &str) -> Vec<&'static str> {
    let mut out: Vec<&'static str> = Vec::new();
    for said in languages().filter_map(said_in) {
        if let Some(text) = said.get(key)
            && !out.contains(&text)
        {
            out.push(text);
        }
    }
    out
}

pub fn lang_saying(key: &str, text: &str) -> Option<&'static str> {
    languages().find(|lang| said_in(lang).and_then(|said| said.get(key)) == Some(text))
}

pub fn heading(lang: &str, key: &str) -> String {
    format!("## {}", t(lang, key))
}

pub fn headings(key: &str) -> &'static [&'static str] {
    static MADE: LazyLock<Mutex<BTreeMap<String, &'static [&'static str]>>> =
        LazyLock::new(Default::default);
    let mut made = MADE.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(found) = made.get(key) {
        return found;
    }
    made.entry(key.to_string()).or_insert_with(|| {
        let all: Vec<&'static str> = every(key)
            .into_iter()
            .map(|one| &*Box::leak(format!("## {one}").into_boxed_str()))
            .collect();
        Box::leak(all.into_boxed_slice())
    })
}

// As i18next does, a key no file has shows as itself; each one is kept once so it can be lent for good.
fn unfound(key: &str) -> &'static str {
    static UNFOUND: LazyLock<Mutex<BTreeMap<String, &'static str>>> =
        LazyLock::new(Default::default);
    let mut unfound = UNFOUND.lock().unwrap_or_else(PoisonError::into_inner);
    unfound
        .entry(key.to_string())
        .or_insert_with(|| Box::leak(key.to_string().into_boxed_str()))
}

pub fn filled(text: &str, vars: &[(&str, &str)]) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(open) = rest.find("{{") {
        let Some(close) = rest[open + 2..].find("}}") else {
            break;
        };
        let end = open + 2 + close + 2;
        let name = rest[open + 2..open + 2 + close]
            .split(',')
            .next()
            .unwrap_or_default()
            .trim()
            .trim_start_matches('-')
            .trim();
        out.push_str(&rest[..open]);
        match vars.iter().find(|(one, _)| *one == name) {
            Some((_, value)) => out.push_str(value),
            None => out.push_str(&rest[open..end]),
        }
        rest = &rest[end..];
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
#[path = "i18n_test.rs"]
mod tests;
