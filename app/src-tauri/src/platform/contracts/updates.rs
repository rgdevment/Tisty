use std::io;
use std::path::Path;

use tauri_plugin_updater::Update;

/// Whether this copy can be replaced. Looking for versions and checking signatures stay common.
pub trait Updates {
    fn replaceable(&self) -> bool;
    fn mounted(&self, running: Option<&Path>) -> bool;
    fn translated(&self) -> bool;
    fn returns(&self, seen: bool) -> io::Result<()>;
    fn readied(&self, update: Update, reopens: bool) -> Update;
}
