use std::collections::BTreeSet;

use serde::de::IgnoredAny;
use serde::{Deserialize, Serialize};

use crate::Refusal;
use crate::contributes::{bad, key_well_formed, keyed, title};

// The only line a plugin marks a document with, always under its own id: `kind: <id>/<name>`.
pub const FIELD: &str = "kind";

const KIND: &str = "documents";
pub(crate) const MOST: usize = 10;

/// A type of document as its plugin declares it, in the shape Tisty's own types have in the core.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DocumentType {
    pub kind: String,
    /// What Settings calls it; it never travels in the log, so without the plugin the kind is shown.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    pub marker: Marker,
    pub made_by: Maker,
    pub write: Write,
    pub place: Place,
    /// What the plugin proposes: it rules nothing until the person says so.
    pub policy: Proposal,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct Marker {
    pub field: String,
    pub value: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(rename_all = "lowercase")]
pub enum Maker {
    Person,
    Agents,
    Plugin,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(rename_all = "kebab-case")]
pub enum Mode {
    Free,
    #[cfg_attr(feature = "contract", schemars(skip))]
    AppendDated,
    #[cfg_attr(feature = "contract", schemars(skip))]
    AppendEntries,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(rename_all = "kebab-case")]
pub enum Rewrite {
    Yes,
    No,
    #[cfg_attr(feature = "contract", schemars(skip))]
    KeepEntries,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct Write {
    pub mode: Mode,
    #[serde(default)]
    #[cfg_attr(feature = "contract", schemars(skip))]
    pub signed: bool,
    pub rewrite: Rewrite,
    pub attach: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[cfg_attr(feature = "contract", schemars(skip))]
    pub persons: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Place {
    pub makes: bool,
    pub takes_pages: bool,
    pub moves: bool,
    pub copies: bool,
    pub goes: bool,
}

impl Place {
    pub const OPEN: Self = Self {
        makes: true,
        takes_pages: true,
        moves: true,
        copies: true,
        goes: true,
    };
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(rename_all = "lowercase")]
pub enum Agents {
    Closed,
    Ask,
    Open,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(rename_all = "lowercase")]
pub enum Share {
    Never,
    Yes,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(rename_all = "lowercase")]
pub enum Plugins {
    Hidden,
    Own,
    Visible,
}

/// What may count a document, by the names a person's own word on a policy uses in the log.
pub const INDICES: [&str; 4] = ["brain", "alike", "review", "forgotten"];

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct Proposal {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agents: Option<Agents>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub share: Option<Share>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plugins: Option<Plugins>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub indices: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<bool>,
}

// Everything Tisty's own types say is read, so what a plugin cannot say yet is refused by its reason and not as an unknown field.
#[derive(Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct SaidDocument {
    kind: String,
    #[serde(default)]
    title: Option<String>,
    marker: Marker,
    made_by: Maker,
    write: Write,
    #[serde(default)]
    #[cfg_attr(feature = "contract", schemars(skip))]
    place: Option<Place>,
    #[serde(default)]
    policy: Proposal,
    #[serde(default)]
    #[cfg_attr(feature = "contract", schemars(skip))]
    name: Option<IgnoredAny>,
    #[serde(default)]
    #[cfg_attr(feature = "contract", schemars(skip))]
    entries: Option<IgnoredAny>,
    #[serde(default)]
    #[cfg_attr(feature = "contract", schemars(skip))]
    texts: Option<IgnoredAny>,
}

pub(crate) fn read(said: Vec<SaidDocument>, plugin: &str) -> Result<Vec<DocumentType>, Refusal> {
    keyed(said, KIND, MOST, |one| {
        if let Some(why) = unfit(&one, plugin) {
            return Err(bad(KIND, &one.kind, why));
        }
        let titled = one
            .title
            .map(|said| title(said, KIND, &one.kind))
            .transpose()?;
        Ok((
            one.kind.clone(),
            DocumentType {
                title: titled,
                kind: one.kind,
                marker: one.marker,
                made_by: one.made_by,
                write: one.write,
                place: Place::OPEN,
                policy: one.policy,
            },
        ))
    })
}

// Only what Tisty applies to a plugin's type is taken: taking more later breaks no plugin, taking it back would.
fn unfit(said: &SaidDocument, plugin: &str) -> Option<&'static str> {
    let write = said.write;
    if !kind_well_formed(&said.kind, plugin) {
        return Some("its kind is not the plugin's id, a slash and a name");
    }
    if said.marker.field != FIELD || said.marker.value != said.kind {
        return Some("its marker is not `kind` with that same kind");
    }
    if said.name.is_some() {
        return Some("only Tisty's own types reserve a name");
    }
    if matches!(write.mode, Mode::AppendDated | Mode::AppendEntries)
        || write.rewrite == Rewrite::KeepEntries
        || said.entries.is_some()
    {
        return Some("only Tisty's own types are written by days or by entries");
    }
    if write.signed {
        return Some("Tisty signs only what is added to its own types");
    }
    if write.persons {
        return Some("only in Tisty's own types is an entry the person's word");
    }
    if write.mode == Mode::None && (write.rewrite != Rewrite::No || write.attach) {
        return Some("a type nothing is written in is neither rewritten nor given files");
    }
    if said.place.is_some_and(|place| place != Place::OPEN) {
        return Some("no plugin keeps a document from being moved, copied, filed or deleted");
    }
    if let Some(named) = &said.policy.indices
        && let Some(why) = misnamed(named)
    {
        return Some(why);
    }
    if said.texts.is_some() {
        return Some("what an agent is told of a refusal is Tisty's to word");
    }
    None
}

/// Why a list of indices is not one the log would read by name.
pub fn misnamed(indices: &[String]) -> Option<&'static str> {
    if indices.iter().any(|one| !INDICES.contains(&one.as_str())) {
        return Some("its policy names an index that is not brain, alike, review or forgotten");
    }
    let mut seen = BTreeSet::new();
    (!indices.iter().all(|one| seen.insert(one))).then_some("its policy names an index twice")
}

fn kind_well_formed(kind: &str, plugin: &str) -> bool {
    kind.split_once('/')
        .is_some_and(|(owner, name)| owner == plugin && key_well_formed(name))
}

#[cfg(test)]
#[path = "documents_test.rs"]
mod tests;
