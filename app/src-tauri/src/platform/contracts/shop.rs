use tauri::AppHandle;

use crate::shop::{Shelf, Trouble};

/// The system's store. The verdict on what it says stays common.
pub trait Shop {
    fn settled(&self) -> Option<Shelf>;
    fn sold(&self) -> bool;
    fn owner(&self, app: &AppHandle) -> Option<isize>;
    fn asked(&self, window: isize, waits: bool) -> Shelf;
    fn take(
        &self,
        window: isize,
        told: impl FnMut(&'static str, u64) + Send + 'static,
    ) -> Result<(), Trouble>;
}
