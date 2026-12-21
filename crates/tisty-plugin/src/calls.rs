use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

#[cfg(feature = "contract")]
pub mod contract;
pub mod docs;
mod held;
mod refused;
pub mod tasks;
#[cfg(feature = "contract")]
pub mod ui;

pub use held::{Day, Few, Id, Mark, Text, plain};
pub use refused::{Ask, By, FOLDERS, Lacks, Refused, Why};

pub trait Call: DeserializeOwned {
    const NAME: &'static str;
    type Value: Serialize;
}

pub const LONGEST_WAIT_MS: u64 = 10_000;
pub const MOST_RUNNING_EACH: usize = 4;

pub fn read<C: Call>(args: &Value) -> Result<C, Refused> {
    if !args.is_object() {
        return Err(Refused::Invalid);
    }
    C::deserialize(args).map_err(|_| Refused::Invalid)
}

#[cfg(test)]
#[path = "calls_test.rs"]
mod tests;
