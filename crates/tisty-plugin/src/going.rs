use serde::Serialize;

/// What the next major version lets go of. Every version of this one keeps it, and says what to use instead.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Going {
    #[serde(skip)]
    pub name: &'static str,
    /// The version of the API that first said it.
    pub since: &'static str,
    /// What to use in its place.
    pub instead: &'static str,
}

pub const PERMISSIONS: &str = "permissions";

pub const CALLS: &[Going] = &[];

/// What a manifest may no longer say then: a permission by its id, or a word by the list it is in.
pub const IN_MANIFEST: &[(&str, Going)] = &[];
