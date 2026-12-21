use std::process::Child;

/// Holds a program with all it starts, so none of it outlives the run that asked for it, nor Tisty.
// Only what a plugin runs is held so, and a build without them has none.
#[cfg_attr(not(tisty_flag = "plugins"), allow(dead_code))]
pub trait Tether {
    /// Dropping what this gives ends the child and whatever it started.
    fn tethered(&self, child: &Child) -> std::io::Result<Box<dyn Send>>;
    /// Ends all still held as Tisty quits. Nothing where the system does it by itself.
    fn let_go_of_all(&self) {}
}
