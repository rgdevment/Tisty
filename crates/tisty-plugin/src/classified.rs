use std::collections::BTreeSet;

use crate::manifest::{hidden_or_reordering, text_well_formed};

/// What Tisty can file a plugin under. One it does not know is passed over, never refused: a later Tisty may add it.
pub const CATEGORIES: [&str; 8] = [
    "developers",
    "writing",
    "planning",
    "visuals",
    "agents",
    "integrations",
    "personal",
    "appearance",
];
pub(crate) const MOST_CATEGORIES: usize = 2;
pub(crate) const LONGEST_CATEGORY: usize = 30;
pub(crate) const MOST_KEYWORDS: usize = 8;
pub(crate) const LONGEST_KEYWORD: usize = 30;
pub(crate) const LONGEST_ABOUT: usize = 1000;

/// The ones Tisty knows of those it says, or none where they are not as they must be.
pub(crate) fn categories(said: Vec<String>) -> Option<Vec<String>> {
    let word = |one: &String| {
        !one.is_empty()
            && one.len() <= LONGEST_CATEGORY
            && one.bytes().all(|c| c.is_ascii_lowercase() || c == b'-')
    };
    let fine = said.len() <= MOST_CATEGORIES && said.iter().all(word) && apart(&said);
    fine.then(|| {
        said.into_iter()
            .filter(|one| CATEGORIES.contains(&one.as_str()))
            .collect()
    })
}

pub(crate) fn keywords_well_formed(said: &[String]) -> bool {
    said.len() <= MOST_KEYWORDS
        && said
            .iter()
            .all(|one| text_well_formed(one, LONGEST_KEYWORD))
        && apart(said)
}

pub(crate) fn about_well_formed(said: &str) -> bool {
    !said.is_empty()
        && said.trim() == said
        && said.chars().count() <= LONGEST_ABOUT
        && said
            .chars()
            .all(|c| c == '\n' || !(c.is_control() || hidden_or_reordering(c)))
}

fn apart(said: &[String]) -> bool {
    let mut seen = BTreeSet::new();
    said.iter().all(|one| seen.insert(one.to_lowercase()))
}

#[cfg(test)]
#[path = "classified_test.rs"]
mod tests;
