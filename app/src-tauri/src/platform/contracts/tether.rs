use std::process::Child;

use tisty_core::processes::Tied;

/// Holds a program with all it starts, so none of it outlives the run that asked for it, nor Tisty.
pub trait Tether {
    /// Dropping what this gives ends the child and whatever it started, unless it is loosed first.
    fn tethered(&self, child: &Child) -> std::io::Result<Tied>;
    /// Ends all still held as Tisty quits. Nothing where the system does it by itself.
    fn let_go_of_all(&self) {}
}
