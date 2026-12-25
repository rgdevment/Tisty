use std::sync::Mutex;

use tisty_markdown::diagrams::{self, Seek};

use crate::{Answer, Session, held};
use tisty_core::api::documents::docs;

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Found {
    file: String,
    title: String,
    section: String,
    nth: usize,
    source: String,
}

// Read after the lock is let go: a store of many documents must not hold every other command back.
#[tauri::command(async)]
pub fn diagrams_everywhere(
    session: tauri::State<'_, Mutex<Session>>,
    language: Option<String>,
) -> Answer<Vec<Found>> {
    let (root, papers) = {
        let session = held(&session);
        let papers: Vec<(String, String)> = session
            .state
            .papers()
            .filter(|kept| !session.state.held_away(kept))
            .map(|kept| (kept.file.clone(), kept.title.clone().unwrap_or_default()))
            .collect();
        (session.paths.docs(), papers)
    };
    Ok(papers
        .into_iter()
        .flat_map(|(file, title)| {
            let body = docs::read(&root, &file).unwrap_or_default();
            found_in(&file, &title, &body, language.as_deref())
        })
        .collect())
}

/// The heading a piece sits under; the document's own title says nothing new.
pub(crate) fn section_over(
    heads: &[tisty_markdown::Head],
    at: usize,
    title: &str,
) -> Option<String> {
    heads
        .iter()
        .rfind(|head| head.at.start < at && head.said != title)
        .map(|head| head.said.clone())
}

fn found_in(file: &str, title: &str, body: &str, language: Option<&str>) -> Vec<Found> {
    let found = match language {
        Some(language) if !body.contains(language) => Vec::new(),
        Some(language) => diagrams::sought_in(body, Seek::Fence(language)),
        None => diagrams::diagrams(body),
    };
    if found.is_empty() {
        return Vec::new();
    }
    let heads = tisty_markdown::outline(&tisty_markdown::read(body));
    found
        .into_iter()
        .enumerate()
        .map(|(nth, one)| Found {
            file: file.to_string(),
            title: title.to_string(),
            section: section_over(&heads, one.at.start, title).unwrap_or_default(),
            nth,
            source: one.source,
        })
        .collect()
}

#[cfg(test)]
#[path = "diagramming_test.rs"]
mod tests;
