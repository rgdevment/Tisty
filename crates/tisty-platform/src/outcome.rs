/// Why a contract could not do what it was asked.
#[derive(Debug)]
pub enum Error {
    /// This system or this session does not have it; asking again never helps.
    Unsupported,
    /// The system or the person said no; the system's settings can change that.
    Denied,
    /// It failed this time.
    Failed(std::io::Error),
}

impl From<std::io::Error> for Error {
    fn from(failed: std::io::Error) -> Self {
        Self::Failed(failed)
    }
}

/// How much of an optional contract this system has, so the window shows the option, tells its difference or hides it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Support {
    Native,
    Limited(&'static str),
    Absent,
}
