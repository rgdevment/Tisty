/// Who this machine and this person are. `None` is "the system did not say", and the person sees the default name.
pub trait Identity {
    /// Blocks while a process runs on some systems: never ask from the window's thread.
    fn computer_name(&self) -> Option<String>;
    fn user_name(&self) -> Option<String>;
    /// The same across starts and reinstalls, and different on every machine.
    fn machine_id(&self) -> Option<String>;
    fn language(&self) -> Option<String>;
    fn languages(&self) -> Vec<String>;
    /// Never empty: at the least, `Facts::NAME`.
    fn os_version(&self) -> String;
}
