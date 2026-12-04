use std::path::Path;

/// Files a cloud left without their body. `false` is "could not tell, or it does not apply".
pub trait Placeholders {
    const FETCHES: bool;
    /// Reads attributes only: opening the file would bring it down.
    fn held_away(&self, at: &Path) -> bool;
    /// Blocks until the cloud answers.
    fn fetched(&self, at: &Path) -> bool;
}
