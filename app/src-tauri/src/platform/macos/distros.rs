use crate::platform::{Current, Distros};
use crate::wiring::places::{DistroHome, Os, Registered};

impl Distros for Current {
    const OS: Os = Os::Macos;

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
