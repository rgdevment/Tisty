//! What the window needs from the system it runs on, one contract per capability, kept on the one `Current`.

#![expect(
    dead_code,
    unused_imports,
    reason = "the contracts come before any system keeps them; once all are kept this turns into a warning"
)]

mod contracts;

pub use contracts::autostart::Autostart;
pub use contracts::command_reach::CommandReach;
pub use contracts::distros::Distros;
pub use contracts::file_stamp::FileStamp;
pub use contracts::global_shortcut::GlobalShortcut;
pub use contracts::lifecycle::Lifecycle;
pub use contracts::links::Links;
pub use contracts::notices::Notices;
pub use contracts::pasting::Pasting;
pub use contracts::pdf::Pdf;
pub use contracts::pictures::Pictures;
pub use contracts::quick_window::QuickWindow;
pub use contracts::shop::Shop;
pub use contracts::sight::Sight;
pub use contracts::spelling::Spelling;
pub use contracts::tray::Tray;
pub use contracts::updates::Updates;
pub use contracts::vault::Vault;
pub use tisty_platform::{Current, Facts};

#[cfg(target_os = "windows")]
#[path = "windows/mod.rs"]
mod system;
#[cfg(target_os = "macos")]
#[path = "macos/mod.rs"]
mod system;

#[cfg(not(any(windows, target_os = "macos")))]
compile_error!("Tisty builds for macOS and Windows only");
