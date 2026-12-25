pub mod abouts;
pub mod ahead;
pub mod api;
pub mod approved;
pub mod archive;
pub mod backing;
pub mod bars;
pub mod bridge;
pub mod bundled;
pub mod calls;
pub mod capture;
pub mod cards;
pub mod classified;
pub mod compiled;
pub mod contributes;
pub mod create;
pub mod directory;
pub mod documents;
pub mod fences;
pub mod frame;
#[cfg(feature = "contract")]
pub mod going;
pub mod guide;
pub mod health;
pub mod install;
pub mod keys;
pub mod libraries;
pub mod license;
pub mod locale;
pub mod manifest;
pub mod names;
pub mod own;
pub mod package;
pub mod permission;
pub mod published;
pub mod record;
pub mod runs;
pub mod safe;
#[cfg(test)]
#[path = "samples_test.rs"]
mod samples;
pub mod sealed;
pub mod settings;
#[cfg(feature = "contract")]
mod shape;
pub mod share;
pub mod sheets;
pub mod targets;
pub mod theme;
pub mod trees;
pub mod trust;
pub mod untouchable;
pub mod update;
pub mod views;

use std::collections::BTreeMap;

use semver::Version;

use crate::manifest::{Manifest, Permission};
use crate::package::Package;
use crate::permission::Class;
use crate::runs::{Here, Stated};
use crate::trust::{Provenance, SealFault, Vouched};

// Ids of Tisty's own plugins: anyone else claiming one would pass for them.
pub const RESERVED_IDS: &[&str] = &["tisty", "agents", "brainsty", "diary", "ideas", "diagrams"];
/// How the id of any other plugin of Tisty's own starts, so that one that comes later takes nobody's.
pub const RESERVED_PREFIX: &str = "tisty-";

/// An id only a plugin of Tisty's own may have.
pub fn reserved(id: &str) -> bool {
    RESERVED_IDS.contains(&id) || id.starts_with(RESERVED_PREFIX)
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Refusal {
    #[error("the .zip cannot be read: {0}")]
    ArchiveUnreadable(String),
    #[error("the .zip holds a link, {0}, and a plugin carries only files")]
    ArchiveLink(String),
    #[error("the .zip is past the {0} limit")]
    ArchiveTooBig(&'static str),
    #[error("the package has no manifest.json, or it does not match its own entry")]
    NoManifest,
    #[error("the package names a path that cannot be a file under its folder: {0}")]
    BadPath(String),
    #[error("two paths of the package are the same file on Windows: {0}")]
    SamePath(String),
    #[error("the package's hash of {0} is not a sha256")]
    BadHash(String),
    #[error("the manifest cannot be read: {0}")]
    Unreadable(String),
    #[error("the manifest does not say {0}")]
    MissingField(String),
    #[error("the manifest's {0} is not one Tisty takes")]
    BadField(&'static str),
    #[error("the license {0:?} is not one a plugin or what it bundles may be under")]
    BadLicense(String),
    #[error("Tisty brings no library called {0:?}")]
    UnknownLibrary(String),
    #[error(
        "Tisty lends {library} only to a plugin that draws its {fence} blocks: this one carries its own copy, under bundles"
    )]
    NotLent {
        library: &'static str,
        fence: &'static str,
    },
    #[error("the package bundles {0}, which Tisty lends it: it is declared in uses instead")]
    BundlesShared(String),
    #[error("the plugin bundles libraries and does not ask for libraries.bundled")]
    BundlesUnasked,
    #[error("the id {0:?} is not 3 to 40 lowercase letters, digits and single dashes")]
    BadId(String),
    #[error("the name {0:?} is empty, too long or carries control characters")]
    BadName(String),
    #[error("the description is empty, too long or carries control characters")]
    BadDescription,
    #[error("the version {0:?} is not SemVer")]
    BadVersion(String),
    #[error("the api {0:?} is not a plain SemVer version")]
    ApiUnreadable(String),
    #[error("the plugin was made for major {} of the api, which this Tisty no longer serves", .0.major)]
    ApiMajor(Version),
    #[error("the api {0} is newer than this Tisty")]
    ApiAhead(Version),
    #[error("the plugin runs on Tisty {0} or newer, and this one is older")]
    OtherTisty(String),
    #[error(
        "the manifest's tisty says only the first Tisty the plugin runs on, as \">=1.61.0\", and {0:?} is not that: every later one with the same major number runs it too"
    )]
    TistyEnds(String),
    #[error("the plugin runs on {0}, not on this system")]
    OtherSystem(String),
    #[error("Tisty has no permission called {0:?}")]
    UnknownPermission(String),
    #[error("the id {0:?} belongs to a plugin of Tisty, which comes only in its installer")]
    ReservedId(String),
    #[error("the name {0:?} could pass for Tisty or for one of its own plugins")]
    TistysName(String),
    #[error("the fence {0} is drawn only by a plugin Tisty reviewed")]
    ReviewedFence(&'static str),
    #[error("{0} can only be asked for as optional")]
    MustBeOptional(String),
    #[error("{id} does not take or is missing {field}")]
    Unfitting { id: String, field: &'static str },
    #[error("the host {0:?} is not a plain lowercase name, or it is repeated")]
    BadHost(String),
    #[error(
        "the file outside Tisty {0:?} is no pattern Tisty takes, names a file no plugin reaches, or is repeated"
    )]
    BadTarget(String),
    #[error(
        "the files outside Tisty {0:?} are in Tisty's own folders, which no plugin reaches this way"
    )]
    OwnFolder(String),
    #[error("the plugin names more than {0} files outside Tisty")]
    TooManyTargets(usize),
    #[error("{0} is asked for twice")]
    Repeated(String),
    #[error("the theme sets no token")]
    EmptyTheme,
    #[error("Tisty has no theme token called {0:?}")]
    UnknownToken(String),
    #[error("{token} in {mode} is not a #rrggbb colour, or its alpha does not fit the token")]
    BadColor {
        mode: &'static str,
        token: &'static str,
    },
    #[error("the {0} theme sets only part of the surfaces, text and accent, which go together")]
    PartPalette(&'static str),
    #[error("{text} does not read on {surface} in the {mode} theme")]
    LowContrast {
        mode: &'static str,
        text: &'static str,
        surface: &'static str,
    },
    #[error("{0} is risky or critical and its warning was not accepted")]
    WarningUnread(String),
    #[error("{0} is installed already: it changes through an update")]
    AlreadyInstalled(String),
    #[error("{0} was not declared as an optional permission within the ceiling")]
    NotOffered(String),
    #[error("the update is for {0}, not for the plugin installed")]
    OtherPlugin(String),
    #[error("the update's version {0} is not newer than the one installed")]
    NotNewer(String),
    #[error("the update comes from {incoming:?}, below the {installed:?} it was installed from")]
    LowerProvenance {
        installed: Provenance,
        incoming: Provenance,
    },
    #[error("the update is by {0}, not by the author of the plugin installed")]
    OtherAuthor(String),
    #[error("the package's seal does not hold: {0:?}")]
    Seal(SealFault),
    #[error("{id} is required and {} is above what a {provenance:?} plugin may ask for", class.name())]
    OverCeiling {
        id: String,
        class: Class,
        provenance: Provenance,
    },
    #[error("this version of Tisty does not offer the permission {0} yet")]
    NotYet(String),
    #[error("mcp.guide is asked for and the package has no guide.md")]
    GuideMissing,
    #[error("the package carries a guide and does not ask for mcp.guide")]
    GuideUnasked,
    #[error("{file} cannot be what a new block starts from: {why}")]
    BadStart { file: String, why: &'static str },
    #[error("{file} cannot be a guide: {why}")]
    BadGuide { file: String, why: &'static str },
    #[error("{file} cannot be read as the plugin's words: {why}")]
    BadLocale { file: String, why: &'static str },
    #[error("the plugin adds {kind} and does not ask for {permission}")]
    ContributionUnasked {
        kind: &'static str,
        permission: &'static str,
    },
    #[error("the plugin adds more than {most} {kind}")]
    TooManyContributions { kind: &'static str, most: usize },
    #[error("{key} of its {kind} cannot be added: {why}")]
    BadContribution {
        kind: &'static str,
        key: String,
        why: &'static str,
    },
    #[error("the package has no {0}, which its manifest opens")]
    EntryMissing(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Admission {
    manifest: Manifest,
    provenance: Provenance,
    sealed_by: Option<String>,
    print: String,
    guides: BTreeMap<String, String>,
    locales: locale::Locales,
    offered: Vec<Permission>,
    withheld: Vec<Permission>,
}

impl Admission {
    pub fn manifest(&self) -> &Manifest {
        &self.manifest
    }

    pub fn provenance(&self) -> Provenance {
        self.provenance
    }

    pub fn sealed_by(&self) -> Option<&str> {
        self.sealed_by.as_deref()
    }

    pub fn print(&self) -> &str {
        &self.print
    }

    pub fn guides(&self) -> &BTreeMap<String, String> {
        &self.guides
    }

    pub fn locales(&self) -> &locale::Locales {
        &self.locales
    }

    pub fn offered(&self) -> &[Permission] {
        &self.offered
    }

    pub fn is_official(&self) -> bool {
        is_official(&self.manifest.id, self.provenance)
    }

    pub fn came_with_tisty(&self) -> bool {
        came_with_tisty(&self.manifest.id, self.provenance)
    }

    pub fn required(&self) -> impl Iterator<Item = &Permission> {
        self.offered.iter().filter(|one| one.required)
    }

    pub fn optional(&self) -> impl Iterator<Item = &Permission> {
        self.offered.iter().filter(|one| !one.required)
    }

    pub fn withheld(&self) -> &[Permission] {
        &self.withheld
    }
}

/// Made by Tisty: it wears the mark and needs no switch for the community's, and nothing else follows from it.
pub(crate) fn is_official(id: &str, provenance: Provenance) -> bool {
    reserved(id) && provenance == Provenance::ReviewedToChangeTisty
}

/// One of those the installer carries, whichever version of it is here, which alone share Tisty's process and are told apart when something fails.
pub(crate) fn came_with_tisty(id: &str, provenance: Provenance) -> bool {
    bundled::OFFICIALS.contains(&id) && is_official(id, provenance)
}

fn names_of<'a>(
    manifest: &'a Manifest,
    locales: &'a locale::Locales,
) -> impl Iterator<Item = &'a str> {
    let said = locales.values().filter_map(|one| one.name.as_deref());
    // Tisty writes the title of a block at the head of its window, where its own name would stand.
    let blocks = manifest.contributes.blocks.iter();
    let titles = locales.values().flat_map(|one| one.blocks.values());
    std::iter::once(manifest.name.as_str())
        .chain(said)
        .chain(blocks.map(|one| one.title.as_str()))
        .chain(titles.map(String::as_str))
}

pub fn admit(package: &Package, vouched: impl Into<Vouched>) -> Result<Admission, Refusal> {
    admit_on(package, vouched, &Here::now())
}

/// As `admit`, for a Tisty and a system other than these: a plugin is checked on one it may not run on.
pub fn admit_on(
    package: &Package,
    vouched: impl Into<Vouched>,
    here: &Here,
) -> Result<Admission, Refusal> {
    let manifest = manifest::read(package.manifest()).map_err(|why| match why {
        Refusal::BadLicense(_) => {
            manifest::made_for_a_later_tisty(package.manifest(), here).unwrap_or(why)
        }
        _ => why,
    })?;
    let Vouched { provenance, by } = vouched.into();
    if reserved(&manifest.id) && !is_official(&manifest.id, provenance) {
        return Err(Refusal::ReservedId(manifest.id));
    }
    Stated::of(&manifest).fits(here)?;
    if fences::claims(&manifest.contributes) && !fences::may_claim(provenance) {
        return Err(Refusal::ReviewedFence(fences::MERMAID));
    }
    let guides = guides(&manifest, package)?;
    let locales = locale::read(&manifest, package)?;
    if !is_official(&manifest.id, provenance)
        && let Some(name) = names_of(&manifest, &locales).find(|one| names::passes_for_tistys(one))
    {
        return Err(Refusal::TistysName(name.to_owned()));
    }
    create::judged(&manifest, package)?;
    if let Some(missing) = manifest
        .entries()
        .into_iter()
        .find(|entry| !package.files().contains_key(*entry))
    {
        return Err(Refusal::EntryMissing(missing.to_owned()));
    }
    let mut offered = Vec::new();
    let mut withheld = Vec::new();
    let mut unserved = None;
    for permission in &manifest.permissions {
        let id = permission.rule.id;
        let allowed = provenance.allows(permission.rule);
        match (allowed, bridge::served(id), permission.required) {
            (true, true, _) => offered.push(permission.clone()),
            (false, _, true) => {
                return Err(Refusal::OverCeiling {
                    id: id.to_owned(),
                    class: permission.rule.class,
                    provenance,
                });
            }
            (_, false, _) => unserved = unserved.or(Some(id)),
            (false, true, false) => withheld.push(permission.clone()),
        }
    }
    if let Some(id) = unserved {
        return Err(Refusal::NotYet(id.to_owned()));
    }
    Ok(Admission {
        manifest,
        provenance,
        sealed_by: by,
        print: package.print(),
        guides,
        locales,
        offered,
        withheld,
    })
}

fn guides(manifest: &Manifest, package: &Package) -> Result<BTreeMap<String, String>, Refusal> {
    let guides: BTreeMap<String, String> = package
        .files()
        .iter()
        .filter(|(path, _)| guide::is_guide(path))
        .map(|(path, print)| (path.clone(), print.clone()))
        .collect();
    let asked = manifest
        .permissions
        .iter()
        .any(|one| one.rule.id == guide::PERMISSION);
    if !asked && !guides.is_empty() {
        return Err(Refusal::GuideUnasked);
    }
    if asked && !guides.contains_key(guide::GUIDE) {
        return Err(Refusal::GuideMissing);
    }
    for file in guides.keys() {
        let bytes = package.guides().get(file).ok_or(Refusal::BadGuide {
            file: file.clone(),
            why: "not read with the package",
        })?;
        guide::read(file, bytes)?;
    }
    Ok(guides)
}

#[cfg(test)]
#[path = "lib_test.rs"]
mod tests;

#[cfg(test)]
#[path = "officials_test.rs"]
mod officials;
