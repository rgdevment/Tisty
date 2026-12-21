use std::sync::LazyLock;

use crate::keys::Roots;
use crate::sealed::Sealed;

const ROOTS: &str = include_str!("../keys/roots.json");
const LIST: &str = include_str!("../keys/list.json");

static ROOTS_READ: LazyLock<Option<Roots>> =
    LazyLock::new(|| serde_json::from_str(ROOTS).unwrap_or_default());
static LIST_READ: LazyLock<Option<Sealed>> =
    LazyLock::new(|| serde_json::from_str(LIST).unwrap_or_default());

pub fn roots() -> Option<&'static Roots> {
    ROOTS_READ.as_ref()
}

pub fn list() -> Option<&'static Sealed> {
    LIST_READ.as_ref()
}

#[cfg(test)]
#[path = "compiled_test.rs"]
mod tests;
