use std::collections::BTreeSet;

use semver::{Op, Version, VersionReq};
use serde::{Deserialize, Serialize};

use crate::Refusal;
use crate::api;
use crate::bars;
use crate::classified;
use crate::contributes::{self, Contributes, MAIN_ENTRY, SaidContributes, key_well_formed};
use crate::documents::{self, DocumentType, SaidDocument};
use crate::libraries::{self, Bundled, Library, SHARED, SaidBundled};
use crate::license;
use crate::permission::{EVENTS, Narrowing, Rule, rule_of};
use crate::runs::{Here, Platform, Stated};
use crate::share;
use crate::targets;
use crate::theme::{self, SaidTheme, Theme};

pub(crate) const LONGEST_ID: usize = 40;
pub(crate) const LONGEST_NAME: usize = 60;
pub(crate) const LONGEST_DESCRIPTION: usize = 300;
pub(crate) const LONGEST_WHY: usize = 200;
pub(crate) const LONGEST_RANGE: usize = 60;
pub(crate) const LONGEST_ADDRESS: usize = 300;
pub(crate) const LONGEST_PLACE: usize = 200;
const LONGEST_HOST: usize = 253;
pub const DIARY: &str = "diary";
const WRITE: &str = "docs.write";
const LINKED: &str = "linked.";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Manifest {
    pub id: String,
    pub name: String,
    pub version: Version,
    pub api: Version,
    pub description: String,
    /// What it is filed under, of what this Tisty knows.
    pub categories: Vec<String>,
    /// The words it is found by.
    pub keywords: Vec<String>,
    /// What it says of itself at length: its author's own words, always shown as plain text.
    pub about: Option<String>,
    pub author: Author,
    pub repository: String,
    pub license: String,
    /// The first Tisty it runs on.
    pub tisty: VersionReq,
    pub platforms: Vec<Platform>,
    pub permissions: Vec<Permission>,
    /// The libraries it takes from Tisty's one copy, as `name@major`.
    pub uses: Vec<String>,
    /// The production libraries it carries in its own package.
    pub bundles: Vec<Bundled>,
    pub linked: Vec<String>,
    /// Its page out of sight stays open while nobody uses it, where Tisty closes any other.
    pub awake: bool,
    pub theme: Option<Theme>,
    pub contributes: Contributes,
    /// The types of document it declares, which give it no reach over them.
    pub documents: Vec<DocumentType>,
}

impl Manifest {
    /// The pages Tisty opens: those it adds, and the one out of sight for what runs there or stays awake.
    pub fn entries(&self) -> BTreeSet<&str> {
        let mut entries = self.contributes.entries();
        if self.awake {
            entries.insert(MAIN_ENTRY);
        }
        entries
    }

    pub fn asks_once(&self, id: &str) -> bool {
        self.permissions
            .iter()
            .filter(|one| one.rule.id == id)
            .count()
            < 2
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Author {
    pub name: String,
    pub url: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Permission {
    pub rule: &'static Rule,
    pub required: bool,
    pub why: String,
    pub reach: Reach,
}

/// A folder at the top that Tisty itself knows, whatever its id is on each computer: never a name someone could give another.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Root {
    Agents,
}

impl Root {
    pub(crate) fn named(said: &str) -> Option<Self> {
        (said == "agents").then_some(Self::Agents)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Reach {
    Everything,
    List(String),
    Folder(String),
    Diary,
    Root(Root),
    Type(String),
    Hosts(Vec<String>),
    Event(String),
}

#[derive(Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub(crate) struct Said {
    #[cfg_attr(feature = "contract", schemars(required))]
    id: Option<String>,
    #[cfg_attr(feature = "contract", schemars(required))]
    name: Option<String>,
    #[cfg_attr(feature = "contract", schemars(required))]
    version: Option<String>,
    #[cfg_attr(feature = "contract", schemars(required))]
    api: Option<String>,
    #[cfg_attr(feature = "contract", schemars(required))]
    description: Option<String>,
    #[serde(default)]
    categories: Vec<String>,
    #[serde(default)]
    keywords: Vec<String>,
    #[serde(default)]
    about: Option<String>,
    #[cfg_attr(feature = "contract", schemars(required))]
    author: Option<SaidAuthor>,
    #[cfg_attr(feature = "contract", schemars(required))]
    repository: Option<String>,
    #[cfg_attr(feature = "contract", schemars(required))]
    license: Option<String>,
    #[cfg_attr(feature = "contract", schemars(required))]
    tisty: Option<String>,
    #[cfg_attr(feature = "contract", schemars(required))]
    platforms: Option<Vec<String>>,
    #[cfg_attr(feature = "contract", schemars(required))]
    permissions: Option<Vec<SaidPermission>>,
    #[serde(default)]
    uses: Vec<String>,
    #[serde(default)]
    bundles: Vec<SaidBundled>,
    #[serde(default)]
    linked: Option<Vec<String>>,
    #[serde(default)]
    awake: bool,
    #[serde(default)]
    theme: Option<SaidTheme>,
    #[cfg_attr(feature = "contract", schemars(required))]
    contributes: Option<SaidContributes>,
    #[serde(default)]
    documents: Vec<SaidDocument>,
}

#[derive(Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
struct SaidAuthor {
    #[cfg_attr(feature = "contract", schemars(required))]
    name: Option<String>,
    #[cfg_attr(feature = "contract", schemars(required))]
    url: Option<String>,
}

#[derive(Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
struct SaidPermission {
    id: String,
    required: bool,
    #[cfg_attr(feature = "contract", schemars(required))]
    why: Option<String>,
    #[serde(default)]
    list: Option<String>,
    #[serde(default)]
    folder: Option<String>,
    #[serde(default)]
    root: Option<String>,
    #[serde(default)]
    hosts: Option<Vec<String>>,
    #[serde(default)]
    event: Option<String>,
    #[serde(default)]
    kind: Option<String>,
}

pub fn read(bytes: &[u8]) -> Result<Manifest, Refusal> {
    read_with(bytes, SHARED)
}

/// One already approved, read as it opens again. The colours of Tisty its theme is told apart from may have changed since,
/// and then it goes without its theme.
pub fn read_again(bytes: &[u8]) -> Result<Manifest, Refusal> {
    judged(bytes, SHARED, theme::read_again)
}

pub(crate) fn read_with(bytes: &[u8], shared: &[Library]) -> Result<Manifest, Refusal> {
    judged(bytes, shared, |said| theme::read(said).map(Some))
}

fn judged(
    bytes: &[u8],
    shared: &[Library],
    themed: impl Fn(SaidTheme) -> Result<Option<Theme>, Refusal>,
) -> Result<Manifest, Refusal> {
    made_for(bytes)?;
    let said: Said =
        serde_json::from_slice(bytes).map_err(|e| Refusal::Unreadable(e.to_string()))?;
    let id = required(said.id, "id")?;
    if !id_well_formed(&id) {
        return Err(Refusal::BadId(id));
    }
    let name = required(said.name, "name")?;
    if !text_well_formed(&name, LONGEST_NAME) {
        return Err(Refusal::BadName(name));
    }
    let version = required(said.version, "version")?;
    let version = Version::parse(&version).map_err(|_| Refusal::BadVersion(version))?;
    let api = api::served(&required(said.api, "api")?)?;
    let description = required(said.description, "description")?;
    if !text_well_formed(&description, LONGEST_DESCRIPTION) {
        return Err(Refusal::BadDescription);
    }
    let categories =
        classified::categories(said.categories).ok_or(Refusal::BadField("categories"))?;
    if !classified::keywords_well_formed(&said.keywords) {
        return Err(Refusal::BadField("keywords"));
    }
    if said
        .about
        .as_deref()
        .is_some_and(|one| !classified::about_well_formed(one))
    {
        return Err(Refusal::BadField("about"));
    }
    let author = author(required(said.author, "author")?)?;
    let repository = address(required(said.repository, "repository")?, "repository")?;
    let license = license::read(required(said.license, "license")?)?;
    let tisty = tisty(&required(said.tisty, "tisty")?)?;
    let platforms = platforms(&required(said.platforms, "platforms")?)?;
    let asked = required(said.permissions, "permissions")?;
    let contributes = required(said.contributes, "contributes")?;
    let mut seen = BTreeSet::new();
    let mut permissions = Vec::with_capacity(asked.len());
    for one in asked {
        let permission = permission(one)?;
        let reach = match &permission.reach {
            Reach::Hosts(_) => Reach::Everything,
            other => other.clone(),
        };
        if !seen.insert((permission.rule.id, reach)) {
            return Err(Refusal::Repeated(permission.rule.id.to_owned()));
        }
        permissions.push(permission);
    }
    let linked = linked(&permissions, said.linked.as_deref())?;
    // What is shared goes through its page whenever Tisty asks, so that page never closes.
    let awake = said.awake || permissions.iter().any(|one| one.rule.id == share::PROVIDER);
    let uses = libraries::uses(said.uses, shared)?;
    let bundles = libraries::bundles(said.bundles, &permissions)?;
    let theme = said.theme.map(themed).transpose()?.flatten();
    let documents = documents::read(said.documents, &id)?;
    let contributes = contributes::read(contributes, &id, &permissions, &documents)?;
    libraries::lent(&uses, &bundles, &contributes.blocks, shared)?;
    if let Some(bar) = bars::typeless(&contributes.bars, &documents) {
        return Err(contributes::bad(
            "bars",
            bar,
            "its `when` names a type the plugin does not declare",
        ));
    }
    Ok(Manifest {
        id,
        name,
        version,
        api,
        description,
        categories,
        keywords: said.keywords,
        about: said.about,
        author,
        repository,
        license,
        tisty,
        platforms,
        permissions,
        uses,
        bundles,
        linked,
        awake,
        theme,
        contributes,
        documents,
    })
}

#[derive(Deserialize)]
struct MadeFor {
    api: Option<String>,
}

// Read alone and first: one made for a newer API may carry what this Tisty cannot read, and it is not broken for that.
fn made_for(bytes: &[u8]) -> Result<(), Refusal> {
    let Ok(MadeFor { api: Some(said) }) = serde_json::from_slice(bytes) else {
        return Ok(());
    };
    match api::served(&said) {
        Err(why @ (Refusal::ApiAhead(_) | Refusal::ApiMajor(_))) => Err(why),
        _ => Ok(()),
    }
}

#[derive(Deserialize)]
struct Since {
    tisty: String,
}

/// Read alone, for one under a licence this Tisty does not know: a later one may, and then it is this Tisty that is old.
pub(crate) fn made_for_a_later_tisty(bytes: &[u8], here: &Here) -> Option<Refusal> {
    let Since { tisty: said } = serde_json::from_slice(bytes).ok()?;
    let stated = Stated {
        tisty: Some(tisty(&said).ok()?),
        ..Stated::default()
    };
    stated.fits(here).err()
}

#[derive(Deserialize)]
struct Kept {
    repository: String,
}

/// Where its author keeps it, read alone: a plugin this Tisty no longer opens still says where a newer one may be.
pub fn repository(bytes: &[u8]) -> Option<String> {
    let Kept { repository } = serde_json::from_slice(bytes).ok()?;
    address(repository, "repository").ok()
}

#[derive(Deserialize)]
struct Signed {
    author: Named,
}

#[derive(Deserialize)]
struct Named {
    name: String,
}

/// Who made it, read alone for the same reason.
pub fn author_name(bytes: &[u8]) -> Option<String> {
    let Signed { author } = serde_json::from_slice(bytes).ok()?;
    text_well_formed(&author.name, LONGEST_NAME).then_some(author.name)
}

// Said by name, so whoever wrote the manifest knows what to add.
pub(crate) fn required<T>(said: Option<T>, field: &str) -> Result<T, Refusal> {
    said.ok_or_else(|| Refusal::MissingField(field.to_owned()))
}

fn author(said: SaidAuthor) -> Result<Author, Refusal> {
    let name = required(said.name, "author.name")?;
    if !text_well_formed(&name, LONGEST_NAME) {
        return Err(Refusal::BadField("author.name"));
    }
    Ok(Author {
        name,
        url: address(required(said.url, "author.url")?, "author.url")?,
    })
}

// An https page on a plain name, with no user or port that could make it read as another.
fn address(said: String, field: &'static str) -> Result<String, Refusal> {
    let fits = said.len() <= LONGEST_ADDRESS
        && said
            .chars()
            .all(|c| c.is_ascii_graphic() && !"\"<>\\^`{|}".contains(c))
        && said.strip_prefix("https://").is_some_and(|rest| {
            host_well_formed(rest.split(['/', '?', '#']).next().unwrap_or_default())
        });
    if fits {
        Ok(said)
    } else {
        Err(Refusal::BadField(field))
    }
}

// From when, never until when: any end would turn the plugin off as Tisty updates, with the API it was made for still served.
pub(crate) fn tisty(said: &str) -> Result<VersionReq, Refusal> {
    let asked = VersionReq::parse(said)
        .ok()
        .filter(|_| said.len() <= LONGEST_RANGE)
        .ok_or(Refusal::BadField("tisty"))?;
    match asked.comparators.as_slice() {
        [first] if first.op == Op::GreaterEq => Ok(asked),
        _ => Err(Refusal::TistyEnds(said.to_owned())),
    }
}

fn platforms(said: &[String]) -> Result<Vec<Platform>, Refusal> {
    let mut platforms = Vec::with_capacity(said.len());
    for one in said {
        match Platform::named(one) {
            Some(platform) if !platforms.contains(&platform) => platforms.push(platform),
            _ => return Err(Refusal::BadField("platforms")),
        }
    }
    if platforms.is_empty() {
        return Err(Refusal::BadField("platforms"));
    }
    Ok(platforms)
}

// The files outside Tisty every `linked.*` permission reaches, named once for all of them.
fn linked(permissions: &[Permission], said: Option<&[String]>) -> Result<Vec<String>, Refusal> {
    let asked = permissions
        .iter()
        .find(|one| one.rule.id.starts_with(LINKED));
    match (asked, said) {
        (None, None) => Ok(Vec::new()),
        (Some(one), None | Some([])) => Err(Refusal::Unfitting {
            id: one.rule.id.to_owned(),
            field: "linked",
        }),
        (None, Some(_)) => Err(Refusal::Unfitting {
            id: LINKED.trim_end_matches('.').to_owned(),
            field: "linked",
        }),
        (Some(_), Some(said)) => targets::read(said),
    }
}

fn permission(said: SaidPermission) -> Result<Permission, Refusal> {
    let rule = rule_of(&said.id).ok_or_else(|| Refusal::UnknownPermission(said.id.clone()))?;
    if rule.optional_only && said.required {
        return Err(Refusal::MustBeOptional(said.id));
    }
    let reach = reach(rule, &said)?;
    let why = required(said.why, &format!("why ({})", rule.id))?;
    if !text_well_formed(&why, LONGEST_WHY) {
        return Err(Refusal::BadField("why"));
    }
    Ok(Permission {
        rule,
        required: said.required,
        why,
        reach,
    })
}

fn reach(rule: &'static Rule, said: &SaidPermission) -> Result<Reach, Refusal> {
    let given = [
        ("list", said.list.is_some()),
        ("folder", said.folder.is_some()),
        ("hosts", said.hosts.is_some()),
        ("event", said.event.is_some()),
        ("kind", said.kind.is_some()),
    ];
    // The diary is named by its kind to write in it too, never by the name of a folder.
    if rule.id == WRITE && said.kind.as_deref() == Some(DIARY) {
        let alone =
            said.root.is_none() && given.iter().filter(|(_, present)| *present).count() == 1;
        return match alone {
            true => Ok(Reach::Diary),
            false => Err(Refusal::Unfitting {
                id: rule.id.to_owned(),
                field: "kind",
            }),
        };
    }
    let takes = rule.narrowing.field();
    if let Some((field, _)) = given
        .iter()
        .find(|(field, present)| *present && Some(*field) != takes)
    {
        return Err(Refusal::Unfitting {
            id: rule.id.to_owned(),
            field,
        });
    }
    // A folder of Tisty's own goes where the person's may, and one permission names one place.
    if said.root.is_some() && (rule.narrowing != Narrowing::OptionalFolder || said.folder.is_some())
    {
        return Err(Refusal::Unfitting {
            id: rule.id.to_owned(),
            field: "root",
        });
    }
    let unfitting = |field| Refusal::Unfitting {
        id: rule.id.to_owned(),
        field,
    };
    match rule.narrowing {
        Narrowing::Nothing => Ok(Reach::Everything),
        Narrowing::OptionalList => match &said.list {
            None => Ok(Reach::Everything),
            Some(list) if text_well_formed(list, LONGEST_PLACE) => Ok(Reach::List(list.clone())),
            Some(_) => Err(unfitting("list")),
        },
        Narrowing::OptionalFolder => match &said.folder {
            None if said.root.is_some() => said
                .root
                .as_deref()
                .and_then(Root::named)
                .map(Reach::Root)
                .ok_or_else(|| unfitting("root")),
            None => Ok(Reach::Everything),
            Some(folder) if text_well_formed(folder, LONGEST_PLACE) => {
                Ok(Reach::Folder(folder.clone()))
            }
            Some(_) => Err(unfitting("folder")),
        },
        Narrowing::RequiredHosts => hosts(rule, said.hosts.as_deref().unwrap_or_default()),
        Narrowing::RequiredEvent => said
            .event
            .as_deref()
            .and_then(|on| EVENTS.iter().find(|one| **one == on))
            .map(|on| Reach::Event((*on).to_owned()))
            .ok_or_else(|| unfitting("event")),
        Narrowing::RequiredType => said
            .kind
            .as_deref()
            .filter(|kind| type_well_formed(kind))
            .map(|kind| Reach::Type(kind.to_owned()))
            .ok_or_else(|| unfitting("kind")),
    }
}

fn hosts(rule: &'static Rule, said: &[String]) -> Result<Reach, Refusal> {
    if said.is_empty() {
        return Err(Refusal::Unfitting {
            id: rule.id.to_owned(),
            field: "hosts",
        });
    }
    let mut hosts = BTreeSet::new();
    for host in said {
        if !host_well_formed(host) || !hosts.insert(host.clone()) {
            return Err(Refusal::BadHost(host.clone()));
        }
    }
    Ok(Reach::Hosts(hosts.into_iter().collect()))
}

// The id names its folder in `cache/addons/` and its origin in the `tisty-plugin` scheme.
pub fn id_well_formed(id: &str) -> bool {
    (3..=LONGEST_ID).contains(&id.len())
        && id.starts_with(|c: char| c.is_ascii_lowercase())
        && !id.ends_with('-')
        && !id.contains("--")
        && id
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

pub(crate) fn type_well_formed(kind: &str) -> bool {
    match kind.split_once('/') {
        Some((plugin, name)) => id_well_formed(plugin) && key_well_formed(name),
        None => key_well_formed(kind),
    }
}

pub(crate) fn text_well_formed(said: &str, longest: usize) -> bool {
    !said.trim().is_empty()
        && said.trim() == said
        && said.chars().count() <= longest
        && !said
            .chars()
            .any(|c| c.is_control() || hidden_or_reordering(c))
}

// Shown in the install dialog: text that hides or reorders itself could pass for another plugin.
pub fn hidden_or_reordering(c: char) -> bool {
    matches!(c,
        '\u{ad}' | '\u{61c}' | '\u{115f}' | '\u{1160}' | '\u{180e}' | '\u{200b}'..='\u{200f}'
        | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{2800}' | '\u{3164}' | '\u{feff}' | '\u{ffa0}' | '\u{e0000}'..='\u{e0fff}')
}

// A name alone, lowercase: no scheme, port, wildcard or bare address, so what is approved is what is reached.
// `localhost` at the end names this computer: the window's own channel and every plugin's files are served under it.
pub(crate) fn host_well_formed(host: &str) -> bool {
    let labels: Vec<&str> = host.split('.').collect();
    host.len() <= LONGEST_HOST
        && labels.len() >= 2
        && labels.iter().all(|label| {
            (1..=63).contains(&label.len())
                && !label.starts_with('-')
                && !label.ends_with('-')
                && label
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        })
        && labels
            .last()
            .is_some_and(|top| *top != "localhost" && top.chars().any(|c| c.is_ascii_lowercase()))
}

#[cfg(test)]
#[path = "manifest_test.rs"]
mod tests;
