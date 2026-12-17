// Anywhere but a phone the shell only compiles, so the workspace's desktop checks still read it.
#[cfg(target_os = "android")]
#[path = "android/mod.rs"]
mod system;
#[cfg(target_os = "ios")]
#[path = "ios/mod.rs"]
mod system;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
#[path = "elsewhere/mod.rs"]
mod system;

pub use system::{folders, plugin, reach_ready, scanner, secrets, show, started};
