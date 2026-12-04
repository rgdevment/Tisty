//! Where this system keeps a person's tokens: the one place in the carrier that asks which system it runs on.

#[cfg(target_os = "windows")]
#[path = "windows/mod.rs"]
mod system;
#[cfg(target_os = "macos")]
#[path = "macos/mod.rs"]
mod system;
#[cfg(all(unix, not(target_os = "macos")))]
#[path = "linux/mod.rs"]
mod system;
#[cfg(unix)]
mod unix;

pub use system::exports;
