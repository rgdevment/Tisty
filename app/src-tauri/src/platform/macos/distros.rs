use crate::platform::{Current, Distros};
use crate::wiring::places::{DistroHome, Registered};

impl Distros for Current {
    fn registered(&self) -> Vec<Registered> {
        Vec::new()
    }

    fn running(&self) -> Vec<String> {
        Vec::new()
    }

    fn owned_by(&self, _: &str, _: &DistroHome) -> bool {
        false
    }
}
