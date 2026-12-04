//! The bits Windows sets on a file a cloud keeper holds away, read without asking Windows.

pub(crate) const OFFLINE: u32 = 0x0000_1000;
pub(crate) const REPARSE_POINT: u32 = 0x0000_0400;
pub(crate) const RECALL_ON_OPEN: u32 = 0x0004_0000;
pub(crate) const RECALL_ON_DATA_ACCESS: u32 = 0x0040_0000;

pub(crate) fn marked(attributes: u32) -> bool {
    attributes & (OFFLINE | RECALL_ON_DATA_ACCESS) != 0
        || attributes & (REPARSE_POINT | RECALL_ON_OPEN) == REPARSE_POINT | RECALL_ON_OPEN
}

#[cfg(test)]
#[path = "attributes_test.rs"]
mod tests;
