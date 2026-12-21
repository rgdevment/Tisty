/// The folders of the person a system opens to a program only once they say so.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Guard {
    /// Under the home, each with a yes of its own; `/*` stands for every folder there.
    pub home: &'static [&'static str],
    /// Where the drives that are not this computer's own appear, one folder each.
    pub drives: &'static str,
    /// What the system fails with there, unlike a folder closed by its own permissions.
    pub refuses_with: i32,
}

/// Whether the first look at a folder may bring up a question of the system's own. No system tells beforehand.
pub trait FolderGuard {
    const GUARD: Option<Guard>;
}
