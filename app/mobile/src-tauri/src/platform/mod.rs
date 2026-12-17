// Anywhere but a phone the shell only compiles, so the workspace's desktop checks still read it.
#[cfg(target_os = "android")]
#[path = "android/mod.rs"]
mod system;
#[cfg(not(target_os = "android"))]
#[path = "elsewhere/mod.rs"]
mod system;

pub use system::{
    NOT_OFFERED, browse, folders, google, google_token, plugin, reach_ready, returned, scanner,
    secrets, show, sign_in, started,
};
