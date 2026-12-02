use std::collections::HashMap;
use std::ops::Range;

use crate::{Doc, Kind};

include!(concat!(env!("OUT_DIR"), "/locales.rs"));

/// The heading an assistant's notes go under, as every language writes it.
pub fn assistant_notes() -> &'static [&'static str] {
    static MADE: std::sync::OnceLock<Vec<&'static str>> = std::sync::OnceLock::new();
    MADE.get_or_init(|| {
        let mut all: Vec<&'static str> = Vec::new();
        for (_, _, table) in LOCALES {
            if let Ok(at) =
                table.binary_search_by_key(&"markdown.assistantNotes", |(one, _, _)| one)
            {
                let heading: &'static str =
                    Box::leak(format!("## {}", table[at].1).into_boxed_str());
                if !all.contains(&heading) {
                    all.push(heading);
                }
            }
        }
        all
    })
}

pub fn signer(line: &str) -> Option<&str> {
    let rest = line.trim().strip_prefix("**")?;
    let (day, by) = rest.split_once("** · ")?;
    let stamped = day.len() == 16
        && day.as_bytes()[4] == b'-'
        && day.as_bytes()[10] == b' '
        && day.as_bytes()[13] == b':';
    (stamped && !by.trim().is_empty()).then_some(by.trim())
}

// Only under the assistant's heading: a person's own `**date** · name` elsewhere stays as written.
pub(crate) fn signers(doc: &Doc) -> HashMap<usize, Range<usize>> {
    let text = doc.text();
    let mut found = HashMap::new();
    let mut under: Option<u8> = None;
    for block in doc.blocks() {
        match block.kind {
            Kind::Heading(level) => {
                if under.is_some_and(|own| level <= own) {
                    under = None;
                }
                if under.is_none() && assistant_notes().contains(&text[block.at.clone()].trim()) {
                    under = Some(level);
                }
            }
            Kind::Paragraph if under.is_some() => {
                if let Some(name) = named_at(text, &block.at) {
                    found.insert(block.at.start, name);
                }
            }
            _ => {}
        }
    }
    found
}

fn named_at(text: &str, at: &Range<usize>) -> Option<Range<usize>> {
    let said = &text[at.clone()];
    let line = said.split('\n').next().unwrap_or(said);
    let name = signer(line)?;
    let from = at.start + (name.as_ptr() as usize - said.as_ptr() as usize);
    Some(from..from + name.len())
}

#[cfg(test)]
#[path = "signed_test.rs"]
mod tests;
