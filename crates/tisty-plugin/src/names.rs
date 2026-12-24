use std::collections::BTreeSet;
use std::sync::LazyLock;

use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

use crate::RESERVED_IDS;

const TISTY: &str = "tisty";

// What each official is called in every language, and what a person calls the part of Tisty it took the place of.
const OFFICIALS: &[&str] = &[
    "Agents",
    "Agentes",
    "Brain",
    "Brain viewer",
    "Visor del cerebro",
    "Visionneuse du cerveau",
    "Brainsty",
    "Cerebro",
    "Cerveau",
    "Diary",
    "Diario",
    "Journal",
    "Ideas",
    "Idées",
    "Diagrams",
    "Diagramas",
    "Diagrammes",
];

// Words that say who made it, in each language, and those that only join them to the rest. «For Tisty» claims nothing.
const CLAIMS: &[&str] = &[TISTY, "official", "oficial", "officiel", "officielle"];
const JOINS: &[&str] = &[
    "s",
    "by",
    "from",
    "of",
    "the",
    "de",
    "del",
    "el",
    "la",
    "los",
    "las",
    "por",
    "du",
    "des",
    "le",
    "les",
    "d",
    "l",
    "par",
    "app",
    "plugin",
    "complemento",
    "extension",
];

static TAKEN: LazyLock<BTreeSet<String>> = LazyLock::new(|| {
    let all = OFFICIALS.iter().chain(RESERVED_IDS);
    all.map(|one| read_as(one)).collect()
});

// Letters of other alphabets, and digits, that a person reads as one of these.
fn seen_as(c: char) -> char {
    match c {
        'а' | 'α' | 'ɑ' => 'a',
        'в' | 'β' | 'ь' => 'b',
        'с' | 'ϲ' => 'c',
        'ԁ' => 'd',
        'е' | 'ε' => 'e',
        'ɡ' => 'g',
        'н' | 'һ' | 'η' => 'h',
        'і' | 'ӏ' | 'ı' | 'ι' | 'l' | '1' | '|' => 'i',
        'ј' => 'j',
        'м' | 'μ' => 'm',
        'ν' => 'n',
        'о' | 'ο' | '0' => 'o',
        'р' | 'ρ' => 'p',
        'ѕ' => 's',
        'т' | 'τ' => 't',
        'у' | 'υ' | 'γ' => 'y',
        'ѵ' => 'v',
        'ԝ' => 'w',
        c => c,
    }
}

fn read_as(word: &str) -> String {
    word.nfkd()
        .filter(|c| !is_combining_mark(*c))
        .flat_map(char::to_lowercase)
        .map(seen_as)
        .filter(|c| c.is_alphanumeric())
        .collect()
}

// Split before letters are read as others: a sign as ™ would otherwise count as two of them.
fn words_of(name: &str) -> Vec<String> {
    name.split(|c: char| !c.is_alphanumeric() && !is_combining_mark(c))
        .map(read_as)
        .filter(|one| !one.is_empty())
        .collect()
}

/// A name a person would take for Tisty's or for one of its own plugins', whatever its case, accents, spaces or alphabet.
pub fn passes_for_tistys(name: &str) -> bool {
    let words = words_of(name);
    let whole = words.concat();
    let glued = whole
        .strip_prefix(TISTY)
        .or_else(|| whole.strip_suffix(TISTY));
    if TAKEN.contains(&whole) || glued.is_some_and(|one| TAKEN.contains(one)) {
        return true;
    }
    let claims = |one: &String| CLAIMS.iter().any(|word| read_as(word) == *one);
    let joins = |one: &String| JOINS.iter().any(|word| read_as(word) == *one);
    let bare: String = words
        .iter()
        .filter(|one| !claims(one) && !joins(one))
        .map(String::as_str)
        .collect();
    words.iter().any(claims) && (bare.is_empty() || TAKEN.contains(&bare))
}

#[cfg(test)]
#[path = "names_test.rs"]
mod tests;
