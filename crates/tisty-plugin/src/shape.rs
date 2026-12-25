use std::collections::BTreeMap;

use schemars::generate::SchemaSettings;
use serde_json::{Map, Value, json};
use tisty_markdown::vocab;

use crate::archive::LIMITS;
use crate::bridge::served;
use crate::contributes::ICONS;
use crate::documents::INDICES;
use crate::going::{Going, IN_MANIFEST};
use crate::guide::TONGUES;
use crate::libraries::SHARED;
use crate::manifest::Said;
use crate::permission::{EVENTS, Narrowing, Rule, TABLE};
use crate::theme::Token;
use crate::{
    RESERVED_IDS, RESERVED_PREFIX, ahead, bars, capture, cards, classified, contributes, create,
    documents, libraries, license, manifest, settings, sheets, targets, trees, views,
};

const PLATFORMS: [&str; 3] = ["windows", "macos", "linux"];
const ROOTS: [&str; 1] = ["agents"];
const SETTINGS: [&str; 7] = [
    "toggle", "choice", "text", "number", "folder", "list", "secret",
];

/// What a manifest may say, told from what reads it, so that no later version takes less than one before.
pub(crate) fn told() -> Value {
    let settings = SchemaSettings::draft07().for_deserialize().with(|it| {
        it.inline_subschemas = true;
        it.meta_schema = None;
    });
    let fields = settings.into_generator().into_root_schema_for::<Said>();
    json!({
        "fields": fields,
        "words": words(),
        "refuses": refuses(),
        "limits": limits(),
        "permissions": permissions(),
        "going": going(IN_MANIFEST),
    })
}

fn going(all: &[(&'static str, Going)]) -> BTreeMap<&'static str, BTreeMap<&'static str, Going>> {
    let mut said: BTreeMap<_, BTreeMap<_, _>> = BTreeMap::new();
    for (of, one) in all {
        said.entry(*of).or_default().insert(one.name, *one);
    }
    said
}

fn first<T>(all: &[(&'static str, T)]) -> Vec<&'static str> {
    all.iter().map(|(word, _)| *word).collect()
}

fn words() -> Value {
    json!({
        "cardAhead": first(cards::AHEAD),
        "events": EVENTS,
        "folderHues": vocab::HUES,
        "folderIcons": vocab::ICONS,
        "icons": ICONS,
        "indices": INDICES,
        "libraries": SHARED.iter().map(|one| one.named).collect::<Vec<_>>(),
        "licenses": license::all(),
        "locales": TONGUES,
        "platforms": PLATFORMS,
        "roots": ROOTS,
        "settings": SETTINGS,
        "theme": Token::ALL.map(Token::name),
        "viewAhead": first(views::AHEAD),
        "viewHeaders": first(&views::HEADERS),
        "viewOpenings": first(&views::OPENINGS),
    })
}

// Lists of what is not taken: here one word more, and not one less, is what leaves a plugin out.
fn refuses() -> Value {
    json!({
        "ids": RESERVED_IDS,
        "idPrefixes": [RESERVED_PREFIX],
        "linkedEndings": targets::DENIED_ENDINGS,
        "linkedFiles": targets::DENIED,
        "linkedFolders": targets::DENIED_FOLDERS,
    })
}

fn limits() -> Map<String, Value> {
    let all = [
        ("aboutCharacters", json!(classified::LONGEST_ABOUT)),
        ("actionsMost", json!(trees::MOST_ACTIONS)),
        ("addressCharacters", json!(manifest::LONGEST_ADDRESS)),
        ("aheadMost", json!(ahead::MOST_AHEAD)),
        ("barsMost", json!(bars::MOST)),
        ("blocksMost", json!(contributes::MOST_BLOCKS)),
        ("bundlesMost", json!(libraries::MOST_BUNDLED)),
        ("buttonsMost", json!(bars::MOST_BUTTONS)),
        ("captureCharacters", json!(capture::LONGEST)),
        ("capturesMost", json!(capture::MOST)),
        ("cardsMost", json!(cards::MOST)),
        ("categoriesMost", json!(classified::MOST_CATEGORIES)),
        ("categoryCharacters", json!(classified::LONGEST_CATEGORY)),
        ("commandsMost", json!(contributes::MOST_COMMANDS)),
        ("createMost", json!(create::MOST)),
        (
            "descriptionCharacters",
            json!(manifest::LONGEST_DESCRIPTION),
        ),
        ("documentsMost", json!(documents::MOST)),
        ("entryCharacters", json!(contributes::LONGEST_ENTRY)),
        ("fileBytes", json!(LIMITS.file_bytes)),
        ("files", json!(LIMITS.files)),
        ("folderCharacters", json!(create::LONGEST_FOLDER)),
        ("idCharacters", json!(manifest::LONGEST_ID)),
        ("keyCharacters", json!(contributes::LONGEST_KEY)),
        ("keywordCharacters", json!(classified::LONGEST_KEYWORD)),
        ("keywordsMost", json!(classified::MOST_KEYWORDS)),
        ("kindsMost", json!(bars::MOST_TYPES)),
        ("linkedMost", json!(targets::MOST)),
        ("nameCharacters", json!(manifest::LONGEST_NAME)),
        ("notesMost", json!(trees::MOST_NOTES)),
        ("optionsMost", json!(settings::MOST_OPTIONS)),
        ("packedBytes", json!(LIMITS.packed_bytes)),
        ("placeCharacters", json!(manifest::LONGEST_PLACE)),
        ("sectionsMost", json!(trees::MOST_SECTIONS)),
        ("settingHintCharacters", json!(settings::LONGEST_HINT)),
        ("settingNumberMost", json!(settings::LARGEST_NUMBER)),
        ("settingSecretCharacters", json!(settings::LONGEST_SECRET)),
        ("settingTextCharacters", json!(settings::LONGEST_TEXT)),
        ("settingTitleCharacters", json!(settings::LONGEST_TITLE)),
        ("settingsMost", json!(settings::MOST)),
        ("sheetMenuMost", json!(sheets::MOST_CHOICES)),
        ("sheetsMost", json!(sheets::MOST)),
        ("startBytes", json!(create::LONGEST_START)),
        ("starterCharacters", json!(contributes::LONGEST_STARTER)),
        ("startsMost", json!(create::MOST_STARTS)),
        ("statesMost", json!(trees::MOST_STATES)),
        ("titleCharacters", json!(contributes::LONGEST_TITLE)),
        ("tistyCharacters", json!(manifest::LONGEST_RANGE)),
        ("totalBytes", json!(LIMITS.total_bytes)),
        ("treesMost", json!(trees::MOST)),
        ("usesMost", json!(libraries::MOST_USED)),
        ("viewsMost", json!(contributes::MOST_VIEWS)),
        ("whyCharacters", json!(manifest::LONGEST_WHY)),
    ];
    all.into_iter()
        .map(|(name, most)| (name.to_owned(), most))
        .collect()
}

fn permissions() -> Map<String, Value> {
    TABLE
        .iter()
        .filter(|one| served(one.id))
        .map(|one| (one.id.to_owned(), permission(one)))
        .collect()
}

fn permission(rule: &Rule) -> Value {
    let mut said = json!({ "risk": rule.class.name() });
    if let Some(by) = rule.narrowing.field() {
        let needed = !matches!(
            rule.narrowing,
            Narrowing::OptionalList | Narrowing::OptionalFolder
        );
        said["reach"] = json!({ "by": by, "needed": needed });
    }
    for (key, holds) in [
        ("optionalOnly", rule.optional_only),
        ("changesTisty", rule.changes_tisty),
    ] {
        if holds {
            said[key] = json!(true);
        }
    }
    said
}

#[cfg(test)]
#[path = "shape_test.rs"]
mod tests;
