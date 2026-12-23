use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::Refusal;
use crate::guide::TONGUES;
use crate::manifest::{Manifest, hidden_or_reordering};
use crate::package::Package;

// What Tisty itself shows of a plugin, in each language it speaks. The plugin's own words stay in its code.
pub const FOLDER: &str = "locales";
// The window falls back to this language, then to the manifest's own name and titles.
pub const FALLBACK: &str = "en";
const LONGEST_LOCALE: usize = 16 * 1024;
const LONGEST_NAME: usize = 60;
const LONGEST_DESCRIPTION: usize = 300;
const LONGEST_TITLE: usize = 60;
const LONGEST_HINT: usize = 200;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Said {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub commands: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub views: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub bars: BTreeMap<String, String>,
    // Why an option of a menu is disabled, by the id of the option.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub reasons: BTreeMap<String, String>,
    // A block has no id of its own: it is named by the language its fences are written in.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub blocks: BTreeMap<String, String>,
    // A type of document is named by its kind.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub documents: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub settings: BTreeMap<String, SaidSetting>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub captures: BTreeMap<String, SaidCapture>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub create: BTreeMap<String, SaidCreate>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub trees: BTreeMap<String, SaidTree>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub cards: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SaidCapture {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hint: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SaidCreate {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub folder: Option<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub starts: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SaidTree {
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub sections: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub states: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub notes: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub actions: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SaidSetting {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hint: Option<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub options: BTreeMap<String, String>,
}

pub type Locales = BTreeMap<String, Said>;

pub fn named<'a>(locales: &'a Locales, name: &'a str, tongue: &str) -> &'a str {
    [tongue, FALLBACK]
        .into_iter()
        .find_map(|one| locales.get(one)?.name.as_deref())
        .unwrap_or(name)
}

pub fn file_of(tongue: &str) -> String {
    format!("{FOLDER}/{tongue}.json")
}

// Only a language Tisty speaks is read; any other file under locales/ stays the plugin's own.
pub fn is_locale(path: &str) -> bool {
    TONGUES.iter().any(|one| file_of(one) == path)
}

fn fits(said: &str, longest: usize) -> bool {
    !said.trim().is_empty()
        && said.trim() == said
        && said.chars().count() <= longest
        && !said
            .chars()
            .any(|c| c.is_control() || hidden_or_reordering(c))
}

fn titled<'a>(
    file: &str,
    said: &BTreeMap<String, String>,
    declared: impl Iterator<Item = &'a str> + Clone,
) -> Result<(), Refusal> {
    let bad = |why| Refusal::BadLocale {
        file: file.to_owned(),
        why,
    };
    for (id, title) in said {
        if !declared.clone().any(|one| one == id) {
            return Err(bad("it titles something the manifest does not add"));
        }
        if !fits(title, LONGEST_TITLE) {
            return Err(bad(
                "a title is empty, too long or carries control characters",
            ));
        }
    }
    Ok(())
}

fn worded(
    file: &str,
    said: &BTreeMap<String, SaidSetting>,
    declared: &[crate::settings::Setting],
) -> Result<(), Refusal> {
    let bad = |why| Refusal::BadLocale {
        file: file.to_owned(),
        why,
    };
    for (id, words) in said {
        let setting = declared
            .iter()
            .find(|one| &one.id == id)
            .ok_or(bad("it words a setting the manifest does not add"))?;
        let options: Vec<&str> = match &setting.kind {
            crate::settings::Kind::Choice { options, .. } => {
                options.iter().map(|one| one.id.as_str()).collect()
            }
            _ => Vec::new(),
        };
        let fine = words
            .title
            .as_deref()
            .is_none_or(|one| fits(one, LONGEST_TITLE))
            && words
                .hint
                .as_deref()
                .is_none_or(|one| fits(one, LONGEST_HINT))
            && words.options.iter().all(|(option, title)| {
                options.contains(&option.as_str()) && fits(title, LONGEST_TITLE)
            });
        if !fine {
            return Err(bad(
                "a setting's words are empty, too long, carry control characters or name an option it does not offer",
            ));
        }
    }
    Ok(())
}

fn captured(
    file: &str,
    said: &BTreeMap<String, SaidCapture>,
    declared: &[crate::capture::Capture],
) -> Result<(), Refusal> {
    let bad = |why| Refusal::BadLocale {
        file: file.to_owned(),
        why,
    };
    for (id, words) in said {
        if !declared.iter().any(|one| &one.id == id) {
            return Err(bad("it words a capture the manifest does not add"));
        }
        if ![&words.title, &words.hint, &words.to]
            .into_iter()
            .flatten()
            .all(|one| fits(one, LONGEST_TITLE))
        {
            return Err(bad(
                "a capture's words are empty, too long or carry control characters",
            ));
        }
    }
    Ok(())
}

fn created(
    file: &str,
    said: &BTreeMap<String, SaidCreate>,
    declared: &[crate::create::Create],
) -> Result<(), Refusal> {
    let bad = |why| Refusal::BadLocale {
        file: file.to_owned(),
        why,
    };
    for (id, words) in said {
        let create = declared
            .iter()
            .find(|one| &one.id == id)
            .ok_or(bad("it words something new the manifest does not add"))?;
        let fine = [&words.title, &words.folder]
            .into_iter()
            .flatten()
            .chain(words.starts.values())
            .all(|one| fits(one, LONGEST_TITLE))
            && words
                .folder
                .as_deref()
                .is_none_or(crate::create::names_a_folder);
        if !fine {
            return Err(bad(
                "the words of something new are empty, too long, carry control characters or name no folder",
            ));
        }
        titled(
            file,
            &words.starts,
            create.starts.iter().map(|one| one.id.as_str()),
        )?;
    }
    Ok(())
}

fn branched(
    file: &str,
    said: &BTreeMap<String, SaidTree>,
    declared: &[crate::trees::Tree],
) -> Result<(), Refusal> {
    let bad = |why| Refusal::BadLocale {
        file: file.to_owned(),
        why,
    };
    for (id, words) in said {
        let tree = declared
            .iter()
            .find(|one| &one.id == id)
            .ok_or(bad("it words a tree the manifest does not add"))?;
        titled(
            file,
            &words.sections,
            tree.sections.iter().map(|one| one.id.as_str()),
        )?;
        titled(
            file,
            &words.states,
            tree.states.iter().map(|one| one.id.as_str()),
        )?;
        titled(
            file,
            &words.notes,
            tree.notes.iter().map(|one| one.id.as_str()),
        )?;
        titled(
            file,
            &words.actions,
            tree.actions.iter().map(|one| one.id.as_str()),
        )?;
        let named = |id: &String| tree.notes.iter().find(|one| one.id == *id);
        let as_declared = words.notes.iter().all(|(id, said)| {
            named(id).is_some_and(|one| {
                crate::trees::takes_a_name(said) == crate::trees::takes_a_name(&one.title)
            })
        });
        if !as_declared {
            return Err(bad(
                "a note does not leave {name} where the manifest does, or only there",
            ));
        }
    }
    Ok(())
}

fn one(file: &str, bytes: &[u8], manifest: &Manifest) -> Result<Said, Refusal> {
    let bad = |why| Refusal::BadLocale {
        file: file.to_owned(),
        why,
    };
    if bytes.len() > LONGEST_LOCALE {
        return Err(bad("too long"));
    }
    let said: Said = serde_json::from_slice(bytes).map_err(|_| bad("not the JSON Tisty reads"))?;
    if said
        .name
        .as_deref()
        .is_some_and(|one| !fits(one, LONGEST_NAME))
    {
        return Err(bad(
            "the name is empty, too long or carries control characters",
        ));
    }
    if said
        .description
        .as_deref()
        .is_some_and(|one| !fits(one, LONGEST_DESCRIPTION))
    {
        return Err(bad(
            "the description is empty, too long or carries control characters",
        ));
    }
    let adds = &manifest.contributes;
    titled(
        file,
        &said.commands,
        adds.commands.iter().map(|one| one.id.as_str()),
    )?;
    titled(
        file,
        &said.views,
        adds.views.iter().map(|one| one.id.as_str()),
    )?;
    titled(
        file,
        &said.bars,
        adds.bars.iter().map(|one| one.id.as_str()),
    )?;
    let with_reason = adds.bars.iter().filter(|one| one.reason.is_some());
    titled(file, &said.reasons, with_reason.map(|one| one.id.as_str()))?;
    titled(
        file,
        &said.blocks,
        adds.blocks.iter().map(|one| one.language.as_str()),
    )?;
    worded(file, &said.settings, &adds.settings)?;
    captured(file, &said.captures, &adds.captures)?;
    created(file, &said.create, &adds.create)?;
    branched(file, &said.trees, &adds.trees)?;
    titled(
        file,
        &said.cards,
        adds.cards.iter().map(|one| one.id.as_str()),
    )?;
    titled(
        file,
        &said.documents,
        manifest.documents.iter().map(|one| one.kind.as_str()),
    )?;
    Ok(said)
}

// Read with the package, so its words are signed with it: a review covers every file the print does.
pub fn read(manifest: &Manifest, package: &Package) -> Result<Locales, Refusal> {
    TONGUES
        .iter()
        .filter_map(|tongue| {
            let file = file_of(tongue);
            package
                .files()
                .contains_key(&file)
                .then_some((tongue, file))
        })
        .map(|(tongue, file)| {
            let bytes = package.locales().get(&file).ok_or(Refusal::BadLocale {
                file: file.clone(),
                why: "not read with the package",
            })?;
            Ok(((*tongue).to_owned(), one(&file, bytes, manifest)?))
        })
        .collect()
}

#[cfg(test)]
#[path = "locale_test.rs"]
mod tests;
