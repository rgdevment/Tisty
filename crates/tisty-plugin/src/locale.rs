use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::Refusal;
use crate::bars::{self, BarItem};
use crate::classified;
use crate::guide::TONGUES;
use crate::manifest::{DIARY, LONGEST_WHY, Manifest, Reach, Root, hidden_or_reordering};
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
    // Its own words to be found by in this language, which stand in for the manifest's.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub keywords: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub about: Option<String>,
    // Why it asks for each permission, by its id, or by its id and what narrows it: `events.hear event:tasks`.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub permissions: BTreeMap<String, String>,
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

/// The words a plugin is found by in this language, or else in English, or as its manifest has them.
pub fn keywords<'a>(locales: &'a Locales, first: &'a [String], tongue: &str) -> &'a [String] {
    [tongue, FALLBACK]
        .into_iter()
        .filter_map(|one| locales.get(one))
        .map(|one| one.keywords.as_slice())
        .find(|all| !all.is_empty())
        .unwrap_or(first)
}

/// What a plugin says of itself at length, in this language, or else in English, or as its manifest has it.
pub fn about<'a>(locales: &'a Locales, first: Option<&'a str>, tongue: &str) -> Option<&'a str> {
    [tongue, FALLBACK]
        .into_iter()
        .find_map(|one| locales.get(one)?.about.as_deref())
        .or(first)
}

pub fn named<'a>(locales: &'a Locales, name: &'a str, tongue: &str) -> &'a str {
    [tongue, FALLBACK]
        .into_iter()
        .find_map(|one| locales.get(one)?.name.as_deref())
        .unwrap_or(name)
}

// A permission asked for twice is told apart by what narrows it, written as its manifest does.
fn narrowed(id: &str, reach: &Reach) -> Option<String> {
    let by = match reach {
        Reach::Everything | Reach::Hosts(_) => return None,
        Reach::Diary => format!("kind:{DIARY}"),
        Reach::Root(Root::Agents) => "root:agents".to_owned(),
        Reach::List(list) => format!("list:{list}"),
        Reach::Folder(folder) => format!("folder:{folder}"),
        Reach::Type(kind) => format!("kind:{kind}"),
        Reach::Event(event) => format!("event:{event}"),
    };
    Some(format!("{id} {by}"))
}

// Asked for twice, its id alone stands only for the one nothing narrows: the others would show a reason not theirs.
fn why<'a>(said: &'a Said, id: &str, reach: &Reach, once: bool) -> Option<&'a String> {
    let apart = narrowed(id, reach);
    let plain = once || apart.is_none();
    apart
        .and_then(|one| said.permissions.get(&one))
        .or_else(|| said.permissions.get(id).filter(|_| plain))
}

/// Why it asks for one permission, in each language it says it in; `once` when it asks for that permission only once.
pub fn whys(locales: &Locales, id: &str, reach: &Reach, once: bool) -> BTreeMap<String, String> {
    locales
        .iter()
        .filter_map(|(tongue, said)| Some((tongue.clone(), why(said, id, reach, once)?.clone())))
        .collect()
}

/// The permissions whose reason a language lacks, by language. English lacks none: the manifest stands for it.
pub fn unsaid(manifest: &Manifest, locales: &Locales) -> BTreeMap<&'static str, Vec<String>> {
    let lacking = |said: Option<&Said>| -> Vec<String> {
        manifest
            .permissions
            .iter()
            .filter_map(|one| {
                let (id, once) = (one.rule.id, manifest.asks_once(one.rule.id));
                if said.is_some_and(|said| why(said, id, &one.reach, once).is_some()) {
                    return None;
                }
                let apart = narrowed(id, &one.reach).filter(|_| !once);
                Some(apart.unwrap_or_else(|| id.to_owned()))
            })
            .collect()
    };
    TONGUES
        .iter()
        .filter(|tongue| **tongue != FALLBACK)
        .map(|tongue| (*tongue, lacking(locales.get(*tongue))))
        .filter(|(_, names)| !names.is_empty())
        .collect()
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

fn reasoned(
    file: &str,
    said: &BTreeMap<String, String>,
    manifest: &Manifest,
) -> Result<(), Refusal> {
    let bad = |why| Refusal::BadLocale {
        file: file.to_owned(),
        why,
    };
    for (key, why) in said {
        let asked = manifest.permissions.iter().any(|one| {
            let id = one.rule.id;
            key == id || narrowed(id, &one.reach).as_ref() == Some(key)
        });
        if !asked {
            return Err(bad(
                "it says why of a permission the manifest does not ask for",
            ));
        }
        if !fits(why, LONGEST_WHY) {
            return Err(bad(
                "why it asks for a permission is empty, too long or carries control characters",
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
    if !classified::keywords_well_formed(&said.keywords) {
        return Err(bad(
            "its keywords are too many, repeated, empty, too long or carry control characters",
        ));
    }
    if said
        .about
        .as_deref()
        .is_some_and(|one| !classified::about_well_formed(one))
    {
        return Err(bad(
            "about is empty, too long or carries control characters that are not line breaks",
        ));
    }
    reasoned(file, &said.permissions, manifest)?;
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
    let marked = |one: &BarItem| {
        let said = said.bars.get(&one.id);
        said.is_none_or(|title| bars::marked(title, one.at))
    };
    if !adds.bars.iter().all(marked) {
        return Err(bad(
            "a title in bars has braces that are not {document} in a block's window",
        ));
    }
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
    each(manifest, package).collect()
}

/// What a plugin already let in says, without the languages that do not read: Tisty may come to speak one it never checked.
pub fn readable(manifest: &Manifest, package: &Package) -> Locales {
    each(manifest, package).filter_map(Result::ok).collect()
}

fn each<'a>(
    manifest: &'a Manifest,
    package: &'a Package,
) -> impl Iterator<Item = Result<(String, Said), Refusal>> + 'a {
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
}

#[cfg(test)]
#[path = "locale_test.rs"]
mod tests;
