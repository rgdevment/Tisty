use std::collections::BTreeSet;

use semver::Version;
use serde::Deserialize;

use crate::contributes::Block;
use crate::fences;
use crate::manifest::{Permission, required, text_well_formed};
use crate::package::sha256;
use crate::{Refusal, license};

pub const PERMISSION: &str = "libraries.bundled";
// Under a plugin's own address, where its frames load what it declares. No package may hold it.
pub const SEGMENT: &str = "@uses";

pub(crate) const MOST_USED: usize = 20;
pub(crate) const MOST_BUNDLED: usize = 200;
const LONGEST_NAME: usize = 214;

/// A library Tisty brings once, for every plugin that declares it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Library {
    /// Its package and major version, as a manifest declares it: `mermaid@11`.
    pub named: &'static str,
    /// Each file it is made of, as `sha256sum` writes it, under the exact version it was made from.
    pub table: &'static str,
    /// The fence of Tisty's own whose drawer alone it is lent to. Whoever does not draw it carries a copy.
    pub fence: Option<&'static str>,
}

/// The ones the installer carries, once, for the window and the plugins alike. Their tables are written by
/// `pnpm run libraries` in `app`, and the window does not build with files that say otherwise.
pub const SHARED: &[Library] = &[Library {
    named: "mermaid@13",
    table: include_str!("libraries/mermaid@13.sha256"),
    fence: Some(fences::MERMAID),
}];

impl Library {
    fn package(&self) -> &'static str {
        self.named
            .rsplit_once('@')
            .map_or(self.named, |(package, _)| package)
    }

    // The fence it is lent for, when none of these blocks draws it.
    fn undrawn(&self, blocks: &[Block]) -> Option<&'static str> {
        self.fence
            .filter(|fence| !blocks.iter().any(|one| one.language == *fence))
    }

    fn print_of(&self, file: &str) -> Option<&'static str> {
        self.table
            .lines()
            .filter_map(|line| line.split_once("  "))
            .find_map(|(print, name)| (name == file).then_some(print))
    }
}

/// A production library the plugin carries in its own package.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bundled {
    pub name: String,
    pub version: Version,
    pub license: String,
    /// Changed by the plugin's build, so Tisty's own copy cannot stand in for it.
    pub modified: bool,
}

#[derive(Deserialize)]
#[cfg_attr(feature = "contract", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub(crate) struct SaidBundled {
    #[cfg_attr(feature = "contract", schemars(required))]
    name: Option<String>,
    #[cfg_attr(feature = "contract", schemars(required))]
    version: Option<String>,
    #[cfg_attr(feature = "contract", schemars(required))]
    license: Option<String>,
    #[serde(default)]
    modified: bool,
}

pub(crate) fn uses(said: Vec<String>, shared: &[Library]) -> Result<Vec<String>, Refusal> {
    if said.len() > MOST_USED {
        return Err(Refusal::BadField("uses"));
    }
    let mut seen = BTreeSet::new();
    for one in &said {
        if !shared.iter().any(|library| library.named == one) {
            if !text_well_formed(one, LONGEST_NAME) {
                return Err(Refusal::BadField("uses"));
            }
            return Err(Refusal::UnknownLibrary(one.clone()));
        }
        if !seen.insert(one) {
            return Err(Refusal::Repeated(one.clone()));
        }
    }
    Ok(said)
}

/// Each library of Tisty's goes one way: lent to who may have it, and in the package of anyone else.
pub(crate) fn lent(
    uses: &[String],
    bundles: &[Bundled],
    blocks: &[Block],
    shared: &[Library],
) -> Result<(), Refusal> {
    for library in shared {
        if let Some(fence) = library.undrawn(blocks) {
            match uses.iter().any(|one| one == library.named) {
                true => {
                    return Err(Refusal::NotLent {
                        library: library.named,
                        fence,
                    });
                }
                false => continue,
            }
        }
        let carried = |one: &Bundled| !one.modified && one.name == library.package();
        if bundles.iter().any(carried) {
            return Err(Refusal::BundlesShared(library.package().to_owned()));
        }
    }
    Ok(())
}

pub(crate) fn bundles(
    said: Vec<SaidBundled>,
    permissions: &[Permission],
) -> Result<Vec<Bundled>, Refusal> {
    if said.len() > MOST_BUNDLED {
        return Err(Refusal::BadField("bundles"));
    }
    let asked = permissions.iter().find(|one| one.rule.id == PERMISSION);
    let unfitting = |field| {
        Err(Refusal::Unfitting {
            id: PERMISSION.to_owned(),
            field,
        })
    };
    match asked {
        None if !said.is_empty() => return Err(Refusal::BundlesUnasked),
        Some(_) if said.is_empty() => return unfitting("bundles"),
        // What the package carries runs either way, so it cannot be turned down on its own.
        Some(one) if !one.required => return unfitting("required"),
        _ => {}
    }
    let mut seen = BTreeSet::new();
    let mut bundled = Vec::with_capacity(said.len());
    for one in said {
        let name = required(one.name, "bundles.name")?;
        if !name_well_formed(&name) {
            return Err(Refusal::BadField("bundles.name"));
        }
        let version = Version::parse(&required(one.version, "bundles.version")?)
            .map_err(|_| Refusal::BadField("bundles.version"))?;
        let license = license::read(required(one.license, "bundles.license")?)?;
        // One package may come in two versions, never twice in one.
        if !seen.insert((name.clone(), version.clone())) {
            return Err(Refusal::Repeated(name));
        }
        bundled.push(Bundled {
            name,
            version,
            license,
            modified: one.modified,
        });
    }
    Ok(bundled)
}

// npm's own names, scoped or not.
fn name_well_formed(name: &str) -> bool {
    let bare = |one: &str| {
        one.starts_with(|c: char| c.is_ascii_alphanumeric())
            && one
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
    };
    name.len() <= LONGEST_NAME
        && match name.strip_prefix('@') {
            Some(scoped) => scoped
                .split_once('/')
                .is_some_and(|(scope, one)| bare(scope) && bare(one)),
            None => bare(name),
        }
}

/// One file of a shared library, only as the table names it and only with the bytes the table pinned. `read` answers
/// for the place all of them lie in, each under its own name.
pub fn copy(
    read: impl FnOnce(&str) -> Option<Vec<u8>>,
    shared: &[Library],
    named: &str,
    file: &str,
) -> Option<Vec<u8>> {
    let library = shared.iter().find(|one| one.named == named)?;
    let print = library.print_of(file)?;
    let bytes = read(&format!("{named}/{file}"))?;
    (sha256(&bytes) == print).then_some(bytes)
}

#[cfg(test)]
#[path = "libraries_test.rs"]
mod tests;
