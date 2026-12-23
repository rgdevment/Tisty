//! What the window needs from the system it runs on, one contract per capability, kept on the one `Current`.

mod contracts;

#[cfg(test)]
mod conformance;

pub use contracts::autostart::Autostart;
pub use contracts::chimes::Chimes;
pub use contracts::command_reach::CommandReach;
pub use contracts::distros::Distros;
pub use contracts::file_stamp::FileStamp;
#[cfg(tisty_flag = "plugins")]
pub use contracts::folder_guard::{FolderGuard, Guard};
pub use contracts::global_shortcut::GlobalShortcut;
pub use contracts::lifecycle::Lifecycle;
pub use contracts::links::Links;
pub use contracts::material::Material;
pub use contracts::notices::Notices;
#[cfg(tisty_flag = "plugins")]
pub use contracts::notices::{Notice, Shows};
pub use contracts::pasting::Pasting;
pub use contracts::pdf::Pdf;
pub use contracts::pictures::Pictures;
pub use contracts::plugin_frames::PluginFrames;
pub use contracts::quick_window::QuickWindow;
pub use contracts::roots::Roots;
pub use contracts::shop::Shop;
pub use contracts::sight::Sight;
pub use contracts::spelling::Spelling;
pub use contracts::tether::Tether;
pub use contracts::tray::Tray;
pub use contracts::updates::Updates;
pub use contracts::vault::Vault;
#[cfg(feature = "isolation-probe")]
pub use system::frame_probe;
pub use tisty_platform::{Current, Facts};

#[cfg(windows)]
mod plain;
#[cfg(target_os = "windows")]
#[path = "windows/mod.rs"]
mod system;
#[cfg(target_os = "macos")]
#[path = "macos/mod.rs"]
mod system;
// Off Windows only the tests read it, so what Windows alone calls goes unused there.
#[cfg(all(test, not(windows)))]
#[allow(dead_code)]
mod plain;

#[cfg(not(any(windows, target_os = "macos")))]
compile_error!("Tisty builds for macOS and Windows only");
