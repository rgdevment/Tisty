use serde_json::Value;
use tisty_core::api::documents::docs;
use tisty_core::{Paths, State};
use tisty_markdown::diagrams::{Seek, sought_in};
use tisty_plugin::bridge::{Method, holds};
use tisty_plugin::calls::blocks::{BlockFound, DocsListBlocks, MOST_BLOCKS, MOST_CHARACTERS};
use tisty_plugin::calls::{Fault, Partly, Text};
use tisty_plugin::record::Installed;

use super::{Body, DocCard, Refused, cut, doc_card, doc_reached, json};
use crate::diagramming::section_over;

const DRAWS: &str = "ui.blocks";

#[derive(Debug)]
pub struct Asked {
    record: Installed,
    language: Option<String>,
    within: Vec<(DocCard, String)>,
}

pub fn asked(
    state: &State,
    record: &Installed,
    args: &Value,
    stopped: &dyn Fn() -> bool,
) -> Result<Asked, Fault> {
    let reads = |one: &str| holds(record, one);
    let method = Method::DocsListBlocks;
    if !(reads(method.permission()) || method.beside().is_some_and(reads)) || !reads(DRAWS) {
        return Err(Refused::Denied.into());
    }
    let DocsListBlocks { language } = tisty_plugin::calls::read(args)?;
    let language = language.0.map(Text::into_string);
    let within = state
        .papers()
        .take_while(|_| !stopped())
        .filter(|kept| !state.held_away(kept) && doc_reached(state, record, kept))
        .map(|kept| (doc_card(state, record, kept), kept.file.clone()))
        .collect();
    Ok(Asked {
        record: record.clone(),
        language,
        within,
    })
}

pub fn found(
    asked: Asked,
    paths: &Paths,
    drawer: Option<&str>,
    stopped: &dyn Fn() -> bool,
) -> Result<Value, Refused> {
    let mut languages = crate::plugin_open::languages_of(&paths.plugins(), &asked.record, drawer)
        .ok_or(Refused::Failed)?;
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
) -> Partly<BlockFound> {
    let mut all = Partly {
        items: Vec::new(),
        more: false,
    };
    let mut told = 0;
    for (card, file) in within {
        if stopped() {
            break;
        }
        for one in blocks_in(&card, &read(&file), languages) {
            told += one.source.chars().count();
            if all.items.len() == MOST_BLOCKS || told > MOST_CHARACTERS {
                all.more = true;
                return all;
            }
            all.items.push(one);
        }
    }
    all
}

fn blocks_in(card: &DocCard, body: &str, languages: &[String]) -> Vec<BlockFound> {
    let mut found: Vec<(usize, BlockFound)> = Vec::new();
    for language in languages.iter().filter(|one| body.contains(one.as_str())) {
        let fences = sought_in(body, Seek::Fence(language));
        for (nth, one) in fences.into_iter().enumerate() {
            let Body { text, cut } = cut(one.source);
            let block = BlockFound {
                doc: card.clone(),
                language: language.clone(),
                section: None,
                nth,
                source: text,
                cut,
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
        .map(|(at, block)| BlockFound {
            section: section_over(&heads, at, title),
            ..block
        })
        .collect()
}

#[cfg(test)]
#[path = "plugin_bridge_blocks_test.rs"]
mod tests;
