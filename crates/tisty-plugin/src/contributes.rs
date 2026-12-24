use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::Refusal;
use crate::bars::{self, SaidBar};
pub use crate::bars::{Bar, BarItem, When};
use crate::capture::{self, Capture, SaidCapture};
use crate::cards::{self, Card, SaidCard};
use crate::create::{self, Create, SaidCreate};
use crate::documents::DocumentType;
use crate::fences;
use crate::languages;
use crate::manifest::{Permission, Reach, Root, hidden_or_reordering};
use crate::settings::{self, SaidSetting, Setting};
use crate::sheets::{self, SaidSheet, Sheet};
use crate::trees::{self, SaidTree, Tree};

// The page that answers a plugin's commands and bar items, says its rows in the sidebar, and takes what is captured in its modes: it runs behind the window, never shown.
pub const MAIN_ENTRY: &str = "index.html";

pub(crate) const MOST_COMMANDS: usize = 30;
pub const MOST_VIEWS: usize = 5;
pub(crate) const MOST_BLOCKS: usize = 10;
pub(crate) const LONGEST_KEY: usize = 40;
pub(crate) const LONGEST_TITLE: usize = 60;
pub(crate) const LONGEST_ENTRY: usize = 200;
pub(crate) const LONGEST_STARTER: usize = 2_000;

pub const ICONS: &[&str] = &[
    "puzzle",
    "grid",
    "list",
    "chart",
    "calendar",
    "star",
    "bolt",
    "book",
    "layout",
    "code",
    "table",
    "kanban",
    "flag",
    "tag",
    "clock",
    "map",
    "bell",
    "pencil",
    "leaf",
    "network",
    "robot",
    "idea",
    "book-heart",
    "graph",
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Command {
    pub id: String,
    pub title: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct View {
    pub id: String,
    pub title: String,
    pub icon: String,
    pub entry: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Block {
    pub language: String,
    pub title: String,
    pub entry: String,
    // A page of its own where the person works on the block at length, writing back to its fence.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub window: Option<String>,
    // A page that is never shown: asked for the block as an SVG where no page runs, on paper and in Word.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub picture: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub starter: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Contributes {
    #[serde(default)]
    pub commands: Vec<Command>,
    #[serde(default)]
    pub views: Vec<View>,
    #[serde(default)]
    pub bars: Vec<BarItem>,
    #[serde(default)]
    pub blocks: Vec<Block>,
    #[serde(default)]
    pub settings: Vec<Setting>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub captures: Vec<Capture>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sheets: Vec<Sheet>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub create: Vec<Create>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub trees: Vec<Tree>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cards: Vec<Card>,
}

impl Contributes {
    pub fn is_empty(&self) -> bool {
        self.commands.is_empty()
            && self.views.is_empty()
            && self.bars.is_empty()
            && self.blocks.is_empty()
            && self.settings.is_empty()
            && self.captures.is_empty()
            && self.sheets.is_empty()
            && self.create.is_empty()
            && self.trees.is_empty()
            && self.cards.is_empty()
    }

    pub fn entries(&self) -> BTreeSet<&str> {
        let runs = !self.commands.is_empty() || !self.captures.is_empty() || !self.trees.is_empty();
        let main = runs.then_some(MAIN_ENTRY);
        main.into_iter()
            .chain(self.views.iter().map(|one| one.entry.as_str()))
            .chain(self.sheets.iter().map(|one| one.entry.as_str()))
            .chain(self.cards.iter().map(|one| one.entry.as_str()))
            .chain(self.blocks.iter().map(|one| one.entry.as_str()))
            .chain(self.blocks.iter().filter_map(|one| one.window.as_deref()))
            .chain(self.blocks.iter().filter_map(|one| one.picture.as_deref()))
            .collect()
    }
}

#[derive(Default, Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub(crate) struct SaidContributes {
    #[serde(default)]
    commands: Vec<SaidCommand>,
    #[serde(default)]
    views: Vec<SaidView>,
    #[serde(default)]
    bars: Vec<SaidBar>,
    #[serde(default)]
    blocks: Vec<SaidBlock>,
    #[serde(default)]
    settings: Vec<SaidSetting>,
    #[serde(default)]
    captures: Vec<SaidCapture>,
    #[serde(default)]
    sheets: Vec<SaidSheet>,
    #[serde(default)]
    create: Vec<SaidCreate>,
    #[serde(default)]
    trees: Vec<SaidTree>,
    #[serde(default)]
    cards: Vec<SaidCard>,
}

#[derive(Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
struct SaidCommand {
    id: String,
    title: String,
}

#[derive(Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
struct SaidView {
    id: String,
    title: String,
    icon: String,
    entry: String,
}

#[derive(Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
struct SaidBlock {
    language: String,
    title: String,
    entry: String,
    #[serde(default)]
    window: Option<String>,
    #[serde(default)]
    picture: Option<String>,
    #[serde(default)]
    starter: Option<String>,
}

pub(crate) fn read(
    said: SaidContributes,
    plugin: &str,
    permissions: &[Permission],
    documents: &[DocumentType],
) -> Result<Contributes, Refusal> {
    let asked = |permission: &'static str, kind: &'static str, present: bool| {
        if present && !permissions.iter().any(|one| one.rule.id == permission) {
            return Err(Refusal::ContributionUnasked { kind, permission });
        }
        Ok(())
    };
    asked("ui.commands", "commands", !said.commands.is_empty())?;
    asked("ui.views", "views", !said.views.is_empty())?;
    asked("ui.bars", "bars", !said.bars.is_empty())?;
    asked("ui.blocks", "blocks", !said.blocks.is_empty())?;
    asked(settings::PERMISSION, "settings", !said.settings.is_empty())?;
    asked(capture::PERMISSION, "captures", !said.captures.is_empty())?;
    asked(trees::PERMISSION, "trees", !said.trees.is_empty())?;
    asked(cards::PERMISSION, "cards", !said.cards.is_empty())?;
    let settings = settings::read(said.settings)?;
    let captures = capture::read(said.captures)?;

    let commands = keyed(said.commands, "commands", MOST_COMMANDS, |one| {
        let title = title(one.title, "commands", &one.id)?;
        Ok((one.id.clone(), Command { id: one.id, title }))
    })?;
    let views = keyed(said.views, "views", MOST_VIEWS, |one| {
        if !ICONS.contains(&one.icon.as_str()) {
            return Err(bad("views", &one.id, "its icon is not one Tisty draws"));
        }
        let title = title(one.title, "views", &one.id)?;
        let entry = entry(one.entry, "views", &one.id)?;
        Ok((
            one.id.clone(),
            View {
                id: one.id,
                title,
                icon: one.icon,
                entry,
            },
        ))
    })?;
    let bars = bars::read(said.bars, &commands, plugin)?;
    let blocks = keyed(said.blocks, "blocks", MOST_BLOCKS, |one| {
        if !language_well_formed(&one.language, plugin) {
            return Err(bad(
                "blocks",
                &one.language,
                "its language is not mermaid, the plugin's id, or its id, a colon and a name",
            ));
        }
        let title = title(one.title, "blocks", &one.language)?;
        let window = one
            .window
            .map(|page| entry(page, "blocks", &one.language))
            .transpose()?;
        let picture = one
            .picture
            .map(|page| entry(page, "blocks", &one.language))
            .transpose()?;
        let entry = entry(one.entry, "blocks", &one.language)?;
        let starter = one
            .starter
            .map(|text| starter(text, &one.language))
            .transpose()?;
        Ok((
            one.language.clone(),
            Block {
                language: one.language,
                title,
                entry,
                window,
                picture,
                starter,
            },
        ))
    })?;
    let sheets = sheets::read(said.sheets, plugin, documents, permissions, &commands)?;
    let windowless = blocks.iter().all(|one| one.window.is_none());
    if let Some(bar) = bars.iter().find(|one| one.at == Bar::Block && windowless) {
        return Err(bad("bars", &bar.id, "no block of the plugin has a window"));
    }
    let create = create::read(said.create, &blocks)?;
    let trees = trees::read(said.trees, &commands)?;
    let cards = cards::read(said.cards, permissions)?;
    Ok(Contributes {
        commands,
        views,
        bars,
        blocks,
        settings,
        captures,
        sheets,
        create,
        trees,
        cards,
    })
}

/// A folder of Tisty's own a contribution stands in: one it knows, and that the plugin asks to read.
pub(crate) fn root_read(
    said: &str,
    permissions: &[Permission],
    kind: &'static str,
    key: &str,
) -> Result<Root, Refusal> {
    let root = Root::named(said)
        .ok_or_else(|| bad(kind, key, "its root is not a folder Tisty itself knows"))?;
    let read = permissions.iter().any(|one| {
        one.rule.id == "docs.read" && [Reach::Everything, Reach::Root(root)].contains(&one.reach)
    });
    match read {
        true => Ok(root),
        false => Err(bad(
            kind,
            key,
            "it stands in a folder the plugin does not ask to read",
        )),
    }
}

pub(crate) fn keyed<S, T>(
    said: Vec<S>,
    kind: &'static str,
    most: usize,
    one: impl Fn(S) -> Result<(String, T), Refusal>,
) -> Result<Vec<T>, Refusal> {
    if said.len() > most {
        return Err(Refusal::TooManyContributions { kind, most });
    }
    let mut seen = BTreeSet::new();
    let mut read = Vec::with_capacity(said.len());
    for each in said {
        let (key, value) = one(each)?;
        if !matches!(kind, "blocks" | "documents" | "sheets") && !key_well_formed(&key) {
            return Err(bad(
                kind,
                &key,
                "its id is not 1 to 40 lowercase letters, digits and single dashes",
            ));
        }
        if !seen.insert(key.clone()) {
            return Err(bad(kind, &key, "it is declared twice"));
        }
        read.push(value);
    }
    Ok(read)
}

pub(crate) fn bad(kind: &'static str, key: &str, why: &'static str) -> Refusal {
    Refusal::BadContribution {
        kind,
        key: key.to_owned(),
        why,
    }
}

/// Whether a title a plugin gives may be shown in Tisty's window: short, on one line, and hiding or reordering nothing.
pub(crate) fn title_fits(said: &str) -> bool {
    !said.trim().is_empty()
        && said.trim() == said
        && said.chars().count() <= LONGEST_TITLE
        && !said
            .chars()
            .any(|c| c.is_control() || hidden_or_reordering(c))
}

pub(crate) fn title(said: String, kind: &'static str, key: &str) -> Result<String, Refusal> {
    if title_fits(&said) {
        Ok(said)
    } else {
        Err(bad(
            kind,
            key,
            "its title is empty, too long or carries control characters",
        ))
    }
}

pub(crate) fn entry(said: String, kind: &'static str, key: &str) -> Result<String, Refusal> {
    let fine = said.len() <= LONGEST_ENTRY
        && said.ends_with(".html")
        && said.split('/').all(|segment| {
            !segment.is_empty()
                && !segment.starts_with('.')
                && segment
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
        });
    if fine {
        Ok(said)
    } else {
        Err(bad(
            kind,
            key,
            "its entry is not an .html page of the package",
        ))
    }
}

pub(crate) fn key_well_formed(key: &str) -> bool {
    (1..=LONGEST_KEY).contains(&key.len())
        && key.starts_with(|c: char| c.is_ascii_lowercase())
        && !key.ends_with('-')
        && !key.contains("--")
        && key
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

fn starter(said: String, language: &str) -> Result<String, Refusal> {
    let fences = |line: &str| {
        let line = line.trim_start();
        line.starts_with("```") || line.starts_with("~~~")
    };
    let odd = |c: char| (c.is_control() && c != '\n' && c != '\t') || hidden_or_reordering(c);
    let fine = !said.trim().is_empty()
        && said.chars().count() <= LONGEST_STARTER
        && !said.chars().any(odd)
        && !said.lines().any(fences);
    match fine {
        true => Ok(said.trim_end_matches('\n').to_owned()),
        false => Err(bad(
            "blocks",
            language,
            "its starter is empty, too long, or carries a fence or control characters",
        )),
    }
}

// Named after the plugin, a block never takes over a language Tisty or another plugin draws; the one Tisty
// hands over is judged by who reviewed the plugin, which a manifest does not say.
fn language_well_formed(language: &str, plugin: &str) -> bool {
    if fences::never_handed(language) || languages::coloured(language) {
        return false;
    }
    if language == fences::MERMAID {
        return true;
    }
    match language.split_once(':') {
        None => language == plugin,
        Some((owner, name)) => owner == plugin && key_well_formed(name),
    }
}

#[cfg(test)]
#[path = "contributes_test.rs"]
mod tests;
