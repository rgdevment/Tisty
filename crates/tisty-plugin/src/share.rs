use crate::manifest::{Reach, host_well_formed};
use crate::record::{Grant, Installed, Standing};

pub const PROVIDER: &str = "share.provider";
pub const NETWORK: &str = "network.fetch";

pub const LONGEST_TITLE: usize = 500;
pub const LONGEST_TEXT: usize = 950_000;
pub const LONGEST_SHARE: usize = 200;
pub const LONGEST_LINK: usize = 2_048;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Provider {
    pub id: String,
    pub hosts: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Withheld {
    Disabled,
    NoProvider,
    NoNetwork,
}

pub fn provider(installed: &Installed, served: &[(u64, u64)]) -> Result<Provider, Withheld> {
    if installed.standing(served) != Standing::Ready {
        return Err(Withheld::Disabled);
    }
    if held(installed, PROVIDER).next().is_none() {
        return Err(Withheld::NoProvider);
    }
    let hosts = hosts(installed);
    if hosts.is_empty() {
        return Err(Withheld::NoNetwork);
    }
    Ok(Provider {
        id: installed.id.clone(),
        hosts,
    })
}

// Only what was approved, and judged again: a record is a file on disk, and no name it holds may reach this computer.
pub fn hosts(installed: &Installed) -> Vec<String> {
    let mut hosts: Vec<String> = held(installed, NETWORK)
        .flat_map(hosts_of)
        .filter(|host| host_well_formed(host))
        .cloned()
        .collect();
    hosts.sort();
    hosts.dedup();
    hosts
}

fn held<'a>(installed: &'a Installed, id: &'static str) -> impl Iterator<Item = &'a Grant> {
    installed
        .granted
        .iter()
        .filter(move |one| one.id == id && installed.within_ceiling(one))
}

fn hosts_of(grant: &Grant) -> &[String] {
    match &grant.reach {
        Reach::Hosts(hosts) => hosts,
        _ => &[],
    }
}

#[cfg(test)]
#[path = "share_test.rs"]
mod tests;
