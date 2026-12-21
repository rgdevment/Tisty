use serde::Serialize;
use serde_json::Value;
use tisty_core::api::documents::docs;
use tisty_core::{Paths, State};
use tisty_markdown::diagrams::{Seek, sought_in};
use tisty_plugin::bridge::{Method, holds};
use tisty_plugin::record::Installed;

use super::{Body, DocCard, Refused, cut, doc_card, doc_reached, json, text_arg};
use crate::diagramming::section_over;

const DRAWS: &str = "ui.blocks";
const MOST_FOUND: usize = 200;
// Every source told together, in characters: well under what one answer to a frame may weigh once written as JSON.
const MOST_TEXT: usize = 400_000;

#[derive(Debug)]
pub struct Asked {
    record: Installed,
    language: Option<String>,
    within: Vec<(DocCard, String)>,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct Block {
    doc: DocCard,
    language: String,
    section: Option<String>,
    // Among the document's blocks of that language, from 0, as the page counts them.
    nth: usize,
    #[serde(flatten)]
    source: Source,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
struct Source {
    source: String,
    cut: bool,
}

#[derive(Debug, Default, Serialize, PartialEq, Eq)]
pub struct Found {
    found: Vec<Block>,
    more: bool,
}

pub fn asked(
    state: &State,
    record: &Installed,
    args: &Value,
    stopped: &dyn Fn() -> bool,
) -> Result<Asked, Refused> {
    if !holds(record, Method::DocsBlocks.permission()) || !holds(record, DRAWS) {
        return Err(Refused::Denied);
    }
    let language = text_arg(args, "language")?.map(str::to_owned);
    // What the person put away stays out even with docs.locked, as it does from Tisty's own list of diagrams.
    let within = state
        .papers()
        .take_while(|_| !stopped())
        .filter(|kept| !state.held_away(kept) && doc_reached(state, record, kept))
        .map(|kept| (doc_card(kept), kept.file.clone()))
        .collect();
    Ok(Asked {
        record: record.clone(),
        language,
        within,
    })
}

pub fn found(asked: Asked, paths: &Paths, stopped: &dyn Fn() -> bool) -> Result<Value, Refused> {
    // The languages come from the package the person approved, never from what the call says.
    let manifest = crate::plugin_open::approved_manifest(&paths.plugins(), &asked.record)
        .ok_or(Refused::Failed)?;
    let mut languages: Vec<String> = manifest
        .contributes
        .blocks
        .into_iter()
        .map(|one| one.language)
        .collect();
    if let Some(wanted) = &asked.language {
        languages.retain(|one| one == wanted);
        if languages.is_empty() {
            return Err(Refused::Denied);
        }
    }
    json(&gathered(asked.within, &languages, stopped, |file| {
        docs::read(&paths.docs(), file).unwrap_or_default()
    }))
}

fn gathered(
    within: Vec<(DocCard, String)>,
    languages: &[String],
    stopped: &dyn Fn() -> bool,
    read: impl Fn(&str) -> String,
) -> Found {
    let mut all = Found::default();
    let mut told = 0;
    for (card, file) in within {
        if stopped() {
            break;
        }
        for one in blocks_in(&card, &read(&file), languages) {
            told += one.source.source.chars().count();
            if all.found.len() == MOST_FOUND || told > MOST_TEXT {
                all.more = true;
                return all;
            }
            all.found.push(one);
        }
    }
    all
}

fn blocks_in(card: &DocCard, body: &str, languages: &[String]) -> Vec<Block> {
    let mut found: Vec<(usize, Block)> = Vec::new();
    // Most documents hold none, and reading one whole for its headings costs more than looking for the word.
    for language in languages.iter().filter(|one| body.contains(one.as_str())) {
        let fences = sought_in(body, Seek::Fence(language));
        for (nth, one) in fences.into_iter().enumerate() {
            let Body { text, cut } = cut(one.source);
            let block = Block {
                doc: card.clone(),
                language: language.clone(),
                section: None,
                nth,
                source: Source { source: text, cut },
            };
            found.push((one.at.start, block));
        }
    }
    if found.is_empty() {
        return Vec::new();
    }
    found.sort_by_key(|(at, _)| *at);
    let heads = tisty_markdown::outline(&tisty_markdown::read(body));
    let title = card.title.as_deref().unwrap_or_default();
    found
        .into_iter()
        .map(|(at, block)| Block {
            section: section_over(&heads, at, title),
            ..block
        })
        .collect()
}

#[cfg(test)]
#[path = "plugin_bridge_blocks_test.rs"]
mod tests;
