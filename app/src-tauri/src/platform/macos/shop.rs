use tauri::AppHandle;

use crate::platform::{Current, Shop};
use crate::shop::{Shelf, Trouble};

impl Shop for Current {
    fn settled(&self) -> Option<Shelf> {
        None
    }

    fn sold(&self) -> bool {
        false
    }

    fn owner(&self, _app: &AppHandle) -> Option<isize> {
        None
    }

    fn asked(&self, _window: isize, _waits: bool) -> Shelf {
        Shelf::Silent
    }

    fn take(
        &self,
        _window: isize,
        _told: impl FnMut(&'static str, u64) + Send + 'static,
    ) -> Result<(), Trouble> {
        Err(Trouble::Gone)
    }
}
