use crate::Refusal;
use crate::manifest::text_well_formed;

// The refusal shows it to the person, so what is not plain and short is not repeated.
const LONGEST_SHOWN: usize = 60;

// What a plugin, and each library it bundles, may be under: the licences that fit the AGPL Tisty is under. Another one
// that fits goes here alone, by its SPDX name, and `node scripts/plugin-kit.mjs` takes it to the template's check.
pub const LICENSES: &[&str] = &[
    "MIT",
    "ISC",
    "BSD-2-Clause",
    "BSD-3-Clause",
    "Apache-2.0",
    "MPL-2.0",
    "LGPL-3.0",
    "GPL-3.0",
    "AGPL-3.0",
];

const GNU: &[&str] = &["LGPL-3.0", "GPL-3.0", "AGPL-3.0"];

/// Every name `fits` takes, spelled out.
pub fn all() -> Vec<String> {
    let ended = GNU
        .iter()
        .flat_map(|one| ["-only", "-or-later"].map(|ending| format!("{one}{ending}")));
    LICENSES
        .iter()
        .map(|one| (*one).to_owned())
        .chain(ended)
        .collect()
}

// SPDX now writes the GNU ones with their ending, and each is still the version the list names.
pub fn fits(said: &str) -> bool {
    LICENSES.contains(&said)
        || ["-only", "-or-later"].iter().any(|ending| {
            said.strip_suffix(ending)
                .is_some_and(|bare| GNU.contains(&bare))
        })
}

pub fn read(said: String) -> Result<String, Refusal> {
    if fits(&said) {
        Ok(said)
    } else if !text_well_formed(&said, LONGEST_SHOWN) {
        Err(Refusal::BadField("license"))
    } else {
        Err(Refusal::BadLicense(said))
    }
}

#[cfg(test)]
#[path = "license_test.rs"]
mod tests;
