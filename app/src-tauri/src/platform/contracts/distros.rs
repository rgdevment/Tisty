use crate::wiring::places::{DistroHome, Registered};

/// The WSL distributions where assistants live.
pub trait Distros {
    /// Never starts a distribution: it only reads what is registered.
    fn registered(&self) -> Vec<Registered>;
    fn running(&self) -> Vec<String>;
    fn owned_by(&self, name: &str, home: &DistroHome) -> bool;
}
