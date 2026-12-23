use std::collections::BTreeSet;
use std::sync::LazyLock;

use serde::Deserialize;

// The window offers and colours these same ones, so a language added there is Tisty's here too.
const LIST: &str = include_str!("../../../app/src/ui/codeLanguages.json");

#[derive(Deserialize)]
struct Language {
    tag: String,
    also: Vec<String>,
}

static TISTYS: LazyLock<BTreeSet<String>> = LazyLock::new(|| {
    let all: Vec<Language> = serde_json::from_str(LIST).unwrap_or_default();
    all.into_iter()
        .flat_map(|one| std::iter::once(one.tag).chain(one.also))
        .collect()
});

/// A language Tisty colours, by its name or any other a fence writes it with: no plugin goes by it or draws it.
pub fn coloured(word: &str) -> bool {
    TISTYS.contains(word)
}

pub fn all() -> impl Iterator<Item = &'static str> {
    TISTYS.iter().map(String::as_str)
}

#[cfg(test)]
#[path = "languages_test.rs"]
mod tests;
