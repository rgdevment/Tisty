use semver::Version;

use crate::Refusal;

// The major Tisty shares with its API and the newest minor it knows: every 1.x serves all of 1.x, and 2 promises nothing to 1.
pub const SERVED: &[(u64, u64)] = &[(1, 0)];

// Goes up when only words or what a plugin carries of Tisty change, and back to 0 with the next minor.
const PATCH: u64 = 0;

/// The first Tisty that serves each minor: an older one may install the plugin, and lacks its calls.
pub const SINCE: &[((u64, u64), Version)] = &[((1, 0), Version::new(1, 61, 0))];

/// The version of the contract and of the kit that travels with it.
pub fn newest() -> Version {
    let (major, minor) = SERVED[SERVED.len() - 1];
    Version::new(major, minor, PATCH)
}

pub fn served(said: &str) -> Result<Version, Refusal> {
    let api = Version::parse(said).map_err(|_| Refusal::ApiUnreadable(said.to_owned()))?;
    if !api.pre.is_empty() || !api.build.is_empty() {
        return Err(Refusal::ApiUnreadable(said.to_owned()));
    }
    serves(&api, SERVED)?;
    Ok(api)
}

pub fn serves(api: &Version, served: &[(u64, u64)]) -> Result<(), Refusal> {
    let Some(&(_, newest_minor)) = served.iter().find(|(major, _)| *major == api.major) else {
        let ahead = served.iter().all(|(major, _)| *major < api.major);
        return Err(match ahead {
            true => Refusal::ApiAhead(api.clone()),
            false => Refusal::ApiMajor(api.clone()),
        });
    };
    if api.minor > newest_minor {
        return Err(Refusal::ApiAhead(api.clone()));
    }
    Ok(())
}

#[cfg(test)]
#[path = "api_test.rs"]
mod tests;
