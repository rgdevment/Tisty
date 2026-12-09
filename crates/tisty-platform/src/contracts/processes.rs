use std::path::Path;
use std::process::{Child, Command};

/// Starting and ending child processes. It only says whether a file would start, and leaves the
/// choice of program to the caller; it sets no deadline and reads no output.
pub trait Processes {
    /// No window on Windows, a group of its own on Unix.
    fn alone(&self, command: &mut Command);
    /// No window, and nothing else: the command line gives its children no group of their own.
    fn windowless(&self, _command: &mut Command) {}
    /// Always ends the child itself and never fails; blocks while the system ends the tree.
    fn felled(&self, child: &mut Child);
    /// Whether the system would start `at` as a program: on Unix, a file with an execute bit.
    fn runnable(&self, at: &Path) -> bool {
        at.is_file()
    }
    /// The program file name of the process that started this one, when the system says.
    fn parent_name(&self) -> Option<String> {
        None
    }
    /// The id of the process that started this one, when the system says.
    fn parent_id(&self) -> Option<u32> {
        None
    }
}
