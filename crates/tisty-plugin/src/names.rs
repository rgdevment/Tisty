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

fn read_as(name: &str) -> String {
    name.nfkd()
        .filter(|c| !is_combining_mark(*c))
        .flat_map(char::to_lowercase)
        .map(seen_as)
        .filter(|c| c.is_alphanumeric())
        .collect()
}

/// A name a person would take for Tisty's or for one of its own plugins', whatever its case, accents, spaces or alphabet.
pub fn passes_for_tistys(name: &str) -> bool {
    let read = read_as(name);
    let bare = read
        .strip_prefix(TISTY)
        .or_else(|| read.strip_suffix(TISTY))
        .unwrap_or(&read);
    (bare.is_empty() && !read.is_empty()) || TAKEN.contains(bare)
}

#[cfg(test)]
#[path = "names_test.rs"]
mod tests;
