use std::process::{Child, Command};

/// Starting and ending child processes. It picks no program, sets no deadline and reads no output.
pub trait Processes {
    /// No window on Windows, a group of its own on Unix.
    fn alone(&self, command: &mut Command);
    /// No window, and nothing else: the command line gives its children no group of their own.
    fn windowless(&self, _command: &mut Command) {}
    /// Always ends with `child.kill()` and never fails; blocks while the system ends the tree.
    fn felled(&self, child: &mut Child);
}
