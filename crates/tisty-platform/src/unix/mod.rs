//! What macOS and Linux, and later Android and iOS, do alike, written once for whichever of them runs.

mod file_identity;
mod permissions;

#[cfg(test)]
#[path = "folders_test.rs"]
mod folders_test;
#[cfg(test)]
#[path = "permissions_test.rs"]
mod permissions_test;
