//! The window's contracts on macOS, kept on `tisty_platform::Current` so there is one `Current` to name.

mod autostart;
mod chimes;
mod command_reach;
mod distros;
mod file_stamp;
#[cfg(tisty_flag = "plugins")]
mod folder_guard;
mod frame_guard;
#[cfg(feature = "isolation-probe")]
pub mod frame_probe;
mod global_shortcut;
mod lifecycle;
mod links;
mod material;
mod notices;
mod pasting;
mod pdf;
mod pictures;
mod plugin_frames;
mod quick_window;
mod roots;
mod shop;
mod sight;
mod spelling;
mod tether;
mod tray;
mod updates;
mod vault;

#[cfg(test)]
#[path = "conformance_test.rs"]
mod conformance_test;
