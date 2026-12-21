use std::sync::LazyLock;

use crate::keys::{self, Keys, Roots};
use crate::sealed::Sealed;

const ROOTS: &str = include_str!("../keys/roots.json");
const LIST: &str = include_str!("../keys/list.json");

static ROOTS_READ: LazyLock<Option<Roots>> =
    LazyLock::new(|| serde_json::from_str(ROOTS).unwrap_or_default());
static LIST_READ: LazyLock<Option<Keys>> = LazyLock::new(|| {
    let list: Option<Sealed> = serde_json::from_str(LIST).unwrap_or_default();
    keys::opened(&list?, ROOTS_READ.as_ref()?).ok()
});

pub fn roots() -> Option<&'static Roots> {
    ROOTS_READ.as_ref()
}

pub fn list() -> Option<&'static Keys> {
    LIST_READ.as_ref()
}

#[cfg(test)]
#[path = "compiled_test.rs"]
mod tests;
