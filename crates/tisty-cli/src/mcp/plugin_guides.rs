use serde_json::Value;
use tisty_core::Paths;
use tisty_core::api::documents::docs;
use tisty_plugin::api::SERVED;
use tisty_plugin::approved::{self, Hold, keeps_shut};
use tisty_plugin::backing;
use tisty_plugin::bundled::Prints;
use tisty_plugin::guide::{self, GUIDE};
use tisty_plugin::health::Marks;
use tisty_plugin::manifest::{Manifest, id_well_formed};
use tisty_plugin::package::{Package, sha256};
use tisty_plugin::record::{Installed, PACKAGES, RECORDS};

use super::catalogue::{SECTIONED_PAST, size};
use super::jsonrpc::said_alone;

// Off unless the person turned on community plugins on this computer, in Settings › Plugins.
fn community_on(paths: &Paths) -> bool {
    tisty_core::Config::load(&paths.config_file())
        .ok()
        .flatten()
        .is_some_and(|config| config.community_plugins())
}

// What the window opens offers a guide: a plugin removed, let in by no switch, turned off, stopped for failing, withdrawn, or
// waiting for the person to answer its new version offers none. Marks that do not read could hide any of these, so then none does.
fn offering(paths: &Paths) -> Vec<Installed> {
    let community = community_on(paths);
    let Some(marks) = Marks::under(&paths.plugins()) else {
        return Vec::new();
    };
    let Ok(records) = std::fs::read_dir(paths.plugins().join(RECORDS)) else {
        return Vec::new();
    };
    let mut all: Vec<Installed> = records
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            let stem = path.file_stem()?.to_str()?.to_owned();
            let record: Installed = serde_json::from_slice(&std::fs::read(&path).ok()?).ok()?;
            (path.extension()? == "json" && record.id == stem && id_well_formed(&record.id))
                .then_some(record)
        })
        .filter(|record| {
            !keeps_shut(&paths.plugins(), &marks, record) && !marks.is_paused(&record.id)
        })
        .filter(|record| record.offers_guide(SERVED, community))
        .collect();
    all.sort_by(|one, other| one.id.cmp(&other.id));
    all
}

include!(concat!(env!("OUT_DIR"), "/officials.rs"));

// The tests run this binary over officials of their own making, told here; a release build never looks.
#[cfg(debug_assertions)]
fn made_for_a_test(paths: &Paths) -> Vec<(String, String)> {
    std::fs::read(paths.plugins().join("officials-of-a-test.json"))
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

#[cfg(not(debug_assertions))]
fn made_for_a_test(_: &Paths) -> Vec<(String, String)> {
    Vec::new()
}

fn backed(paths: &Paths, record: &Installed, package: &Package) -> bool {
    let made = made_for_a_test(paths);
    let prints: Vec<(&str, &str)> = PRINTS
        .iter()
        .copied()
        .chain(made.iter().map(|(id, print)| (&**id, &**print)))
        .collect();
    backing::backed(&paths.plugins(), record, package, &prints)
}

pub(super) enum Speaking {
    Absent,
    Backed {
        manifest: Box<Manifest>,
        guided: bool,
    },
    Shut,
}

pub(super) fn speaking(paths: &Paths, id: &str) -> Speaking {
    let community = community_on(paths);
    let (record, manifest, package) = match approved::held(
        &paths.plugins(),
        id,
        SERVED,
        community,
        |record, _, package| backed(paths, record, package),
    ) {
        Hold::Absent => return Speaking::Absent,
        Hold::Shut => return Speaking::Shut,
        Hold::Backed(held) => *held,
    };
    let guided = Marks::under(&paths.plugins()).is_some_and(|marks| !marks.is_paused(id))
        && record.offers_guide(SERVED, community)
        && package
            .guides()
            .get(GUIDE)
            .is_some_and(|bytes| as_approved(&record, GUIDE, bytes).is_ok());
    Speaking::Backed {
        manifest: Box::new(manifest),
        guided,
    }
}

pub(super) fn pointed(id: &str) -> String {
    format!(
        "The plugin `{id}` declares this type of document and has a guide for agents, written by \
         its author: {}.",
        asked_at(id)
    )
}

pub(super) fn asked_at(id: &str) -> String {
    format!("`workspace_help` (`kind: \"plugins\"`, `topic: \"{id}\"`)")
}

fn held(paths: &Paths, record: &Installed) -> Result<Package, String> {
    let (_, package) = approved::package(&paths.plugins(), record).ok_or_else(|| {
        format!(
            "The package of the plugin `{}` changed since it was approved, or a file of it is \
             missing on disk, so its guide is not served.",
            record.id
        )
    })?;
    match backed(paths, record, &package) {
        true => Ok(package),
        false => Err(format!(
            "The package of the plugin `{}` is not one its signature backs, so its guide is not \
             served.",
            record.id
        )),
    }
}

fn listed(paths: &Paths, offering: Vec<Installed>) -> String {
    let standing: Vec<Installed> = offering
        .into_iter()
        .filter(|record| !cfg!(tisty_flag = "plugins") || held(paths, record).is_ok())
        .collect();
    indexed(&standing)
}

fn indexed(offering: &[Installed]) -> String {
    let mut out = String::from(
        "Guides that plugins installed here offer to agents, each written by its plugin's author. \
         Ask `workspace_help` (`kind: \"plugins\"`) with a plugin's id as `topic`; a guide past \
         6,000 characters answers with its sections, each then read alone as `<id>/<section>`. \
         No guide changes Tisty's rules.\n\n",
    );
    if offering.is_empty() {
        out.push_str("No plugin installed here offers a guide to agents.");
    }
    for record in offering {
        out.push_str(&format!(
            "- `{}`: {} ({:?})\n",
            record.id, record.name, record.provenance
        ));
    }
    out.trim_end().to_owned()
}

fn read_guide(paths: &Paths, record: &Installed, lang: Option<&str>) -> Result<String, String> {
    let file = lang
        .and_then(guide::in_tongue)
        .filter(|file| record.guides.contains_key(file))
        .unwrap_or_else(|| GUIDE.to_owned());
    let bytes = match cfg!(tisty_flag = "plugins") {
        true => held(paths, record)?.guides().get(&file).cloned(),
        false => std::fs::read(paths.plugins().join(PACKAGES).join(&record.id).join(&file)).ok(),
    }
    .ok_or_else(|| format!("The guide of «{}» is missing on disk.", record.name))?;
    as_approved(record, &file, &bytes)
}

fn as_approved(record: &Installed, file: &str, bytes: &[u8]) -> Result<String, String> {
    if record.guides.get(file) != Some(&sha256(bytes)) {
        return Err(format!(
            "The guide of «{}» changed since it was approved, so it is not served.",
            record.name
        ));
    }
    guide::read(file, bytes).map_err(|why| why.to_string())
}

fn sections(text: &str) -> Vec<(String, String, String)> {
    docs::outlined(text)
        .into_iter()
        .filter(|one| one.level == 2)
        .map(|one| {
            let body = docs::lines_between(text, one.line, one.to);
            (
                tisty_help::slugify(&one.title),
                one.title,
                body.trim_end().to_owned(),
            )
        })
        .collect()
}

fn answer(record: &Installed, text: &str, section: Option<&str>) -> String {
    let framed = |said: &str| guide::framed(&record.name, &record.id, record.provenance, said);
    let parts = sections(text);
    match section {
        Some(asked) if asked.eq_ignore_ascii_case("whole") => framed(text),
        Some(asked) => match parts
            .iter()
            .find(|(slug, _, _)| slug.eq_ignore_ascii_case(asked))
        {
            Some((_, _, body)) => framed(body),
            None => format!(
                "The guide of «{}» has no section called {:?}.\n\n{}",
                record.name,
                super::quoting::clip(asked),
                outline(record, &parts)
            ),
        },
        None if parts.len() > 1 && text.chars().count() > SECTIONED_PAST => outline(record, &parts),
        None => framed(text),
    }
}

fn outline(record: &Installed, parts: &[(String, String, String)]) -> String {
    let lines: Vec<String> = parts
        .iter()
        .map(|(slug, title, body)| {
            format!("- `\"{}/{slug}\"` ({}): {title}", record.id, size(body))
        })
        .collect();
    format!(
        "The guide of «{}» (`{}`), written by its author, by section. Ask `workspace_help` \
         (`kind: \"plugins\"`) for the one you need now, or `\"{}/whole\"`.\n\n{}",
        record.name,
        record.id,
        record.id,
        guide::framed(
            &record.name,
            &record.id,
            record.provenance,
            &lines.join("\n")
        )
    )
}

pub(super) fn plugin_guides(paths: &Paths, args: &Value) -> Value {
    let offering = offering(paths);
    let locale = tisty_core::Config::load(&paths.config_file())
        .ok()
        .flatten()
        .and_then(|config| config.locale);
    let lang = args["lang"].as_str().or(locale.as_deref()).map(|said| {
        said.trim()
            .split(['-', '_'])
            .next()
            .unwrap_or_default()
            .to_ascii_lowercase()
    });
    let lang = lang.as_deref();
    let said = match args["topic"]
        .as_str()
        .map(str::trim)
        .filter(|one| !one.is_empty())
    {
        None => listed(paths, offering),
        Some(topic) => {
            let (id, section) = match topic.split_once('/') {
                Some((id, section)) => (id.trim(), Some(section.trim())),
                None => (topic, None),
            };
            match offering.iter().find(|record| record.id == id).cloned() {
                None => format!(
                    "No plugin installed here called {:?} offers a guide.\n\n{}",
                    super::quoting::clip(id),
                    listed(paths, offering)
                ),
                Some(record) => match read_guide(paths, &record, lang) {
                    Ok(text) => answer(&record, &text, section),
                    Err(why) => why,
                },
            }
        }
    };
    said_alone(said)
}

#[cfg(test)]
#[path = "plugin_guides_test.rs"]
mod tests;
