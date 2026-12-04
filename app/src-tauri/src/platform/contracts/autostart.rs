use std::io;

use crate::waking::Waking;

/// Opening Tisty with the system. Whether a development copy offers it stays common.
pub trait Autostart {
    fn waking(&self) -> Waking;
    /// Turning off what was not there is no failure; only this copy's entry is touched.
    fn wake(&self, wanted: bool) -> io::Result<()>;
}
