use std::path::Path;

use serde::Serialize;
use tisty_plugin::api::SERVED;
use tisty_plugin::approved::{self, is_turned_off};
use tisty_plugin::directory::Directory;
use tisty_plugin::locale::{FALLBACK, Locales, keywords, read};
use tisty_plugin::record::{Installed, Standing};

use super::asked::{Asked, granted, offered};
use super::{UNBACKED, code, provenance_name};
use crate::answers::directory::by_an_account;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Row {
    pub(super) id: String,
    pub(super) name: String,
    pub(super) version: String,
    pub(super) provenance: &'static str,
    pub(super) official: bool,
    pub(super) standing: &'static str,
    pub(super) why: Option<&'static str>,
    pub(super) about: Option<String>,
    pub(super) repository: Option<String>,
    pub(super) failed: bool,
    pub(super) stopped: bool,
    pub(super) turned_off: bool,
    pub(super) withdrawn: Option<Withdrawn>,
    /// What its package says of it; none when the package is no longer the one approved.
    pub(super) says: Option<Says>,
    pub(super) granted: Vec<Asked>,
    pub(super) off: Vec<Asked>,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Says {
    pub(super) description: String,
    pub(super) author: String,
    /// Whose it is in the signed directory, when it came from there.
    pub(super) account: Option<String>,
    pub(super) icon: Option<String>,
    pub(super) categories: Vec<String>,
    pub(super) keywords: Vec<String>,
}

/// What the directory said when it withdrew the version installed.
#[derive(Serialize)]
pub struct Withdrawn {
    reason: tisty_plugin::directory::Reason,
    why: String,
}

pub(super) fn standing(
    record: &Installed,
    community: bool,
    safe: bool,
    backed: bool,
) -> (&'static str, Option<&'static str>, Option<String>) {
    let own = record.standing(SERVED);
    if let Standing::Disabled(why) = own {
        let (why, about) = code(&why);
        return ("disabled", Some(why), about);
    }
    if !backed {
        return ("disabled", Some(UNBACKED), None);
    }
    if !record.is_official() && !community {
        return ("off", Some("communityOff"), None);
    }
    if safe && !record.came_with_tisty() {
        return ("safe", Some("safeStart"), None);
    }
    if let Standing::Short(_) = own {
        return ("short", None, None);
    }
    ("ready", None, None)
}

pub(super) fn row_of(
    cache: &Path,
    record: &Installed,
    community: bool,
    launches: &tisty_plugin::safe::Launches,
    health: &tisty_plugin::health::Marks,
    backed: bool,
    locales: &Locales,
) -> Row {
    let (standing, why, about) =
        match standing(record, community, launches.safe().is_some(), backed) {
            // Nothing backs what this Tisty cannot read either, and then nobody touched it: its author has to catch up.
            said @ (_, Some(UNBACKED), _) => {
                approved::refused(cache, record).map_or(said, |refused| {
                    let (why, about) = code(&refused);
                    ("disabled", Some(why), about)
                })
            }
            said => said,
        };
    let wont_open = standing == "disabled" && why != Some(UNBACKED) && !record.is_official();
    Row {
        id: record.id.clone(),
        name: record.name.clone(),
        version: record.version.clone(),
        provenance: provenance_name(record.provenance),
        official: record.is_official() && backed,
        standing,
        why,
        about,
        repository: wont_open
            .then(|| approved::repository(cache, record))
            .flatten(),
        failed: launches.failed(&record.id),
        stopped: health.stopped(&record.id).is_some(),
        turned_off: is_turned_off(cache, &record.id),
        says: None,
        withdrawn: health.withdrawn(record).map(|one| Withdrawn {
            reason: one.reason,
            why: one.why.clone(),
        }),
        granted: record.granted.iter().map(granted).collect(),
        off: record
            .off()
            .into_iter()
            .map(|one| offered(one, &record.stated, locales))
            .collect(),
    }
}

pub(super) fn says_of(
    cache: &Path,
    record: &Installed,
    directory: Option<&Directory>,
    tongue: &str,
) -> Option<Says> {
    let (manifest, package) = approved::package(cache, record)?;
    let locales = read(&manifest, &package).unwrap_or_default();
    let said = [tongue, FALLBACK]
        .into_iter()
        .find_map(|one| locales.get(one)?.description.clone());
    let keywords = keywords(&locales, &manifest.keywords, tongue).to_vec();
    let contributes = manifest.contributes;
    let icon = match contributes.views.into_iter().next() {
        Some(view) => Some(view.icon),
        None => contributes.bars.into_iter().find_map(|bar| bar.icon),
    };
    Some(Says {
        description: said.unwrap_or(manifest.description),
        author: manifest.author.name,
        account: directory
            .filter(|_| by_an_account(record))
            .and_then(|one| one.account_of(&record.id)),
        icon,
        categories: manifest.categories,
        keywords,
    })
}
