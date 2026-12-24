use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use tisty_markdown::vocab;

use crate::Refusal;
use crate::contributes::{Block, bad, key_well_formed, keyed, title};
use crate::guide::TONGUES;
use crate::manifest::{Manifest, hidden_or_reordering};
use crate::package::Package;

pub const FOLDER: &str = "starts";
pub const MOST: usize = 3;
pub const MOST_STARTS: usize = 12;
pub const LONGEST_START: usize = 16 * 1024;

const KIND: &str = "create";
const LONGEST_PATH: usize = 120;
pub(crate) const LONGEST_FOLDER: usize = 40;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Create {
    pub id: String,
    pub title: String,
    pub language: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub folder: Option<Home>,
    pub starts: Vec<Start>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Home {
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hue: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Start {
    pub id: String,
    pub title: String,
    pub source: String,
}

#[derive(Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub(crate) struct SaidCreate {
    id: String,
    title: String,
    language: String,
    #[serde(default)]
    folder: Option<SaidHome>,
    starts: Vec<SaidStart>,
}

#[derive(Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
struct SaidHome {
    title: String,
    #[serde(default)]
    icon: Option<String>,
    #[serde(default)]
    hue: Option<String>,
}

#[derive(Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
struct SaidStart {
    id: String,
    title: String,
    source: String,
}

pub(crate) fn read(said: Vec<SaidCreate>, blocks: &[Block]) -> Result<Vec<Create>, Refusal> {
    keyed(said, KIND, MOST, |one| {
        if !blocks.iter().any(|block| block.language == one.language) {
            return Err(bad(
                KIND,
                &one.id,
                "it writes a block the plugin does not declare",
            ));
        }
        if one.starts.is_empty() {
            return Err(bad(KIND, &one.id, "it has nothing to start from"));
        }
        let folder = one.folder.map(|home| homed(home, &one.id)).transpose()?;
        let starts = keyed(one.starts, "starts", MOST_STARTS, |start| {
            if !placed(&start.source) {
                return Err(bad(
                    "starts",
                    &start.id,
                    "its source is not a file of the package, right under starts/",
                ));
            }
            Ok((
                start.id.clone(),
                Start {
                    title: title(start.title, "starts", &start.id)?,
                    source: start.source,
                    id: start.id,
                },
            ))
        })?;
        Ok((
            one.id.clone(),
            Create {
                title: title(one.title, KIND, &one.id)?,
                language: one.language,
                folder,
                starts,
                id: one.id,
            },
        ))
    })
}

fn homed(said: SaidHome, key: &str) -> Result<Home, Refusal> {
    if !said.icon.as_deref().is_none_or(vocab::icon) || !said.hue.as_deref().is_none_or(vocab::hue)
    {
        return Err(bad(
            KIND,
            key,
            "its folder's icon or hue is not one of Tisty's",
        ));
    }
    if !names_a_folder(&said.title) {
        return Err(bad(
            KIND,
            key,
            "its folder's title is over 40 characters or has a slash",
        ));
    }
    Ok(Home {
        title: title(said.title, KIND, key)?,
        icon: said.icon,
        hue: said.hue,
    })
}

pub(crate) fn names_a_folder(said: &str) -> bool {
    said.chars().count() <= LONGEST_FOLDER && !said.contains('/')
}

fn placed(path: &str) -> bool {
    let Some((name, ending)) = path
        .strip_prefix(FOLDER)
        .and_then(|rest| rest.strip_prefix('/'))
        .and_then(|name| name.split_once('.'))
    else {
        return false;
    };
    path.len() <= LONGEST_PATH && key_well_formed(name) && key_well_formed(ending)
}

pub fn in_tongue(path: &str, tongue: &str) -> Option<String> {
    let (name, ending) = path.split_once('.')?;
    TONGUES
        .contains(&tongue)
        .then(|| format!("{name}.{tongue}.{ending}"))
}

pub fn is_start(path: &str) -> bool {
    path.strip_prefix(FOLDER)
        .is_some_and(|rest| rest.starts_with('/'))
}

fn text(file: &str, bytes: &[u8]) -> Result<String, Refusal> {
    let bad = |why: &'static str| Refusal::BadStart {
        file: file.to_owned(),
        why,
    };
    if bytes.len() > LONGEST_START {
        return Err(bad("too long"));
    }
    let said = std::str::from_utf8(bytes).map_err(|_| bad("not UTF-8"))?;
    if said
        .chars()
        .any(|c| (c.is_control() && !matches!(c, '\n' | '\r' | '\t')) || hidden_or_reordering(c))
    {
        return Err(bad("control or hidden characters"));
    }
    if said.trim().is_empty() {
        return Err(bad("empty"));
    }
    let said = said.replace("\r\n", "\n").replace('\r', "\n");
    Ok(format!("{}\n", said.trim_end_matches('\n')))
}

pub(crate) fn judged(manifest: &Manifest, package: &Package) -> Result<(), Refusal> {
    let starts = manifest
        .contributes
        .create
        .iter()
        .flat_map(|one| &one.starts);
    for start in starts {
        if !package.files().contains_key(&start.source) {
            return Err(Refusal::EntryMissing(start.source.clone()));
        }
        let said = TONGUES
            .iter()
            .filter_map(|tongue| in_tongue(&start.source, tongue));
        for file in std::iter::once(start.source.clone())
            .chain(said.filter(|file| package.files().contains_key(file)))
        {
            let bytes = package.starts().get(&file).ok_or(Refusal::BadStart {
                file: file.clone(),
                why: "not read with the package",
            })?;
            text(&file, bytes)?;
        }
    }
    Ok(())
}

pub fn source_of(
    manifest: &Manifest,
    starts: &BTreeMap<String, Vec<u8>>,
    create: &str,
    start: &str,
    tongue: &str,
) -> Option<String> {
    let start = manifest
        .contributes
        .create
        .iter()
        .find(|one| one.id == create)?
        .starts
        .iter()
        .find(|one| one.id == start)?;
    let (file, bytes) = in_tongue(&start.source, tongue)
        .and_then(|file| starts.get_key_value(&file))
        .or_else(|| starts.get_key_value(&start.source))?;
    text(file, bytes).ok()
}

pub fn fenced(language: &str, source: &str) -> String {
    let longest = source
        .split(|c| c != '`')
        .map(str::len)
        .max()
        .unwrap_or_default();
    let fence = "`".repeat(longest.max(2) + 1);
    format!("{fence}{language}\n{source}{fence}")
}

#[cfg(test)]
#[path = "create_test.rs"]
mod tests;
