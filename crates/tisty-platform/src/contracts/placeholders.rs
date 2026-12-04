use std::path::Path;

/// Files a cloud left without their body. `false` is "could not tell, or it does not apply".
pub trait Placeholders {
    const FETCHES: bool = false;

    /// Reads attributes only: opening the file would bring it down.
    fn held_away(&self, _at: &Path) -> bool {
        false
    }

    /// Blocks until the cloud answers.
    fn fetched(&self, _at: &Path) -> bool {
        false
    }
}
